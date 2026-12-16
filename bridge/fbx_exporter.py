import sys
import os
import json
import bpy


def _export_fbx(filepath, objs, with_armature=False):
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


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :]
    blend_path = os.path.abspath(argv[0])
    out_fbx = os.path.abspath(argv[1])
    status_path = os.path.abspath(argv[2])

    result = {"status": "failed", "exported_files": [], "error": None}
    try:
        bpy.ops.wm.open_mainfile(filepath=blend_path)
        scene = bpy.context.scene

        armatures = [o for o in scene.objects if o.type == "ARMATURE"]
        for arm in armatures:
            if arm.animation_data:
                arm.animation_data.action = None
        scene.frame_set(0)
        bpy.context.view_layer.update()

        col_objs = [o for o in scene.objects if o.name == "Colliders" or o.name.startswith("UCX_")]
        col_set = {o.name for o in col_objs}

        # Exclude LOD1/LOD2 duplicates & colliders from main FBX
        main_objs = [
            o for o in scene.objects
            if o.name not in col_set
            and o.name not in ("LOD1", "LOD2")
            and "_LOD1" not in o.name
            and "_LOD2" not in o.name
            and o.type in ("MESH", "ARMATURE", "EMPTY")
        ]

        os.makedirs(os.path.dirname(out_fbx), exist_ok=True)
        _export_fbx(out_fbx, main_objs, with_armature=len(armatures) > 0)
        result["exported_files"].append(out_fbx)

        if len(col_objs) > 1:
            stem, _ = os.path.splitext(out_fbx)
            col_fbx = f"{stem}_colliders.fbx"
            _export_fbx(col_fbx, col_objs, with_armature=False)
            result["exported_files"].append(col_fbx)

        result["status"] = "success"
    except Exception as e:
        result["error"] = str(e)

    with open(status_path, "w", encoding="utf-8") as f:
        json.dump(result, f, indent=2)


if __name__ == "__main__":
    main()