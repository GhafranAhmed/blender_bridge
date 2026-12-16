import math
import bpy
import numpy as np


def _generate_pbr_arrays(mat_spec, size=512):
    name = mat_spec["name"].lower()
    base = np.array(mat_spec["base_color"][:3], dtype=np.float32)
    metallic = float(mat_spec["metallic"])
    roughness = float(mat_spec["roughness"])
    alpha = float(mat_spec.get("alpha", 1.0))

    u = np.linspace(0.0, 1.0, size, dtype=np.float32)[None, :]
    v = np.linspace(0.0, 1.0, size, dtype=np.float32)[:, None]

    # Deterministic per-material phase seed
    seed = sum(ord(c) for c in mat_spec["name"]) % 97
    rng = np.random.default_rng(seed + 101)
    fine_noise = rng.normal(0.0, 1.0, (size, size)).astype(np.float32)

    if alpha < 0.95:
        # Frosted / warm lantern glass
        wave = 0.5 + 0.5 * np.sin((u * 6.0 + v * 6.0) * math.pi)
        height_map = 0.15 * wave + 0.05 * fine_noise
        color_mult = 0.96 + 0.06 * wave
        rough_map = np.clip(roughness + 0.04 * (wave - 0.5), 0.05, 0.95)
        bump_strength = 0.08
    elif any(k in name for k in ("stone", "brick", "masonry", "cobble", "granite")):
        # Ashlar stone blocks with mortar joints & granite grain
        rows, cols = 8.0, 4.0
        row_idx = np.floor(v * rows)
        u_shift = np.mod(u * cols + 0.5 * np.mod(row_idx, 2.0), 1.0)
        v_cell = np.mod(v * rows, 1.0)
        mortar_u = np.minimum(u_shift, 1.0 - u_shift) < 0.045
        mortar_v = np.minimum(v_cell, 1.0 - v_cell) < 0.065
        mortar = (mortar_u | mortar_v).astype(np.float32)

        block_hash = np.sin(row_idx * 17.3 + np.floor(u * cols + 0.5 * np.mod(row_idx, 2.0)) * 31.7) * 0.5 + 0.5
        grain = 0.5 + 0.5 * np.sin(u * 42.0 + v * 37.0 + fine_noise * 1.4)
        height_map = (1.0 - mortar) * (0.65 + 0.25 * block_hash + 0.10 * grain) + 0.12 * fine_noise
        color_mult = (1.0 - 0.32 * mortar) * (0.86 + 0.22 * block_hash + 0.08 * grain)
        rough_map = np.clip(roughness + 0.12 * mortar + 0.08 * (0.5 - grain), 0.45, 0.98)
        bump_strength = 0.55
    elif any(k in name for k in ("slate", "shingle", "roof", "tile", "terracotta")):
        # Overlapping layered roof shingles
        rows, cols = 14.0, 8.0
        row_idx = np.floor(v * rows)
        u_cell = np.mod(u * cols + 0.5 * np.mod(row_idx, 2.0), 1.0)
        v_cell = np.mod(v * rows, 1.0)
        gap_u = np.minimum(u_cell, 1.0 - u_cell) < 0.035
        overlap_step = v_cell
        shingle_var = np.sin(row_idx * 13.1 + np.floor(u * cols) * 29.3) * 0.5 + 0.5
        height_map = overlap_step * 0.75 * (1.0 - gap_u.astype(np.float32)) + 0.15 * shingle_var + 0.08 * fine_noise
        color_mult = (1.0 - 0.25 * gap_u.astype(np.float32)) * (0.84 + 0.24 * shingle_var + 0.08 * overlap_step)
        rough_map = np.clip(roughness + 0.10 * (0.5 - shingle_var), 0.35, 0.95)
        bump_strength = 0.48
    elif any(k in name for k in ("plaster", "stucco", "chalk")):
        # Troweled medieval wall plaster
        swirl = 0.5 + 0.5 * np.sin(u * 12.0 + np.sin(v * 10.0) * 1.8)
        pitting = np.clip(fine_noise, -1.5, 1.5) * 0.12
        height_map = 0.55 * swirl + pitting
        color_mult = 0.92 + 0.12 * swirl + 0.03 * pitting
        rough_map = np.clip(roughness + 0.10 * (0.5 - swirl), 0.55, 0.98)
        bump_strength = 0.24
    elif metallic >= 0.5:
        # Anisotropic brushed metal
        streak_row = rng.normal(0.0, 1.0, (size, 1)).astype(np.float32)
        scratches = np.sin(v * 190.0 + streak_row * 2.2) * 0.5 + 0.5
        patina = 0.5 + 0.5 * np.sin(u * 9.0 + np.cos(v * 7.0) * 1.5)
        height_map = 0.65 * scratches + 0.25 * patina + 0.10 * fine_noise
        color_mult = 0.90 + 0.16 * scratches - 0.06 * patina
        rough_map = np.clip(roughness + 0.12 * (0.5 - scratches) + 0.06 * patina, 0.08, 0.85)
        bump_strength = 0.22
    elif roughness >= 0.72 or any(k in name for k in ("linen", "cotton", "canvas", "wool", "fabric")):
        # Cross-hatch woven fabric
        warp = np.sin(u * size * 0.65)
        weft = np.sin(v * size * 0.65)
        weave = 0.5 + 0.25 * (warp + weft)
        slub = 0.5 + 0.5 * np.sin((u * 14.0 - v * 11.0) * math.pi)
        height_map = 0.70 * weave + 0.20 * slub + 0.10 * fine_noise
        color_mult = 0.88 + 0.20 * weave + 0.05 * slub
        rough_map = np.clip(roughness + 0.08 * (0.5 - weave), 0.55, 0.98)
        bump_strength = 0.35
    else:
        # Procedural organic wood grain rings + fibers
        warp_u = u + 0.035 * np.sin(v * 8.0 * math.pi + seed * 0.1)
        rings = 0.5 + 0.5 * np.sin((warp_u * 26.0 + v * 2.5) * math.pi)
        rings = np.power(rings, 0.65)
        fibers = 0.5 + 0.5 * np.sin(u * size * 0.45 + rng.normal(0.0, 0.4, (1, size)).astype(np.float32))
        height_map = 0.65 * rings + 0.25 * fibers + 0.10 * fine_noise
        color_mult = 0.82 + 0.28 * rings + 0.06 * fibers
        rough_map = np.clip(roughness + 0.14 * (0.5 - rings), 0.18, 0.88)
        bump_strength = 0.30

    # BaseColor RGBA
    rgb = np.clip(base[None, None, :] * color_mult[:, :, None], 0.0, 1.0)
    rgba_col = np.ones((size, size, 4), dtype=np.float32)
    rgba_col[:, :, :3] = rgb

    # Roughness RGBA (grayscale)
    rgba_rough = np.ones((size, size, 4), dtype=np.float32)
    rgba_rough[:, :, 0] = rough_map
    rgba_rough[:, :, 1] = rough_map
    rgba_rough[:, :, 2] = rough_map

    # Tangent-space Normal Map from height_map gradients
    dy, dx = np.gradient(height_map)
    nx = -dx * bump_strength * 4.0
    ny = -dy * bump_strength * 4.0
    nz = np.ones_like(nx)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    rgba_norm = np.ones((size, size, 4), dtype=np.float32)
    rgba_norm[:, :, 0] = np.clip((nx * inv_len) * 0.5 + 0.5, 0.0, 1.0)
    rgba_norm[:, :, 1] = np.clip((ny * inv_len) * 0.5 + 0.5, 0.0, 1.0)
    rgba_norm[:, :, 2] = np.clip((nz * inv_len) * 0.5 + 0.5, 0.0, 1.0)

    return rgba_col.ravel(), rgba_rough.ravel(), rgba_norm.ravel()


def _make_packed_image(img_name, flat_pixels, size, colorspace):
    img = bpy.data.images.new(name=img_name, width=size, height=size, alpha=False, float_buffer=False)
    img.colorspace_settings.name = colorspace
    img.pixels.foreach_set(flat_pixels)
    img.update()
    img.pack()
    return img


def create_material(mat_spec, production=False):
    mat = bpy.data.materials.new(name=mat_spec["name"])
    mat.diffuse_color = mat_spec["base_color"]
    mat.metallic = mat_spec["metallic"]
    mat.roughness = mat_spec["roughness"]
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    if not bsdf:
        return mat

    bsdf.inputs["Base Color"].default_value = mat_spec["base_color"]
    bsdf.inputs["Metallic"].default_value = mat_spec["metallic"]
    bsdf.inputs["Roughness"].default_value = mat_spec["roughness"]
    if "Alpha" in bsdf.inputs:
        bsdf.inputs["Alpha"].default_value = mat_spec.get("alpha", 1.0)

    if not production:
        return mat

    size = 512
    col_px, rough_px, norm_px = _generate_pbr_arrays(mat_spec, size=size)
    mname = mat_spec["name"]

    tex_coord = nt.nodes.new("ShaderNodeTexCoord")
    tex_coord.location = (-720, 0)

    # 1. BaseColor Texture
    img_col = _make_packed_image(f"{mname}_BaseColor", col_px, size, "sRGB")
    node_col = nt.nodes.new("ShaderNodeTexImage")
    node_col.image = img_col
    node_col.location = (-440, 260)
    nt.links.new(tex_coord.outputs["UV"], node_col.inputs["Vector"])
    nt.links.new(node_col.outputs["Color"], bsdf.inputs["Base Color"])

    # 2. Roughness Texture
    img_rough = _make_packed_image(f"{mname}_Roughness", rough_px, size, "Non-Color")
    node_rough = nt.nodes.new("ShaderNodeTexImage")
    node_rough.image = img_rough
    node_rough.location = (-440, 0)
    nt.links.new(tex_coord.outputs["UV"], node_rough.inputs["Vector"])
    nt.links.new(node_rough.outputs["Color"], bsdf.inputs["Roughness"])

    # 3. Normal Map Texture
    img_norm = _make_packed_image(f"{mname}_Normal", norm_px, size, "Non-Color")
    node_norm_img = nt.nodes.new("ShaderNodeTexImage")
    node_norm_img.image = img_norm
    node_norm_img.location = (-440, -260)
    nt.links.new(tex_coord.outputs["UV"], node_norm_img.inputs["Vector"])

    node_norm_map = nt.nodes.new("ShaderNodeNormalMap")
    node_norm_map.inputs["Strength"].default_value = 0.45
    node_norm_map.location = (-180, -260)
    nt.links.new(node_norm_img.outputs["Color"], node_norm_map.inputs["Color"])
    nt.links.new(node_norm_map.outputs["Normal"], bsdf.inputs["Normal"])

    return mat


def apply_uv_projection(obj, uv_mode):
    if len(obj.data.polygons) == 0:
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
    elif uv_mode == "BoxProject" or not obj.data.uv_layers:
        bpy.ops.uv.cube_project()

    bpy.ops.object.mode_set(mode="OBJECT")