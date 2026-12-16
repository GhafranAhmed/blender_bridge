use crate::dataset::parametric::{spec_to_scene_plan, AssetSpec};
use crate::env::layout::{
    build_castle_environment_with_spec, build_house_environment_with_spec, extract_entity_count,
    Footprint2D,
};
use crate::env::neural::WorldSpec;
use crate::env::world::{
    knight_spec_for_theme, spawn_knight, spawn_wolf, wolf_spec_for_theme, EngineManifestCharacter,
    EngineManifestClip, EngineManifestModule, EngineManifestProp, EngineWorldManifest,
    LivingWorldBridgeRequest,
};
use crate::neural::inference::clamp_dims_for_category;
use crate::rig::archetypes::{
    build_armored_knight_from_spec, build_dire_wolf_from_spec, CharacterSpec,
};
use crate::rig::planner::{knight_clips_from_spec, wolf_clips_from_spec, RigBridgeRequest};
use crate::schema::OutputPaths;
use crate::spatial;
use crate::validator::{self, export_check, structural};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum SavedAssetState {
    Prop {
        prompt: String,
        spec: AssetSpec,
    },
    Character {
        prompt: String,
        spec: CharacterSpec,
    },
    World {
        prompt: String,
        spec: WorldSpec,
    },
}

pub fn save_asset_state(out_name: &str, state: &SavedAssetState) -> Result<(), String> {
    fs::create_dir_all("generated").map_err(|e| e.to_string())?;
    let path = format!("generated/{}_state.json", out_name);
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn load_asset_state(name: &str) -> Result<SavedAssetState, String> {
    let path = format!("generated/{}_state.json", name);
    let json = fs::read_to_string(&path)
        .map_err(|_| format!("No saved neural state found at '{}'. Generate it first.", path))?;
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

fn parse_delta_count(edit_prompt: &str, keywords: &[&str], current: usize, max_val: usize) -> usize {
    let lower = edit_prompt.to_lowercase();
    for k in keywords {
        if lower.contains(&format!("remove {}", k))
            || lower.contains(&format!("no {}", k))
            || lower.contains(&format!("clear {}", k))
        {
            return 0;
        }
    }

    let tokens: Vec<String> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();

    for (i, tok) in tokens.iter().enumerate() {
        if keywords.iter().any(|k| tok == k) {
            let num = if i > 0 {
                tokens[i - 1].parse::<usize>().ok().or_else(|| match tokens[i - 1].as_str() {
                    "one" | "a" | "an" => Some(1),
                    "two" => Some(2),
                    "three" => Some(3),
                    "four" => Some(4),
                    _ => None,
                })
            } else {
                None
            };
            let n = num.or_else(|| if i > 1 { tokens[i - 2].parse::<usize>().ok() } else { None });
            if let Some(val) = n {
                let is_additive = (i > 0 && tokens[i - 1] == "more")
                    || (i > 1 && tokens[i - 2] == "more")
                    || lower.contains("add ");
                if is_additive {
                    return (current + val).min(max_val);
                } else {
                    return val.min(max_val);
                }
            }
        }
    }
    extract_entity_count(edit_prompt, keywords, current, max_val)
}

fn apply_prop_delta(spec: &mut AssetSpec, edit_prompt: &str) {
    let lower = edit_prompt.to_lowercase();
    if lower.contains("wider") || lower.contains("wide") {
        spec.width *= 1.25;
    }
    if lower.contains("narrower") || lower.contains("slim") {
        spec.width *= 0.80;
    }
    if lower.contains("taller") || lower.contains("tall") {
        spec.height *= 1.25;
    }
    if lower.contains("shorter") || lower.contains("low") {
        spec.height *= 0.80;
    }
    if lower.contains("deeper") {
        spec.depth *= 1.25;
    }
    if lower.contains("oak") {
        spec.wood_idx = 0;
    } else if lower.contains("walnut") || lower.contains("dark wood") {
        spec.wood_idx = 1;
    } else if lower.contains("pine") || lower.contains("light wood") {
        spec.wood_idx = 2;
    } else if lower.contains("mahogany") || lower.contains("red wood") {
        spec.wood_idx = 3;
    } else if lower.contains("ash") || lower.contains("weathered") {
        spec.wood_idx = 4;
    }
    if lower.contains("gold") || lower.contains("brass") {
        spec.accent_idx = 1;
    } else if lower.contains("iron") || lower.contains("black") {
        spec.accent_idx = 0;
    } else if lower.contains("silver") || lower.contains("steel") {
        spec.accent_idx = 2;
    }
    if lower.contains("cushion") || lower.contains("padded") {
        spec.has_cushion = true;
    } else if lower.contains("no cushion") || lower.contains("remove cushion") {
        spec.has_cushion = false;
    }
    let (w, d, h, sp) = clamp_dims_for_category(spec.category, spec.width, spec.depth, spec.height, spec.splay_deg);
    spec.width = w;
    spec.depth = d;
    spec.height = h;
    spec.splay_deg = sp;
}

fn apply_character_delta(spec: &mut CharacterSpec, edit_prompt: &str) {
    let lower = edit_prompt.to_lowercase();
    if lower.contains("massive") || lower.contains("heavy") || lower.contains("colossal") {
        spec.build_idx = 2;
    } else if lower.contains("slim") || lower.contains("agile") || lower.contains("lean") {
        spec.build_idx = 0;
    } else if lower.contains("standard") || lower.contains("medium") {
        spec.build_idx = 1;
    }

    if spec.archetype_idx == 0 {
        if lower.contains("gold") || lower.contains("royal") {
            spec.primary_mat_idx = 1;
        } else if lower.contains("obsidian") || lower.contains("dark") || lower.contains("black") {
            spec.primary_mat_idx = 2;
        } else if lower.contains("bronze") || lower.contains("copper") {
            spec.primary_mat_idx = 3;
        } else if lower.contains("emerald") || lower.contains("mithril") {
            spec.primary_mat_idx = 4;
        } else if lower.contains("steel") || lower.contains("silver") {
            spec.primary_mat_idx = 0;
        }

        if lower.contains("greatsword") || lower.contains("tower shield") {
            spec.gear_idx = 1;
        } else if lower.contains("no shield") || lower.contains("shortblade") || lower.contains("scout") {
            spec.gear_idx = 2;
        } else if lower.contains("broadsword") || lower.contains("kite shield") {
            spec.gear_idx = 0;
        }
    } else {
        if lower.contains("white") || lower.contains("arctic") || lower.contains("frost") {
            spec.primary_mat_idx = 1;
        } else if lower.contains("black") || lower.contains("shadow") || lower.contains("obsidian") {
            spec.primary_mat_idx = 2;
        } else if lower.contains("brown") || lower.contains("timber") {
            spec.primary_mat_idx = 3;
        } else if lower.contains("silver") {
            spec.primary_mat_idx = 4;
        }
        if lower.contains("mane") || lower.contains("alpha") {
            spec.gear_idx = 1;
        }
    }

    if lower.contains("faster") || lower.contains("swift") || lower.contains("furious") {
        spec.speed_mult = (spec.speed_mult * 1.25).clamp(0.65, 1.65);
        spec.swing_amp = (spec.swing_amp * 1.15).clamp(0.70, 1.45);
    } else if lower.contains("slower") || lower.contains("heavy") {
        spec.speed_mult = (spec.speed_mult * 0.82).clamp(0.65, 1.65);
    }
}

fn apply_world_delta(spec: &mut WorldSpec, edit_prompt: &str) {
    let lower = edit_prompt.to_lowercase();
    if lower.contains("grand") || lower.contains("citadel") || lower.contains("expand") {
        spec.scale_idx = 2;
    } else if lower.contains("small") || lower.contains("compact") {
        spec.scale_idx = 0;
    }

    if lower.contains("gold") || lower.contains("royal") {
        spec.knight_theme_idx = 1;
    } else if lower.contains("obsidian") || lower.contains("dark") || lower.contains("shadow") {
        spec.knight_theme_idx = 2;
    } else if lower.contains("emerald") || lower.contains("mithril") {
        spec.knight_theme_idx = 3;
    } else if lower.contains("steel") || lower.contains("iron") {
        spec.knight_theme_idx = 0;
    }

    if lower.contains("white") || lower.contains("arctic") || lower.contains("frost") {
        spec.wolf_theme_idx = 1;
    } else if lower.contains("black") || lower.contains("shadow") {
        spec.wolf_theme_idx = 2;
    } else if lower.contains("brown") || lower.contains("timber") {
        spec.wolf_theme_idx = 3;
    }

    spec.n_tables = parse_delta_count(edit_prompt, &["table", "tables"], spec.n_tables, 3);
    spec.n_chairs = parse_delta_count(edit_prompt, &["chair", "chairs"], spec.n_chairs, 8);
    spec.n_chests = parse_delta_count(edit_prompt, &["chest", "chests"], spec.n_chests, 5);
    spec.n_barrels = parse_delta_count(edit_prompt, &["barrel", "barrels"], spec.n_barrels, 6);
    spec.n_knights = parse_delta_count(edit_prompt, &["knight", "knights", "guard", "guards", "paladin", "paladins"], spec.n_knights, 8);
    spec.n_wolves = parse_delta_count(edit_prompt, &["wolf", "wolves", "hound", "hounds"], spec.n_wolves, 6);
}

pub fn edit_existing_asset(source_name: &str, edit_prompt: &str, out_name: &str) -> Result<(), String> {
    let mut state = load_asset_state(source_name)?;
    println!("Editing '{}' with instruction: \"{}\"", source_name, edit_prompt);

    match &mut state {
        SavedAssetState::Prop { prompt, spec } => {
            apply_prop_delta(spec, edit_prompt);
            *prompt = format!("{} | edit: {}", prompt, edit_prompt);
            println!("Updated Neural Prop Spec: {:?}", spec);

            let mut plan = spec_to_scene_plan(spec, out_name);
            let outputs = OutputPaths {
                blend_path: format!("generated/{}.blend", out_name),
                glb_path: format!("generated/{}.glb", out_name),
                preview_path: format!("generated/{}.png", out_name),
            };
            let (res, _) = validator::build_and_validate_with_profile(
                out_name,
                &mut plan,
                outputs,
                crate::schema::ExportProfile::ProductionBaked,
            )?;
            println!("Edited Prop Validated | Parts: {} | Output: generated/{}.glb", res.part_diagnostics.len(), out_name);
        }
        SavedAssetState::Character { prompt, spec } => {
            apply_character_delta(spec, edit_prompt);
            *prompt = format!("{} | edit: {}", prompt, edit_prompt);
            println!("Updated Neural Character Spec: {:?}", spec);

            let (mut plan, rig, clips) = if spec.archetype_idx == 1 {
                let (p, r) = build_dire_wolf_from_spec(out_name, spec);
                (p, r, wolf_clips_from_spec(spec))
            } else {
                let (p, r) = build_armored_knight_from_spec(out_name, spec);
                (p, r, knight_clips_from_spec(spec))
            };
            structural::validate_structural(&plan)?;
            spatial::resolve_scene_constraints(&mut plan)?;

            let req = RigBridgeRequest {
                protocol_version: 1,
                request_id: out_name.into(),
                fps: 24,
                output_paths: OutputPaths {
                    blend_path: format!("generated/{}.blend", out_name),
                    glb_path: format!("generated/{}.glb", out_name),
                    preview_path: format!("generated/{}.png", out_name),
                },
                plan,
                rig,
                clips,
            };
            let res = crate::bridge::execute_rigged_character(&req)?;
            if res.status != "success" {
                return Err(res.error.map(|e| e.message).unwrap_or_else(|| "Character edit failed".into()));
            }
            export_check::validate_exports(&req.output_paths)?;
            println!("Edited Character Validated | Speed: {:.2}x | Output: generated/{}.glb", spec.speed_mult, out_name);
        }
        SavedAssetState::World { prompt, spec } => {
            apply_world_delta(spec, edit_prompt);
            *prompt = format!("{} | edit: {}", prompt, edit_prompt);
            println!("Updated Neural World Spec: {:?}", spec);

            let is_castle = spec.archetype_idx == 0;
            let (base_env, mut footprints) = if is_castle {
                build_castle_environment_with_spec("", spec, "checkpoints/v2", out_name)?
            } else {
                build_house_environment_with_spec("", spec, "checkpoints/v2", out_name)?
            };

            let half = if spec.scale_idx == 2 { 7.0 } else if spec.scale_idx == 0 { 4.75 } else { 5.75 };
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
                ]
            } else {
                vec![(-0.45, -1.55, 15.0, "Idle"), (-1.85, -2.85, 35.0, "Attack")]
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
                vec![(0.75, -2.05, -30.0, "Walk"), (0.15, -3.15, 0.0, "Walk")]
            };

            let mut characters = Vec::new();
            for i in 0..spec.n_knights {
                for &(cx, cy, yaw, clip) in &knight_slots {
                    let cand = Footprint2D { cx, cy, hx: 0.42, hy: 0.42 };
                    if footprints.iter().any(|fp| fp.overlaps(&cand, 0.12)) {
                        continue;
                    }
                    footprints.push(cand);
                    let kspec = knight_spec_for_theme(spec.knight_theme_idx, i);
                    characters.push(spawn_knight(&format!("Knight_Guard_{}", i + 1), [cx, cy, 0.0], yaw, clip, &kspec)?);
                    break;
                }
            }
            for i in 0..spec.n_wolves {
                for &(cx, cy, yaw, clip) in &wolf_slots {
                    let cand = Footprint2D { cx, cy, hx: 0.55, hy: 0.55 };
                    if footprints.iter().any(|fp| fp.overlaps(&cand, 0.12)) {
                        continue;
                    }
                    footprints.push(cand);
                    let wspec_char = wolf_spec_for_theme(spec.wolf_theme_idx, i);
                    characters.push(spawn_wolf(&format!("Dire_Wolf_{}", i + 1), [cx, cy, 0.0], yaw, clip, &wspec_char)?);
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
                return Err(res.error.map(|e| e.message).unwrap_or_else(|| "World edit failed".into()));
            }
            export_check::validate_exports(&req.output_paths)?;

            let total_verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
            let total_faces: usize = res.part_diagnostics.iter().map(|d| d.face_count).sum();
            let manifest = EngineWorldManifest {
                schema_version: 1,
                world_name: out_name.into(),
                archetype: if is_castle { "Populated Medieval Castle".into() } else { "Populated Cottage Homestead".into() },
                prompt: prompt.clone(),
                export_files: vec![
                    format!("generated/{}.glb", out_name),
                    format!("generated/{}_colliders.glb", out_name),
                    format!("generated/{}.blend", out_name),
                ],
                total_vertices: total_verts,
                total_faces,
                modules: req.modules.iter().map(|m| EngineManifestModule {
                    name: m.instance_name.clone(),
                    position: m.world_position,
                    yaw_deg: m.yaw_deg,
                    part_count: m.plan.parts.len(),
                }).collect(),
                props: req.props.iter().map(|p| EngineManifestProp {
                    name: p.instance_name.clone(),
                    category: format!("{:?}", p.plan.category),
                    position: p.world_position,
                    yaw_deg: p.yaw_deg,
                }).collect(),
                characters: req.characters.iter().map(|c| EngineManifestCharacter {
                    name: c.instance_name.clone(),
                    archetype: if c.instance_name.contains("Wolf") { "QuadrupedDireWolf".into() } else { "HumanoidArmoredKnight".into() },
                    position: c.world_position,
                    yaw_deg: c.yaw_deg,
                    bone_count: c.rig.bones.len(),
                    default_clip: c.hero_clip.clone(),
                    clips: c.clips.iter().map(|cl| EngineManifestClip {
                        name: cl.name.clone(),
                        frame_start: cl.frame_start,
                        frame_end: cl.frame_end,
                    }).collect(),
                }).collect(),
            };
            let manifest_path = format!("generated/{}_manifest.json", out_name);
            fs::write(&manifest_path, serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;

            println!(
                "Edited World Validated | Modules: {} | Props: {} | Characters: {} | Verts: {} | Output: generated/{}.glb",
                req.modules.len(),
                req.props.len(),
                req.characters.len(),
                total_verts,
                out_name
            );
        }
    }
    save_asset_state(out_name, &state)?;
    Ok(())
}
