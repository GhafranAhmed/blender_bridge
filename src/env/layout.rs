use super::modules;
use crate::dataset::parametric::spec_to_scene_plan;
use crate::neural::inference::predict_spec;
use crate::schema::{OutputPaths, ScenePlan};
use crate::spatial;
use crate::validator::{export_check, semantic, structural};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacedScenePlan {
    pub instance_name: String,
    pub world_position: [f32; 3],
    pub yaw_deg: f32,
    pub plan: ScenePlan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentBridgeRequest {
    pub protocol_version: u32,
    pub request_id: String,
    pub output_paths: OutputPaths,
    pub modules: Vec<PlacedScenePlan>,
    pub props: Vec<PlacedScenePlan>,
}

#[derive(Debug, Clone, Copy)]
pub struct Footprint2D {
    pub cx: f32,
    pub cy: f32,
    pub hx: f32,
    pub hy: f32,
}

impl Footprint2D {
    pub fn overlaps(&self, other: &Footprint2D, clearance: f32) -> bool {
        (self.cx - other.cx).abs() < (self.hx + other.hx + clearance)
            && (self.cy - other.cy).abs() < (self.hy + other.hy + clearance)
    }
}

pub fn extract_entity_count(prompt: &str, keywords: &[&str], default_count: usize, max_count: usize) -> usize {
    let tokens: Vec<String> = prompt
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();

    for (i, tok) in tokens.iter().enumerate() {
        if keywords.iter().any(|k| tok == k) {
            if i > 0 {
                if let Ok(n) = tokens[i - 1].parse::<usize>() {
                    return n.min(max_count);
                }
                let word_num = match tokens[i - 1].as_str() {
                    "zero" | "no" => Some(0),
                    "one" | "a" | "an" => Some(1),
                    "two" | "pair" => Some(2),
                    "three" => Some(3),
                    "four" => Some(4),
                    "five" => Some(5),
                    "six" => Some(6),
                    "eight" => Some(8),
                    _ => None,
                };
                if let Some(n) = word_num {
                    return n.min(max_count);
                }
            }
            if i > 1 {
                if let Ok(n) = tokens[i - 2].parse::<usize>() {
                    return n.min(max_count);
                }
            }
        }
    }
    default_count.min(max_count)
}

fn validate_module_plan(plan: &mut ScenePlan) -> Result<(), String> {
    structural::validate_structural(plan)?;
    spatial::resolve_scene_constraints(plan)?;
    Ok(())
}

fn generate_ai_prop_plan(prompt: &str, ckpt_dir: &str, inst_name: &str) -> Result<ScenePlan, String> {
    let spec = predict_spec(prompt, ckpt_dir)?;
    let mut plan = spec_to_scene_plan(&spec, inst_name);
    structural::validate_structural(&plan)?;
    spatial::resolve_scene_constraints(&mut plan)?;
    semantic::validate_semantic(&plan)?;
    Ok(plan)
}

fn populate_dynamic_props(
    prompt: &str,
    ckpt_dir: &str,
    is_castle: bool,
    half: f32,
    keep_y: f32,
    footprints: &mut Vec<Footprint2D>,
) -> Result<Vec<PlacedScenePlan>, String> {
    let n_tables = extract_entity_count(prompt, &["table", "tables"], 1, 4);
    let n_chairs = extract_entity_count(prompt, &["chair", "chairs"], n_tables * 2, 8);
    let n_chests = extract_entity_count(prompt, &["chest", "chests"], 1, 6);
    let n_barrels = extract_entity_count(prompt, &["barrel", "barrels"], if is_castle { 2 } else { 1 }, 8);
    let n_crates = extract_entity_count(prompt, &["crate", "crates"], 1, 6);

    let mut candidate_slots: Vec<(f32, f32, f32)> = if is_castle {
        vec![
            (-1.6, -0.6, 0.0),
            (-1.6, -1.45, 0.0),
            (-1.6, 0.25, 180.0),
            (1.85, keep_y, -35.0),
            (2.45, -0.85, 0.0),
            (3.05, -0.35, 25.0),
            (2.40, -1.65, 15.0),
            (-3.2, -1.8, 30.0),
            (-3.4, 0.4, -20.0),
            (1.4, -2.4, 10.0),
            (3.1, 1.8, -45.0),
            (-2.8, -3.1, 45.0),
            (0.0, 0.8, 0.0),
            (2.8, -2.9, -15.0),
        ]
    } else {
        vec![
            (-1.9, -1.6, 0.0),
            (-2.65, -1.6, -90.0),
            (-1.15, -1.6, 90.0),
            (1.85, -1.95, -15.0),
            (2.35, -1.15, 0.0),
            (2.95, -1.35, 20.0),
            (-2.4, -2.7, 30.0),
            (0.4, -2.6, -10.0),
            (2.6, -2.6, 40.0),
            (-0.9, -2.7, 15.0),
        ]
    };

    let mut props = Vec::new();

    if is_castle {
        for (lname, lx) in [("Gate_Lantern_L", -1.65), ("Gate_Lantern_R", 1.65)] {
            let ly = -half + 1.15;
            let cand = Footprint2D { cx: lx, cy: ly, hx: 0.24, hy: 0.24 };
            if !footprints.iter().any(|fp| fp.overlaps(&cand, 0.06)) {
                let plan = generate_ai_prop_plan("a wrought iron hanging lantern with glass", ckpt_dir, lname)?;
                footprints.push(cand);
                props.push(PlacedScenePlan {
                    instance_name: lname.into(),
                    world_position: [lx, ly, 0.0],
                    yaw_deg: 0.0,
                    plan,
                });
            }
        }
    }

    let mut place_batch = |prefix: &str, p_prompt: &str, count: usize, hx: f32, hy: f32| -> Result<(), String> {
        let mut placed = 0;
        let mut idx = 0;
        while placed < count && idx < candidate_slots.len() {
            let (px, py, yaw) = candidate_slots[idx];
            idx += 1;
            let cand = Footprint2D { cx: px, cy: py, hx, hy };
            if footprints.iter().any(|fp| fp.overlaps(&cand, 0.10)) {
                continue;
            }
            let inst_name = format!("{}_{}", prefix, placed + 1);
            let plan = generate_ai_prop_plan(p_prompt, ckpt_dir, &inst_name)?;
            footprints.push(cand);
            props.push(PlacedScenePlan {
                instance_name: inst_name,
                world_position: [px, py, 0.0],
                yaw_deg: yaw,
                plan,
            });
            placed += 1;
        }
        candidate_slots.retain(|(sx, sy, _)| {
            !footprints.iter().any(|fp| fp.overlaps(&Footprint2D { cx: *sx, cy: *sy, hx: 0.2, hy: 0.2 }, 0.05))
        });
        Ok(())
    };

    place_batch("Dining_Table", "a large oak trestle dining table", n_tables, 0.90, 0.55)?;
    place_batch("Wooden_Chair", "a rustic oak wooden dining chair", n_chairs, 0.34, 0.34)?;
    place_batch("Treasure_Chest", "a medium walnut arched-lid treasure chest with warmbrass lock", n_chests, 0.52, 0.34)?;
    place_batch("Oak_Barrel", "a sturdy oak tavern barrel with darkiron hoops", n_barrels, 0.36, 0.36)?;
    place_batch("Storage_Crate", "a rustic pine slatted wooden storage crate", n_crates, 0.42, 0.38)?;

    Ok(props)
}

pub fn build_castle_environment_with_footprints(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<(EnvironmentBridgeRequest, Vec<Footprint2D>), String> {
    let lower = prompt.to_lowercase();
    let grand = lower.contains("grand") || lower.contains("fortress") || lower.contains("citadel");
    let span: f32 = if grand { 14.0 } else { 11.0 };
    let half = span * 0.5;
    let tower_r = if grand { 1.55 } else { 1.30 };
    let tower_h = if grand { 6.6 } else { 5.4 };
    let wall_h = if grand { 4.2 } else { 3.5 };
    let wall_t = 0.85;
    let wall_len = (span - tower_r * 1.75).max(4.0);

    let mut modules = Vec::new();
    let mut footprints = Vec::new();

    for (tname, sx, sy, spire) in [
        ("Tower_NW", -1.0, 1.0, true),
        ("Tower_NE", 1.0, 1.0, true),
        ("Tower_SW", -1.0, -1.0, false),
        ("Tower_SE", 1.0, -1.0, false),
    ] {
        let mut plan = modules::build_corner_tower(tname, tower_r, tower_h, spire);
        validate_module_plan(&mut plan)?;
        let (cx, cy) = (sx * half, sy * half);
        modules.push(PlacedScenePlan {
            instance_name: tname.into(),
            world_position: [cx, cy, 0.0],
            yaw_deg: 0.0,
            plan,
        });
        footprints.push(Footprint2D { cx, cy, hx: tower_r + 0.35, hy: tower_r + 0.35 });
    }

    let mut wall_n = modules::build_curtain_wall("Wall_North", wall_len, wall_h, wall_t);
    validate_module_plan(&mut wall_n)?;
    modules.push(PlacedScenePlan {
        instance_name: "Wall_North".into(),
        world_position: [0.0, half, 0.0],
        yaw_deg: 180.0,
        plan: wall_n,
    });
    footprints.push(Footprint2D { cx: 0.0, cy: half, hx: wall_len * 0.5, hy: wall_t * 0.70 });

    let mut wall_w = modules::build_curtain_wall("Wall_West", wall_len, wall_h, wall_t);
    validate_module_plan(&mut wall_w)?;
    modules.push(PlacedScenePlan {
        instance_name: "Wall_West".into(),
        world_position: [-half, 0.0, 0.0],
        yaw_deg: 90.0,
        plan: wall_w,
    });
    footprints.push(Footprint2D { cx: -half, cy: 0.0, hx: wall_t * 0.70, hy: wall_len * 0.5 });

    let mut wall_e = modules::build_curtain_wall("Wall_East", wall_len, wall_h, wall_t);
    validate_module_plan(&mut wall_e)?;
    modules.push(PlacedScenePlan {
        instance_name: "Wall_East".into(),
        world_position: [half, 0.0, 0.0],
        yaw_deg: -90.0,
        plan: wall_e,
    });
    footprints.push(Footprint2D { cx: half, cy: 0.0, hx: wall_t * 0.70, hy: wall_len * 0.5 });

    let gate_w = wall_len;
    let gate_d = 1.45;
    let mut gate = modules::build_gatehouse("South_Gatehouse", gate_w, gate_d, wall_h + 0.9);
    validate_module_plan(&mut gate)?;
    modules.push(PlacedScenePlan {
        instance_name: "South_Gatehouse".into(),
        world_position: [0.0, -half, 0.0],
        yaw_deg: 0.0,
        plan: gate,
    });
    footprints.push(Footprint2D { cx: 0.0, cy: -half, hx: gate_w * 0.5, hy: gate_d * 0.60 });
    // Keep main gate archway walkable
    footprints.push(Footprint2D { cx: 0.0, cy: -half + 1.4, hx: 1.25, hy: 1.25 });

    let keep_w = 4.2;
    let keep_d = 3.2;
    let keep_y = half - wall_t - keep_d * 0.5 - 0.55;
    let mut keep = modules::build_cottage_house("Inner_Keep", keep_w, keep_d, 2.75);
    validate_module_plan(&mut keep)?;
    modules.push(PlacedScenePlan {
        instance_name: "Inner_Keep".into(),
        world_position: [-1.1, keep_y, 0.0],
        yaw_deg: 0.0,
        plan: keep,
    });
    footprints.push(Footprint2D { cx: -1.1, cy: keep_y, hx: keep_w * 0.56, hy: keep_d * 0.56 });

    let mut stairs = modules::build_stone_staircase("Rampart_Stairs", 1.15, 2.8, wall_h, 9);
    validate_module_plan(&mut stairs)?;
    let stair_x = half - wall_t - 0.75;
    let stair_y = 1.6;
    modules.push(PlacedScenePlan {
        instance_name: "Rampart_Stairs".into(),
        world_position: [stair_x, stair_y, 0.0],
        yaw_deg: 0.0,
        plan: stairs,
    });
    footprints.push(Footprint2D { cx: stair_x, cy: stair_y, hx: 0.70, hy: 1.55 });

    let props = populate_dynamic_props(prompt, ckpt_dir, true, half, keep_y, &mut footprints)?;

    Ok((
        EnvironmentBridgeRequest {
            protocol_version: 1,
            request_id: out_name.into(),
            output_paths: OutputPaths {
                blend_path: format!("generated/{}.blend", out_name),
                glb_path: format!("generated/{}.glb", out_name),
                preview_path: format!("generated/{}.png", out_name),
            },
            modules,
            props,
        },
        footprints,
    ))
}

pub fn build_house_environment_with_footprints(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<(EnvironmentBridgeRequest, Vec<Footprint2D>), String> {
    let lower = prompt.to_lowercase();
    let manor = lower.contains("manor") || lower.contains("large") || lower.contains("villa");
    let w = if manor { 6.2 } else { 4.8 };
    let d = if manor { 4.6 } else { 3.6 };
    let wall_h = if manor { 3.1 } else { 2.7 };

    let mut modules = Vec::new();
    let mut footprints = Vec::new();

    let mut main_house = modules::build_cottage_house("Main_House", w, d, wall_h);
    validate_module_plan(&mut main_house)?;
    modules.push(PlacedScenePlan {
        instance_name: "Main_House".into(),
        world_position: [0.0, 1.2, 0.0],
        yaw_deg: 0.0,
        plan: main_house,
    });
    footprints.push(Footprint2D { cx: 0.0, cy: 1.2, hx: w * 0.56, hy: d * 0.56 });

    let mut wall_left = modules::build_curtain_wall("GardenWall_Left", 5.8, 1.15, 0.42);
    validate_module_plan(&mut wall_left)?;
    modules.push(PlacedScenePlan {
        instance_name: "GardenWall_Left".into(),
        world_position: [-4.2, 0.5, 0.0],
        yaw_deg: 90.0,
        plan: wall_left,
    });
    footprints.push(Footprint2D { cx: -4.2, cy: 0.5, hx: 0.35, hy: 3.0 });

    let mut wall_right = modules::build_curtain_wall("GardenWall_Right", 5.8, 1.15, 0.42);
    validate_module_plan(&mut wall_right)?;
    modules.push(PlacedScenePlan {
        instance_name: "GardenWall_Right".into(),
        world_position: [4.2, 0.5, 0.0],
        yaw_deg: -90.0,
        plan: wall_right,
    });
    footprints.push(Footprint2D { cx: 4.2, cy: 0.5, hx: 0.35, hy: 3.0 });

    let props = populate_dynamic_props(prompt, ckpt_dir, false, 3.8, 0.0, &mut footprints)?;

    Ok((
        EnvironmentBridgeRequest {
            protocol_version: 1,
            request_id: out_name.into(),
            output_paths: OutputPaths {
                blend_path: format!("generated/{}.blend", out_name),
                glb_path: format!("generated/{}.glb", out_name),
                preview_path: format!("generated/{}.png", out_name),
            },
            modules,
            props,
        },
        footprints,
    ))
}

pub fn build_castle_environment(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<EnvironmentBridgeRequest, String> {
    Ok(build_castle_environment_with_footprints(prompt, ckpt_dir, out_name)?.0)
}

pub fn build_house_environment(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<EnvironmentBridgeRequest, String> {
    Ok(build_house_environment_with_footprints(prompt, ckpt_dir, out_name)?.0)
}

pub fn generate_environment_from_prompt(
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

    let req = if is_castle {
        build_castle_environment(prompt, ckpt_dir, out_name)?
    } else {
        build_house_environment(prompt, ckpt_dir, out_name)?
    };

    let res = crate::bridge::execute_environment(&req)?;
    if res.status != "success" {
        return Err(
            res.error
                .map(|e| e.message)
                .unwrap_or_else(|| "Environment assembly failed".into()),
        );
    }

    export_check::validate_exports(&req.output_paths)?;
    let total_verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
    let glb_kb = std::fs::metadata(&req.output_paths.glb_path)
        .map(|m| m.len() / 1024)
        .unwrap_or(0);

    println!(
        "3D Environment Validated | Archetype: {} | Arch Modules: {} | AI Props: {} | Total Parts: {} | Verts: {} | GLB: {} KB | Time: {} ms | Preview: {}",
        if is_castle { "Medieval Castle" } else { "Timber-Framed House" },
        req.modules.len(),
        req.props.len(),
        res.part_diagnostics.len(),
        total_verts,
        glb_kb,
        res.execution_ms,
        req.output_paths.preview_path
    );
    Ok(())
}