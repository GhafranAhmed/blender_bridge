use crate::schema::*;

pub fn build_wooden_chair_test() -> ScenePlan {
    let materials = vec![
        Material {
            id: 1,
            name: "WarmOakWood".to_string(),
            base_color: [0.34, 0.18, 0.08, 1.0],
            metallic: 0.0,
            roughness: 0.45,
            alpha: 1.0,
        },
        Material {
            id: 2,
            name: "CharcoalLinenFabric".to_string(),
            base_color: [0.14, 0.16, 0.19, 1.0],
            metallic: 0.0,
            roughness: 0.85,
            alpha: 1.0,
        },
    ];

    let uv = UvProjectionMode::SmartProject { angle_deg: 66.0, margin: 0.02 };
    let wood_mods = vec![
        Modifier::Bevel { width: 0.008, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];

    // 1. Seat Frame (Root)
    let seat_frame = Part {
        id: 1,
        name: "SeatFrame".to_string(),
        parent_id: None,
        topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::Box { width: 0.46, depth: 0.44, height: 0.045 },
        transform: Transform3D::from_pos(0.0, 0.0, 0.44),
        pivot: PivotMode::Center,
        material_id: 1,
        uv_mode: uv.clone(),
        modifiers: wood_mods.clone(),
    };

    // 2. Upholstered Fabric Cushion
    let cushion = Part {
        id: 2,
        name: "SeatCushion".to_string(),
        parent_id: Some(1),
        topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::Box { width: 0.42, depth: 0.36, height: 0.035 },
        transform: Transform3D::from_pos(0.0, -0.025, 0.041),
        pivot: PivotMode::BottomCenter,
        material_id: 2,
        uv_mode: uv.clone(),
        modifiers: vec![
            Modifier::Bevel { width: 0.012, segments: 3, angle_limit_deg: 30.0 },
            Modifier::SmoothByAngle { angle_deg: 45.0 },
        ],
    };

    // 3..6. Four Outward-Angled Tapered Legs (corrected +Y sign for true outward splay)
    let leg_specs = [
        (3, "Leg_FrontLeft", [-7.0, 7.0, 0.0]),
        (4, "Leg_FrontRight", [-7.0, -7.0, 0.0]),
        (5, "Leg_RearLeft", [7.0, 7.0, 0.0]),
        (6, "Leg_RearRight", [7.0, -7.0, 0.0]),
    ];

    let mut parts = vec![seat_frame, cushion];
    for (id, name, euler) in leg_specs {
        parts.push(Part {
            id,
            name: name.to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: 0.022,
                radius_bottom: 0.014,
                height: 0.43,
                segments: 16,
            },
            transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], euler),
            pivot: PivotMode::TopCenter,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
        });
    }

    // 7 & 8. Rear Backrest Support Posts
    for (id, name) in [(7, "BackPost_Left"), (8, "BackPost_Right")] {
        parts.push(Part {
            id,
            name: name.to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.032, depth: 0.032, height: 0.40 },
            transform: Transform3D::from_pos_euler_deg([0.0, 0.0, 0.0], [-10.0, 0.0, 0.0]),
            pivot: PivotMode::BottomCenter,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        });
    }

    // 9. Curved Rectangular-Profile Wooden Backrest (flush against tilted rear posts)
    parts.push(Part {
        id: 9,
        name: "CurvedBackrest".to_string(),
        parent_id: Some(1),
        topology_policy: TopologyPolicy::ClosedSolid,
        geometry: GeometryType::CurveSweep {
            control_points: vec![
                [-0.21, -0.028, 0.0],
                [-0.10,  0.015, 0.0],
                [ 0.10,  0.015, 0.0],
                [ 0.21, -0.028, 0.0],
            ],
            interpolation: CurveInterpolation::Bezier,
            profile: SweepProfile::Rectangle { width: 0.024, height: 0.145, corner_radius: 0.004 },
            twist_mode: TwistMode::ZUp,
            cap_ends: true,
            resolution: 12,
        },
        transform: Transform3D::from_pos_euler_deg([0.0, 0.243, 0.335], [-10.0, 0.0, 0.0]),
        pivot: PivotMode::Center,
        material_id: 1,
        uv_mode: uv.clone(),
        modifiers: vec![Modifier::SmoothByAngle { angle_deg: 35.0 }],
    });

    // 10 & 11. Two Lower Side Support Rails (stretcher bars connecting front & rear legs)
    for (id, name, x_pos) in [(10, "SideRail_Left", -0.214), (11, "SideRail_Right", 0.214)] {
        parts.push(Part {
            id,
            name: name.to_string(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.022, depth: 0.39, height: 0.026 },
            transform: Transform3D::from_pos(x_pos, 0.0, -0.24),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: wood_mods.clone(),
        });
    }

    let constraints = vec![
        Constraint::AttachAnchor {
            child_part_id: 3,
            parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner { x_sign: -1.0, y_sign: -1.0, inset_x: 0.045, inset_y: 0.045 },
            penetration_allowance_m: 0.008,
        },
        Constraint::AttachAnchor {
            child_part_id: 4,
            parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner { x_sign: 1.0, y_sign: -1.0, inset_x: 0.045, inset_y: 0.045 },
            penetration_allowance_m: 0.008,
        },
        Constraint::AttachAnchor {
            child_part_id: 5,
            parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner { x_sign: -1.0, y_sign: 1.0, inset_x: 0.045, inset_y: 0.045 },
            penetration_allowance_m: 0.008,
        },
        Constraint::AttachAnchor {
            child_part_id: 6,
            parent_part_id: 1,
            child_anchor: AnchorPoint::TopCenter,
            parent_anchor: AnchorPoint::BottomCorner { x_sign: 1.0, y_sign: 1.0, inset_x: 0.045, inset_y: 0.045 },
            penetration_allowance_m: 0.008,
        },
        Constraint::AttachAnchor {
            child_part_id: 7,
            parent_part_id: 1,
            child_anchor: AnchorPoint::BottomCenter,
            parent_anchor: AnchorPoint::TopCorner { x_sign: -1.0, y_sign: 1.0, inset_x: 0.045, inset_y: 0.025 },
            penetration_allowance_m: 0.006,
        },
        Constraint::AttachAnchor {
            child_part_id: 8,
            parent_part_id: 1,
            child_anchor: AnchorPoint::BottomCenter,
            parent_anchor: AnchorPoint::TopCorner { x_sign: 1.0, y_sign: 1.0, inset_x: 0.045, inset_y: 0.025 },
            penetration_allowance_m: 0.006,
        },
        // Structural mortise joints
        Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 7 },
        Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 8 },
        Constraint::SupportRequired { supported_part_id: 10, supporter_part_id: 3 },
        Constraint::SupportRequired { supported_part_id: 10, supporter_part_id: 5 },
        Constraint::SupportRequired { supported_part_id: 11, supporter_part_id: 4 },
        Constraint::SupportRequired { supported_part_id: 11, supporter_part_id: 6 },
    ];

    ScenePlan {
        plan_version: 1,
        asset_name: "lowpoly_wooden_chair_v1".to_string(),
        category: ObjectCategory::Chair,
        style: AssetStyle::LowPoly,
        materials,
        parts,
        constraints,
    }
}