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
    #[serde(default)]
    pub variant_idx: usize, // 0, 1, 2 structural sub-type per category
    #[serde(default = "default_shelves")]
    pub shelf_count: usize, // 2, 3, or 4 shelves for bookshelves
    pub wood_idx: usize,
    pub accent_idx: usize,
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    pub splay_deg: f32,
    pub has_cushion: bool,
}

fn default_shelves() -> usize {
    2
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
    let variant_idx = rng.range_usize(3);
    let wood_idx = rng.range_usize(WOODS.len());

    match cat_idx {
        0 => {
            let (w_min, w_max) = if variant_idx == 1 { (0.50, 0.60) } else { (0.42, 0.52) };
            AssetSpec {
                category: ObjectCategory::Chair,
                variant_idx,
                shelf_count: 2,
                wood_idx,
                accent_idx: rng.range_usize(FABRICS.len()),
                width: rng.range_f32(w_min, w_max),
                depth: rng.range_f32(0.42, 0.50),
                height: rng.range_f32(0.42, 0.48),
                splay_deg: rng.range_f32(4.0, 8.5),
                has_cushion: variant_idx == 1 || rng.range_usize(4) != 0,
            }
        }
        1 => {
            let (w_min, w_max, h_min, h_max, splay) = match variant_idx {
                1 => (0.90, 1.35, 0.42, 0.50, 0.0), // Coffee table with lower shelf
                2 => (1.20, 1.80, 0.72, 0.80, 4.5), // Trestle dining table
                _ => (0.95, 1.75, 0.70, 0.80, rng.range_f32(3.5, 7.5)),
            };
            AssetSpec {
                category: ObjectCategory::Table,
                variant_idx,
                shelf_count: 2,
                wood_idx,
                accent_idx: 0,
                width: rng.range_f32(w_min, w_max),
                depth: rng.range_f32(0.60, 0.98),
                height: rng.range_f32(h_min, h_max),
                splay_deg: splay,
                has_cushion: false,
            }
        }
        _ => {
            let (h_min, h_max, shelves) = match variant_idx {
                1 => (1.05, 1.55, 2 + rng.range_usize(3)), // Open bookshelf (2..=4 shelves)
                2 => (0.75, 1.15, 3),                      // 3-drawer chest
                _ => (0.75, 1.25, 2),                      // Double-door cabinet
            };
            AssetSpec {
                category: ObjectCategory::Cabinet,
                variant_idx,
                shelf_count: shelves,
                wood_idx,
                accent_idx: rng.range_usize(METALS.len()),
                width: rng.range_f32(0.65, 1.10),
                depth: rng.range_f32(0.34, 0.48),
                height: rng.range_f32(h_min, h_max),
                splay_deg: 0.0,
                has_cushion: false,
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

    // Variant 1: Armchair (front arm posts + horizontal armrests)
    if spec.variant_idx == 1 {
        let arm_x = spec.width * 0.5 - 0.035;
        let front_y = -(spec.depth * 0.5 - 0.045);
        let back_post_front_y = (spec.depth * 0.5 - 0.025) + 0.0375 - 0.016;
        let arm_start_y = front_y - 0.013;
        let arm_end_y = back_post_front_y - 0.002;
        let arm_len = arm_end_y - arm_start_y;
        let arm_mid_y = (arm_start_y + arm_end_y) * 0.5;

        for (idx, sx) in [(-1.0f32), (1.0f32)].into_iter().enumerate() {
            parts.push(Part {
                id: 10 + idx as u32 * 2,
                name: if sx < 0.0 { "ArmPost_Left".into() } else { "ArmPost_Right".into() },
                parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.026, depth: 0.026, height: 0.185 },
                transform: Transform3D::from_pos(sx * arm_x, front_y, 0.1135),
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

    // Variant 2: StretcherChair (side & rear support stretchers)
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
        let geom = if is_coffee {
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

    // Variant 1: CoffeeTable lower shelf tucked 1.5mm into the 4 vertical legs
    if is_coffee {
        parts.push(Part {
            id: 6, name: "LowerShelf".into(), parent_id: Some(1), topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box {
                width: spec.width - 0.161,
                depth: spec.depth - 0.161,
                height: 0.022,
            },
            transform: Transform3D::from_pos(0.0, 0.0, -(spec.height * 0.62)),
            pivot: PivotMode::Center, material_id: 1, uv_mode: uv.clone(), modifiers: wood_mods,
        });
    }

    // Variant 2: TrestleTable longitudinal beam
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
    let inner_w = w - 0.0364; // 1.8mm mortise tuck into Left/Right walls
    let inner_d = d - 0.0204; // 1.8mm mortise tuck into BackPanel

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
        // Variant 1: Open Bookshelf (2..=4 evenly spaced shelves, no doors)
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
        // Variant 2: 3-Drawer Chest (3 stacked front drawers + metallic horizontal pulls)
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
        // Variant 0: Double-Door Storage Cabinet (2 internal shelves + 2 doors + 2 vertical handles)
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