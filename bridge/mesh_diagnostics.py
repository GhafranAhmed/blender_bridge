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


def _compute_scene_bounds(mesh_objects):
    min_pt = Vector((float("inf"), float("inf"), float("inf")))
    max_pt = Vector((float("-inf"), float("-inf"), float("-inf")))
    found = False

    for obj in mesh_objects:
        if obj.type != "MESH" or len(obj.data.vertices) == 0:
            continue
        found = True
        for corner in obj.bound_box:
            wc = obj.matrix_world @ Vector(corner)
            min_pt.x = min(min_pt.x, wc.x)
            min_pt.y = min(min_pt.y, wc.y)
            min_pt.z = min(min_pt.z, wc.z)
            max_pt.x = max(max_pt.x, wc.x)
            max_pt.y = max(max_pt.y, wc.y)
            max_pt.z = max(max_pt.z, wc.z)

    if not found:
        return Vector((0.0, 0.0, 0.42)), 1.0

    center = (min_pt + max_pt) * 0.5
    extent = max_pt - min_pt
    max_dim = max(extent.x, extent.y, extent.z, 0.16)
    return center, max_dim


def _build_convex_hull_mesh(src_obj, collider_name):
    bm = bmesh.new()
    bm.from_mesh(src_obj.data)
    if len(bm.verts) < 4:
        bm.free()
        return None

    ret = bmesh.ops.convex_hull(bm, input=list(bm.verts))
    hull_faces = [g for g in ret["geom"] if isinstance(g, bmesh.types.BMFace)]

    out_bm = bmesh.new()
    vert_map = {}
    for f in hull_faces:
        new_verts = []
        for v in f.verts:
            if v.index not in vert_map:
                vert_map[v.index] = out_bm.verts.new(v.co)
            new_verts.append(vert_map[v.index])
        try:
            out_bm.faces.new(new_verts)
        except ValueError:
            pass

    if len(out_bm.faces) > 0:
        bmesh.ops.recalc_face_normals(out_bm, faces=list(out_bm.faces))

    mesh = bpy.data.meshes.new(collider_name)
    out_bm.to_mesh(mesh)
    bm.free()
    out_bm.free()
    return mesh


def _build_lods_and_colliders(obj_map):
    scene = bpy.context.scene
    root_col = scene.collection

    lod0_grp = bpy.data.objects.new("LOD0", None)
    lod1_grp = bpy.data.objects.new("LOD1", None)
    lod2_grp = bpy.data.objects.new("LOD2", None)
    col_grp = bpy.data.objects.new("Colliders", None)
    for grp in (lod0_grp, lod1_grp, lod2_grp, col_grp):
        root_col.objects.link(grp)

    parts = list(obj_map.values())
    lod0_objs = [lod0_grp] + parts
    lod1_objs = [lod1_grp]
    lod2_objs = [lod2_grp]
    col_objs = [col_grp]

    # 1. Parent root LOD0 parts under LOD0 group while preserving world transforms
    for obj in parts:
        if obj.parent is None:
            mw = obj.matrix_world.copy()
            obj.parent = lod0_grp
            obj.matrix_world = mw

    # 2. Generate LOD1 (55% poly) and LOD2 (28% poly)
    for lod_idx, (ratio, parent_empty, bucket) in enumerate(
        [(0.55, lod1_grp, lod1_objs), (0.28, lod2_grp, lod2_objs)], start=1
    ):
        for obj in parts:
            dup_mesh = obj.data.copy()
            dup_mesh.name = f"{obj.name}_LOD{lod_idx}_Mesh"
            dup_obj = bpy.data.objects.new(f"{obj.name}_LOD{lod_idx}", dup_mesh)
            root_col.objects.link(dup_obj)
            dup_obj.parent = parent_empty
            dup_obj.matrix_world = obj.matrix_world.copy()
            bucket.append(dup_obj)

            if len(dup_mesh.polygons) >= 36:
                dec = dup_obj.modifiers.new(name="LODDecimate", type="DECIMATE")
                dec.ratio = ratio
                bpy.ops.object.select_all(action="DESELECT")
                dup_obj.select_set(True)
                bpy.context.view_layer.objects.active = dup_obj
                bpy.ops.object.modifier_apply(modifier=dec.name)

    # 3. Generate UCX_ Convex Hull Physics Colliders
    for obj in parts:
        ucx_name = f"UCX_{obj.name}"
        hull_mesh = _build_convex_hull_mesh(obj, ucx_name)
        if hull_mesh is not None:
            ucx_obj = bpy.data.objects.new(ucx_name, hull_mesh)
            root_col.objects.link(ucx_obj)
            ucx_obj.parent = col_grp
            ucx_obj.matrix_world = obj.matrix_world.copy()
            ucx_obj.hide_render = True
            col_objs.append(ucx_obj)

    return lod0_objs, lod1_objs, lod2_objs, col_objs


def _export_selected_glb(filepath, objs, with_materials=True):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(
        filepath=os.path.abspath(filepath),
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_texcoords=with_materials,
        export_normals=True,
        export_materials="EXPORT" if with_materials else "NONE",
    )


def export_all_outputs(out_paths, obj_map=None, production=False):
    for p in out_paths.values():
        os.makedirs(os.path.dirname(os.path.abspath(p)), exist_ok=True)

    # 1. Clean Studio Workbench Preview Render (zero shadow-acne on legacy iGPU)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 512
    scene.render.resolution_y = 512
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

    mesh_objs = list(obj_map.values()) if obj_map else [o for o in scene.objects if o.type == "MESH"]
    center, max_dim = _compute_scene_bounds(mesh_objs)
    scale = max_dim / 0.78

    cam_data = bpy.data.cameras.new("PreviewCam")
    cam_data.lens = 42.0
    cam_data.clip_start = 0.01
    cam_data.clip_end = 100.0
    cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
    scene.collection.objects.link(cam_obj)
    scene.camera = cam_obj

    cam_obj.location = center + Vector((1.55 * scale, -1.65 * scale, 1.05 * scale))
    direction = center - cam_obj.location
    cam_obj.rotation_quaternion = direction.to_track_quat("-Z", "Y")
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(cam_obj, do_unlink=True)

    # 2. Export Master .blend and Clean Non-Overlapping .glb Files
    glb_base = os.path.abspath(out_paths["glb_path"])
    if production and obj_map:
        lod0_objs, lod1_objs, lod2_objs, col_objs = _build_lods_and_colliders(obj_map)
        bpy.context.view_layer.update()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))

        stem, ext = os.path.splitext(glb_base)
        _export_selected_glb(glb_base, lod0_objs, with_materials=True)
        _export_selected_glb(f"{stem}_LOD1{ext}", lod1_objs, with_materials=True)
        _export_selected_glb(f"{stem}_LOD2{ext}", lod2_objs, with_materials=True)
        _export_selected_glb(f"{stem}_colliders{ext}", col_objs, with_materials=False)
    else:
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))
        bpy.ops.export_scene.gltf(
            filepath=glb_base,
            export_format="GLB",
            export_apply=True,
        )