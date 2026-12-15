use crate::schema::*;

pub fn build_wooden_cabinet_test() -> ScenePlan {
    let materials = vec![
        Material {
            id: 1,
            name: "NaturalAshWood".to_string(),
            base_color: [0.46, 0.30, 0.16, 1.0],
            metallic: 0.0,
            roughness: 0.50,
            alpha: 1.0,
        },
        Material {
            id: 2,
            name: "BrushedSteel".to_string(),
            base_color: [0.65, 0.67, 0.70, 1.0],
            metallic: 0.90,
            roughness: 0.25,
            alpha: 1.0,
        },
    ];

    let uv = UvProjectionMode::SmartProject { angle_deg: 66.0, margin: 0.02 };
    let wood_mods = vec![
        Modifier::Bevel { width: 0.004, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];

    let mut parts = vec![
        // 1. Bottom Base Panel (Root)
        Part {
            id: 1,
            name: "BottomPanel".to_string(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.80, depth: 0.40, height: 0.02 },
            transform: Transform3D::from_pos(0.0, 0.0, 0.01),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        },
        // 2. Top Panel
        Part {
            id: 2,
            name: "TopPanel".to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.80, depth: 0.40, height: 0.02 },
            transform: Transform3D::from_pos(0.0, 0.0, 0.88),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        },
        // 3 & 4. Left & Right Carcass Side Walls
        Part {
            id: 3,
            name: "LeftPanel".to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.02, depth: 0.40, height: 0.86 },
            transform: Transform3D::from_pos(-0.39, 0.0, 0.44),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        },
        Part {
            id: 4,
            name: "RightPanel".to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.02, depth: 0.40, height: 0.86 },
            transform: Transform3D::from_pos(0.39, 0.0, 0.44),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        },
        // 5. Rear Backboard
        Part {
            id: 5,
            name: "BackPanel".to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.76, depth: 0.012, height: 0.86 },
            transform: Transform3D::from_pos(0.0, 0.194, 0.44),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
        },
    ];

    // 6 & 7. Two Interior Shelves
    for (id, name, z_pos) in [(6, "Shelf_Lower", 0.29), (7, "Shelf_Upper", 0.58)] {
        parts.push(Part {
            id,
            name: name.to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.758, depth: 0.35, height: 0.018 },
            transform: Transform3D::from_pos(0.0, 0.01, z_pos),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        });
    }

    // 8 & 9. Two Front Cabinet Doors
    for (id, name, x_pos) in [(8, "Door_Left", -0.199), (9, "Door_Right", 0.199)] {
        parts.push(Part {
            id,
            name: name.to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.394, depth: 0.018, height: 0.892 },
            transform: Transform3D::from_pos(x_pos, -0.210, 0.44),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        });
    }

    // 10 & 11. Two Metallic Door Handles
    for (id, name, x_pos) in [(10, "Handle_Left", -0.035), (11, "Handle_Right", 0.035)] {
        parts.push(Part {
            id,
            name: name.to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: 0.007,
                radius_bottom: 0.007,
                height: 0.14,
                segments: 12,
            },
            transform: Transform3D::from_pos(x_pos, -0.227, 0.48),
            pivot: PivotMode::Center,
            material_id: 2,
            uv_mode: uv.clone(),
            modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
        });
    }

    ScenePlan {
        plan_version: 1,
        asset_name: "wooden_storage_cabinet_v1".to_string(),
        category: ObjectCategory::Cabinet,
        style: AssetStyle::CleanModern,
        materials,
        parts,
        constraints: vec![Constraint::GroundContact { part_id: 1 }],
    }
}