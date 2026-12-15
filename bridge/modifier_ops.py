import math
import bpy


def apply_modifiers(obj, modifiers):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj

    for mod in modifiers:
        mtype = mod["type"]
        if mtype == "Bevel":
            m = obj.modifiers.new(name="Bevel", type="BEVEL")
            m.width = mod["width"]
            m.segments = mod["segments"]
            m.limit_method = "ANGLE"
            m.angle_limit = math.radians(mod["angle_limit_deg"])
            bpy.ops.object.modifier_apply(modifier=m.name)

        elif mtype == "Taper":
            m = obj.modifiers.new(name="Taper", type="SIMPLE_DEFORM")
            m.deform_method = "TAPER"
            m.deform_axis = mod["axis"]
            m.factor = mod["factor"]
            bpy.ops.object.modifier_apply(modifier=m.name)

        elif mtype == "Mirror":
            m = obj.modifiers.new(name="Mirror", type="MIRROR")
            m.use_axis = (mod["axis_x"], mod["axis_y"], False)
            m.use_clip = mod["use_clipping"]
            bpy.ops.object.modifier_apply(modifier=m.name)

        elif mtype == "LinearArray":
            m = obj.modifiers.new(name="Array", type="ARRAY")
            m.count = mod["count"]
            if mod["offset_mode"] == "ConstantMeters":
                m.use_relative_offset = False
                m.use_constant_offset = True
                m.constant_offset_displace = mod["offset"]
            else:
                m.use_relative_offset = True
                m.use_constant_offset = False
                m.relative_offset_displace = mod["offset"]
            bpy.ops.object.modifier_apply(modifier=m.name)

        elif mtype == "Subdivision":
            m = obj.modifiers.new(name="Subsurf", type="SUBSURF")
            m.levels = mod["levels"]
            m.render_levels = mod["levels"]
            bpy.ops.object.modifier_apply(modifier=m.name)

        elif mtype == "SmoothByAngle":
            for poly in obj.data.polygons:
                poly.use_smooth = True
            if bpy.app.version < (4, 1, 0):
                obj.data.use_auto_smooth = True
                obj.data.auto_smooth_angle = math.radians(mod["angle_deg"])