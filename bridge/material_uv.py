import math
import bpy


def create_material(mat_spec):
    mat = bpy.data.materials.new(name=mat_spec["name"])
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = mat_spec["base_color"]
        bsdf.inputs["Metallic"].default_value = mat_spec["metallic"]
        bsdf.inputs["Roughness"].default_value = mat_spec["roughness"]
        if "Alpha" in bsdf.inputs:
            bsdf.inputs["Alpha"].default_value = mat_spec.get("alpha", 1.0)
    return mat


def apply_uv_projection(obj, uv_mode):
    if uv_mode == "Preserve" or len(obj.data.polygons) == 0:
        return

    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")

    if isinstance(uv_mode, dict) and "SmartProject" in uv_mode:
        cfg = uv_mode["SmartProject"]
        bpy.ops.uv.smart_project(
            angle_limit=math.radians(cfg["angle_deg"]),
            island_margin=cfg["margin"],
        )
    elif uv_mode == "BoxProject":
        bpy.ops.uv.cube_project()

    bpy.ops.object.mode_set(mode="OBJECT")