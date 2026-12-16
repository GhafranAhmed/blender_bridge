use super::layout::{
    build_castle_environment_with_spec, build_house_environment_with_spec,
    extract_entity_count, Footprint2D, PlacedScenePlan,
};
use super::neural::predict_world_spec;
use crate::rig::archetypes::{
    build_armored_knight_from_spec, build_dire_wolf_from_spec, CharacterSpec, RigSpec,
};
use crate::rig::planner::{knight_clips_from_spec, wolf_clips_from_spec, AnimationClip};
use crate::schema::{OutputPaths, ScenePlan};
use crate::spatial;
use crate::validator::{export_check, structural};
use serde::{Deserialize, Serialize};
use std::fs;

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
pub struct EngineManifestModule {
    pub name: String,
    pub position: [f32; 3],
    pub yaw_deg: f32,
    pub part_count: usize,
}

#[derive(Debug, Serialize)]
pub struct EngineManifestProp {
    pub name: String,
    pub category: String,
    pub position: [f32; 3],
    pub yaw_deg: f32,
}

#[derive(Debug, Serialize)]
pub struct EngineManifestClip {
    pub name: String,
    pub frame_start: u32,
    pub frame_end: u32,
}

#[derive(Debug, Serialize)]
pub struct EngineManifestCharacter {
    pub name: String,
    pub archetype: String,
    pub position: [f32; 3],
    pub yaw_deg: f32,
    pub bone_count: usize,
    pub default_clip: String,
    pub clips: Vec<EngineManifestClip>,
}

#[derive(Debug, Serialize)]
pub struct EngineWorldManifest {
    pub schema_version: u32,
    pub world_name: String,
    pub archetype: String,
    pub prompt: String,
    pub export_files: Vec<String>,
    pub total_vertices: usize,
    pub total_faces: usize,
    pub modules: Vec<EngineManifestModule>,
    pub props: Vec<EngineManifestProp>,
    pub characters: Vec<EngineManifestCharacter>,
}

pub fn knight_spec_for_theme(theme_idx: usize, idx: usize) -> CharacterSpec {
    let primary_mat_idx = match theme_idx {
        1 => 1, // Royal Gold
        2 => 2, // Obsidian Dark
        3 => 4, // Emerald Mithril
        _ => 0, // Plate Steel
    };
    let accent_mat_idx = match theme_idx {
        1 => 0, // Crimson
        2 => 3, // Imperial Purple
        3 => 2, // Forest Green
        _ => 1, // Royal Blue
    };
    CharacterSpec {
        archetype_idx: 0,
        build_idx: if idx == 0 { 2 } else { 1 },
        primary_mat_idx,
        accent_mat_idx,
        gear_idx: if idx % 3 == 1 { 1 } else { 0 },
        temperament_idx: if idx % 2 == 0 { 0 } else { 1 },
        speed_mult: if idx % 2 == 0 { 1.0 } else { 1.25 },
        swing_amp: if idx % 2 == 0 { 1.0 } else { 1.20 },
    }
}

pub fn wolf_spec_for_theme(theme_idx: usize, idx: usize) -> CharacterSpec {
    let (primary_mat_idx, accent_mat_idx) = match theme_idx {
        1 => (1, 1), // Arctic White + Ice Cyan
        2 => (2, 2), // Shadow Black + Crimson
        3 => (3, 3), // Timber Brown + Emerald
        _ => (0, 0), // Slate + Amber
    };
    CharacterSpec {
        archetype_idx: 1,
        build_idx: if idx == 0 { 2 } else { 1 },
        primary_mat_idx,
        accent_mat_idx,
        gear_idx: if idx == 0 { 1 } else { 0 },
        temperament_idx: 1,
        speed_mult: 1.32,
        swing_amp: 1.18,
    }
}

pub fn spawn_knight(
    inst_name: &str,
    pos: [f32; 3],
    yaw_deg: f32,
    hero_clip: &str,
    spec: &CharacterSpec,
) -> Result<PlacedRiggedCharacter, String> {
    let (mut plan, rig) = build_armored_knight_from_spec(inst_name, spec);
    structural::validate_structural(&plan)?;
    spatial::resolve_scene_constraints(&mut plan)?;
    Ok(PlacedRiggedCharacter {
        instance_name: inst_name.into(),
        world_position: pos,
        yaw_deg,
        hero_clip: hero_clip.into(),
        plan,
        rig,
        clips: knight_clips_from_spec(spec),
    })
}

pub fn spawn_wolf(
    inst_name: &str,
    pos: [f32; 3],
    yaw_deg: f32,
    hero_clip: &str,
    spec: &CharacterSpec,
) -> Result<PlacedRiggedCharacter, String> {
    let (mut plan, rig) = build_dire_wolf_from_spec(inst_name, spec);
    structural::validate_structural(&plan)?;
    spatial::resolve_scene_constraints(&mut plan)?;
    Ok(PlacedRiggedCharacter {
        instance_name: inst_name.into(),
        world_position: pos,
        yaw_deg,
        hero_clip: hero_clip.into(),
        plan,
        rig,
        clips: wolf_clips_from_spec(spec),
    })
}

pub fn generate_living_world_from_prompt(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<(), String> {
    let wspec = predict_world_spec(prompt, "checkpoints/world_v1")?;
    println!("Prompt: \"{}\"", prompt);
    println!("Neural World & Spatial Plan: {:?}", wspec);

    let is_castle = wspec.archetype_idx == 0;
    let (base_env, mut footprints) = if is_castle {
        build_castle_environment_with_spec(prompt, &wspec, ckpt_dir, out_name)?
    } else {
        build_house_environment_with_spec(prompt, &wspec, ckpt_dir, out_name)?
    };

    let n_knights = extract_entity_count(
        prompt,
        &["knight", "knights", "guard", "guards", "soldier", "soldiers", "warrior", "warriors", "paladin", "paladins"],
        wspec.n_knights,
        8,
    );
    let n_wolves = extract_entity_count(
        prompt,
        &["wolf", "wolves", "hound", "hounds", "beast", "beasts"],
        wspec.n_wolves,
        6,
    );

    let half = if wspec.scale_idx == 2 { 7.0 } else if wspec.scale_idx == 0 { 4.75 } else { 5.75 };
    let keep_y = half - 0.85 - 1.6 - 0.55;

    let knight_slots: Vec<(f32, f32, f32, &str)> = if is_castle {
        vec![
            (-1.55, -half + 1.55, 0.0, "Idle"),
            (1.55, -half + 1.55, 0.0, "Attack"),
            (0.65, keep_y - 2.25, -25.0, "Walk"),
            (-0.35, -1.85, 10.0, "Attack"),
            (2.95, -3.15, -30.0, "Idle"),
            (-2.85, -3.25, 25.0, "Walk"),
            (0.85, -3.65, -15.0, "Walk"),
            (-1.9, -4.4, 20.0, "Attack"),
            (1.8, -4.4, -20.0, "Walk"),
            (-0.2, -4.4, 0.0, "Idle"),
        ]
    } else {
        vec![
            (-0.45, -1.55, 15.0, "Idle"),
            (-1.85, -2.85, 35.0, "Attack"),
            (1.95, -2.95, -45.0, "Idle"),
            (-0.85, -3.25, 10.0, "Idle"),
        ]
    };

    let wolf_slots: Vec<(f32, f32, f32, &str)> = if is_castle {
        vec![
            (1.85, 1.25, -135.0, "Attack"),
            (2.65, 2.55, -155.0, "Walk"),
            (1.20, 2.80, -140.0, "Walk"),
            (3.60, 0.20, -90.0, "Attack"),
            (0.00, 0.45, 180.0, "Idle"),
            (-3.45, 0.85, 75.0, "Idle"),
        ]
    } else {
        vec![
            (0.75, -2.05, -30.0, "Walk"),
            (0.15, -3.15, 0.0, "Walk"),
            (2.85, -0.35, -75.0, "Walk"),
        ]
    };

    let mut characters = Vec::new();

    for i in 0..n_knights {
        for &(cx, cy, yaw, clip) in &knight_slots {
            let cand = Footprint2D { cx, cy, hx: 0.42, hy: 0.42 };
            if footprints.iter().any(|fp| fp.overlaps(&cand, 0.12)) {
                continue;
            }
            footprints.push(cand);
            let kspec = knight_spec_for_theme(wspec.knight_theme_idx, i);
            characters.push(spawn_knight(
                &format!("Knight_Guard_{}", i + 1),
                [cx, cy, 0.0],
                yaw,
                clip,
                &kspec,
            )?);
            break;
        }
    }

    for i in 0..n_wolves {
        for &(cx, cy, yaw, clip) in &wolf_slots {
            let cand = Footprint2D { cx, cy, hx: 0.55, hy: 0.55 };
            if footprints.iter().any(|fp| fp.overlaps(&cand, 0.12)) {
                continue;
            }
            footprints.push(cand);
            let w_char_spec = wolf_spec_for_theme(wspec.wolf_theme_idx, i);
            characters.push(spawn_wolf(
                &format!("Dire_Wolf_{}", i + 1),
                [cx, cy, 0.0],
                yaw,
                clip,
                &w_char_spec,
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
    let glb_kb = fs::metadata(&req.output_paths.glb_path).map(|m| m.len() / 1024).unwrap_or(0);

    let archetype_label = if is_castle {
        "Populated Medieval Castle"
    } else {
        "Populated Cottage Homestead"
    };

    let manifest = EngineWorldManifest {
        schema_version: 1,
        world_name: out_name.into(),
        archetype: archetype_label.into(),
        prompt: prompt.into(),
        export_files: vec![
            format!("generated/{}.glb", out_name),
            format!("generated/{}_colliders.glb", out_name),
            format!("generated/{}.blend", out_name),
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

    crate::compiler::editor::save_asset_state(
        out_name,
        &crate::compiler::editor::SavedAssetState::World {
            prompt: prompt.into(),
            spec: wspec,
        },
    )?;

    println!(
        "Living 3D World Validated | Archetype: {} | Modules: {} | Semantic Props: {} | Animated Characters: {} | Verts: {} | GLB: {} KB | Manifest: {} | Time: {} ms",
        archetype_label,
        req.modules.len(),
        req.props.len(),
        req.characters.len(),
        total_verts,
        glb_kb,
        manifest_path,
        res.execution_ms
    );
    Ok(())
}