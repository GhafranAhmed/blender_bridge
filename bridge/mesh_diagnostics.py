import os
import math
import bpy
import bmesh
from mathutils import Vector, Euler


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

def _export_selected_fbx(filepath, objs, with_armature=False):
    try:
        bpy.ops.file.pack_all()
    except Exception:
        pass
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.fbx(
        filepath=os.path.abspath(filepath),
        use_selection=True,
        apply_scale_options="FBX_SCALE_UNITS",
        object_types={"ARMATURE", "MESH", "EMPTY"} if with_armature else {"MESH", "EMPTY"},
        use_mesh_modifiers=True,
        mesh_smooth_type="FACE",
        add_leaf_bones=False,
        bake_anim=with_armature,
        bake_anim_use_all_actions=with_armature,
        bake_anim_use_nla_strips=with_armature,
        bake_anim_force_startend_keying=with_armature,
        path_mode="COPY",
        embed_textures=True,
    )

def render_studio_preview(scene, mesh_objs, preview_path, resolution=512, lens=42.0, cam_dir=(1.55, -1.65, 1.05)):
    os.makedirs(os.path.dirname(os.path.abspath(preview_path)), exist_ok=True)
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 16
    scene.cycles.use_adaptive_sampling = True
    try:
        scene.cycles.use_denoising = True
    except Exception:
        pass
    scene.render.resolution_x = resolution
    scene.render.resolution_y = resolution
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.filepath = os.path.abspath(preview_path)

    world = bpy.data.worlds.get("StudioWorld") or bpy.data.worlds.new("StudioWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs["Color"].default_value = (0.74, 0.77, 0.82, 1.0)
        bg.inputs["Strength"].default_value = 0.85

    key_data = bpy.data.lights.new(name="StudioKeySun", type="SUN")
    key_data.energy = 2.6
    key_data.angle = math.radians(12.0)
    key_obj = bpy.data.objects.new("StudioKeySun", key_data)
    scene.collection.objects.link(key_obj)
    key_obj.rotation_euler = Euler((math.radians(48.0), math.radians(18.0), math.radians(-35.0)), "XYZ")

    fill_data = bpy.data.lights.new(name="StudioFillSun", type="SUN")
    fill_data.energy = 1.1
    fill_data.color = (0.85, 0.92, 1.0)
    fill_obj = bpy.data.objects.new("StudioFillSun", fill_data)
    scene.collection.objects.link(fill_obj)
    fill_obj.rotation_euler = Euler((math.radians(60.0), math.radians(-25.0), math.radians(145.0)), "XYZ")

    center, max_dim = _compute_scene_bounds(mesh_objs)
    scale = max_dim / 0.78

    cam_data = bpy.data.cameras.new("PreviewCam")
    cam_data.lens = lens
    cam_data.clip_start = 0.01
    cam_data.clip_end = 500.0
    cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
    scene.collection.objects.link(cam_obj)
    scene.camera = cam_obj

    cam_obj.location = center + Vector((cam_dir[0] * scale, cam_dir[1] * scale, cam_dir[2] * scale))
    direction = center - cam_obj.location
    cam_obj.rotation_quaternion = direction.to_track_quat("-Z", "Y")

    bpy.ops.render.render(write_still=True)

    bpy.data.objects.remove(cam_obj, do_unlink=True)
    bpy.data.cameras.remove(cam_data)
    bpy.data.objects.remove(key_obj, do_unlink=True)
    bpy.data.lights.remove(key_data)
    bpy.data.objects.remove(fill_obj, do_unlink=True)
    bpy.data.lights.remove(fill_data)    


def export_all_outputs(out_paths, obj_map=None, production=False):
    for p in out_paths.values():
        os.makedirs(os.path.dirname(os.path.abspath(p)), exist_ok=True)

    scene = bpy.context.scene
    mesh_objs = list(obj_map.values()) if obj_map else [o for o in scene.objects if o.type == "MESH"]
    render_studio_preview(scene, mesh_objs, out_paths["preview_path"], resolution=512, lens=42.0)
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
    # Compute exact bounding sphere distance so entire object/castle fills ~75% of frame
    fov_rad = 2.0 * math.atan(18.0 / lens)
    dist = (max_dim * 0.85) / max(math.sin(fov_rad * 0.5), 0.25)

    dir_vec = Vector(cam_dir).normalized()
    cam_data = bpy.data.cameras.new("PreviewCam")
    cam_data.lens = lens
    cam_data.clip_start = 0.05
    cam_data.clip_end = max(1000.0, dist * 10.0)
    cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
    scene.collection.objects.link(cam_obj)
    scene.camera = cam_obj

    cam_obj.location = center + dir_vec * dist
    direction = center - cam_obj.location
    cam_obj.rotation_quaternion = direction.to_track_quat("-Z", "Y")
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(cam_obj, do_unlink=True)

   # 2. Export Master .blend, .glb, and Unity/Unreal .fbx Files
    glb_base = os.path.abspath(out_paths["glb_path"])
    stem, ext = os.path.splitext(glb_base)
    if production and obj_map:
        lod0_objs, lod1_objs, lod2_objs, col_objs = _build_lods_and_colliders(obj_map)
        bpy.context.view_layer.update()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))

        _export_selected_glb(glb_base, lod0_objs, with_materials=True)
        _export_selected_glb(f"{stem}_LOD1{ext}", lod1_objs, with_materials=True)
        _export_selected_glb(f"{stem}_LOD2{ext}", lod2_objs, with_materials=True)
        _export_selected_glb(f"{stem}_colliders{ext}", col_objs, with_materials=False)
        _export_selected_fbx(f"{stem}.fbx", lod0_objs, with_armature=False)
        _export_selected_fbx(f"{stem}_colliders.fbx", col_objs, with_armature=False)
    else:
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out_paths["blend_path"]))
        bpy.ops.export_scene.gltf(
            filepath=glb_base,
            export_format="GLB",
            export_apply=True,
        )
        if mesh_objs:
            _export_selected_fbx(f"{stem}.fbx", mesh_objs, with_armature=False)