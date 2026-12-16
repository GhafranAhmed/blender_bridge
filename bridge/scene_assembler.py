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
from mesh_diagnostics import (
    inspect_mesh,
    render_studio_preview,
    _build_convex_hull_mesh,
    _export_selected_glb,
    _export_selected_fbx,
)


def _apply_local_transform(obj, tf):
    obj.location = Vector(tf["position"])
    qx, qy, qz, qw = tf["rotation"]
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = Quaternion((qw, qx, qy, qz))
    obj.scale = Vector(tf["scale"])


def _get_cached_material(cache, mat_spec, production=True):
    key = (
        mat_spec["name"],
        tuple(round(x, 4) for x in mat_spec["base_color"]),
        round(mat_spec["metallic"], 4),
        round(mat_spec["roughness"], 4),
        round(mat_spec.get("alpha", 1.0), 4),
    )
    if key not in cache:
        cache[key] = create_material(mat_spec, production=production)
    return cache[key]


def _instantiate_placed_plan(placed, parent_group, mat_cache, all_meshes, diagnostics, diag_offset):
    plan = placed["plan"]
    inst_name = placed["instance_name"]
    pos = placed["world_position"]
    yaw_deg = float(placed.get("yaw_deg", 0.0))

    anchor = bpy.data.objects.new(inst_name, None)
    bpy.context.scene.collection.objects.link(anchor)
    anchor.parent = parent_group
    anchor.location = Vector(pos)
    anchor.rotation_mode = "XYZ"
    anchor.rotation_euler = Euler((0.0, 0.0, math.radians(yaw_deg)), "XYZ")

    local_mats = {m["id"]: _get_cached_material(mat_cache, m, production=True) for m in plan["materials"]}
    local_objs = {}

    for part in plan["parts"]:
        part_copy = dict(part)
        part_copy["name"] = f"{inst_name}_{part['name']}"
        obj = build_part_object(part_copy)
        _apply_local_transform(obj, part["transform"])
        if part["material_id"] in local_mats:
            obj.data.materials.append(local_mats[part["material_id"]])
        apply_modifiers(obj, part["modifiers"])
        apply_uv_projection(obj, part["uv_mode"])
        local_objs[part["id"]] = obj
        all_meshes.append(obj)

    for part in plan["parts"]:
        pid = part["parent_id"]
        if pid is not None and pid in local_objs:
            local_objs[part["id"]].parent = local_objs[pid]
        else:
            local_objs[part["id"]].parent = anchor

    bpy.context.view_layer.update()
    for idx, part in enumerate(plan["parts"]):
        diagnostics.append(inspect_mesh(diag_offset + idx + 1, local_objs[part["id"]]))


def _instantiate_rigged_character(char_item, char_group, mat_cache, all_meshes, char_export_objs, diagnostics, diag_offset):
    inst_name = char_item["instance_name"]
    pos = char_item["world_position"]
    yaw_deg = float(char_item.get("yaw_deg", 0.0))
    hero_clip_name = char_item.get("hero_clip", "Attack")
    plan = char_item["plan"]
    rig_spec = char_item["rig"]
    clips = char_item["clips"]

    # 1. Build Armature at local origin
    arm_data = bpy.data.armatures.new(name=f"{inst_name}_Armature")
    arm_data.display_type = "OCTAHEDRAL"
    arm_obj = bpy.data.objects.new(f"{inst_name}_Rig", arm_data)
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

    # 2. Build & Skin Character Mesh Parts
    local_mats = {m["id"]: _get_cached_material(mat_cache, m, production=True) for m in plan["materials"]}
    part_bone_map = {int(b["part_id"]): b["bone_name"] for b in rig_spec["bindings"]}
    part_objs = {}

    for part in plan["parts"]:
        part_copy = dict(part)
        part_copy["name"] = f"{inst_name}_{part['name']}"
        obj = build_part_object(part_copy)
        _apply_local_transform(obj, part["transform"])
        if part["material_id"] in local_mats:
            obj.data.materials.append(local_mats[part["material_id"]])
        apply_modifiers(obj, part["modifiers"])
        apply_uv_projection(obj, part["uv_mode"])
        part_objs[part["id"]] = obj

    for part in plan["parts"]:
        pid = part["parent_id"]
        if pid is not None and pid in part_objs:
            part_objs[part["id"]].parent = part_objs[pid]

    bpy.context.view_layer.update()
    for idx, part in enumerate(plan["parts"]):
        diagnostics.append(inspect_mesh(diag_offset + idx + 1, part_objs[part["id"]]))

    char_meshes = []
    for part in plan["parts"]:
        obj = part_objs[part["id"]]
        world_mat = obj.matrix_world.copy()
        obj.parent = None
        obj.matrix_world = world_mat
        target_bone = part_bone_map.get(part["id"], rig_spec["bones"][0]["name"])
        vg = obj.vertex_groups.new(name=target_bone)
        v_ids = [v.index for v in obj.data.vertices]
        if v_ids:
            vg.add(v_ids, 1.0, "REPLACE")
        obj.parent = arm_obj
        obj.matrix_parent_inverse = arm_obj.matrix_world.inverted()
        mod = obj.modifiers.new(name="Armature", type="ARMATURE")
        mod.object = arm_obj
        mod.use_vertex_groups = True
        char_meshes.append(obj)
        all_meshes.append(obj)

    # 3. Bake NLA Animation Clips
    if not arm_obj.animation_data:
        arm_obj.animation_data_create()
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="POSE")
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"

    created_actions = []
    for clip in clips:
        clip_name = f"{inst_name}_{clip['name']}"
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
                    (math.radians(rot_deg[0]), math.radians(rot_deg[1]), math.radians(rot_deg[2])),
                    "XYZ",
                )
                pb.location = Vector(loc_off)
                pb.keyframe_insert(data_path="rotation_euler", frame=frame)
                pb.keyframe_insert(data_path="location", frame=frame)

        created_actions.append((clip["name"], int(clip["frame_start"]), int(clip["frame_end"]), action))

    arm_obj.animation_data.action = None
    hero_tuple = None
    for cname, f_start, f_end, action in created_actions:
        nla_track = arm_obj.animation_data.nla_tracks.new()
        nla_track.name = cname
        strip = nla_track.strips.new(cname, f_start, action)
        strip.action_frame_start = f_start
        strip.action_frame_end = f_end
        if cname.lower() == hero_clip_name.lower():
            hero_tuple = (f_start, f_end, action)

    if hero_tuple is None and created_actions:
        _, f_s, f_e, act = created_actions[-1]
        hero_tuple = (f_s, f_e, act)

    if hero_tuple is not None:
        f_s, f_e, act = hero_tuple
        arm_obj.animation_data.action = act
        bpy.context.scene.frame_set(max(f_s, (f_s + f_e) // 2))

    bpy.ops.object.mode_set(mode="OBJECT")

    # 4. Place Rigged Character in World
    arm_obj.parent = char_group
    arm_obj.location = Vector(pos)
    arm_obj.rotation_mode = "XYZ"
    arm_obj.rotation_euler = Euler((0.0, 0.0, math.radians(yaw_deg)), "XYZ")

    char_export_objs.append(arm_obj)
    char_export_objs.extend(char_meshes)
    return arm_obj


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
        scene.render.fps = 24

        arch_group = bpy.data.objects.new("Architecture", None)
        prop_group = bpy.data.objects.new("Props", None)
        char_group = bpy.data.objects.new("Characters", None)
        col_group = bpy.data.objects.new("Colliders", None)
        for grp in (arch_group, prop_group, char_group, col_group):
            root_col.objects.link(grp)

        mat_cache = {}
        static_meshes = []
        all_meshes = []
        char_export_objs = []
        armatures = []
        diagnostics = []

        for mod_item in req["modules"]:
            _instantiate_placed_plan(
                mod_item, arch_group, mat_cache, static_meshes, diagnostics, len(diagnostics)
            )

        for prop_item in req["props"]:
            _instantiate_placed_plan(
                prop_item, prop_group, mat_cache, static_meshes, diagnostics, len(diagnostics)
            )

        all_meshes.extend(static_meshes)

        for char_item in req.get("characters", []):
            arm = _instantiate_rigged_character(
                char_item, char_group, mat_cache, all_meshes, char_export_objs, diagnostics, len(diagnostics)
            )
            armatures.append(arm)

        bpy.context.view_layer.update()
        response["part_diagnostics"] = diagnostics

        out_paths = req["output_paths"]
        for p in out_paths.values():
            os.makedirs(os.path.dirname(os.path.abspath(p)), exist_ok=True)

        # 1. High-resolution 1024x1024 Living World Isometric Preview
        render_studio_preview(scene, all_meshes, out_paths["preview_path"], resolution=1024, lens=38.0, cam_dir=(1.45, -1.65, 1.15))

        # 2. Build UCX_ Convex Hull Physics Colliders for Static Architecture & Props
        col_objs = [col_group]
        for obj in static_meshes:
            ucx_name = f"UCX_{obj.name}"
            hull_mesh = _build_convex_hull_mesh(obj, ucx_name)
            if hull_mesh is not None:
                ucx_obj = bpy.data.objects.new(ucx_name, hull_mesh)
                root_col.objects.link(ucx_obj)
                ucx_obj.parent = col_group
                ucx_obj.matrix_world = obj.matrix_world.copy()
                ucx_obj.hide_render = True
                col_objs.append(ucx_obj)

        bpy.context.view_layer.update()

        # 3. Save Master .blend, then Export .glb and Unity/Unreal .fbx
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))

        for arm in armatures:
            if arm.animation_data:
                arm.animation_data.action = None
        bpy.context.scene.frame_set(0)
        bpy.context.view_layer.update()

        env_objs = [arch_group, prop_group, char_group] + static_meshes + char_export_objs
        glb_base = os.path.abspath(out_paths["glb_path"])
        stem, ext = os.path.splitext(glb_base)
        has_chars = len(armatures) > 0

        _export_selected_glb(glb_base, env_objs, with_materials=True)
        _export_selected_glb(f"{stem}_colliders{ext}", col_objs, with_materials=False)
        _export_selected_fbx(f"{stem}.fbx", env_objs, with_armature=has_chars)
        _export_selected_fbx(f"{stem}_colliders.fbx", col_objs, with_armature=False)

        response["status"] = "success"
    except Exception as e:
        response["error"] = {
            "code": "BLENDER_ENV_EXECUTION_ERROR",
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