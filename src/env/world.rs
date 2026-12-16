use super::layout::{
    build_castle_environment_with_footprints, build_house_environment_with_footprints,
    extract_entity_count, Footprint2D, PlacedScenePlan,
};
use crate::rig::archetypes::{build_armored_knight, build_dire_wolf, RigSpec};
use crate::rig::planner::{knight_clips, wolf_clips, AnimationClip};
use crate::schema::{OutputPaths, ScenePlan};
use crate::spatial;
use crate::validator::{export_check, structural};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacedRiggedCharacter {
    pub instance_name: String,
    pub world_position: [f32; 3],
    pub yaw_deg: f32,
    pub hero_clip: String,
    pub plan: ScenePlan,
    pub rig: RigSpec,
    pub clips: Vec<AnimationClip>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivingWorldBridgeRequest {
    pub protocol_version: u32,
    pub request_id: String,
    pub output_paths: OutputPaths,
    pub modules: Vec<PlacedScenePlan>,
    pub props: Vec<PlacedScenePlan>,
    pub characters: Vec<PlacedRiggedCharacter>,
}

#[derive(Debug, Serialize)]
struct EngineManifestModule {
    name: String,
    position: [f32; 3],
    yaw_deg: f32,
    part_count: usize,
}

#[derive(Debug, Serialize)]
struct EngineManifestProp {
    name: String,
    category: String,
    position: [f32; 3],
    yaw_deg: f32,
}

#[derive(Debug, Serialize)]
struct EngineManifestClip {
    name: String,
    frame_start: u32,
    frame_end: u32,
}

#[derive(Debug, Serialize)]
struct EngineManifestCharacter {
    name: String,
    archetype: String,
    position: [f32; 3],
    yaw_deg: f32,
    bone_count: usize,
    default_clip: String,
    clips: Vec<EngineManifestClip>,
}

#[derive(Debug, Serialize)]
struct EngineWorldManifest {
    schema_version: u32,
    world_name: String,
    archetype: String,
    prompt: String,
    export_files: Vec<String>,
    total_vertices: usize,
    total_faces: usize,
    modules: Vec<EngineManifestModule>,
    props: Vec<EngineManifestProp>,
    characters: Vec<EngineManifestCharacter>,
}

fn spawn_knight(
    inst_name: &str,
    pos: [f32; 3],
    yaw_deg: f32,
    hero_clip: &str,
) -> Result<PlacedRiggedCharacter, String> {
    let (mut plan, rig) = build_armored_knight(inst_name);
    structural::validate_structural(&plan)?;
    spatial::resolve_scene_constraints(&mut plan)?;
    Ok(PlacedRiggedCharacter {
        instance_name: inst_name.into(),
        world_position: pos,
        yaw_deg,
        hero_clip: hero_clip.into(),
        plan,
        rig,
        clips: knight_clips(),
    })
}

fn spawn_wolf(
    inst_name: &str,
    pos: [f32; 3],
    yaw_deg: f32,
    hero_clip: &str,
) -> Result<PlacedRiggedCharacter, String> {
    let (mut plan, rig) = build_dire_wolf(inst_name);
    structural::validate_structural(&plan)?;
    spatial::resolve_scene_constraints(&mut plan)?;
    Ok(PlacedRiggedCharacter {
        instance_name: inst_name.into(),
        world_position: pos,
        yaw_deg,
        hero_clip: hero_clip.into(),
        plan,
        rig,
        clips: wolf_clips(),
    })
}

pub fn generate_living_world_from_prompt(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<(), String> {
    let lower = prompt.to_lowercase();
    let is_castle = lower.contains("castle")
        || lower.contains("fortress")
        || lower.contains("citadel")
        || lower.contains("keep")
        || lower.contains("tower");

    let (base_env, mut footprints) = if is_castle {
        build_castle_environment_with_footprints(prompt, ckpt_dir, out_name)?
    } else {
        build_house_environment_with_footprints(prompt, ckpt_dir, out_name)?
    };

    let default_knights = if is_castle { 3 } else { 1 };
    let default_wolves = if lower.contains("wolves") { 2 } else { 1 };
    let n_knights = extract_entity_count(
        prompt,
        &["knight", "knights", "guard", "guards", "soldier", "soldiers", "warrior", "warriors"],
        default_knights,
        8,
    );
    let n_wolves = extract_entity_count(
        prompt,
        &["wolf", "wolves", "hound", "hounds", "beast", "beasts"],
        default_wolves,
        6,
    );

    let grand = lower.contains("grand") || lower.contains("fortress") || lower.contains("citadel");
    let half = if grand { 7.0 } else { 5.5 };
    let keep_y = half - 0.85 - 1.6 - 0.55;

    let character_slots: Vec<(f32, f32, f32, &str)> = if is_castle {
        vec![
            (-1.55, -half + 1.55, 0.0, "Idle"),
            (1.55, -half + 1.55, 0.0, "Attack"),
            (0.65, keep_y - 2.25, -25.0, "Walk"),
            (1.85, 1.25, -135.0, "Attack"),
            (-2.85, -3.25, 25.0, "Walk"),
            (2.95, -3.15, -30.0, "Idle"),
            (-0.35, -1.85, 10.0, "Attack"),
            (2.65, 2.55, -155.0, "Walk"),
            (-3.45, 0.85, 75.0, "Idle"),
            (0.85, -3.65, -15.0, "Walk"),
            (-2.25, -1.85, 45.0, "Idle"),
            (3.15, -1.95, -60.0, "Attack"),
            (0.0, 0.45, 180.0, "Idle"),
            (-4.2, -1.2, 60.0, "Walk"),
            (-4.2, 1.6, 110.0, "Idle"),
            (3.6, 0.2, -90.0, "Attack"),
            (1.2, 2.8, -140.0, "Walk"),
            (-0.2, -4.4, 0.0, "Idle"),
            (1.8, -4.4, -20.0, "Walk"),
            (-1.9, -4.4, 20.0, "Attack"),
        ]
    } else {
        vec![
            (-0.45, -1.55, 15.0, "Idle"),
            (0.75, -2.05, -30.0, "Walk"),
            (-1.85, -2.85, 35.0, "Attack"),
            (1.95, -2.95, -45.0, "Idle"),
            (0.15, -3.15, 0.0, "Walk"),
            (-2.95, -0.65, 65.0, "Idle"),
            (2.85, -0.35, -75.0, "Walk"),
            (-0.85, -3.25, 10.0, "Idle"),
        ]
    };

    let mut characters = Vec::new();
    let mut slot_idx = 0usize;

    for i in 0..n_knights {
        while slot_idx < character_slots.len() {
            let (cx, cy, yaw, clip) = character_slots[slot_idx];
            slot_idx += 1;
            let cand = Footprint2D { cx, cy, hx: 0.42, hy: 0.42 };
            if footprints.iter().any(|fp| fp.overlaps(&cand, 0.12)) {
                continue;
            }
            footprints.push(cand);
            characters.push(spawn_knight(
                &format!("Knight_Guard_{}", i + 1),
                [cx, cy, 0.0],
                yaw,
                clip,
            )?);
            break;
        }
    }

    for i in 0..n_wolves {
        while slot_idx < character_slots.len() {
            let (cx, cy, yaw, clip) = character_slots[slot_idx];
            slot_idx += 1;
            let cand = Footprint2D { cx, cy, hx: 0.55, hy: 0.55 };
            if footprints.iter().any(|fp| fp.overlaps(&cand, 0.12)) {
                continue;
            }
            footprints.push(cand);
            characters.push(spawn_wolf(
                &format!("Dire_Wolf_{}", i + 1),
                [cx, cy, 0.0],
                yaw,
                clip,
            )?);
            break;
        }
    }

    let req = LivingWorldBridgeRequest {
        protocol_version: 1,
        request_id: out_name.into(),
        output_paths: base_env.output_paths,
        modules: base_env.modules,
        props: base_env.props,
        characters,
    };

    let res = crate::bridge::execute_living_world(&req)?;
    if res.status != "success" {
        return Err(
            res.error
                .map(|e| e.message)
                .unwrap_or_else(|| "Living world assembly failed".into()),
        );
    }

    export_check::validate_exports(&req.output_paths)?;
    let total_verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
    let total_faces: usize = res.part_diagnostics.iter().map(|d| d.face_count).sum();
    let fbx_path = Path::new(&req.output_paths.glb_path).with_extension("fbx");
    let fbx_kb = fs::metadata(&fbx_path).map(|m| m.len() / 1024).unwrap_or(0);
    let glb_kb = fs::metadata(&req.output_paths.glb_path).map(|m| m.len() / 1024).unwrap_or(0);

    let archetype_label = if is_castle {
        "Populated Medieval Castle"
    } else {
        "Populated Cottage Homestead"
    };

    // Export Game Engine Scene Manifest (Unity / Unreal / Godot)
    let manifest = EngineWorldManifest {
        schema_version: 1,
        world_name: out_name.into(),
        archetype: archetype_label.into(),
        prompt: prompt.into(),
        export_files: vec![
            format!("generated/{}.fbx", out_name),
            format!("generated/{}_colliders.fbx", out_name),
            format!("generated/{}.glb", out_name),
            format!("generated/{}_colliders.glb", out_name),
            format!("generated/{}.blend", out_name),
            format!("generated/{}.png", out_name),
        ],
        total_vertices: total_verts,
        total_faces,
        modules: req
            .modules
            .iter()
            .map(|m| EngineManifestModule {
                name: m.instance_name.clone(),
                position: m.world_position,
                yaw_deg: m.yaw_deg,
                part_count: m.plan.parts.len(),
            })
            .collect(),
        props: req
            .props
            .iter()
            .map(|p| EngineManifestProp {
                name: p.instance_name.clone(),
                category: format!("{:?}", p.plan.category),
                position: p.world_position,
                yaw_deg: p.yaw_deg,
            })
            .collect(),
        characters: req
            .characters
            .iter()
            .map(|c| EngineManifestCharacter {
                name: c.instance_name.clone(),
                archetype: if c.instance_name.contains("Wolf") {
                    "QuadrupedDireWolf".into()
                } else {
                    "HumanoidArmoredKnight".into()
                },
                position: c.world_position,
                yaw_deg: c.yaw_deg,
                bone_count: c.rig.bones.len(),
                default_clip: c.hero_clip.clone(),
                clips: c
                    .clips
                    .iter()
                    .map(|cl| EngineManifestClip {
                        name: cl.name.clone(),
                        frame_start: cl.frame_start,
                        frame_end: cl.frame_end,
                    })
                    .collect(),
            })
            .collect(),
    };

    let manifest_path = format!("generated/{}_manifest.json", out_name);
    let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(&manifest_path, manifest_json).map_err(|e| e.to_string())?;

    println!(
        "Living 3D World Validated | Archetype: {} | Modules: {} | AI Props: {} | Animated Characters: {} | Verts: {} | FBX: {} KB | GLB: {} KB | Manifest: {} | Time: {} ms | Preview: {}",
        archetype_label,
        req.modules.len(),
        req.props.len(),
        req.characters.len(),
        total_verts,
        fbx_kb,
        glb_kb,
        manifest_path,
        res.execution_ms,
        req.output_paths.preview_path
    );
    Ok(())
}