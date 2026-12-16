import sys
import os
import json
import time
import bpy
from mathutils import Quaternion, Vector

# Ensure sibling modules inside bridge/ are importable in Blender's embedded Python
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from geometry_builder import build_part_object
from modifier_ops import apply_modifiers
from material_uv import create_material, apply_uv_projection
from mesh_diagnostics import inspect_mesh, export_all_outputs


def apply_transform(obj, tf):
    obj.location = Vector(tf["position"])
    qx, qy, qz, qw = tf["rotation"]
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = Quaternion((qw, qx, qy, qz))
    obj.scale = Vector(tf["scale"])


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
        plan = req["scene_plan"]
        production = req.get("export_profile") == "production_baked"
        mat_map = {m["id"]: create_material(m, production=production) for m in plan["materials"]}
        obj_map = {}

        for part in plan["parts"]:
            obj = build_part_object(part)
            apply_transform(obj, part["transform"])
            if part["material_id"] in mat_map:
                obj.data.materials.append(mat_map[part["material_id"]])
            apply_modifiers(obj, part["modifiers"])
            apply_uv_projection(obj, part["uv_mode"])
            obj_map[part["id"]] = obj

        for part in plan["parts"]:
            pid = part["parent_id"]
            if pid is not None and pid in obj_map:
                obj_map[part["id"]].parent = obj_map[pid]

        bpy.context.view_layer.update()

        for part in plan["parts"]:
            response["part_diagnostics"].append(inspect_mesh(part["id"], obj_map[part["id"]]))

        export_all_outputs(req["output_paths"], obj_map=obj_map, production=production)
        response["status"] = "success"
    except Exception as e:
        response["error"] = {
            "code": "BLENDER_EXECUTION_ERROR",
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