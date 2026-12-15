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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetSpec {
    pub category: ObjectCategory,
    pub wood_idx: usize,
    pub accent_idx: usize,
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    pub splay_deg: f32,
    pub has_cushion: bool,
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
    let cat_idx = rng.range_usize(3);
    let wood_idx = rng.range_usize(WOODS.len());
    match cat_idx {
        0 => AssetSpec {
            category: ObjectCategory::Chair,
            wood_idx,
            accent_idx: rng.range_usize(FABRICS.len()),
            width: rng.range_f32(0.42, 0.54),
            depth: rng.range_f32(0.40, 0.50),
            height: rng.range_f32(0.41, 0.48), // Seat height
            splay_deg: rng.range_f32(4.0, 9.0),
            has_cushion: rng.range_usize(5) != 0,
        },
        1 => AssetSpec {
            category: ObjectCategory::Table,
            wood_idx,
            accent_idx: 0,
            width: rng.range_f32(0.95, 1.80),
            depth: rng.range_f32(0.65, 1.00),
            height: rng.range_f32(0.70, 0.80),
            splay_deg: rng.range_f32(3.0, 8.0),
            has_cushion: false,
        },
        _ => AssetSpec {
            category: ObjectCategory::Cabinet,
            wood_idx,
            accent_idx: rng.range_usize(METALS.len()),
            width: rng.range_f32(0.65, 1.10),
            depth: rng.range_f32(0.35, 0.50),
            height: rng.range_f32(0.75, 1.25),
            splay_deg: 0.0,
            has_cushion: false,
        },
    }
}

pub fn spec_to_scene_plan(spec: &AssetSpec, name: &str) -> ScenePlan {
    let (w_name, w_col, w_rough) = WOODS[spec.wood_idx];
    let wood_mat = Material {
        id: 1,
        name: format!("{}Wood", w_name),
        base_color: w_col,
        metallic: 0.0,
        roughness: w_rough,
        alpha: 1.0,
    };
    let uv = UvProjectionMode::SmartProject { angle_deg: 66.0, margin: 0.02 };

    match spec.category {
        ObjectCategory::Chair => build_chair(spec, name, wood_mat, uv),
        ObjectCategory::Table => build_table(spec, name, wood_mat, uv),
        _ => build_cabinet(spec, name, wood_mat, uv),
    }
}

fn build_chair(spec: &AssetSpec, name: &str, wood_mat: Material, uv: UvProjectionMode) -> ScenePlan {
    let (f_name, f_col) = FABRICS[spec.accent_idx % FABRICS.len()];
    let fabric_mat = Material {
        id: 2, name: f_name.into(), base_color: f_col, metallic: 0.0, roughness: 0.85, alpha: 1.0,
    };
    let wood_mods = vec![
        Modifier::Bevel { width: 0.007, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let mut parts = vec![Part {
        id: 1, name: "SeatFrame".into(), parent_id: None,
        topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::Box { width: spec.width, depth: spec.depth, height: 0.045 },
        transform: Transform3D::from_pos(0.0, 0.0, spec.height),
        pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
    }];

    if spec.has_cushion {
        parts.push(Part {
            id: 2, name: "SeatCushion".into(), parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: spec.width - 0.04, depth: spec.depth - 0.08, height: 0.035 },
            transform: Transform3D::from_pos(0.0, -0.025, 0.041),
            pivot: PivotMode::BottomCenter, material_id: 2, uv_mode: uv.clone(),
            modifiers: vec![Modifier::Bevel { width: 0.010, segments: 2, angle_limit_deg: 30.0 }],
        });
    }

    let s = spec.splay_deg;
    let legs = [
        (3, "Leg_FrontLeft", [-s, s, 0.0], -1.0, -1.0),
        (4, "Leg_FrontRight", [-s, -s, 0.0], 1.0, -1.0),
        (5, "Leg_RearLeft", [s, s, 0.0], -1.0, 1.0),
        (6, "Leg_RearRight", [s, -s, 0.0], 1.0, 1.0),
    ];
    let mut constraints = Vec::new();
    for (id, lname, euler, sx, sy) in legs {
        parts.push(Part {
            id, name: lname.into(), parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: 0.022, radius_bottom: 0.014, height: spec.height - 0.015, segments: 16,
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
            id, name: pname.into(), parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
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
        id: 9, name: "CurvedBackrest".into(), parent_id: Some(1),
        topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::CurveSweep {
            control_points: vec![[-hw, -0.028, 0.0], [-hw * 0.48, 0.015, 0.0], [hw * 0.48, 0.015, 0.0], [hw, -0.028, 0.0]],
            interpolation: CurveInterpolation::Bezier,
            profile: SweepProfile::Rectangle { width: 0.024, height: 0.145, corner_radius: 0.004 },
            twist_mode: TwistMode::ZUp, cap_ends: true, resolution: 12,
        },
        transform: Transform3D::from_pos_euler_deg([0.0, back_y, 0.335], [-10.0, 0.0, 0.0]),
        pivot: PivotMode::Center, material_id: 1, uv_mode: uv,
        modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
    });
    constraints.push(Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 7 });
    constraints.push(Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 8 });

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Chair,
        style: AssetStyle::LowPoly, materials: vec![wood_mat, fabric_mat], parts, constraints,
    }
}

fn build_table(spec: &AssetSpec, name: &str, wood_mat: Material, uv: UvProjectionMode) -> ScenePlan {
    let mut parts = vec![Part {
        id: 1, name: "TableTop".into(), parent_id: None,
        topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::Box { width: spec.width, depth: spec.depth, height: 0.045 },
        transform: Transform3D::from_pos(0.0, 0.0, spec.height),
        pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(),
        modifiers: vec![
            Modifier::Bevel { width: 0.010, segments: 2, angle_limit_deg: 30.0 },
            Modifier::SmoothByAngle { angle_deg: 35.0 },
        ],
    }];
    let s = spec.splay_deg;
    let legs = [
        (2, "Leg_FrontLeft", [-s, s, 0.0], -1.0, -1.0),
        (3, "Leg_FrontRight", [-s, -s, 0.0], 1.0, -1.0),
        (4, "Leg_RearLeft", [s, s, 0.0], -1.0, 1.0),
        (5, "Leg_RearRight", [s, -s, 0.0], 1.0, 1.0),
    ];
    let mut constraints = Vec::new();
    for (id, lname, euler, sx, sy) in legs {
        parts.push(Part {
            id, name: lname.into(), parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: 0.028, radius_bottom: 0.018, height: spec.height - 0.022, segments: 16,
            },
            transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], euler),
            pivot: PivotMode::TopCenter, material_id: 1, uv_mode: uv.clone(),
            modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
        });
        constraints.push(Constraint::AttachAnchor {
            child_part_id: id, parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner { x_sign: sx, y_sign: sy, inset_x: 0.08, inset_y: 0.08 },
            penetration_allowance_m: 0.008,
        });
    }
    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Table,
        style: AssetStyle::CleanModern, materials: vec![wood_mat], parts, constraints,
    }
}

fn build_cabinet(spec: &AssetSpec, name: &str, wood_mat: Material, uv: UvProjectionMode) -> ScenePlan {
    let (m_name, m_col) = METALS[spec.accent_idx % METALS.len()];
    let metal_mat = Material {
        id: 2, name: m_name.into(), base_color: m_col, metallic: 0.90, roughness: 0.25, alpha: 1.0,
    };
    let wood_mods = vec![
        Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let (w, d, h) = (spec.width, spec.depth, spec.height);
    let inner_w = w - 0.0364; // 1.8mm mortise tuck into Left/Right walls (< 2.0mm limit)
    let inner_d = d - 0.0204; // 1.8mm mortise tuck into BackPanel (< 2.0mm limit)

    let parts = vec![
        // 1. Bottom Base Panel (Root at [0, 0, 0.01])
        Part {
            id: 1, name: "BottomPanel".into(), parent_id: None, topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: inner_d, height: 0.020 },
            transform: Transform3D::from_pos(0.0, 0.0, 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        // 2. Top Panel (world z = h - 0.010 => local z = h - 0.020)
        Part {
            id: 2, name: "TopPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: inner_d, height: 0.020 },
            transform: Transform3D::from_pos(0.0, 0.0, h - 0.020), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        // 3 & 4. Full-Height Side Walls (world z = h/2 => local z = h/2 - 0.010)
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
        // 5. Full-Height Rear BackPanel (seals bottom-rear edge flush at y = +d/2, z = 0..h)
        Part {
            id: 5, name: "BackPanel".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: 0.012, height: h },
            transform: Transform3D::from_pos(0.0, d * 0.5 - 0.006, h * 0.5 - 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: vec![],
        },
        // 6 & 7. Interior Shelves
        Part {
            id: 6, name: "Shelf_Lower".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: d - 0.040, height: 0.018 },
            transform: Transform3D::from_pos(0.0, 0.0, h * 0.33 - 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        Part {
            id: 7, name: "Shelf_Upper".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: inner_w, depth: d - 0.040, height: 0.018 },
            transform: Transform3D::from_pos(0.0, 0.0, h * 0.66 - 0.010), pivot: PivotMode::Center,
            material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        // 8 & 9. Front Doors (1.8mm contact tuck against front carcass)
        Part {
            id: 8, name: "Door_Left".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: w * 0.5 - 0.003, depth: 0.018, height: h - 0.004 },
            transform: Transform3D::from_pos(-(w * 0.25), -(d * 0.5 + 0.0072), h * 0.5 - 0.010),
            pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods.clone(),
        },
        Part {
            id: 9, name: "Door_Right".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: w * 0.5 - 0.003, depth: 0.018, height: h - 0.004 },
            transform: Transform3D::from_pos(w * 0.25, -(d * 0.5 + 0.0072), h * 0.5 - 0.010),
            pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods,
        },
        // 10 & 11. Metallic Handles (1.5mm embedded into door front face)
        Part {
            id: 10, name: "Handle_Left".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: 0.007, radius_bottom: 0.007, height: 0.14, segments: 12 },
            transform: Transform3D::from_pos(-0.035, -(d * 0.5 + 0.0217), h * 0.53 - 0.010),
            pivot: PivotMode::Center, material_id: 2, uv_mode: uv.clone(), modifiers: vec![],
        },
        Part {
            id: 11, name: "Handle_Right".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder { radius_top: 0.007, radius_bottom: 0.007, height: 0.14, segments: 12 },
            transform: Transform3D::from_pos(0.035, -(d * 0.5 + 0.0217), h * 0.53 - 0.010),
            pivot: PivotMode::Center, material_id: 2, uv_mode: uv, modifiers: vec![],
        },
    ];

    ScenePlan {
        plan_version: 1, asset_name: name.into(), category: ObjectCategory::Cabinet,
        style: AssetStyle::CleanModern, materials: vec![wood_mat, metal_mat],
        parts, constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}