use crate::schema::*;

pub fn build_dining_table_test() -> ScenePlan {
    let materials = vec![Material {
        id: 1,
        name: "WalnutWood".to_string(),
        base_color: [0.24, 0.12, 0.06, 1.0],
        metallic: 0.0,
        roughness: 0.42,
        alpha: 1.0,
    }];

    let uv = UvProjectionMode::SmartProject { angle_deg: 66.0, margin: 0.02 };

    // 1. Thick Beveled Rectangular Tabletop (Root)
    let tabletop = Part {
        id: 1,
        name: "TableTop".to_string(),
        parent_id: None,
        topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::Box { width: 1.20, depth: 0.75, height: 0.045 },
        transform: Transform3D::from_pos(0.0, 0.0, 0.74),
        pivot: PivotMode::Center,
        material_id: 1,
        uv_mode: uv.clone(),
        modifiers: vec![
            Modifier::Bevel { width: 0.010, segments: 2, angle_limit_deg: 30.0 },
            Modifier::SmoothByAngle { angle_deg: 35.0 },
        ],
    };

    let mut parts = vec![tabletop];
    let mut constraints = Vec::new();

    // 2..5. Four Tapered Angled Legs
    let leg_specs = [
        (2, "Leg_FrontLeft",  [-6.0,  6.0, 0.0], -1.0, -1.0),
        (3, "Leg_FrontRight", [-6.0, -6.0, 0.0],  1.0, -1.0),
        (4, "Leg_RearLeft",   [ 6.0,  6.0, 0.0], -1.0,  1.0),
        (5, "Leg_RearRight",  [ 6.0, -6.0, 0.0],  1.0,  1.0),
    ];

    for (id, name, euler, sx, sy) in leg_specs {
        parts.push(Part {
            id,
            name: name.to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: 0.028,
                radius_bottom: 0.018,
                height: 0.72,
                segments: 16,
            },
            transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], euler),
            pivot: PivotMode::TopCenter,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
        });

        constraints.push(Constraint::AttachAnchor {
            child_part_id: id,
            parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner {
                x_sign: sx,
                y_sign: sy,
                inset_x: 0.08,
                inset_y: 0.08,
            },
            penetration_allowance_m: 0.008,
        });
    }

    ScenePlan {
        plan_version: 1,
        asset_name: "wooden_dining_table_v1".to_string(),
        category: ObjectCategory::Table,
        style: AssetStyle::CleanModern,
        materials,
        parts,
        constraints,
    }
}