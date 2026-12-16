import sys
import os
import json
import math
import time
import bpy
from mathutils import Euler, Quaternion, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from geometry_builder import build_part_object
from modifier_ops import apply_modifiers
from material_uv import create_material, apply_uv_projection
from mesh_diagnostics import inspect_mesh, render_studio_preview, _compute_scene_bounds, _export_selected_glb, _export_selected_fbx


def _apply_local_transform(obj, tf):
    obj.location = Vector(tf["position"])
    qx, qy, qz, qw = tf["rotation"]
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = Quaternion((qw, qx, qy, qz))
    obj.scale = Vector(tf["scale"])


def _bind_part_to_bone(obj, arm_obj, bone_name):
    vg = obj.vertex_groups.new(name=bone_name)
    vert_indices = [v.index for v in obj.data.vertices]
    if vert_indices:
        vg.add(vert_indices, 1.0, "REPLACE")

    obj.parent = arm_obj
    obj.matrix_parent_inverse = arm_obj.matrix_world.inverted()

    mod = obj.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = arm_obj
    mod.use_vertex_groups = True


def _build_armature(rig_spec):
    arm_data = bpy.data.armatures.new(name=f"{rig_spec['rig_name']}_Armature")
    arm_data.display_type = "OCTAHEDRAL"
    arm_obj = bpy.data.objects.new(rig_spec["rig_name"], arm_data)
    bpy.context.scene.collection.objects.link(arm_obj)

    bpy.ops.object.select_all(action="DESELECT")
    arm_obj.select_set(True)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")

    edit_bones = {}
    for b in rig_spec["bones"]:
        eb = arm_data.edit_bones.new(b["name"])
        head = Vector(b["head"])
        tail = Vector(b["tail"])
        if (tail - head).length < 0.05:
            tail = head + Vector((0.0, 0.0, 0.08))
        eb.head = head
        eb.tail = tail
        eb.roll = math.radians(float(b.get("roll_deg", 0.0)))
        eb.use_connect = False
        edit_bones[b["name"]] = eb

    for b in rig_spec["bones"]:
        p_name = b.get("parent")
        if p_name and p_name in edit_bones:
            edit_bones[b["name"]].parent = edit_bones[p_name]

    bpy.ops.object.mode_set(mode="OBJECT")
    return arm_obj


def _bake_animation_clips(arm_obj, clips):
    if not arm_obj.animation_data:
        arm_obj.animation_data_create()

    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="POSE")

    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"

    created_actions = []
    for clip in clips:
        clip_name = clip["name"]
        action = bpy.data.actions.new(name=clip_name)
        arm_obj.animation_data.action = action

        for pb in arm_obj.pose.bones:
            pb.location = Vector((0.0, 0.0, 0.0))
            pb.rotation_euler = Euler((0.0, 0.0, 0.0), "XYZ")

        for track in clip["tracks"]:
            bname = track["bone_name"]
            if bname not in arm_obj.pose.bones:
                continue
            pb = arm_obj.pose.bones[bname]
            for kf in track["keyframes"]:
                frame = int(kf["frame"])
                rot_deg = kf["rotation_deg"]
                loc_off = kf.get("location_offset", [0.0, 0.0, 0.0])
                pb.rotation_euler = Euler(
                    (
                        math.radians(rot_deg[0]),
                        math.radians(rot_deg[1]),
                        math.radians(rot_deg[2]),
                    ),
                    "XYZ",
                )
                pb.location = Vector(loc_off)
                pb.keyframe_insert(data_path="rotation_euler", frame=frame)
                pb.keyframe_insert(data_path="location", frame=frame)

        for fcurve in action.fcurves:
            for kp in fcurve.keyframe_points:
                kp.interpolation = "BEZIER"

        created_actions.append((clip_name, int(clip["frame_start"]), int(clip["frame_end"]), action))

    # Push all actions onto NLA tracks so glTF exports every clip cleanly
    arm_obj.animation_data.action = None
    for clip_name, f_start, f_end, action in created_actions:
        nla_track = arm_obj.animation_data.nla_tracks.new()
        nla_track.name = clip_name
        strip = nla_track.strips.new(clip_name, f_start, action)
        strip.action_frame_start = f_start
        strip.action_frame_end = f_end

    # Pose character in the final clip's peak action frame for preview screenshot
    if created_actions:
        _, f_start, f_end, hero_action = created_actions[-1]
        arm_obj.animation_data.action = hero_action
        bpy.context.scene.frame_set(max(f_start, (f_start + f_end) // 2))

    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.context.view_layer.update()


def main():
    start = time.time()
    argv = sys.argv[sys.argv.index("--") + 1 :]
    req_path, res_path = argv[0], argv[1]

    with open(req_path, "r", encoding="utf-8") as f:
        req = json.load(f)

    response = {
        "protocol_version": 1,
        "request_id": req["request_id"],
        "status": "failed",
        "blender_version": bpy.app.version_string,
        "execution_ms": 0,
        "part_diagnostics": [],
        "error": None,
        "warnings": [],
    }

    try:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        root_col = scene.collection
        scene.render.fps = int(req.get("fps", 24))

        plan = req["plan"]
        rig_spec = req["rig"]
        part_bone_map = {int(b["part_id"]): b["bone_name"] for b in rig_spec["bindings"]}

        # 1. Build PBR Materials & Articulated Mesh Parts
        mats = {m["id"]: create_material(m, production=True) for m in plan["materials"]}
        part_objs = {}
        for part in plan["parts"]:
            obj = build_part_object(part)
            _apply_local_transform(obj, part["transform"])
            if part["material_id"] in mats:
                obj.data.materials.append(mats[part["material_id"]])
            apply_modifiers(obj, part["modifiers"])
            apply_uv_projection(obj, part["uv_mode"])
            part_objs[part["id"]] = obj

        for part in plan["parts"]:
            pid = part["parent_id"]
            if pid is not None and pid in part_objs:
                part_objs[part["id"]].parent = part_objs[pid]

        bpy.context.view_layer.update()

        diagnostics = []
        for part in plan["parts"]:
            diagnostics.append(inspect_mesh(part["id"], part_objs[part["id"]]))
        response["part_diagnostics"] = diagnostics

        # 2. Build Skeleton Armature & Bind Skin Weights
        arm_obj = _build_armature(rig_spec)
        mesh_list = []
        for part in plan["parts"]:
            obj = part_objs[part["id"]]
            world_mat = obj.matrix_world.copy()
            obj.parent = None
            obj.matrix_world = world_mat
            target_bone = part_bone_map.get(part["id"], rig_spec["bones"][0]["name"])
            _bind_part_to_bone(obj, arm_obj, target_bone)
            mesh_list.append(obj)

        # 3. Bake Multi-Clip Keyframe Animations (Idle, Walk, Attack)
        _bake_animation_clips(arm_obj, req["clips"])

        out_paths = req["output_paths"]
        for p in out_paths.values():
            os.makedirs(os.path.dirname(os.path.abspath(p)), exist_ok=True)

        # 4. Render Posed Action Preview PNG
        render_studio_preview(scene, mesh_list, out_paths["preview_path"], resolution=1024, lens=45.0, cam_dir=(1.35, -1.85, 0.45))

        # 5. Export Master .blend & Animated Skinned .glb (with NLA clips)
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))

        # Clear active action so glTF exports all NLA animation strips cleanly
        if arm_obj.animation_data:
            arm_obj.animation_data.action = None
        bpy.context.scene.frame_set(0)
        bpy.context.view_layer.update()

        export_objs = [arm_obj] + mesh_list
        _export_selected_glb(os.path.abspath(out_paths["glb_path"]), export_objs, with_materials=True)
        stem, _ = os.path.splitext(os.path.abspath(out_paths["glb_path"]))
        _export_selected_fbx(f"{stem}.fbx", export_objs, with_armature=True)

        response["status"] = "success"
    except Exception as e:
        response["error"] = {
            "code": "BLENDER_RIG_EXECUTION_ERROR",
            "operation_id": None,
            "message": str(e),
        }

    response["execution_ms"] = int((time.time() - start) * 1000)
    tmp_res = res_path + ".tmp"
    with open(tmp_res, "w", encoding="utf-8") as f:
        json.dump(response, f, indent=2)
    os.replace(tmp_res, res_path)


if __name__ == "__main__":
    main()