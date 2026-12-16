use crate::schema::{
    AssetStyle, Constraint, GeometryType, Material, Modifier, ObjectCategory, Part, PivotMode,
    ScenePlan, TopologyPolicy, Transform3D, UvProjectionMode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoneSpec {
    pub name: String,
    pub parent: Option<String>,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll_deg: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartBoneBinding {
    pub part_id: u32,
    pub bone_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RigSpec {
    pub rig_name: String,
    pub bones: Vec<BoneSpec>,
    pub bindings: Vec<PartBoneBinding>,
}

pub fn build_armored_knight(name: &str) -> (ScenePlan, RigSpec) {
    let uv = UvProjectionMode::BoxProject;
    let bevel = vec![
        Modifier::Bevel { width: 0.008, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];

    let materials = vec![
        Material {
            id: 1,
            name: "PlateSteel".into(),
            base_color: [0.58, 0.62, 0.68, 1.0],
            metallic: 0.88,
            roughness: 0.30,
            alpha: 1.0,
        },
        Material {
            id: 2,
            name: "CrimsonTunicFabric".into(),
            base_color: [0.52, 0.10, 0.12, 1.0],
            metallic: 0.0,
            roughness: 0.84,
            alpha: 1.0,
        },
        Material {
            id: 3,
            name: "WarmBrassTrim".into(),
            base_color: [0.82, 0.64, 0.24, 1.0],
            metallic: 0.90,
            roughness: 0.28,
            alpha: 1.0,
        },
        Material {
            id: 4,
            name: "DarkLeather".into(),
            base_color: [0.16, 0.10, 0.06, 1.0],
            metallic: 0.0,
            roughness: 0.72,
            alpha: 1.0,
        },
        Material {
            id: 5,
            name: "OakShieldWood".into(),
            base_color: [0.34, 0.21, 0.11, 1.0],
            metallic: 0.0,
            roughness: 0.62,
            alpha: 1.0,
        },
    ];

    // Pelvis root at Z = 0.86; legs extend down to Z = 0.00
    let parts = vec![
        Part {
            id: 1,
            name: "Pelvis".into(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.36, depth: 0.22, height: 0.18 },
            transform: Transform3D::from_pos(0.0, 0.0, 0.86),
            pivot: PivotMode::Center,
            material_id: 2,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 2,
            name: "Torso".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.42, depth: 0.25, height: 0.46 },
            transform: Transform3D::from_pos(0.0, 0.0, 0.31),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 3,
            name: "HelmetHead".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Cylinder {
                radius_top: 0.115,
                radius_bottom: 0.125,
                height: 0.26,
                segments: 16,
            },
            transform: Transform3D::from_pos(0.0, 0.0, 0.68),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: smooth.clone(),
        },
        Part {
            id: 4,
            name: "HelmetCrest".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.03, depth: 0.22, height: 0.08 },
            transform: Transform3D::from_pos(0.0, 0.0, 0.851),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 5,
            name: "UpperArm_L".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.11, depth: 0.11, height: 0.30 },
            transform: Transform3D::from_pos(-0.285, 0.0, 0.37),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 6,
            name: "UpperArm_R".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.11, depth: 0.11, height: 0.30 },
            transform: Transform3D::from_pos(0.285, 0.0, 0.37),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 7,
            name: "Forearm_L".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.10, depth: 0.10, height: 0.28 },
            transform: Transform3D::from_pos(-0.285, 0.0, 0.075),
            pivot: PivotMode::Center,
            material_id: 4,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 8,
            name: "Forearm_R".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.10, depth: 0.10, height: 0.28 },
            transform: Transform3D::from_pos(0.285, 0.0, 0.075),
            pivot: PivotMode::Center,
            material_id: 4,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 9,
            name: "BroadSword".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.032, depth: 0.72, height: 0.075 },
            transform: Transform3D::from_pos(0.285, -0.37, -0.02),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 10,
            name: "KiteShield".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.038, depth: 0.34, height: 0.48 },
            transform: Transform3D::from_pos(-0.365, -0.04, 0.09),
            pivot: PivotMode::Center,
            material_id: 5,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 11,
            name: "Leg_L".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.13, depth: 0.14, height: 0.78 },
            transform: Transform3D::from_pos(-0.11, 0.0, -0.47),
            pivot: PivotMode::Center,
            material_id: 4,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 12,
            name: "Leg_R".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.13, depth: 0.14, height: 0.78 },
            transform: Transform3D::from_pos(0.11, 0.0, -0.47),
            pivot: PivotMode::Center,
            material_id: 4,
            uv_mode: uv,
            modifiers: bevel,
        },
    ];

    let constraints = vec![
        Constraint::GroundContact { part_id: 11 },
        Constraint::GroundContact { part_id: 12 },
        Constraint::SupportRequired { supported_part_id: 2, supporter_part_id: 1 },
        Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 8 },
        Constraint::SupportRequired { supported_part_id: 10, supporter_part_id: 7 },
        Constraint::SupportRequired { supported_part_id: 11, supporter_part_id: 1 },
        Constraint::SupportRequired { supported_part_id: 12, supporter_part_id: 1 },
    ];

    let plan = ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Stylized,
        materials,
        parts,
        constraints,
    };

    let bones = vec![
        BoneSpec { name: "Root".into(), parent: None, head: [0.0, 0.0, 0.78], tail: [0.0, 0.0, 0.95], roll_deg: 0.0 },
        BoneSpec { name: "Spine".into(), parent: Some("Root".into()), head: [0.0, 0.0, 0.95], tail: [0.0, 0.0, 1.40], roll_deg: 0.0 },
        BoneSpec { name: "Head".into(), parent: Some("Spine".into()), head: [0.0, 0.0, 1.41], tail: [0.0, 0.0, 1.72], roll_deg: 0.0 },
        BoneSpec { name: "Arm_L".into(), parent: Some("Spine".into()), head: [-0.285, 0.0, 1.36], tail: [-0.285, 0.0, 1.08], roll_deg: 0.0 },
        BoneSpec { name: "Forearm_L".into(), parent: Some("Arm_L".into()), head: [-0.285, 0.0, 1.07], tail: [-0.285, 0.0, 0.80], roll_deg: 0.0 },
        BoneSpec { name: "Arm_R".into(), parent: Some("Spine".into()), head: [0.285, 0.0, 1.36], tail: [0.285, 0.0, 1.08], roll_deg: 0.0 },
        BoneSpec { name: "Forearm_R".into(), parent: Some("Arm_R".into()), head: [0.285, 0.0, 1.07], tail: [0.285, 0.0, 0.80], roll_deg: 0.0 },
        BoneSpec { name: "Leg_L".into(), parent: Some("Root".into()), head: [-0.11, 0.0, 0.78], tail: [-0.11, 0.0, 0.0], roll_deg: 0.0 },
        BoneSpec { name: "Leg_R".into(), parent: Some("Root".into()), head: [0.11, 0.0, 0.78], tail: [0.11, 0.0, 0.0], roll_deg: 0.0 },
    ];

    let bindings = vec![
        PartBoneBinding { part_id: 1, bone_name: "Root".into() },
        PartBoneBinding { part_id: 2, bone_name: "Spine".into() },
        PartBoneBinding { part_id: 3, bone_name: "Head".into() },
        PartBoneBinding { part_id: 4, bone_name: "Head".into() },
        PartBoneBinding { part_id: 5, bone_name: "Arm_L".into() },
        PartBoneBinding { part_id: 6, bone_name: "Arm_R".into() },
        PartBoneBinding { part_id: 7, bone_name: "Forearm_L".into() },
        PartBoneBinding { part_id: 8, bone_name: "Forearm_R".into() },
        PartBoneBinding { part_id: 9, bone_name: "Forearm_R".into() },
        PartBoneBinding { part_id: 10, bone_name: "Forearm_L".into() },
        PartBoneBinding { part_id: 11, bone_name: "Leg_L".into() },
        PartBoneBinding { part_id: 12, bone_name: "Leg_R".into() },
    ];

    (plan, RigSpec { rig_name: format!("{}_Rig", name), bones, bindings })
}

pub fn build_dire_wolf(name: &str) -> (ScenePlan, RigSpec) {
    let uv = UvProjectionMode::BoxProject;
    let bevel = vec![
        Modifier::Bevel { width: 0.012, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];

    let materials = vec![
        Material {
            id: 1,
            name: "WolfSlateFur".into(),
            base_color: [0.22, 0.24, 0.27, 1.0],
            metallic: 0.0,
            roughness: 0.88,
            alpha: 1.0,
        },
        Material {
            id: 2,
            name: "SilverUnderbellyFur".into(),
            base_color: [0.56, 0.58, 0.62, 1.0],
            metallic: 0.0,
            roughness: 0.85,
            alpha: 1.0,
        },
        Material {
            id: 3,
            name: "AmberEyeGlow".into(),
            base_color: [0.96, 0.65, 0.14, 1.0],
            metallic: 0.0,
            roughness: 0.15,
            alpha: 1.0,
        },
    ];

    let parts = vec![
        Part {
            id: 1,
            name: "HipBody".into(),
            parent_id: None,
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.28, depth: 0.42, height: 0.26 },
            transform: Transform3D::from_pos(0.0, 0.20, 0.55),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 2,
            name: "ChestBody".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.32, depth: 0.44, height: 0.30 },
            transform: Transform3D::from_pos(0.0, -0.40, 0.02),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 3,
            name: "WolfHead".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.22, depth: 0.24, height: 0.22 },
            transform: Transform3D::from_pos(0.0, -0.741, 0.17),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 4,
            name: "WolfSnout".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.12, depth: 0.18, height: 0.11 },
            transform: Transform3D::from_pos(0.0, -0.952, 0.13),
            pivot: PivotMode::Center,
            material_id: 2,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 5,
            name: "WolfTail".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.08, depth: 0.42, height: 0.08 },
            transform: Transform3D::from_pos(0.0, 0.421, 0.04),
            pivot: PivotMode::Center,
            material_id: 2,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 6,
            name: "FrontLeg_L".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.085, depth: 0.095, height: 0.44 },
            transform: Transform3D::from_pos(-0.11, -0.46, -0.33),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 7,
            name: "FrontLeg_R".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.085, depth: 0.095, height: 0.44 },
            transform: Transform3D::from_pos(0.11, -0.46, -0.33),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 8,
            name: "BackLeg_L".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.085, depth: 0.105, height: 0.44 },
            transform: Transform3D::from_pos(-0.10, 0.04, -0.33),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
        Part {
            id: 9,
            name: "BackLeg_R".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.085, depth: 0.105, height: 0.44 },
            transform: Transform3D::from_pos(0.10, 0.04, -0.33),
            pivot: PivotMode::Center,
            material_id: 1,
            uv_mode: uv.clone(),
            modifiers: bevel,
        },
        Part {
            id: 10,
            name: "Eye_L".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Sphere { radius: 0.022, rings: 8, segments: 10 },
            transform: Transform3D::from_pos(-0.065, -0.882, 0.21),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
        Part {
            id: 11,
            name: "Eye_R".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Sphere { radius: 0.022, rings: 8, segments: 10 },
            transform: Transform3D::from_pos(0.065, -0.882, 0.21),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv,
            modifiers: vec![],
        },
    ];

    let constraints = vec![
        Constraint::GroundContact { part_id: 6 },
        Constraint::GroundContact { part_id: 7 },
        Constraint::GroundContact { part_id: 8 },
        Constraint::GroundContact { part_id: 9 },
        Constraint::SupportRequired { supported_part_id: 2, supporter_part_id: 1 },
        Constraint::SupportRequired { supported_part_id: 3, supporter_part_id: 2 },
        Constraint::SupportRequired { supported_part_id: 4, supporter_part_id: 3 },
        Constraint::SupportRequired { supported_part_id: 6, supporter_part_id: 2 },
        Constraint::SupportRequired { supported_part_id: 7, supporter_part_id: 2 },
        Constraint::SupportRequired { supported_part_id: 8, supporter_part_id: 1 },
        Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 1 },
        Constraint::SupportRequired { supported_part_id: 10, supporter_part_id: 3 },
        Constraint::SupportRequired { supported_part_id: 11, supporter_part_id: 3 },
    ];

    let plan = ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Stylized,
        materials,
        parts,
        constraints,
    };

    let bones = vec![
        BoneSpec { name: "Root".into(), parent: None, head: [0.0, 0.20, 0.55], tail: [0.0, -0.02, 0.56], roll_deg: 0.0 },
        BoneSpec { name: "SpineFront".into(), parent: Some("Root".into()), head: [0.0, -0.02, 0.56], tail: [0.0, -0.40, 0.60], roll_deg: 0.0 },
        BoneSpec { name: "Head".into(), parent: Some("SpineFront".into()), head: [0.0, -0.40, 0.62], tail: [0.0, -0.78, 0.72], roll_deg: 0.0 },
        BoneSpec { name: "Tail".into(), parent: Some("Root".into()), head: [0.0, 0.41, 0.58], tail: [0.0, 0.82, 0.60], roll_deg: 0.0 },
        BoneSpec { name: "FrontLeg_L".into(), parent: Some("SpineFront".into()), head: [-0.11, -0.26, 0.44], tail: [-0.11, -0.26, 0.0], roll_deg: 0.0 },
        BoneSpec { name: "FrontLeg_R".into(), parent: Some("SpineFront".into()), head: [0.11, -0.26, 0.44], tail: [0.11, -0.26, 0.0], roll_deg: 0.0 },
        BoneSpec { name: "BackLeg_L".into(), parent: Some("Root".into()), head: [-0.10, 0.24, 0.44], tail: [-0.10, 0.24, 0.0], roll_deg: 0.0 },
        BoneSpec { name: "BackLeg_R".into(), parent: Some("Root".into()), head: [0.10, 0.24, 0.44], tail: [0.10, 0.24, 0.0], roll_deg: 0.0 },
    ];

    let bindings = vec![
        PartBoneBinding { part_id: 1, bone_name: "Root".into() },
        PartBoneBinding { part_id: 2, bone_name: "SpineFront".into() },
        PartBoneBinding { part_id: 3, bone_name: "Head".into() },
        PartBoneBinding { part_id: 4, bone_name: "Head".into() },
        PartBoneBinding { part_id: 5, bone_name: "Tail".into() },
        PartBoneBinding { part_id: 6, bone_name: "FrontLeg_L".into() },
        PartBoneBinding { part_id: 7, bone_name: "FrontLeg_R".into() },
        PartBoneBinding { part_id: 8, bone_name: "BackLeg_L".into() },
        PartBoneBinding { part_id: 9, bone_name: "BackLeg_R".into() },
        PartBoneBinding { part_id: 10, bone_name: "Head".into() },
        PartBoneBinding { part_id: 11, bone_name: "Head".into() },
    ];

    (plan, RigSpec { rig_name: format!("{}_Rig", name), bones, bindings })
}