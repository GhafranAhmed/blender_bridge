import os
import bpy
import bmesh
from mathutils import Vector


def inspect_mesh(part_id, obj):
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    non_manifold = sum(1 for e in bm.edges if not e.is_manifold and not e.is_boundary)
    boundary = sum(1 for e in bm.edges if e.is_boundary)
    degenerate = sum(1 for f in bm.faces if f.calc_area() < 1e-8)
    v_count = len(bm.verts)
    f_count = len(bm.faces)
    bm.free()
    return {
        "part_id": part_id,
        "name": obj.name,
        "vertex_count": v_count,
        "face_count": f_count,
        "non_manifold_edges": non_manifold,
        "boundary_edges": boundary,
        "degenerate_faces": degenerate,
    }


def export_all_outputs(out_paths):
    for p in out_paths.values():
        os.makedirs(os.path.dirname(os.path.abspath(p)), exist_ok=True)

    # 1. Workbench isometric preview render
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 512
    scene.render.resolution_y = 512
    scene.render.filepath = os.path.abspath(out_paths["preview_path"])

    cam_data = bpy.data.cameras.new("PreviewCam")
    cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
    scene.collection.objects.link(cam_obj)
    scene.camera = cam_obj

    cam_obj.location = Vector((1.6, -1.6, 1.35))
    direction = Vector((0.0, 0.0, 0.42)) - cam_obj.location
    cam_obj.rotation_quaternion = direction.to_track_quat("-Z", "Y")
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(cam_obj, do_unlink=True)

    # 2. Editable master .blend + game-importable .glb
    bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))
    bpy.ops.export_scene.gltf(
        filepath=os.path.abspath(out_paths["glb_path"]),
        export_format="GLB",
        export_apply=True,
    )