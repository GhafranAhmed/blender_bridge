use crate::schema::{
    AssetStyle, Constraint, GeometryType, Material, Modifier, ObjectCategory, Part, PivotMode,
    ScenePlan, TopologyPolicy, Transform3D, UvProjectionMode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterSpec {
    pub archetype_idx: usize,   // 0 = HumanoidKnight, 1 = QuadrupedWolf
    pub build_idx: usize,       // 0 = Slim/Agile, 1 = Standard, 2 = Heavy/Colossal
    pub primary_mat_idx: usize, // 0..5 armor/fur material
    pub accent_mat_idx: usize,  // 0..4 tunic/eye/crest accent
    pub gear_idx: usize,        // 0 = Standard, 1 = Heavy/Alpha, 2 = Light/Scout
    pub temperament_idx: usize, // 0 = Balanced, 1 = Aggressive, 2 = HeavyTank, 3 = SwiftScout
    pub speed_mult: f32,        // 0.65 .. 1.65
    pub swing_amp: f32,         // 0.70 .. 1.45
}

impl Default for CharacterSpec {
    fn default() -> Self {
        Self {
            archetype_idx: 0,
            build_idx: 1,
            primary_mat_idx: 0,
            accent_mat_idx: 0,
            gear_idx: 0,
            temperament_idx: 0,
            speed_mult: 1.0,
            swing_amp: 1.0,
        }
    }
}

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

fn build_scales(build_idx: usize) -> (f32, f32) {
    match build_idx {
        0 => (0.88, 0.96), // Agile / Slim
        2 => (1.22, 1.12), // Heavy / Colossal
        _ => (1.00, 1.00), // Standard
    }
}

fn scale_part(p: &mut Part, sw: f32, sh: f32) {
    p.transform.position[0] *= sw;
    p.transform.position[1] *= sw;
    p.transform.position[2] *= sh;
    match &mut p.geometry {
        GeometryType::Box { width, depth, height } => {
            *width *= sw;
            *depth *= sw;
            *height *= sh;
        }
        GeometryType::Cylinder { radius_top, radius_bottom, height, .. } => {
            *radius_top *= sw;
            *radius_bottom *= sw;
            *height *= sh;
        }
        GeometryType::Sphere { radius, .. } => {
            *radius *= sw;
        }
        _ => {}
    }
}

fn scale_bones(bones: &mut [BoneSpec], sw: f32, sh: f32) {
    for b in bones.iter_mut() {
        b.head = [b.head[0] * sw, b.head[1] * sw, b.head[2] * sh];
        b.tail = [b.tail[0] * sw, b.tail[1] * sw, b.tail[2] * sh];
    }
}

fn knight_materials(primary_idx: usize, accent_idx: usize) -> Vec<Material> {
    let primary = match primary_idx {
        1 => Material {
            id: 1,
            name: "RoyalGoldPlate".into(),
            base_color: [0.86, 0.68, 0.24, 1.0],
            metallic: 0.92,
            roughness: 0.24,
            alpha: 1.0,
        },
        2 => Material {
            id: 1,
            name: "ObsidianDarkSteel".into(),
            base_color: [0.16, 0.18, 0.22, 1.0],
            metallic: 0.86,
            roughness: 0.34,
            alpha: 1.0,
        },
        3 => Material {
            id: 1,
            name: "BronzeCopperArmor".into(),
            base_color: [0.68, 0.42, 0.22, 1.0],
            metallic: 0.88,
            roughness: 0.30,
            alpha: 1.0,
        },
        4 => Material {
            id: 1,
            name: "EmeraldMithrilPlate".into(),
            base_color: [0.22, 0.62, 0.48, 1.0],
            metallic: 0.90,
            roughness: 0.25,
            alpha: 1.0,
        },
        _ => Material {
            id: 1,
            name: "PlateSteel".into(),
            base_color: [0.58, 0.62, 0.68, 1.0],
            metallic: 0.88,
            roughness: 0.30,
            alpha: 1.0,
        },
    };

    let (tunic_color, trim_color) = match accent_idx {
        1 => ([0.10, 0.24, 0.56, 1.0], [0.76, 0.82, 0.90, 1.0]), // Royal Blue + Silver
        2 => ([0.12, 0.42, 0.20, 1.0], [0.84, 0.68, 0.26, 1.0]), // Forest Green + Gold
        3 => ([0.34, 0.12, 0.48, 1.0], [0.88, 0.72, 0.30, 1.0]), // Imperial Purple + Gold
        _ => ([0.52, 0.10, 0.12, 1.0], [0.82, 0.64, 0.24, 1.0]), // Crimson + WarmBrass
    };

    vec![
        primary,
        Material {
            id: 2,
            name: "TunicFabric".into(),
            base_color: tunic_color,
            metallic: 0.0,
            roughness: 0.84,
            alpha: 1.0,
        },
        Material {
            id: 3,
            name: "WeaponTrimMetal".into(),
            base_color: trim_color,
            metallic: 0.90,
            roughness: 0.26,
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
    ]
}

fn wolf_materials(primary_idx: usize, accent_idx: usize) -> Vec<Material> {
    let (fur_main, fur_sub) = match primary_idx {
        1 => ([0.84, 0.86, 0.90, 1.0], [0.95, 0.96, 0.98, 1.0]), // Arctic White Wolf
        2 => ([0.11, 0.12, 0.14, 1.0], [0.24, 0.25, 0.28, 1.0]), // Shadow Black Wolf
        3 => ([0.36, 0.24, 0.15, 1.0], [0.58, 0.44, 0.30, 1.0]), // Timber Brown Wolf
        4 => ([0.48, 0.52, 0.58, 1.0], [0.74, 0.78, 0.82, 1.0]), // Silver Frost Wolf
        _ => ([0.22, 0.24, 0.27, 1.0], [0.56, 0.58, 0.62, 1.0]), // Slate Dire Wolf
    };

    let eye_color = match accent_idx {
        1 => [0.18, 0.78, 0.98, 1.0], // Ice Cyan Eyes
        2 => [0.95, 0.18, 0.18, 1.0], // Crimson Ruby Eyes
        3 => [0.25, 0.92, 0.45, 1.0], // Emerald Glow Eyes
        _ => [0.96, 0.65, 0.14, 1.0], // Amber Glow Eyes
    };

    vec![
        Material {
            id: 1,
            name: "WolfPrimaryFur".into(),
            base_color: fur_main,
            metallic: 0.0,
            roughness: 0.88,
            alpha: 1.0,
        },
        Material {
            id: 2,
            name: "WolfSecondaryFur".into(),
            base_color: fur_sub,
            metallic: 0.0,
            roughness: 0.85,
            alpha: 1.0,
        },
        Material {
            id: 3,
            name: "WolfEyeGlow".into(),
            base_color: eye_color,
            metallic: 0.0,
            roughness: 0.15,
            alpha: 1.0,
        },
    ]
}

pub fn build_armored_knight_from_spec(name: &str, spec: &CharacterSpec) -> (ScenePlan, RigSpec) {
    let uv = UvProjectionMode::BoxProject;
    let bevel = vec![
        Modifier::Bevel { width: 0.008, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let smooth = vec![Modifier::SmoothByAngle { angle_deg: 35.0 }];
    let (sw, sh) = build_scales(spec.build_idx);

    let (sword_w, sword_d, sword_h, sword_y) = match spec.gear_idx {
        1 => (0.044, 0.96, 0.095, -0.52), // Heavy Greatsword (clearance-safe at colossal scale)
        2 => (0.026, 0.48, 0.060, -0.25), // Agile Shortblade
        _ => (0.032, 0.72, 0.075, -0.37), // Standard Broadsword
    };

    let mut parts = vec![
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
            modifiers: smooth,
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
            name: "PrimarySword".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: sword_w, depth: sword_d, height: sword_h },
            transform: Transform3D::from_pos(0.285, sword_y - 0.02, -0.02),
            pivot: PivotMode::Center,
            material_id: 3,
            uv_mode: uv.clone(),
            modifiers: vec![],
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
            uv_mode: uv.clone(),
            modifiers: bevel.clone(),
        },
    ];

    let mut constraints = vec![
        Constraint::GroundContact { part_id: 11 },
        Constraint::GroundContact { part_id: 12 },
        Constraint::SupportRequired { supported_part_id: 2, supporter_part_id: 1 },
        Constraint::SupportRequired { supported_part_id: 9, supporter_part_id: 8 },
        Constraint::SupportRequired { supported_part_id: 11, supporter_part_id: 1 },
        Constraint::SupportRequired { supported_part_id: 12, supporter_part_id: 1 },
    ];

    let mut bindings = vec![
        PartBoneBinding { part_id: 1, bone_name: "Root".into() },
        PartBoneBinding { part_id: 2, bone_name: "Spine".into() },
        PartBoneBinding { part_id: 3, bone_name: "Head".into() },
        PartBoneBinding { part_id: 4, bone_name: "Head".into() },
        PartBoneBinding { part_id: 5, bone_name: "Arm_L".into() },
        PartBoneBinding { part_id: 6, bone_name: "Arm_R".into() },
        PartBoneBinding { part_id: 7, bone_name: "Forearm_L".into() },
        PartBoneBinding { part_id: 8, bone_name: "Forearm_R".into() },
        PartBoneBinding { part_id: 9, bone_name: "Forearm_R".into() },
        PartBoneBinding { part_id: 11, bone_name: "Leg_L".into() },
        PartBoneBinding { part_id: 12, bone_name: "Leg_R".into() },
    ];

    // Add Kite or Heavy Tower Shield unless Scout (gear_idx == 2)
    if spec.gear_idx != 2 {
        let (sh_w, sh_d, sh_h, sh_x) = if spec.gear_idx == 1 {
            (0.045, 0.42, 0.62, -0.378)
        } else {
            (0.038, 0.34, 0.48, -0.365)
        };
        parts.push(Part {
            id: 10,
            name: "ArmShield".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: sh_w, depth: sh_d, height: sh_h },
            transform: Transform3D::from_pos(sh_x, -0.04, 0.09),
            pivot: PivotMode::Center,
            material_id: 5,
            uv_mode: uv,
            modifiers: bevel,
        });
        constraints.push(Constraint::SupportRequired { supported_part_id: 10, supporter_part_id: 7 });
        bindings.push(PartBoneBinding { part_id: 10, bone_name: "Forearm_L".into() });
    }

    for p in &mut parts {
        scale_part(p, sw, sh);
    }

    let mut bones = vec![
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
    scale_bones(&mut bones, sw, sh);

    let plan = ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Stylized,
        materials: knight_materials(spec.primary_mat_idx, spec.accent_mat_idx),
        parts,
        constraints,
    };

    (plan, RigSpec { rig_name: format!("{}_Rig", name), bones, bindings })
}

pub fn build_dire_wolf_from_spec(name: &str, spec: &CharacterSpec) -> (ScenePlan, RigSpec) {
    let uv = UvProjectionMode::BoxProject;
    let bevel = vec![
        Modifier::Bevel { width: 0.012, segments: 2, angle_limit_deg: 30.0 },
        Modifier::SmoothByAngle { angle_deg: 35.0 },
    ];
    let (sw, sh) = build_scales(spec.build_idx);

    let mut parts = vec![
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
            modifiers: bevel.clone(),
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
            uv_mode: uv.clone(),
            modifiers: vec![],
        },
    ];

    let mut constraints = vec![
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

    let mut bindings = vec![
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

    // Alpha / War Beast Dorsal Fur Mane (gear_idx == 1)
    if spec.gear_idx == 1 {
        parts.push(Part {
            id: 12,
            name: "AlphaDorsalMane".into(),
            parent_id: Some(1),
            topology_policy: TopologyPolicy::ClosedSolid,
            geometry: GeometryType::Box { width: 0.14, depth: 0.36, height: 0.06 },
            transform: Transform3D::from_pos(0.0, -0.40, 0.201),
            pivot: PivotMode::Center,
            material_id: 2,
            uv_mode: uv,
            modifiers: bevel,
        });
        constraints.push(Constraint::SupportRequired { supported_part_id: 12, supporter_part_id: 2 });
        bindings.push(PartBoneBinding { part_id: 12, bone_name: "SpineFront".into() });
    }

    for p in &mut parts {
        scale_part(p, sw, sh);
    }

    let mut bones = vec![
        BoneSpec { name: "Root".into(), parent: None, head: [0.0, 0.20, 0.55], tail: [0.0, -0.02, 0.56], roll_deg: 0.0 },
        BoneSpec { name: "SpineFront".into(), parent: Some("Root".into()), head: [0.0, -0.02, 0.56], tail: [0.0, -0.40, 0.60], roll_deg: 0.0 },
        BoneSpec { name: "Head".into(), parent: Some("SpineFront".into()), head: [0.0, -0.40, 0.62], tail: [0.0, -0.78, 0.72], roll_deg: 0.0 },
        BoneSpec { name: "Tail".into(), parent: Some("Root".into()), head: [0.0, 0.41, 0.58], tail: [0.0, 0.82, 0.60], roll_deg: 0.0 },
        BoneSpec { name: "FrontLeg_L".into(), parent: Some("SpineFront".into()), head: [-0.11, -0.26, 0.44], tail: [-0.11, -0.26, 0.0], roll_deg: 0.0 },
        BoneSpec { name: "FrontLeg_R".into(), parent: Some("SpineFront".into()), head: [0.11, -0.26, 0.44], tail: [0.11, -0.26, 0.0], roll_deg: 0.0 },
        BoneSpec { name: "BackLeg_L".into(), parent: Some("Root".into()), head: [-0.10, 0.24, 0.44], tail: [-0.10, 0.24, 0.0], roll_deg: 0.0 },
        BoneSpec { name: "BackLeg_R".into(), parent: Some("Root".into()), head: [0.10, 0.24, 0.44], tail: [0.10, 0.24, 0.0], roll_deg: 0.0 },
    ];
    scale_bones(&mut bones, sw, sh);

    let plan = ScenePlan {
        plan_version: 1,
        asset_name: name.into(),
        category: ObjectCategory::Prop,
        style: AssetStyle::Stylized,
        materials: wolf_materials(spec.primary_mat_idx, spec.accent_mat_idx),
        parts,
        constraints,
    };

    (plan, RigSpec { rig_name: format!("{}_Rig", name), bones, bindings })
}

pub fn build_armored_knight(name: &str) -> (ScenePlan, RigSpec) {
    build_armored_knight_from_spec(name, &CharacterSpec::default())
}

pub fn build_dire_wolf(name: &str) -> (ScenePlan, RigSpec) {
    let spec = CharacterSpec { archetype_idx: 1, ..CharacterSpec::default() };
    build_dire_wolf_from_spec(name, &spec)
}
