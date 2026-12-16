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
from mesh_diagnostics import inspect_mesh, _compute_scene_bounds, _build_convex_hull_mesh, _export_selected_glb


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

        arch_group = bpy.data.objects.new("Architecture", None)
        prop_group = bpy.data.objects.new("Props", None)
        col_group = bpy.data.objects.new("Colliders", None)
        for grp in (arch_group, prop_group, col_group):
            root_col.objects.link(grp)

        mat_cache = {}
        all_meshes = []
        diagnostics = []

        for mod_item in req["modules"]:
            _instantiate_placed_plan(
                mod_item, arch_group, mat_cache, all_meshes, diagnostics, len(diagnostics)
            )

        for prop_item in req["props"]:
            _instantiate_placed_plan(
                prop_item, prop_group, mat_cache, all_meshes, diagnostics, len(diagnostics)
            )

        bpy.context.view_layer.update()
        response["part_diagnostics"] = diagnostics

        out_paths = req["output_paths"]
        for p in out_paths.values():
            os.makedirs(os.path.dirname(os.path.abspath(p)), exist_ok=True)

        # 1. High-resolution 1024x1024 Architectural Isometric Preview
        scene.render.engine = "BLENDER_WORKBENCH"
        scene.render.resolution_x = 1024
        scene.render.resolution_y = 1024
        scene.render.filepath = os.path.abspath(out_paths["preview_path"])

        try:
            scene.display.shading.light = "STUDIO"
            scene.display.shading.studio_light = "Default"
            scene.display.shading.color_type = "MATERIAL"
            scene.display.shading.show_shadows = False
            scene.display.shading.show_cavity = False
            scene.display.shading.show_specular_highlight = True
        except Exception:
            pass

        center, max_dim = _compute_scene_bounds(all_meshes)
        scale = max_dim / 0.82

        cam_data = bpy.data.cameras.new("EnvPreviewCam")
        cam_data.lens = 38.0
        cam_data.clip_start = 0.05
        cam_data.clip_end = 500.0
        cam_obj = bpy.data.objects.new("EnvPreviewCam", cam_data)
        root_col.objects.link(cam_obj)
        scene.camera = cam_obj

        cam_obj.location = center + Vector((1.45 * scale, -1.65 * scale, 1.15 * scale))
        direction = center - cam_obj.location
        cam_obj.rotation_quaternion = direction.to_track_quat("-Z", "Y")
        bpy.ops.render.render(write_still=True)
        bpy.data.objects.remove(cam_obj, do_unlink=True)

        # 2. Build UCX_ Convex Hull Physics Colliders
        col_objs = [col_group]
        for obj in all_meshes:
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

        # 3. Export Master .blend, Full Textured Environment .glb, and _colliders.glb
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))
        env_objs = [arch_group, prop_group] + all_meshes
        glb_base = os.path.abspath(out_paths["glb_path"])
        stem, ext = os.path.splitext(glb_base)
        _export_selected_glb(glb_base, env_objs, with_materials=True)
        _export_selected_glb(f"{stem}_colliders{ext}", col_objs, with_materials=False)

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