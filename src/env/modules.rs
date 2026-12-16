use crate::schema::{
    AssetStyle, Constraint, GeometryType, Material, Modifier, ObjectCategory, Part, PivotMode,
    ScenePlan, TopologyPolicy, Transform3D, UvProjectionMode,
};

fn arch_materials() -> Vec<Material> {
    vec![
        Material {
            id: 1,
            name: "AshlarStone".into(),
            base_color: [0.36, 0.37, 0.39, 1.0],
            metallic: 0.0,
            roughness: 0.86,
            alpha: 1.0,
        },
        Material {
            id: 2,
            name: "DarkSlateRoof".into(),
            base_color: [0.14, 0.16, 0.21, 1.0],
            metallic: 0.05,
            roughness: 0.62,
            alpha: 1.0,
        },
        Material {
            id: 3,
            name: "TimberBeamWood".into(),
            base_color: [0.24, 0.14, 0.07, 1.0],
            metallic: 0.0,
            roughness: 0.68,
            alpha: 1.0,
        },
        Material {
            id: 4,
            name: "MedievalPlaster".into(),
            base_color: [0.76, 0.71, 0.61, 1.0],
            metallic: 0.0,
            roughness: 0.84,
            alpha: 1.0,
        },
        Material {
            id: 5,
            name: "CastleIron".into(),
            base_color: [0.12, 0.13, 0.15, 1.0],
            metallic: 0.88,
            roughness: 0.38,
            alpha: 1.0,
        },
        Material {
            id: 6,
            name: "WarmWindowGlass".into(),
            base_color: [0.96, 0.76, 0.34, 1.0],
            metallic: 0.0,
            roughness: 0.18,
            alpha: 0.90,
        },
    ]
}

pub fn build_curtain_wall(name: &str, length: f32, height: f32, thickness: f32) -> ScenePlan {
    let uv = UvProjectionMode::BoxProject;
    let stone_mods = vec![
        Modifier::Bevel { width: 0.015, segments: 1, angle_limit_deg: 30.0 },
    ];
    let mut parts = vec![
        Part {
            id: 1,
            name: "WallCore".into(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: length, depth: thickness, height },
            transform: Transform3D::from_pos(0.0, 0.0, height * 0.5),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: stone_mods.clone(),
        },
        Part {
            id: 2,
            name: "WalkwayLedge".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: length, depth: thickness + 0.24, height: 0.16 },
            transform: Transform3D::from_pos(0.0, 0.0, height * 0.5 + 0.079),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: stone_mods.clone(),
        },
    ];

    let merlon_count = ((length - 0.5) / 1.15).floor().clamp(2.0, 8.0) as usize;
    let span = length - 0.90;
    let merlon_h = 0.48;
    let merlon_z = height * 0.5 + 0.159 + merlon_h * 0.5 - 0.001;
    let merlon_y = -(thickness * 0.5 + 0.01);

    for i in 0..merlon_count {
        let t = if merlon_count == 1 { 0.5 } else { i as f32 / (merlon_count - 1) as f32 };
        let mx = -span * 0.5 + t * span;
        parts.push(Part {
            id: (3 + i) as u32,
            name: format!("Merlon_{}", i + 1),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.52, depth: 0.22, height: merlon_h },
            transform: Transform3D::from_pos(mx, merlon_y, merlon_z),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: stone_mods.clone(),
        });
    }

    ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Rustic,
        materials: arch_materials(),
        parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

pub fn build_corner_tower(name: &str, radius: f32, height: f32, conical_roof: bool) -> ScenePlan {
    let uv = UvProjectionMode::SmartProject { angle_deg: 66.0, margin: 0.01 };
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];
    let plinth_h = 0.65;
    let shaft_h = (height - plinth_h).max(2.0);
    let gallery_h = 0.38;

    let mut parts = vec![
        Part {
            id: 1,
            name: "TowerPlinth".into(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: radius + 0.14,
                radius_bottom: radius + 0.24,
                height: plinth_h,
                segments: 20,
            },
            transform: Transform3D::from_pos(0.0, 0.0, plinth_h * 0.5),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: smooth.clone(),
        },
        Part {
            id: 2,
            name: "TowerShaft".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: radius,
                radius_bottom: radius + 0.06,
                height: shaft_h,
                segments: 20,
            },
            transform: Transform3D::from_pos(0.0, 0.0, plinth_h * 0.5 + shaft_h * 0.5 - 0.001),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: smooth.clone(),
        },
        Part {
            id: 3,
            name: "TowerGallery".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: radius + 0.24,
                radius_bottom: radius + 0.12,
                height: gallery_h,
                segments: 20,
            },
            transform: Transform3D::from_pos(
                0.0,
                0.0,
                plinth_h * 0.5 + shaft_h + gallery_h * 0.5 - 0.002,
            ),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: smooth.clone(),
        },
    ];

    let top_local_z = plinth_h * 0.5 + shaft_h + gallery_h - 0.002;
    if conical_roof {
        let roof_h = radius * 1.48;
        parts.push(Part {
            id: 4,
            name: "TowerSpireRoof".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cone {
                radius_bottom: radius + 0.36,
                height: roof_h,
                segments: 20,
            },
            transform: Transform3D::from_pos(0.0, 0.0, top_local_z + roof_h * 0.5 - 0.001),
            pivot: PivotMode::Center,
            material_id: 2,
            uv_mode: uv.clone(),
            modifiers: smooth,
        });
        parts.push(Part {
            id: 5,
            name: "SpireFinial".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Sphere { radius: 0.12, rings: 10, segments: 12 },
            transform: Transform3D::from_pos(0.0, 0.0, top_local_z + roof_h + 0.118),
            pivot: PivotMode::Center,
            material_id: 5,
            uv_mode: uv,
            modifiers: vec![],
        });
    } else {
        let ring_r = radius + 0.11;
        let merlon_h = 0.50;
        for i in 0..8 {
            let ang = (i as f32) * 45.0;
            let rad = ang.to_radians();
            parts.push(Part {
                id: (4 + i) as u32,
                name: format!("TurretMerlon_{}", i + 1),
                parent_id: Some(1),
                topology_policy: TopologyPolicy::ClosedSolid,
                geometry: GeometryType::Box { width: 0.38, depth: 0.20, height: merlon_h },
                transform: Transform3D::from_pos_euler_deg(
                    [ring_r * rad.cos(), ring_r * rad.sin(), top_local_z + merlon_h * 0.5 - 0.001],
                    [0.0, 0.0, ang + 90.0],
                ),
                pivot: PivotMode::Center,
                material_id: 1,
                uv_mode: uv.clone(),
                modifiers: vec![],
            });
        }
    }

    ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Rustic,
        materials: arch_materials(),
        parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

pub fn build_gatehouse(name: &str, width: f32, depth: f32, height: f32) -> ScenePlan {
    let uv = UvProjectionMode::BoxProject;
    let stone_mods = vec![Modifier::Bevel { width: 0.015, segments: 1, angle_limit_deg: 30.0 }];
    let passage_w = (width * 0.42).clamp(2.2, 3.4);
    let pier_w = (width - passage_w) * 0.5;
    let passage_h = (height * 0.56).clamp(2.6, 3.8);
    let upper_h = (height - passage_h).max(1.4);

    let mut parts = vec![
        Part {
            id: 1,
            name: "GatePier_Left".into(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: pier_w, depth, height: passage_h },
            transform: Transform3D::from_pos(-(passage_w * 0.5 + pier_w * 0.5), 0.0, passage_h * 0.5),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: stone_mods.clone(),
        },
        Part {
            id: 2,
            name: "GatePier_Right".into(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: pier_w, depth, height: passage_h },
            transform: Transform3D::from_pos(passage_w * 0.5 + pier_w * 0.5, 0.0, passage_h * 0.5),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: stone_mods.clone(),
        },
        Part {
            id: 3,
            name: "GateUpperBridge".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width, depth, height: upper_h },
            transform: Transform3D::from_pos(
                passage_w * 0.5 + pier_w * 0.5,
                0.0,
                passage_h * 0.5 + upper_h * 0.5 - 0.001,
            ),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: stone_mods.clone(),
        },
        Part {
            id: 4,
            name: "GateTimberLintel".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: passage_w + 0.002, depth: depth + 0.14, height: 0.24 },
            transform: Transform3D::from_pos(
                passage_w * 0.5 + pier_w * 0.5,
                0.0,
                passage_h * 0.5 - 0.121,
            ),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
    ];

    let top_z = passage_h * 0.5 + upper_h - 0.001;
    let merlon_h = 0.52;
    for i in 0..5 {
        let t = i as f32 / 4.0;
        let mx = -width * 0.42 + t * (width * 0.84);
        parts.push(Part {
            id: (5 + i) as u32,
            name: format!("GateMerlon_{}", i + 1),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.54, depth: 0.24, height: merlon_h },
            transform: Transform3D::from_pos(
                passage_w * 0.5 + pier_w * 0.5 + mx,
                -(depth * 0.5 - 0.12),
                top_z + merlon_h * 0.5 - 0.001,
            ),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: stone_mods.clone(),
        });
    }

    ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Rustic,
        materials: arch_materials(),
        parts,
        constraints: vec![
            Constraint::GroundContact { part_id: 1 },
            Constraint::GroundContact { part_id: 2 },
        ],
    }
}

pub fn build_cottage_house(name: &str, width: f32, depth: f32, wall_h: f32) -> ScenePlan {
    let uv = UvProjectionMode::BoxProject;
    let plinth_h = 0.42;
    let roof_r = width.max(depth) * 0.76;
    let roof_h = wall_h * 0.68;

    let mut parts = vec![
        Part {
            id: 1,
            name: "StonePlinth".into(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: width + 0.18, depth: depth + 0.18, height: plinth_h },
            transform: Transform3D::from_pos(0.0, 0.0, plinth_h * 0.5),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: vec![Modifier::Bevel { width: 0.012, segments: 1, angle_limit_deg: 30.0 }],
        },
        Part {
            id: 2,
            name: "PlasterWalls".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width, depth, height: wall_h },
            transform: Transform3D::from_pos(0.0, 0.0, plinth_h * 0.5 + wall_h * 0.5 - 0.001),
            pivot: PivotMode::Center,
            material_id: 4,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 3,
            name: "PitchedHipRoof".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: 0.42,
                radius_bottom: roof_r,
                height: roof_h,
                segments: 4,
            },
            transform: Transform3D::from_pos_euler_deg(
                [0.0, 0.0, plinth_h * 0.5 + wall_h + roof_h * 0.5 - 0.002],
                [0.0, 0.0, 45.0],
            ),
            pivot: PivotMode::Center,
            material_id: 2,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 4,
            name: "FrontOakDoor".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 1.05, depth: 0.08, height: 2.05 },
            transform: Transform3D::from_pos(0.0, -(depth * 0.5 + 0.039), plinth_h * 0.5 + 1.024),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 5,
            name: "DoorTimberLintel".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 1.26, depth: 0.12, height: 0.16 },
            transform: Transform3D::from_pos(0.0, -(depth * 0.5 + 0.059), plinth_h * 0.5 + 2.128),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 6,
            name: "StoneHearthWall".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.68, depth: 0.85, height: wall_h },
            transform: Transform3D::from_pos(
                width * 0.5 + 0.339,
                0.0,
                plinth_h * 0.5 + wall_h * 0.5 - 0.002,
            ),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 7,
            name: "RoofChimneyCrown".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.54, depth: 0.54, height: 0.62 },
            transform: Transform3D::from_pos(
                0.0,
                0.0,
                plinth_h * 0.5 + wall_h + roof_h + 0.31 - 0.003,
            ),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
    ];

    let mut next_id = 8u32;
    for (pname, sx, sy) in [
        ("CornerBeam_FL", -1.0, -1.0),
        ("CornerBeam_FR", 1.0, -1.0),
        ("CornerBeam_RL", -1.0, 1.0),
        ("CornerBeam_RR", 1.0, 1.0),
    ] {
        parts.push(Part {
            id: next_id,
            name: pname.into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.14, depth: 0.14, height: wall_h },
            transform: Transform3D::from_pos(
                sx * (width * 0.5 + 0.069),
                sy * (depth * 0.5 + 0.069),
                plinth_h * 0.5 + wall_h * 0.5 - 0.001,
            ),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
        });
        next_id += 1;
    }

    for (pname, sx) in [("Window_Left", -1.0), ("Window_Right", 1.0)] {
        parts.push(Part {
            id: next_id,
            name: pname.into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.78, depth: 0.08, height: 0.92 },
            transform: Transform3D::from_pos(
                sx * (width * 0.30),
                -(depth * 0.5 + 0.039),
                plinth_h * 0.5 + wall_h * 0.56,
            ),
            pivot: PivotMode::Center,
            material_id: 6,
            uv_mode: uv.clone(),
            modifiers: vec![],
        });
        next_id += 1;
    }

    ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Rustic,
        materials: arch_materials(),
        parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}

pub fn build_stone_staircase(name: &str, width: f32, run_depth: f32, total_height: f32, steps: usize) -> ScenePlan {
    let uv = UvProjectionMode::BoxProject;
    let n = steps.clamp(3, 14);
    let step_h = total_height / (n as f32);
    let step_d = run_depth / (n as f32);
    let base_y = -run_depth * 0.5 + step_d * 0.5;
    let base_z = step_h * 0.5;
    let mut parts = Vec::new();

    for i in 0..n {
        let cur_h = step_h * ((i + 1) as f32);
        let pos = if i == 0 {
            [0.0, base_y, base_z]
        } else {
            [0.0, step_d * (i as f32), (cur_h - step_h) * 0.5]
        };
        parts.push(Part {
            id: (i + 1) as u32,
            name: format!("StoneStep_{}", i + 1),
            parent_id: if i == 0 { None } else { Some(1) },
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box {
                width,
                depth: step_d - 0.001,
                height: cur_h,
            },
            transform: Transform3D::from_pos(pos[0], pos[1], pos[2]),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: vec![],
        });
    }

    ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Rustic,
        materials: arch_materials(),
        parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}