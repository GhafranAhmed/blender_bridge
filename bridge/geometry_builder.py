import math
import bpy
import bmesh


def _create_profile_curve(name, profile_spec):
    ptype = profile_spec["profile_type"]
    cdata = bpy.data.curves.new(name=f"{name}_prof", type="CURVE")
    cdata.dimensions = "2D"
    spline = cdata.splines.new("POLY")

    if ptype == "Rectangle":
        hw = profile_spec["width"] * 0.5
        hh = profile_spec["height"] * 0.5
        pts = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
    elif ptype == "Circle":
        r = profile_spec["radius"]
        segs = max(6, profile_spec["segments"])
        pts = [
            (r * math.cos(2.0 * math.pi * i / segs), r * math.sin(2.0 * math.pi * i / segs))
            for i in range(segs)
        ]
    elif ptype == "Custom":
        pts = [(p[0], p[1]) for p in profile_spec["vertices"]]
    else:
        raise ValueError(f"Unsupported sweep profile: {ptype}")

    spline.points.add(len(pts) - 1)
    for idx, (x, y) in enumerate(pts):
        spline.points[idx].co = (x, y, 0.0, 1.0)
    spline.use_cyclic_u = True

    pobj = bpy.data.objects.new(f"{name}_prof_obj", cdata)
    bpy.context.collection.objects.link(pobj)
    return pobj, cdata


def _build_curve_sweep(part_name, geom):
    cdata = bpy.data.curves.new(name=f"{part_name}_curve", type="CURVE")
    cdata.dimensions = "3D"
    cdata.resolution_u = geom["resolution"]
    cdata.twist_mode = "MINIMUM" if geom["twist_mode"] == "Minimum" else "Z_UP"
    cdata.use_fill_caps = geom["cap_ends"]

    spline_type = "BEZIER" if geom["interpolation"] == "Bezier" else "POLY"
    spline = cdata.splines.new(spline_type)
    pts = geom["control_points"]

    if spline_type == "BEZIER":
        spline.bezier_points.add(len(pts) - 1)
        for i, pt in enumerate(pts):
            bp = spline.bezier_points[i]
            bp.co = pt
            bp.handle_left_type = "AUTO"
            bp.handle_right_type = "AUTO"
    else:
        spline.points.add(len(pts) - 1)
        for i, pt in enumerate(pts):
            spline.points[i].co = (pt[0], pt[1], pt[2], 1.0)

    prof_obj, prof_data = _create_profile_curve(part_name, geom["profile"])
    cdata.bevel_mode = "OBJECT"
    cdata.bevel_object = prof_obj

    curve_obj = bpy.data.objects.new(f"{part_name}_tmp_curve", cdata)
    bpy.context.collection.objects.link(curve_obj)
    bpy.context.view_layer.update()

    depsgraph = bpy.context.evaluated_depsgraph_get()
    eval_obj = curve_obj.evaluated_get(depsgraph)
    mesh = bpy.data.meshes.new_from_object(eval_obj)
    mesh.name = f"{part_name}_mesh"

    # Clean up temporary curve & profile objects
    bpy.data.objects.remove(curve_obj, do_unlink=True)
    bpy.data.objects.remove(prof_obj, do_unlink=True)
    bpy.data.curves.remove(cdata)
    bpy.data.curves.remove(prof_data)
    return mesh


def build_part_object(part):
    geom = part["geometry"]
    gtype = geom["type"]
    name = part["name"]

    if gtype == "CurveSweep":
        mesh = _build_curve_sweep(name, geom)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        return obj

    bm = bmesh.new()
    if gtype == "Box":
        bmesh.ops.create_cube(bm, size=1.0)
        for v in bm.verts:
            v.co.x *= geom["width"]
            v.co.y *= geom["depth"]
            v.co.z *= geom["height"]
    elif gtype == "Cylinder":
        bmesh.ops.create_cone(
            bm, cap_ends=True, cap_tris=False, segments=geom["segments"],
            radius1=geom["radius_bottom"], radius2=geom["radius_top"], depth=geom["height"],
        )
    elif gtype == "HollowCylinder":
        segs = max(8, geom["segments"])
        hh = geom["height"] * 0.5
        t = geom["wall_thickness"]
        r_bot_out = geom["radius_bottom"]
        r_top_out = geom["radius_top"]
        r_bot_in = max(0.004, r_bot_out - t)
        r_top_in = max(0.004, r_top_out - t)

        bot_out, top_out, bot_in, top_in = [], [], [], []
        for i in range(segs):
            ang = 2.0 * math.pi * i / segs
            c, s = math.cos(ang), math.sin(ang)
            bot_out.append(bm.verts.new((r_bot_out * c, r_bot_out * s, -hh)))
            top_out.append(bm.verts.new((r_top_out * c, r_top_out * s, hh)))
            bot_in.append(bm.verts.new((r_bot_in * c, r_bot_in * s, -hh)))
            top_in.append(bm.verts.new((r_top_in * c, r_top_in * s, hh)))

        for i in range(segs):
            nxt = (i + 1) % segs
            bm.faces.new((bot_out[i], bot_out[nxt], top_out[nxt], top_out[i]))
            bm.faces.new((bot_in[nxt], bot_in[i], top_in[i], top_in[nxt]))
            bm.faces.new((top_out[i], top_out[nxt], top_in[nxt], top_in[i]))
            bm.faces.new((bot_in[i], bot_in[nxt], bot_out[nxt], bot_out[i]))

        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    elif gtype == "Sphere":
        bmesh.ops.create_uvsphere(
            bm, u_segments=geom["segments"], v_segments=geom["rings"], radius=geom["radius"]
        )
    elif gtype == "Cone":
        bmesh.ops.create_cone(
            bm, cap_ends=True, cap_tris=False, segments=geom["segments"],
            radius1=geom["radius_bottom"], radius2=0.0, depth=geom["height"],
        )
    elif gtype == "Plane":
        bmesh.ops.create_grid(bm, x_segments=1, y_segments=1, size=0.5)
        for v in bm.verts:
            v.co.x *= geom["width"]
            v.co.y *= geom["depth"]
    else:
        bm.free()
        raise ValueError(f"Unsupported geometry type: {gtype}")

    mesh = bpy.data.meshes.new(name=f"{name}_mesh")
    bm.to_mesh(mesh)
    bm.free()

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    return obj