use crate::schema::*;
use serde::{Deserialize, Serialize};

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        let u = (self.next_u64() >> 40) as f32 / ((1u32 << 24) as f32);
        min + u * (max - min)
    }
    pub fn range_usize(&mut self, max_exclusive: usize) -> usize {
        (self.next_u64() as usize) % max_exclusive
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartPrimitive {
    Block,
    Cylinder,
    HollowCylinder,
    Cone,
}

impl PartPrimitive {
    pub const ALL: [PartPrimitive; 4] = [
        Self::Block,
        Self::Cylinder,
        Self::HollowCylinder,
        Self::Cone,
    ];

    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx.min(Self::ALL.len() - 1)]
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&p| p == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetSpec {
    pub category: ObjectCategory,
    #[serde(default)]
    pub variant_idx: usize,
    #[serde(default = "default_shelves")]
    pub shelf_count: usize,
    pub wood_idx: usize,
    pub accent_idx: usize,
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    pub splay_deg: f32,
    pub has_cushion: bool,
    #[serde(default = "default_prim_block")]
    pub base_prim: PartPrimitive,
    #[serde(default = "default_prim_block")]
    pub body_prim: PartPrimitive,
    #[serde(default = "default_prim_block")]
    pub top_prim: PartPrimitive,
}

fn default_shelves() -> usize {
    2
}

fn default_prim_block() -> PartPrimitive {
    PartPrimitive::Block
}

pub const WOODS: [(&str, [f32; 4], f32); 5] = [
    ("Oak",    [0.34, 0.18, 0.08, 1.0], 0.45),
    ("Walnut", [0.22, 0.11, 0.05, 1.0], 0.40),
    ("Ash",    [0.48, 0.33, 0.18, 1.0], 0.50),
    ("Teak",   [0.38, 0.19, 0.07, 1.0], 0.42),
    ("Pine",   [0.56, 0.40, 0.21, 1.0], 0.55),
];

pub const FABRICS: [(&str, [f32; 4]); 4] = [
    ("CharcoalLinen", [0.14, 0.16, 0.19, 1.0]),
    ("NavyCotton",    [0.10, 0.15, 0.26, 1.0]),
    ("OliveCanvas",   [0.18, 0.22, 0.14, 1.0]),
    ("SandWool",      [0.48, 0.43, 0.36, 1.0]),
];

pub const METALS: [(&str, [f32; 4]); 3] = [
    ("BrushedSteel", [0.65, 0.67, 0.70, 1.0]),
    ("MatteBlack",   [0.08, 0.08, 0.09, 1.0]),
    ("WarmBrass",    [0.62, 0.49, 0.22, 1.0]),
];

pub fn sample_random_spec(rng: &mut Rng) -> AssetSpec {
    let cat = ObjectCategory::from_index(rng.range_usize(ObjectCategory::ALL.len()));
    let variant_idx = rng.range_usize(3);
    let wood_idx = rng.range_usize(WOODS.len());

    match cat {
        ObjectCategory::Chair => {
            let (w_min, w_max) = if variant_idx == 1 { (0.50, 0.60) } else { (0.42, 0.52) };
            let leg_prim = if rng.range_usize(2) == 0 { PartPrimitive::Cylinder } else { PartPrimitive::Block };
            AssetSpec {
                category: cat, variant_idx, shelf_count: 2, wood_idx,
                accent_idx: rng.range_usize(FABRICS.len()),
                width: rng.range_f32(w_min, w_max), depth: rng.range_f32(0.42, 0.50),
                height: rng.range_f32(0.42, 0.48), splay_deg: rng.range_f32(4.0, 8.5),
                has_cushion: variant_idx == 1 || rng.range_usize(4) != 0,
                base_prim: leg_prim, body_prim: PartPrimitive::Block, top_prim: PartPrimitive::Block,
            }
        }
        ObjectCategory::Table => {
            let (w_min, w_max, h_min, h_max, splay) = match variant_idx {
                1 => (0.90, 1.35, 0.42, 0.50, 0.0),
                2 => (1.20, 1.80, 0.72, 0.80, 4.5),
                _ => (0.95, 1.75, 0.70, 0.80, rng.range_f32(3.5, 7.5)),
            };
            let leg_prim = if rng.range_usize(2) == 0 { PartPrimitive::Cylinder } else { PartPrimitive::Block };
            AssetSpec {
                category: cat, variant_idx, shelf_count: 2, wood_idx, accent_idx: 0,
                width: rng.range_f32(w_min, w_max), depth: rng.range_f32(0.60, 0.98),
                height: rng.range_f32(h_min, h_max), splay_deg: splay, has_cushion: false,
                base_prim: leg_prim, body_prim: PartPrimitive::Block, top_prim: PartPrimitive::Block,
            }
        }
        ObjectCategory::Cabinet => {
            let (h_min, h_max, shelves) = match variant_idx {
                1 => (1.05, 1.55, 2 + rng.range_usize(3)),
                2 => (0.75, 1.15, 3),
                _ => (0.75, 1.25, 2),
            };
            AssetSpec {
                category: cat, variant_idx, shelf_count: shelves, wood_idx,
                accent_idx: rng.range_usize(METALS.len()),
                width: rng.range_f32(0.65, 1.10), depth: rng.range_f32(0.34, 0.48),
                height: rng.range_f32(h_min, h_max), splay_deg: 0.0, has_cushion: false,
                base_prim: PartPrimitive::Block, body_prim: PartPrimitive::Block, top_prim: PartPrimitive::Block,
            }
        }
        ObjectCategory::Shelf => AssetSpec {
            category: cat, variant_idx, shelf_count: 3 + rng.range_usize(2), wood_idx,
            accent_idx: rng.range_usize(METALS.len()),
            width: rng.range_f32(0.65, 1.05), depth: rng.range_f32(0.30, 0.42),
            height: rng.range_f32(1.00, 1.55), splay_deg: 0.0, has_cushion: false,
            base_prim: PartPrimitive::Block, body_prim: PartPrimitive::Block, top_prim: PartPrimitive::Block,
        },
        ObjectCategory::Crate => AssetSpec {
            category: cat, variant_idx, shelf_count: 2, wood_idx,
            accent_idx: rng.range_usize(METALS.len()),
            width: rng.range_f32(0.42, 0.75), depth: rng.range_f32(0.34, 0.55),
            height: rng.range_f32(0.30, 0.52), splay_deg: 0.0, has_cushion: false,
            base_prim: PartPrimitive::Block, body_prim: PartPrimitive::Block, top_prim: PartPrimitive::Block,
        },
        ObjectCategory::Barrel => {
            let diam = rng.range_f32(0.42, 0.62);
            AssetSpec {
                category: cat, variant_idx, shelf_count: 2, wood_idx,
                accent_idx: rng.range_usize(METALS.len()),
                width: diam, depth: diam,
                height: rng.range_f32(0.62, 0.92), splay_deg: 0.0, has_cushion: false,
                base_prim: PartPrimitive::Cylinder,
                body_prim: if variant_idx == 1 { PartPrimitive::HollowCylinder } else { PartPrimitive::Cylinder },
                top_prim: PartPrimitive::Cylinder,
            }
        }
        ObjectCategory::Chest => AssetSpec {
            category: cat, variant_idx, shelf_count: 2, wood_idx,
            accent_idx: rng.range_usize(METALS.len()),
            width: rng.range_f32(0.68, 1.10), depth: rng.range_f32(0.38, 0.54),
            height: rng.range_f32(0.44, 0.66), splay_deg: 0.0, has_cushion: false,
            base_prim: PartPrimitive::Block, body_prim: PartPrimitive::Block, top_prim: PartPrimitive::Block,
        },
        ObjectCategory::Lamp => {
            let (w, h) = match variant_idx {
                1 => (0.48, rng.range_f32(1.25, 1.55)),
                _ => (0.28, rng.range_f32(0.38, 0.56)),
            };
            let base_p = if variant_idx == 2 { PartPrimitive::Block } else { PartPrimitive::Cylinder };
            let body_p = if variant_idx == 2 { PartPrimitive::Block } else { PartPrimitive::Cylinder };
            AssetSpec {
                category: cat, variant_idx, shelf_count: 2, wood_idx,
                accent_idx: rng.range_usize(FABRICS.len()),
                width: w, depth: w, height: h, splay_deg: 7.0, has_cushion: false,
                base_prim: base_p, body_prim: body_p, top_prim: PartPrimitive::HollowCylinder,
            }
        }
        ObjectCategory::Lantern => AssetSpec {
            category: cat, variant_idx, shelf_count: 2, wood_idx,
            accent_idx: rng.range_usize(METALS.len()),
            width: rng.range_f32(0.18, 0.28), depth: rng.range_f32(0.18, 0.28),
            height: rng.range_f32(0.28, 0.46), splay_deg: 0.0, has_cushion: false,
            base_prim: if variant_idx == 1 { PartPrimitive::Block } else { PartPrimitive::Cylinder },
            body_prim: if variant_idx == 1 { PartPrimitive::Block } else { PartPrimitive::Cylinder },
            top_prim: PartPrimitive::Cone,
        },
        ObjectCategory::Tool => AssetSpec {
            category: cat, variant_idx, shelf_count: 2, wood_idx,
            accent_idx: rng.range_usize(METALS.len()),
            width: 0.22, depth: 0.26,
            height: rng.range_f32(0.34, 0.78), splay_deg: 0.0, has_cushion: false,
            base_prim: PartPrimitive::Block,
            body_prim: if variant_idx == 0 { PartPrimitive::Cylinder } else { PartPrimitive::Block },
            top_prim: PartPrimitive::Block,
        },
        ObjectCategory::Prop => {
            let (bp, mp, tp) = match variant_idx {
                1 => (PartPrimitive::Block, PartPrimitive::Block, PartPrimitive::Block),
                2 => (PartPrimitive::Cylinder, PartPrimitive::Cylinder, PartPrimitive::HollowCylinder),
                _ => (
                    if rng.range_usize(2) == 0 { PartPrimitive::Block } else { PartPrimitive::Cylinder },
                    if rng.range_usize(2) == 0 { PartPrimitive::Cylinder } else { PartPrimitive::Block },
                    if rng.range_usize(2) == 0 { PartPrimitive::Block } else { PartPrimitive::Cylinder },
                ),
            };
            AssetSpec {
                category: cat, variant_idx, shelf_count: 2, wood_idx,
                accent_idx: rng.range_usize(METALS.len()),
                width: rng.range_f32(0.24, 0.42), depth: rng.range_f32(0.24, 0.42),
                height: rng.range_f32(0.24, 0.95), splay_deg: 0.0, has_cushion: false,
                base_prim: bp, body_prim: mp, top_prim: tp,
            }
        }
    }
}

pub fn spec_to_scene_plan(spec: &AssetSpec, name: &str) -> ScenePlan {
    let (w_name, w_col, w_rough) = WOODS[spec.wood_idx % WOODS.len()];
    let wood_mat = Material {
        id: 1, name: format!("{}Wood", w_name), base_color: w_col,
        metallic: 0.0, roughness: w_rough, alpha: 1.0,
    };
    let (m_name, m_col) = METALS[spec.accent_idx % METALS.len()];
    let metal_mat = Material {
        id: 2, name: m_name.into(), base_color: m_col,
        metallic: 0.90, roughness: 0.25, alpha: 1.0,
    };
    let (f_name, f_col) = FABRICS[spec.accent_idx % FABRICS.len()];
    let fabric_mat = Material {
        id: 3, name: f_name.into(), base_color: f_col,
        metallic: 0.0, roughness: 0.85, alpha: 1.0,
    };
    let glass_mat = Material {
        id: 4, name: "WarmLanternGlass".into(), base_color: [0.95, 0.85, 0.55, 1.0],
        metallic: 0.0, roughness: 0.15, alpha: 0.75,
    };
    let mats = vec![wood_mat.clone(), metal_mat.clone(), fabric_mat.clone(), glass_mat];
    let uv = UvProjectionMode::SmartProject { angle_deg: 66.0, margin: 0.02 };

    match spec.category {
        ObjectCategory::Chair => build_chair(spec, name, wood_mat, fabric_mat, uv),
        ObjectCategory::Table => build_table(spec, name, wood_mat, uv),
        ObjectCategory::Cabinet => build_cabinet(spec, name, wood_mat, metal_mat, uv),
        ObjectCategory::Shelf => build_shelf(spec, name, mats, uv),
        ObjectCategory::Crate => build_crate(spec, name, mats, uv),
        ObjectCategory::Barrel => build_barrel(spec, name, mats, uv),
        ObjectCategory::Chest => build_chest(spec, name, mats, uv),
        ObjectCategory::Lamp => build_lamp(spec, name, mats, uv),
        ObjectCategory::Lantern => build_lantern(spec, name, mats, uv),
        ObjectCategory::Tool => build_tool(spec, name, mats, uv),
        ObjectCategory::Prop => build_prop(spec, name, mats, uv),
    }
}

fn build_chair(spec: &AssetSpec, name: &str, wood_mat: Material, mut fabric_mat: Material, uv: UvProjectionMode) -> ScenePlan {
    fabric_mat.id = 2;
    let wood_mods = vec![
        Modifier::Bevel { width: 0.006, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let mut parts = vec![Part {
        id: 1, name: "SeatFrame".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::Box { width: spec.width, depth: spec.depth, height: 0.045 },
        transform: Transform3D::from_pos(0.0, 0.0, spec.height), pivot: PivotMode::Center,
        material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
    }];

    if spec.has_cushion {
        let cush_w = if spec.variant_idx == 1 { spec.width - 0.11 } else { spec.width - 0.04 };
        parts.push(Part {
            id: 2, name: "SeatCushion".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: cush_w, depth: spec.depth - 0.08, height: 0.035 },
            transform: Transform3D::from_pos(0.0, -0.025, 0.041), pivot: PivotMode::BottomCenter,
            material_id: 2, uv_mode: uv.clone(),
            modifiers: vec![Modifier::Bevel { width: 0.010, segments: 2, angle_limit_deg: 30.0 }],
        });
    }

    let s = spec.splay_deg;
    let mut constraints = Vec::new();
    for (id, lname, euler, sx, sy) in [
        (3, "Leg_FrontLeft", [-s, s, 0.0], -1.0, -1.0),
        (4, "Leg_FrontRight", [-s, -s, 0.0], 1.0, -1.0),
        (5, "Leg_RearLeft", [s, s, 0.0], -1.0, 1.0),
        (6, "Leg_RearRight", [s, -s, 0.0], 1.0, 1.0),
    ] {
        parts.push(Part {
            id, name: lname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: if spec.base_prim == PartPrimitive::Block {
                GeometryType::Box { width: 0.036, depth: 0.036, height: spec.height - 0.015 }
            } else {
                GeometryType::Cylinder {
                    radius_top: 0.022, radius_bottom: 0.014, height: spec.height - 0.015, segments: 16,
                }
            },
            transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], euler),
            pivot: PivotMode::TopCenter, material_id: 1, uv_mode: uv.clone(),
            modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
        });
        constraints.push(Constraint::AttachAnchor {
            child_part_id: id, parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner { x_sign: sx, y_sign: sy, inset_x: 0.045, inset_y: 0.045 },
            penetration_allowance_m: 0.008,
        });
    }

    for (id, pname, sx) in [(7, "BackPost_Left", -1.0), (8, "BackPost_Right", 1.0)] {
        parts.push(Part {
            id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.032, depth: 0.032, height: 0.40 },
            transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], [-10.0, 0.0, 0.0]),
            pivot: PivotMode::BottomCenter, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        });
        constraints.push(Constraint::AttachAnchor {
            child_part_id: id, parent_part_id: 1,
            child_anchor: AnchorPoint::BottomCenter,
            parent_anchor: AnchorPoint::TopCorner { x_sign: sx, y_sign: 1.0, inset_x: 0.045, inset_y: 0.025 },
            penetration_allowance_m: 0.006,
        });
    }

    let hw = spec.width * 0.45;
    let back_y = spec.depth * 0.5 + 0.023;
    parts.push(Part {
        id: 9, name: "CurvedBackrest".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::CurveSweep {
            control_points: vec![[-hw, -0.028, 0.0], [-hw * 0.48, 0.015, 0.0], [hw * 0.48, 0.015, 0.0], [hw, -0.028, 0.0]],
            interpolation: CurveInterpolation::Bezier,
            profile: SweepProfile::Rectangle { width: 0.024, height: 0.145, corner_radius: 0.004 },
            twist_mode: TwistMode::ZUp, cap_ends: true, resolution: 12,
        },
        transform: Transform3D::from_pos_euler_deg([0.0, back_y, 0.335], [-10.0, 0.0, 0.0]),
        pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(),
        modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
    });
    constraints.push(Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 7 });
    constraints.push(Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 8 });

   if spec.variant_idx == 1 {
        let arm_x = spec.width * 0.5 - 0.035;
        let front_y = -(spec.depth * 0.5 - 0.045);
        let arm_start_y = front_y - 0.013;
        let arm_end_y = spec.depth * 0.5 - 0.0072;
        let arm_len = arm_end_y - arm_start_y;
        let arm_mid_y = (arm_start_y + arm_end_y) * 0.5;

        for (idx, sx) in [(-1.0f32), (1.0f32)].into_iter().enumerate() {
            parts.push(Part {
                id: 10 + idx as u32 * 2,
                name: if sx < 0.0 { "ArmPost_Left".into() } else { "ArmPost_Right".into() },
                parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.026, depth: 0.026, height: 0.184 },
                transform: Transform3D::from_pos(sx * arm_x, front_y, 0.1130),
                pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
            });
            parts.push(Part {
                id: 11 + idx as u32 * 2,
                name: if sx < 0.0 { "Armrest_Left".into() } else { "Armrest_Right".into() },
                parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.036, depth: arm_len, height: 0.024 },
                transform: Transform3D::from_pos(sx * arm_x, arm_mid_y, 0.216),
                pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
            });
        }
    }

    if spec.variant_idx == 2 {
        let rail_z = -(spec.height * 0.52);
        let side_x = spec.width * 0.5 - 0.062;
        for (id, pname, sx) in [(10, "Stretcher_Left", -1.0), (11, "Stretcher_Right", 1.0)] {
            parts.push(Part {
                id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.018, depth: spec.depth - 0.125, height: 0.022 },
                transform: Transform3D::from_pos(sx * side_x, 0.0, rail_z),
                pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
            });
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Chair,
        style: AssetStyle::LowPoly, materials: vec![wood_mat, fabric_mat], parts, constraints,
    }
}

fn build_table(spec: &AssetSpec, name: &str, wood_mat: Material, uv: UvProjectionMode) -> ScenePlan {
    let wood_mods = vec![
        Modifier::Bevel { width: 0.009, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let mut parts = vec![Part {
        id: 1, name: "TableTop".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::Box { width: spec.width, depth: spec.depth, height: 0.045 },
        transform: Transform3D::from_pos(0.0, 0.0, spec.height), pivot: PivotMode::Center,
        material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
    }];

    let is_coffee = spec.variant_idx == 1;
    let s = if is_coffee { 0.0 } else { spec.splay_deg };
    let inset = if is_coffee { 0.06 } else { 0.085 };
    let mut constraints = Vec::new();

    for (id, lname, euler, sx, sy) in [
        (2, "Leg_FrontLeft", [-s, s, 0.0], -1.0, -1.0),
        (3, "Leg_FrontRight", [-s, -s, 0.0], 1.0, -1.0),
        (4, "Leg_RearLeft", [s, s, 0.0], -1.0, 1.0),
        (5, "Leg_RearRight", [s, -s, 0.0], 1.0, 1.0),
    ] {
        let geom = if spec.base_prim == PartPrimitive::Block {
            GeometryType::Box { width: 0.044, depth: 0.044, height: spec.height - 0.020 }
        } else {
            GeometryType::Cylinder {
                radius_top: 0.028, radius_bottom: 0.018, height: spec.height - 0.022, segments: 16,
            }
        };
        parts.push(Part {
            id, name: lname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: geom, transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], euler),
            pivot: PivotMode::TopCenter, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        });
        constraints.push(Constraint::AttachAnchor {
            child_part_id: id, parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner { x_sign: sx, y_sign: sy, inset_x: inset, inset_y: inset },
            penetration_allowance_m: 0.008,
        });
    }

    if is_coffee {
        parts.push(Part {
            id: 6, name: "LowerShelf".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: spec.width - 0.161, depth: spec.depth - 0.161, height: 0.022 },
            transform: Transform3D::from_pos(0.0, 0.0, -(spec.height * 0.62)),
            pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods,
        });
    }
    if spec.variant_idx == 2 {
        parts.push(Part {
            id: 6, name: "TrestleBeam".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: spec.width - 0.24, depth: 0.055, height: 0.042 },
            transform: Transform3D::from_pos(0.0, 0.0, -(spec.height * 0.72)),
            pivot: PivotMode::Center, material_id: 1, uv_mode: uv,
            modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
        });
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Table,
        style: AssetStyle::CleanModern, materials: vec![wood_mat], parts, constraints,
    }
}

fn build_cabinet(spec: &AssetSpec, name: &str, wood_mat: Material, metal_mat: Material, uv: UvProjectionMode) -> ScenePlan {
    let wood_mods = vec![
        Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let (w, d, h) = (spec.width, spec.depth, spec.height);
    let inner_w = w - 0.0364;
    let inner_d = d - 0.0204;

    let mut parts = vec![
        Part {
            id: 1, name: "BottomPanel".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: inner_d, height: 0.020 },
            transform: Transform3D::from_pos(0.0, 0.0, 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        Part {
            id: 2, name: "TopPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: inner_d, height: 0.020 },
            transform: Transform3D::from_pos(0.0, 0.0, h - 0.020), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        Part {
            id: 3, name: "LeftPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.020, depth: d, height: h },
            transform: Transform3D::from_pos(-(w * 0.5 - 0.010), 0.0, h * 0.5 - 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        Part {
            id: 4, name: "RightPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.020, depth: d, height: h },
            transform: Transform3D::from_pos(w * 0.5 - 0.010, 0.0, h * 0.5 - 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        Part {
            id: 5, name: "BackPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: 0.012, height: h },
            transform: Transform3D::from_pos(0.0, d * 0.5 - 0.006, h * 0.5 - 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
        },
    ];

    let mut next_id = 6u32;
    match spec.variant_idx {
        1 => {
            let count = spec.shelf_count.clamp(2, 4);
            for i in 1..=count {
                let frac = i as f32 / (count + 1) as f32;
                parts.push(Part {
                    id: next_id, name: format!("Shelf_{}", i), parent_id: Some(1),
                    topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: inner_w, depth: d - 0.026, height: 0.018 },
                    transform: Transform3D::from_pos(0.0, -0.002, h * frac - 0.010),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
                });
                next_id += 1;
            }
        }
        2 => {
            let drawer_h = (h - 0.018) / 3.0;
            for i in 0..3 {
                let center_z = 0.006 + drawer_h * (i as f32 + 0.5) - 0.010;
                parts.push(Part {
                    id: next_id, name: format!("Drawer_{}", i + 1), parent_id: Some(1),
                    topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: w - 0.006, depth: 0.018, height: drawer_h - 0.004 },
                    transform: Transform3D::from_pos(0.0, -(d * 0.5 + 0.0072), center_z),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
                });
                next_id += 1;
                parts.push(Part {
                    id: next_id, name: format!("DrawerPull_{}", i + 1), parent_id: Some(1),
                    topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: (w * 0.28).clamp(0.10, 0.24), depth: 0.016, height: 0.012 },
                    transform: Transform3D::from_pos(0.0, -(d * 0.5 + 0.0225), center_z),
                    pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
                });
                next_id += 1;
            }
        }
        _ => {
            for (sname, frac) in [("Shelf_Lower", 0.33), ("Shelf_Upper", 0.66)] {
                parts.push(Part {
                    id: next_id, name: sname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: inner_w, depth: d - 0.040, height: 0.018 },
                    transform: Transform3D::from_pos(0.0, 0.0, h * frac - 0.010),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
                });
                next_id += 1;
            }
            for (dname, sx) in [("Door_Left", -1.0), ("Door_Right", 1.0)] {
                parts.push(Part {
                    id: next_id, name: dname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: w * 0.5 - 0.003, depth: 0.018, height: h - 0.004 },
                    transform: Transform3D::from_pos(sx * (w * 0.25), -(d * 0.5 + 0.0072), h * 0.5 - 0.010),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
                });
                next_id += 1;
            }
            for (hname, sx) in [("Handle_Left", -1.0), ("Handle_Right", 1.0)] {
                parts.push(Part {
                    id: next_id, name: hname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Cylinder { radius_top: 0.007, radius_bottom: 0.007, height: 0.14, segments: 12 },
                    transform: Transform3D::from_pos(sx * 0.035, -(d * 0.5 + 0.0217), h * 0.53 - 0.010),
                    pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
                });
                next_id += 1;
            }
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Cabinet,
        style: AssetStyle::CleanModern, materials: vec![wood_mat, metal_mat],
        parts, constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

fn build_shelf(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let mods = vec![
        Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let (w, d, h) = (spec.width, spec.depth, spec.height);
    let mut parts = Vec::new();

    match spec.variant_idx {
        // Variant 1: 2x2 Cube Organizer
        1 => {
            let inner_w = w - 0.037;
            parts.push(Part {
                id: 1, name: "BottomShelf".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: inner_w, depth: d - 0.004, height: 0.020 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            parts.push(Part {
                id: 2, name: "TopShelf".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: inner_w, depth: d - 0.004, height: 0.020 },
                transform: Transform3D::from_pos(0.0, 0.0, h - 0.020), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            parts.push(Part {
                id: 3, name: "LeftPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.020, depth: d, height: h },
                transform: Transform3D::from_pos(-(w * 0.5 - 0.010), 0.0, h * 0.5 - 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            parts.push(Part {
                id: 4, name: "RightPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.020, depth: d, height: h },
                transform: Transform3D::from_pos(w * 0.5 - 0.010, 0.0, h * 0.5 - 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            parts.push(Part {
                id: 5, name: "MiddleShelf".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: inner_w, depth: d - 0.006, height: 0.018 },
                transform: Transform3D::from_pos(0.0, 0.0, h * 0.5 - 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            let div_h = h * 0.5 - 0.026;
            parts.push(Part {
                id: 6, name: "LowerDivider".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.018, depth: d - 0.008, height: div_h },
                transform: Transform3D::from_pos(0.0, 0.0, h * 0.25 - 0.0045), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            parts.push(Part {
                id: 7, name: "UpperDivider".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.018, depth: d - 0.008, height: div_h },
                transform: Transform3D::from_pos(0.0, 0.0, h * 0.75 - 0.0155), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv, modifiers: mods,
            });
        }
        // Variant 0 & 2: Open 4-Post Shelving (Uniform or Stepped Tiers)
        _ => {
            let shelf_w = w - 0.057;
            parts.push(Part {
                id: 1, name: "BottomShelf".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: shelf_w, depth: d - 0.004, height: 0.020 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.045), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            let mut next_id = 2u32;
            let post_mat = if spec.variant_idx == 2 { 2 } else { 1 };
            for (sx, sy, pname) in [
                (-1.0, -1.0, "Post_FL"), (1.0, -1.0, "Post_FR"),
                (-1.0,  1.0, "Post_RL"), (1.0,  1.0, "Post_RR"),
            ] {
                parts.push(Part {
                    id: next_id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.030, depth: 0.030, height: h },
                    transform: Transform3D::from_pos(sx * (w * 0.5 - 0.015), sy * (d * 0.5 - 0.015), h * 0.5 - 0.045),
                    pivot: PivotMode::Center, material_id: post_mat, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
                next_id += 1;
            }
            let tiers = spec.shelf_count.clamp(3, 4);
            for i in 1..tiers {
                let frac = i as f32 / (tiers - 1) as f32;
                let world_z = 0.045 + frac * (h - 0.065);
                let tier_d = if spec.variant_idx == 2 {
                    (d - 0.004) * (1.0 - 0.35 * frac)
                } else {
                    d - 0.004
                };
                let tier_y = if spec.variant_idx == 2 {
                    (d * 0.5 - 0.002) - tier_d * 0.5
                } else {
                    0.0
                };
                parts.push(Part {
                    id: next_id, name: format!("Shelf_Tier{}", i), parent_id: Some(1),
                    topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: shelf_w, depth: tier_d, height: 0.018 },
                    transform: Transform3D::from_pos(0.0, tier_y, world_z - 0.045),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
                next_id += 1;
            }
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Shelf,
        style: AssetStyle::CleanModern, materials: mats, parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

fn build_crate(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let mods = vec![
        Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let (w, d, h) = (spec.width, spec.depth, spec.height);
    let mut parts = Vec::new();

    match spec.variant_idx {
        // Variant 1: Reinforced Ammo/Storage Box with Lid & Metal Handles
        1 => {
            let body_h = h - 0.024;
            parts.push(Part {
                id: 1, name: "CrateBody".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w - 0.012, depth: d - 0.012, height: body_h },
                transform: Transform3D::from_pos(0.0, 0.0, body_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            parts.push(Part {
                id: 2, name: "CrateLid".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w, depth: d, height: 0.0255 },
                transform: Transform3D::from_pos(0.0, 0.0, (h - 0.01275) - body_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            for (id, pname, sx) in [(3, "SideHandle_Left", -1.0), (4, "SideHandle_Right", 1.0)] {
                parts.push(Part {
                    id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.016, depth: 0.11, height: 0.018 },
                    transform: Transform3D::from_pos(sx * (w * 0.5 + 0.0005), 0.0, body_h * 0.12),
                    pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
                });
            }
        }
        // Variant 0 (3-slat cargo crate) & Variant 2 (2-slat open harvest crate)
        _ => {
            parts.push(Part {
                id: 1, name: "CrateFloor".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w - 0.053, depth: d - 0.053, height: 0.018 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.009), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            let mut next_id = 2u32;
            for (sx, sy, pname) in [
                (-1.0, -1.0, "CornerPost_FL"), (1.0, -1.0, "CornerPost_FR"),
                (-1.0,  1.0, "CornerPost_RL"), (1.0,  1.0, "CornerPost_RR"),
            ] {
                parts.push(Part {
                    id: next_id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.028, depth: 0.028, height: h },
                    transform: Transform3D::from_pos(sx * (w * 0.5 - 0.014), sy * (d * 0.5 - 0.014), h * 0.5 - 0.009),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
                next_id += 1;
            }
            let z_fracs: &[f32] = if spec.variant_idx == 2 { &[0.26, 0.74] } else { &[0.21, 0.53, 0.85] };
            let slat_h = if spec.variant_idx == 2 { h * 0.32 } else { h * 0.21 };
            for (tier, &zf) in z_fracs.iter().enumerate() {
                let lz = h * zf - 0.009;
                for (sy, tag) in [(-1.0, "Front"), (1.0, "Rear")] {
                    parts.push(Part {
                        id: next_id, name: format!("Slat_{}_{}", tag, tier), parent_id: Some(1),
                        topology_policy: TopologyPolicy::ClosedSolid,
                        geometry: GeometryType::Box { width: w - 0.053, depth: 0.014, height: slat_h },
                        transform: Transform3D::from_pos(0.0, sy * (d * 0.5 - 0.007), lz),
                        pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                    });
                    next_id += 1;
                }
                for (sx, tag) in [(-1.0, "Left"), (1.0, "Right")] {
                    parts.push(Part {
                        id: next_id, name: format!("Slat_{}_{}", tag, tier), parent_id: Some(1),
                        topology_policy: TopologyPolicy::ClosedSolid,
                        geometry: GeometryType::Box { width: 0.014, depth: d - 0.053, height: slat_h },
                        transform: Transform3D::from_pos(sx * (w * 0.5 - 0.007), 0.0, lz),
                        pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                    });
                    next_id += 1;
                }
            }
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Crate,
        style: AssetStyle::Rustic, materials: mats, parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

fn build_barrel(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];
    let r = spec.width * 0.5;
    let h = spec.height;
    let body_mat = if spec.variant_idx == 2 { 2 } else { 1 };
    let hoop_mat = if spec.variant_idx == 2 { 1 } else { 2 };

    let (r_end, r_mid) = if spec.variant_idx == 2 { (r * 0.94, r * 0.94) } else { (r * 0.85, r * 0.96) };
    let h1 = h * 0.30;
    let hh = 0.024;
    let h2 = h - 2.0 * h1 - 2.0 * hh + 0.006;

    let z1 = h1 * 0.5;
    let z2 = h1 + hh * 0.5 - 0.0015;
    let z3 = h1 + hh - 0.003 + h2 * 0.5;
    let z4 = h1 + hh - 0.003 + h2 + hh * 0.5 - 0.0015;
    let z5 = h1 + 2.0 * hh - 0.006 + h2 + h1 * 0.5;

    let mut parts = vec![
        Part {
            id: 1, name: "BarrelLowerStaves".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: r_mid, radius_bottom: r_end, height: h1, segments: 24 },
            transform: Transform3D::from_pos(0.0, 0.0, z1), pivot: PivotMode::Center,
            material_id: body_mat, uv_mode: uv.clone(), modifiers: smooth.clone(),
        },
        Part {
            id: 2, name: "BarrelLowerHoop".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: r_mid + 0.008, radius_bottom: r_mid + 0.007, height: hh, segments: 24 },
            transform: Transform3D::from_pos(0.0, 0.0, z2 - z1), pivot: PivotMode::Center,
            material_id: hoop_mat, uv_mode: uv.clone(), modifiers: smooth.clone(),
        },
        Part {
            id: 3, name: "BarrelMidStaves".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: r_mid, radius_bottom: r_mid, height: h2, segments: 24 },
            transform: Transform3D::from_pos(0.0, 0.0, z3 - z1), pivot: PivotMode::Center,
            material_id: body_mat, uv_mode: uv.clone(), modifiers: smooth.clone(),
        },
        Part {
            id: 4, name: "BarrelUpperHoop".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: r_mid + 0.007, radius_bottom: r_mid + 0.008, height: hh, segments: 24 },
            transform: Transform3D::from_pos(0.0, 0.0, z4 - z1), pivot: PivotMode::Center,
            material_id: hoop_mat, uv_mode: uv.clone(), modifiers: smooth.clone(),
        },
        Part {
            id: 5, name: "BarrelUpperStaves".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: r_end, radius_bottom: r_mid, height: h1, segments: 24 },
            transform: Transform3D::from_pos(0.0, 0.0, z5 - z1), pivot: PivotMode::Center,
            material_id: body_mat, uv_mode: uv.clone(), modifiers: smooth.clone(),
        },
    ];

    if spec.variant_idx != 1 {
        let top_z = z5 + h1 * 0.5 + 0.0075;
        parts.push(Part {
            id: 6, name: "BarrelTopLid".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: r_end * 0.94, radius_bottom: r_end * 0.94, height: 0.018, segments: 24 },
            transform: Transform3D::from_pos(0.0, 0.0, top_z - z1), pivot: PivotMode::Center,
            material_id: body_mat, uv_mode: uv, modifiers: smooth,
        });
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Barrel,
        style: AssetStyle::Rustic, materials: mats, parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

fn build_chest(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let mods = vec![
        Modifier::Bevel { width: 0.005, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let lid_mods = vec![
        Modifier::Bevel { width: 0.008, segments: 3, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let (w, d, h) = (spec.width, spec.depth, spec.height);
    let inner_w = w - 0.0364;
    let inner_d = d - 0.0364;
    let mut parts = Vec::new();

    match spec.variant_idx {
        // Variant 1: Domed / Vaulted Treasure Chest
        1 => {
            let box_h = h * 0.64;
            parts.push(Part {
                id: 1, name: "ChestBottom".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: inner_w, depth: inner_d, height: 0.020 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            for (id, pname, sx) in [(2, "Wall_Left", -1.0), (3, "Wall_Right", 1.0)] {
                parts.push(Part {
                    id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.020, depth: d, height: box_h },
                    transform: Transform3D::from_pos(sx * (w * 0.5 - 0.010), 0.0, box_h * 0.5 - 0.010),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
            }
            for (id, pname, sy) in [(4, "Wall_Front", -1.0), (5, "Wall_Rear", 1.0)] {
                parts.push(Part {
                    id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: inner_w, depth: 0.020, height: box_h },
                    transform: Transform3D::from_pos(0.0, sy * (d * 0.5 - 0.010), box_h * 0.5 - 0.010),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
            }
            let t1_h = h * 0.14;
            let t2_h = h * 0.12;
            let t3_h = h * 0.10;
            let z_t1 = box_h + t1_h * 0.5 - 0.0015;
            let z_t2 = box_h + t1_h + t2_h * 0.5 - 0.003;
            let z_t3 = box_h + t1_h + t2_h + t3_h * 0.5 - 0.0045;
            parts.push(Part {
                id: 6, name: "DomedLid_Tier1".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w + 0.008, depth: d + 0.008, height: t1_h },
                transform: Transform3D::from_pos(0.0, 0.0, z_t1 - 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: lid_mods.clone(),
            });
            parts.push(Part {
                id: 7, name: "DomedLid_Tier2".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w + 0.006, depth: d * 0.72, height: t2_h },
                transform: Transform3D::from_pos(0.0, 0.0, z_t2 - 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: lid_mods.clone(),
            });
            parts.push(Part {
                id: 8, name: "DomedLid_Crown".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w + 0.004, depth: d * 0.42, height: t3_h },
                transform: Transform3D::from_pos(0.0, 0.0, z_t3 - 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: lid_mods,
            });
            parts.push(Part {
                id: 9, name: "TreasureLock".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.085, depth: 0.014, height: 0.085 },
                transform: Transform3D::from_pos(0.0, -(d * 0.5 + 0.0055), box_h - 0.057),
                pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
            });
            for (id, pname, sx) in [(10, "FrontStrap_Left", -1.0), (11, "FrontStrap_Right", 1.0)] {
                parts.push(Part {
                    id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.026, depth: 0.010, height: box_h * 0.82 },
                    transform: Transform3D::from_pos(sx * (w * 0.32), -(d * 0.5 + 0.0035), box_h * 0.5 - 0.010),
                    pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
                });
            }
        }
        // Variant 2: Elevated 4-Legged Blanket Chest
        2 => {
            let leg_h = 0.11;
            let base_z = leg_h + 0.0085;
            let box_h = h - leg_h - 0.026;
            parts.push(Part {
                id: 1, name: "ChestBottom".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: inner_w, depth: inner_d, height: 0.020 },
                transform: Transform3D::from_pos(0.0, 0.0, base_z), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            let mut next_id = 2u32;
            for (sx, sy, lname) in [
                (-1.0, -1.0, "Leg_FL"), (1.0, -1.0, "Leg_FR"),
                (-1.0,  1.0, "Leg_RL"), (1.0,  1.0, "Leg_RR"),
            ] {
                parts.push(Part {
                    id: next_id, name: lname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.034, depth: 0.034, height: leg_h },
                    transform: Transform3D::from_pos(sx * (w * 0.5 - 0.034), sy * (d * 0.5 - 0.034), (leg_h * 0.5) - base_z),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
                next_id += 1;
            }
            let wall_center_local_z = box_h * 0.5 - 0.010;
            for (pname, sx) in [("Wall_Left", -1.0), ("Wall_Right", 1.0)] {
                parts.push(Part {
                    id: next_id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.020, depth: d, height: box_h },
                    transform: Transform3D::from_pos(sx * (w * 0.5 - 0.010), 0.0, wall_center_local_z),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
                next_id += 1;
            }
            for (pname, sy) in [("Wall_Front", -1.0), ("Wall_Rear", 1.0)] {
                parts.push(Part {
                    id: next_id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: inner_w, depth: 0.020, height: box_h },
                    transform: Transform3D::from_pos(0.0, sy * (d * 0.5 - 0.010), wall_center_local_z),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
                next_id += 1;
            }
            parts.push(Part {
                id: next_id, name: "OverhangLid".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w + 0.012, depth: d + 0.012, height: 0.026 },
                transform: Transform3D::from_pos(0.0, 0.0, box_h + 0.0015), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods,
            });
            next_id += 1;
            for (pname, sx) in [("SidePull_Left", -1.0), ("SidePull_Right", 1.0)] {
                parts.push(Part {
                    id: next_id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.014, depth: 0.11, height: 0.020 },
                    transform: Transform3D::from_pos(sx * (w * 0.5 + 0.0055), 0.0, wall_center_local_z),
                    pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
                });
                next_id += 1;
            }
        }
        // Variant 0: Classic Flat-Lid Storage Trunk
        _ => {
            let box_h = h - 0.026;
            parts.push(Part {
                id: 1, name: "ChestBottom".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: inner_w, depth: inner_d, height: 0.020 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.010), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
            });
            for (id, pname, sx) in [(2, "Wall_Left", -1.0), (3, "Wall_Right", 1.0)] {
                parts.push(Part {
                    id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.020, depth: d, height: box_h },
                    transform: Transform3D::from_pos(sx * (w * 0.5 - 0.010), 0.0, box_h * 0.5 - 0.010),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
            }
            for (id, pname, sy) in [(4, "Wall_Front", -1.0), (5, "Wall_Rear", 1.0)] {
                parts.push(Part {
                    id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: inner_w, depth: 0.020, height: box_h },
                    transform: Transform3D::from_pos(0.0, sy * (d * 0.5 - 0.010), box_h * 0.5 - 0.010),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: mods.clone(),
                });
            }
            parts.push(Part {
                id: 6, name: "FlatLid".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w + 0.008, depth: d + 0.008, height: 0.0275 },
                transform: Transform3D::from_pos(0.0, 0.0, box_h + 0.00225), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: mods,
            });
            parts.push(Part {
                id: 7, name: "TrunkClasp".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.075, depth: 0.014, height: 0.085 },
                transform: Transform3D::from_pos(0.0, -(d * 0.5 + 0.0055), box_h - 0.057),
                pivot: PivotMode::Center, material_id: 2, uv_mode: uv, modifiers: vec![],
            });
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Chest,
        style: AssetStyle::Rustic, materials: mats, parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

fn build_lamp(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];
    let h = spec.height;
    let mut parts = Vec::new();
    let mut constraints = Vec::new();

    match spec.variant_idx {
        // Variant 1: Tripod Floor Lamp (Hollow Drum Shade + Glowing Bulb)
        1 => {
            let shade_h = 0.28;
            let shade_z = h - shade_h * 0.5;
            parts.push(Part {
                id: 1, name: "TripodShade".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::HollowCylinder {
                    radius_top: 0.19, radius_bottom: 0.23, wall_thickness: 0.004, height: shade_h, segments: 32,
                },
                transform: Transform3D::from_pos(0.0, 0.0, shade_z), pivot: PivotMode::Center,
                material_id: 3, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            let bulb_r = 0.036;
            let bulb_z = shade_z - shade_h * 0.5 + 0.006;
            parts.push(Part {
                id: 2, name: "TripodBulb".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Sphere { radius: bulb_r, rings: 12, segments: 20 },
                transform: Transform3D::from_pos(0.0, 0.0, bulb_z - shade_z), pivot: PivotMode::Center,
                material_id: 4, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            let neck_h = 0.055;
            let neck_z = (bulb_z - bulb_r) - neck_h * 0.5 + 0.0015;
            parts.push(Part {
                id: 3, name: "SocketNeck".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.018, radius_bottom: 0.022, height: neck_h, segments: 20 },
                transform: Transform3D::from_pos(0.0, 0.0, neck_z - shade_z), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            let hub_h = 0.036;
            let hub_z = (neck_z - neck_h * 0.5) - hub_h * 0.5 + 0.0015;
            parts.push(Part {
                id: 4, name: "TripodHub".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.048, radius_bottom: 0.056, height: hub_h, segments: 24 },
                transform: Transform3D::from_pos(0.0, 0.0, hub_z - shade_z), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            constraints.push(Constraint::SupportRequired { supported_part_id: 1, supporter_part_id: 2 });

            let leg_h = (hub_z - hub_h * 0.5) + 0.004;
            for (idx, (sx, sy, euler)) in [
                (0.0, -1.0, [-7.5, 0.0, 0.0]),
                (-0.866, 0.5, [3.75, 6.5, 0.0]),
                (0.866, 0.5, [3.75, -6.5, 0.0]),
            ].into_iter().enumerate() {
                let id = 5 + idx as u32;
                parts.push(Part {
                    id, name: format!("TripodLeg_{}", idx + 1), parent_id: Some(4),
                    topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Cylinder { radius_top: 0.016, radius_bottom: 0.010, height: leg_h, segments: 16 },
                    transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], euler),
                    pivot: PivotMode::TopCenter, material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
                });
                constraints.push(Constraint::AttachAnchor {
                    child_part_id: id, parent_part_id: 4,
                    child_anchor: AnchorPoint::TopCenter,
                    parent_anchor: AnchorPoint::BottomCorner { x_sign: sx, y_sign: sy, inset_x: 0.022, inset_y: 0.022 },
                    penetration_allowance_m: 0.008,
                });
            }
        }
        // Variant 2: Cantilever Reading Desk Lamp (Hollow Conical Shade + Bulb)
        2 => {
            let bevel = vec![
                Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 },
                Modifier::SmoothByAngle { angle_deg: 35.0 },
            ];
            parts.push(Part {
                id: 1, name: "DeskBase".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.16, depth: 0.22, height: 0.024 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.012), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: bevel.clone(),
            });
            let post_h = h * 0.84;
            parts.push(Part {
                id: 2, name: "LampPost".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.010, radius_bottom: 0.012, height: post_h, segments: 16 },
                transform: Transform3D::from_pos(0.0, 0.075, (0.0225 + post_h * 0.5) - 0.012),
                pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            let post_top = 0.0225 + post_h;
            parts.push(Part {
                id: 3, name: "ElbowJoint".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Sphere { radius: 0.016, rings: 10, segments: 16 },
                transform: Transform3D::from_pos(0.0, 0.075, (post_top + 0.0145) - 0.012),
                pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            let joint_z = post_top + 0.0145;
            parts.push(Part {
                id: 4, name: "CantileverArm".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.016, depth: 0.20, height: 0.016 },
                transform: Transform3D::from_pos(0.0, -0.0395, joint_z - 0.012),
                pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: bevel,
            });
            let arm_bottom = joint_z - 0.008;
            let shade_z = arm_bottom - 0.046;
            parts.push(Part {
                id: 5, name: "TaskShade".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::HollowCylinder {
                    radius_top: 0.028, radius_bottom: 0.082, wall_thickness: 0.004, height: 0.095, segments: 28,
                },
                transform: Transform3D::from_pos(0.0, -0.11, shade_z - 0.012),
                pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            let bulb_z = shade_z - 0.0475 + 0.016;
            parts.push(Part {
                id: 6, name: "TaskBulb".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Sphere { radius: 0.022, rings: 10, segments: 16 },
                transform: Transform3D::from_pos(0.0, -0.11, bulb_z - 0.012),
                pivot: PivotMode::Center, material_id: 4, uv_mode: uv, modifiers: smooth,
            });
            constraints.push(Constraint::GroundContact { part_id: 1 });
            constraints.push(Constraint::SupportRequired { supported_part_id: 5, supporter_part_id: 6 });
        }
        // Variant 0: Classic Turned Desk/Table Lamp (Hollow Paper/Fabric Shade + Glowing Bulb)
        _ => {
            let base_h = 0.028;
            let collar_h = 0.024;
            let socket_h = 0.032;
            let bulb_r = 0.028;
            let shade_h = (h * 0.42).clamp(0.16, 0.25);
            let stem_h = (h - base_h - collar_h - socket_h - shade_h * 0.78).max(0.11);

            let collar_z = base_h + collar_h * 0.5 - 0.0015;
            let stem_z = base_h + collar_h + stem_h * 0.5 - 0.003;
            let socket_z = base_h + collar_h + stem_h + socket_h * 0.5 - 0.0045;
            let socket_top = socket_z + socket_h * 0.5;
            let bulb_z = socket_top + bulb_r - 0.002;
            let shade_z = bulb_z + shade_h * 0.5 - 0.010;

            parts.push(Part {
                id: 1, name: "LampBase".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.095, radius_bottom: 0.115, height: base_h, segments: 28 },
                transform: Transform3D::from_pos(0.0, 0.0, base_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 2, name: "BaseCollar".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.026, radius_bottom: 0.046, height: collar_h, segments: 24 },
                transform: Transform3D::from_pos(0.0, 0.0, collar_z - base_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 3, name: "LampStem".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.011, radius_bottom: 0.015, height: stem_h, segments: 20 },
                transform: Transform3D::from_pos(0.0, 0.0, stem_z - base_h * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 4, name: "BulbSocket".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.016, radius_bottom: 0.016, height: socket_h, segments: 20 },
                transform: Transform3D::from_pos(0.0, 0.0, socket_z - base_h * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 5, name: "LampBulb".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Sphere { radius: bulb_r, rings: 12, segments: 20 },
                transform: Transform3D::from_pos(0.0, 0.0, bulb_z - base_h * 0.5), pivot: PivotMode::Center,
                material_id: 4, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 6, name: "LampShade".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::HollowCylinder {
                    radius_top: 0.105, radius_bottom: 0.165, wall_thickness: 0.004, height: shade_h, segments: 32,
                },
                transform: Transform3D::from_pos(0.0, 0.0, shade_z - base_h * 0.5), pivot: PivotMode::Center,
                material_id: 3, uv_mode: uv, modifiers: smooth,
            });
            constraints.push(Constraint::GroundContact { part_id: 1 });
            constraints.push(Constraint::SupportRequired { supported_part_id: 5, supporter_part_id: 4 });
            constraints.push(Constraint::SupportRequired { supported_part_id: 6, supporter_part_id: 5 });
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Lamp,
        style: AssetStyle::CleanModern, materials: mats, parts, constraints,
    }
}

fn build_lantern(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];
    let stone_bevel = vec![
        Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let h = spec.height;
    let mut parts = Vec::new();

    match spec.variant_idx {
        // Variant 1: Japanese Garden Stone Lantern (Toro)
        1 => {
            let p1_h = 0.026;
            let p2_h = 0.020;
            let ring_h = 0.018;
            let s_half = (h * 0.32 - ring_h) * 0.5;
            let f_h = 0.024;
            let c_h = h * 0.24;
            let eaves_h = 0.016;
            let r_h = h * 0.20;

            let z_p2 = p1_h + p2_h * 0.5 - 0.0015;
            let p2_top = p1_h + p2_h - 0.0015;
            let z_s1 = p2_top + s_half * 0.5 - 0.0015;
            let z_ring = p2_top + s_half + ring_h * 0.5 - 0.003;
            let z_s2 = p2_top + s_half + ring_h + s_half * 0.5 - 0.0045;
            let s2_top = p2_top + 2.0 * s_half + ring_h - 0.0045;
            let z_f = s2_top + f_h * 0.5 - 0.0015;
            let f_top = s2_top + f_h - 0.0015;
            let z_c = f_top + c_h * 0.5 - 0.0015;
            let c_top = f_top + c_h - 0.0015;
            let z_eaves = c_top + eaves_h * 0.5 - 0.0015;
            let eaves_top = c_top + eaves_h - 0.0015;
            let z_r = eaves_top + r_h * 0.5 - 0.0015;
            let z_finial = eaves_top + r_h + 0.0165;

            parts.push(Part {
                id: 1, name: "StonePlinth".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.24, depth: 0.24, height: p1_h },
                transform: Transform3D::from_pos(0.0, 0.0, p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: stone_bevel.clone(),
            });
            parts.push(Part {
                id: 2, name: "PlinthStep".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.18, depth: 0.18, height: p2_h },
                transform: Transform3D::from_pos(0.0, 0.0, z_p2 - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: stone_bevel.clone(),
            });
            parts.push(Part {
                id: 3, name: "LowerShaft".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.044, radius_bottom: 0.054, height: s_half, segments: 8 },
                transform: Transform3D::from_pos(0.0, 0.0, z_s1 - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
            });
            parts.push(Part {
                id: 4, name: "ShaftRing".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.056, radius_bottom: 0.056, height: ring_h, segments: 8 },
                transform: Transform3D::from_pos(0.0, 0.0, z_ring - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
            });
            parts.push(Part {
                id: 5, name: "UpperShaft".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.040, radius_bottom: 0.044, height: s_half, segments: 8 },
                transform: Transform3D::from_pos(0.0, 0.0, z_s2 - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
            });
            parts.push(Part {
                id: 6, name: "FireboxPlatform".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.19, depth: 0.19, height: f_h },
                transform: Transform3D::from_pos(0.0, 0.0, z_f - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: stone_bevel.clone(),
            });
            parts.push(Part {
                id: 7, name: "LanternGlowCore".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.072, depth: 0.072, height: c_h },
                transform: Transform3D::from_pos(0.0, 0.0, z_c - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 4, uv_mode: uv.clone(), modifiers: vec![],
            });
            let mut next_id = 8u32;
            for (sx, sy, pname) in [(-1.0, -1.0, "Post_FL"), (1.0, -1.0, "Post_FR"), (-1.0, 1.0, "Post_RL"), (1.0, 1.0, "Post_RR")] {
                parts.push(Part {
                    id: next_id, name: pname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.016, depth: 0.016, height: c_h },
                    transform: Transform3D::from_pos(sx * 0.078, sy * 0.078, z_c - p1_h * 0.5),
                    pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
                });
                next_id += 1;
            }
            parts.push(Part {
                id: next_id, name: "PagodaEaves".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.24, depth: 0.24, height: eaves_h },
                transform: Transform3D::from_pos(0.0, 0.0, z_eaves - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: stone_bevel,
            });
            next_id += 1;
            parts.push(Part {
                id: next_id, name: "PagodaRoof".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cone { radius_bottom: 0.175, height: r_h, segments: 4 },
                transform: Transform3D::from_pos_euler_deg([0.0, 0.0, z_r - p1_h * 0.5], [0.0, 0.0, 45.0]),
                pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
            });
            next_id += 1;
            parts.push(Part {
                id: next_id, name: "RoofFinial".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Sphere { radius: 0.018, rings: 10, segments: 16 },
                transform: Transform3D::from_pos(0.0, 0.0, z_finial - p1_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv, modifiers: smooth,
            });
        }
        // Variant 0 (Caged Storm Lantern) & Variant 2 (Hexagonal Table Lantern)
        _ => {
            let segs = if spec.variant_idx == 2 { 6 } else { 24 };
            let base_h = 0.032;
            let body_h = h * 0.54;
            let cap_h = h * 0.24;
            let z_body = base_h + body_h * 0.5 - 0.0015;
            let z_cap = base_h + body_h + cap_h * 0.5 - 0.003;

            parts.push(Part {
                id: 1, name: "LanternBase".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.088, radius_bottom: 0.102, height: base_h, segments: segs },
                transform: Transform3D::from_pos(0.0, 0.0, base_h * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 2, name: "LanternGlass".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.054, radius_bottom: 0.048, height: body_h, segments: segs },
                transform: Transform3D::from_pos(0.0, 0.0, z_body - base_h * 0.5), pivot: PivotMode::Center,
                material_id: 4, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            let mut next_id = 3u32;
            for (gx, gy, gname) in [
                (-0.072, 0.0, "Guard_Left"), (0.072, 0.0, "Guard_Right"),
                (0.0, -0.072, "Guard_Front"), (0.0, 0.072, "Guard_Rear"),
            ] {
                parts.push(Part {
                    id: next_id, name: gname.into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Cylinder { radius_top: 0.004, radius_bottom: 0.004, height: body_h, segments: 10 },
                    transform: Transform3D::from_pos(gx, gy, z_body - base_h * 0.5), pivot: PivotMode::Center,
                    material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
                });
                next_id += 1;
            }
            parts.push(Part {
                id: next_id, name: "LanternCap".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cone { radius_bottom: 0.106, height: cap_h, segments: segs },
                transform: Transform3D::from_pos(0.0, 0.0, z_cap - base_h * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            next_id += 1;
            let z_loop = base_h + body_h + cap_h - 0.003 + 0.0145;
            parts.push(Part {
                id: next_id, name: "CarryRing".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.016, radius_bottom: 0.016, height: 0.007, segments: 20 },
                transform: Transform3D::from_pos_euler_deg([0.0, 0.0, z_loop - base_h * 0.5], [90.0, 0.0, 0.0]),
                pivot: PivotMode::Center, material_id: 2, uv_mode: uv, modifiers: smooth,
            });
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Lantern,
        style: AssetStyle::Stylized, materials: mats, parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

fn build_tool(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];
    let wood_bevel = vec![
        Modifier::Bevel { width: 0.005, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let h = spec.height;
    let mut parts = Vec::new();

    match spec.variant_idx {
        // Variant 1: Double-Bit Axe
        1 => {
            let pommel_h = 0.026;
            let handle_h = h * 0.80;
            let hub_h = h * 0.14;
            let handle_z = pommel_h + handle_h * 0.5 - 0.0015;
            let hub_z = pommel_h + handle_h + hub_h * 0.5 - 0.003;

            parts.push(Part {
                id: 1, name: "AxePommel".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.028, depth: 0.044, height: pommel_h },
                transform: Transform3D::from_pos(0.0, 0.0, pommel_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: wood_bevel.clone(),
            });
            parts.push(Part {
                id: 2, name: "AxeHandle".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.022, depth: 0.036, height: handle_h },
                transform: Transform3D::from_pos(0.0, 0.0, handle_z - pommel_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: wood_bevel,
            });
            parts.push(Part {
                id: 3, name: "AxeCollar".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.036, depth: 0.046, height: hub_h },
                transform: Transform3D::from_pos(0.0, 0.0, hub_z - pommel_h * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(),
                modifiers: vec![Modifier::Bevel { width: 0.003, segments: 2, angle_limit_deg: 30.0 }],
            });
            for (idx, sx) in [(-1.0f32), (1.0f32)].into_iter().enumerate() {
                parts.push(Part {
                    id: 4 + idx as u32 * 2,
                    name: if sx < 0.0 { "AxeCheek_Left".into() } else { "AxeCheek_Right".into() },
                    parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.038, depth: 0.024, height: hub_h * 1.16 },
                    transform: Transform3D::from_pos(sx * 0.0355, 0.0, hub_z - pommel_h * 0.5),
                    pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(),
                    modifiers: vec![Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 }],
                });
                parts.push(Part {
                    id: 5 + idx as u32 * 2,
                    name: if sx < 0.0 { "AxeBlade_Left".into() } else { "AxeBlade_Right".into() },
                    parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                    geometry: GeometryType::Box { width: 0.042, depth: 0.011, height: hub_h * 1.46 },
                    transform: Transform3D::from_pos(sx * 0.074, 0.0, hub_z - pommel_h * 0.5),
                    pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(),
                    modifiers: vec![
                        Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 25.0 },
                        Modifier::SmoothByAngle { angle_deg: 35.0 },
                    ],
                });
            }
        }
        // Variant 2: Carpenter's Block Plane
        2 => {
            parts.push(Part {
                id: 1, name: "PlaneSole".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.068, depth: 0.25, height: 0.046 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.023), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: wood_bevel.clone(),
            });
            parts.push(Part {
                id: 2, name: "FrontKnob".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Sphere { radius: 0.020, rings: 12, segments: 16 },
                transform: Transform3D::from_pos(0.0, -0.082, 0.0415), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth,
            });
            parts.push(Part {
                id: 3, name: "PlaneBlade".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.046, depth: 0.008, height: 0.064 },
                transform: Transform3D::from_pos(0.0, 0.0, 0.0535), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
            });
            parts.push(Part {
                id: 4, name: "RearTote".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.026, depth: 0.044, height: 0.070 },
                transform: Transform3D::from_pos(0.0, 0.082, 0.0565), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv, modifiers: wood_bevel,
            });
        }
        // Variant 0: Carpenter's Joinery Mallet
        _ => {
            let handle_h = h * 0.80;
            let head_h = 0.068;
            parts.push(Part {
                id: 1, name: "MalletHandle".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.018, radius_bottom: 0.014, height: handle_h, segments: 20 },
                transform: Transform3D::from_pos(0.0, 0.0, handle_h * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth,
            });
            parts.push(Part {
                id: 2, name: "MalletHead".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.165, depth: 0.068, height: head_h },
                transform: Transform3D::from_pos(0.0, 0.0, (handle_h + head_h * 0.5 - 0.0015) - handle_h * 0.5),
                pivot: PivotMode::Center, material_id: 1, uv_mode: uv, modifiers: wood_bevel,
            });
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Tool,
        style: AssetStyle::Rustic, materials: mats, parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

fn build_prop(spec: &AssetSpec, name: &str, mats: Vec<Material>, uv: UvProjectionMode) -> ScenePlan {
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];
    let (w, h) = (spec.width, spec.height);
    let mut parts = Vec::new();
    let mut constraints = vec![Constraint::GroundContact { part_id: 1 }];

    match spec.variant_idx {
        // Variant 1: Stacked Hardcover Books
        1 => {
            let bh = 0.042;
            parts.push(Part {
                id: 1, name: "Tome_Bottom".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w, depth: w * 0.76, height: bh },
                transform: Transform3D::from_pos(0.0, 0.0, bh * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
            });
            parts.push(Part {
                id: 2, name: "Tome_Middle".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w * 0.88, depth: w * 0.68, height: bh },
                transform: Transform3D::from_pos(0.008, -0.005, bh - 0.0015), pivot: PivotMode::Center,
                material_id: 3, uv_mode: uv.clone(), modifiers: vec![],
            });
            parts.push(Part {
                id: 3, name: "Tome_Top".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: w * 0.74, depth: w * 0.58, height: bh },
                transform: Transform3D::from_pos(-0.006, 0.006, 2.0 * bh - 0.003), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv, modifiers: vec![],
            });
        }
        // Variant 2: Hollow Ceremonial Goblet / Chalice / Glass
        2 => {
            let fh = 0.032;
            let sh = h * 0.42;
            let ch = h * 0.50;
            let cup_floor_h = 0.014;
            let bowl_h = (ch - cup_floor_h).max(0.05);

            let z_s = fh + sh * 0.5 - 0.0015;
            let z_floor = fh + sh + cup_floor_h * 0.5 - 0.003;
            let z_bowl = fh + sh + cup_floor_h + bowl_h * 0.5 - 0.0045;

            parts.push(Part {
                id: 1, name: "ChaliceFoot".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.028, radius_bottom: 0.068, height: fh, segments: 24 },
                transform: Transform3D::from_pos(0.0, 0.0, fh * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 2, name: "ChaliceStem".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.016, radius_bottom: 0.014, height: sh, segments: 18 },
                transform: Transform3D::from_pos(0.0, 0.0, z_s - fh * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 3, name: "ChaliceBowlFloor".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: 0.034, radius_bottom: 0.022, height: cup_floor_h, segments: 28 },
                transform: Transform3D::from_pos(0.0, 0.0, z_floor - fh * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 4, name: "ChaliceBowl".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: if spec.top_prim == PartPrimitive::Block {
                    GeometryType::Box { width: 0.14, depth: 0.14, height: bowl_h }
                } else {
                    GeometryType::HollowCylinder {
                        radius_top: 0.088, radius_bottom: 0.034, wall_thickness: 0.005, height: bowl_h, segments: 28,
                    }
                },
                transform: Transform3D::from_pos(0.0, 0.0, z_bowl - fh * 0.5), pivot: PivotMode::Center,
                material_id: 2, uv_mode: uv, modifiers: smooth,
            });
            constraints.push(Constraint::SupportRequired { supported_part_id: 4, supporter_part_id: 3 });
        }
        // Variant 0: Display Pedestal Column (AI-predicted Block vs Cylinder per part)
        _ => {
            let ph = 0.055;
            let ch = 0.045;
            let cap_h = 0.055;
            let sh = (h - ph - ch - cap_h + 0.0045).max(0.18);
            let z_c = ph + ch * 0.5 - 0.0015;
            let z_s = ph + ch + sh * 0.5 - 0.003;
            let z_cap = ph + ch + sh + cap_h * 0.5 - 0.0045;

            let base_geom = if spec.base_prim == PartPrimitive::Cylinder {
                GeometryType::Cylinder { radius_top: w * 0.5, radius_bottom: w * 0.52, height: ph, segments: 28 }
            } else {
                GeometryType::Box { width: w, depth: w, height: ph }
            };
            let shaft_geom = if spec.body_prim == PartPrimitive::Block {
                GeometryType::Box { width: w * 0.60, depth: w * 0.60, height: sh }
            } else {
                GeometryType::Cylinder { radius_top: w * 0.30, radius_bottom: w * 0.33, height: sh, segments: 24 }
            };
            let top_geom = if spec.top_prim == PartPrimitive::Cylinder {
                GeometryType::Cylinder { radius_top: w * 0.48, radius_bottom: w * 0.46, height: cap_h, segments: 28 }
            } else {
                GeometryType::Box { width: w * 0.96, depth: w * 0.96, height: cap_h }
            };

            parts.push(Part {
                id: 1, name: "PedestalPlinth".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
                geometry: base_geom, transform: Transform3D::from_pos(0.0, 0.0, ph * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 2, name: "PedestalCollar".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Cylinder { radius_top: w * 0.36, radius_bottom: w * 0.42, height: ch, segments: 24 },
                transform: Transform3D::from_pos(0.0, 0.0, z_c - ph * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 3, name: "PedestalShaft".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: shaft_geom, transform: Transform3D::from_pos(0.0, 0.0, z_s - ph * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv.clone(), modifiers: smooth.clone(),
            });
            parts.push(Part {
                id: 4, name: "PedestalCapital".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: top_geom, transform: Transform3D::from_pos(0.0, 0.0, z_cap - ph * 0.5), pivot: PivotMode::Center,
                material_id: 1, uv_mode: uv, modifiers: smooth,
            });
        }
    }

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Prop,
        style: AssetStyle::CleanModern, materials: mats, parts, constraints,
    }
}