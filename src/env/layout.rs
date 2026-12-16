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
struct Footprint2D {
    cx: f32,
    cy: f32,
    hx: f32,
    hy: f32,
}

impl Footprint2D {
    fn overlaps(&self, other: &Footprint2D, clearance: f32) -> bool {
        (self.cx - other.cx).abs() < (self.hx + other.hx + clearance)
            && (self.cy - other.cy).abs() < (self.hy + other.hy + clearance)
    }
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

pub fn build_castle_environment(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<EnvironmentBridgeRequest, String> {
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

    // 1. Four Corner Watchtowers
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
        footprints.push(Footprint2D { cx, cy, hx: tower_r + 0.3, hy: tower_r + 0.3 });
    }

    // 2. North, West, East Curtain Walls with Battlements
    let mut wall_n = modules::build_curtain_wall("Wall_North", wall_len, wall_h, wall_t);
    validate_module_plan(&mut wall_n)?;
    modules.push(PlacedScenePlan {
        instance_name: "Wall_North".into(),
        world_position: [0.0, half, 0.0],
        yaw_deg: 180.0,
        plan: wall_n,
    });
    footprints.push(Footprint2D { cx: 0.0, cy: half, hx: wall_len * 0.5, hy: wall_t * 0.65 });

    let mut wall_w = modules::build_curtain_wall("Wall_West", wall_len, wall_h, wall_t);
    validate_module_plan(&mut wall_w)?;
    modules.push(PlacedScenePlan {
        instance_name: "Wall_West".into(),
        world_position: [-half, 0.0, 0.0],
        yaw_deg: 90.0,
        plan: wall_w,
    });
    footprints.push(Footprint2D { cx: -half, cy: 0.0, hx: wall_t * 0.65, hy: wall_len * 0.5 });

    let mut wall_e = modules::build_curtain_wall("Wall_East", wall_len, wall_h, wall_t);
    validate_module_plan(&mut wall_e)?;
    modules.push(PlacedScenePlan {
        instance_name: "Wall_East".into(),
        world_position: [half, 0.0, 0.0],
        yaw_deg: -90.0,
        plan: wall_e,
    });
    footprints.push(Footprint2D { cx: half, cy: 0.0, hx: wall_t * 0.65, hy: wall_len * 0.5 });

    // 3. South Fortified Gatehouse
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
    footprints.push(Footprint2D { cx: 0.0, cy: -half, hx: gate_w * 0.5, hy: gate_d * 0.55 });

    // 4. Inner Keep Cottage + Rampart Stone Staircase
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
    footprints.push(Footprint2D { cx: -1.1, cy: keep_y, hx: keep_w * 0.55, hy: keep_d * 0.55 });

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
    footprints.push(Footprint2D { cx: stair_x, cy: stair_y, hx: 0.65, hy: 1.5 });

    // 5. AI-Generated Courtyard Furniture & Props (NeuroPlannerModel + 2D Footprint Solver)
    let prop_specs = [
        ("Courtyard_Table", "a large oak trestle dining table", -1.6, -0.6, 0.0, 0.95, 0.55),
        ("Courtyard_Chair_1", "a rustic oak wooden dining chair", -1.6, -1.35, 0.0, 0.35, 0.35),
        ("Courtyard_Chair_2", "a rustic oak wooden dining chair", -1.6, 0.15, 180.0, 0.35, 0.35),
        ("Treasure_Chest", "a medium walnut arched-lid treasure chest with warmbrass lock", 1.85, keep_y, -35.0, 0.55, 0.35),
        ("Supply_Barrel_1", "a sturdy oak tavern barrel with darkiron hoops", 2.4, -0.9, 0.0, 0.38, 0.38),
        ("Supply_Barrel_2", "a sturdy oak tavern barrel with darkiron hoops", 2.95, -0.4, 25.0, 0.38, 0.38),
        ("Supply_Crate", "a rustic pine slatted wooden storage crate", 2.35, -1.65, 15.0, 0.45, 0.40),
        ("Gate_Lantern_L", "a wrought iron hanging lantern with glass", -1.65, -half + 1.15, 0.0, 0.25, 0.25),
        ("Gate_Lantern_R", "a wrought iron hanging lantern with glass", 1.65, -half + 1.15, 0.0, 0.25, 0.25),
    ];

    let mut props = Vec::new();
    for (pname, p_prompt, px, py, yaw, hx, hy) in prop_specs {
        let candidate = Footprint2D { cx: px, cy: py, hx, hy };
        if footprints.iter().any(|fp| fp.overlaps(&candidate, 0.08)) {
            continue;
        }
        let plan = generate_ai_prop_plan(p_prompt, ckpt_dir, pname)?;
        footprints.push(candidate);
        props.push(PlacedScenePlan {
            instance_name: pname.into(),
            world_position: [px, py, 0.0],
            yaw_deg: yaw,
            plan,
        });
    }

    Ok(EnvironmentBridgeRequest {
        protocol_version: 1,
        request_id: out_name.into(),
        output_paths: OutputPaths {
            blend_path: format!("generated/{}.blend", out_name),
            glb_path: format!("generated/{}.glb", out_name),
            preview_path: format!("generated/{}.png", out_name),
        },
        modules,
        props,
    })
}

pub fn build_house_environment(
    prompt: &str,
    ckpt_dir: &str,
    out_name: &str,
) -> Result<EnvironmentBridgeRequest, String> {
    let lower = prompt.to_lowercase();
    let manor = lower.contains("manor") || lower.contains("large") || lower.contains("villa");
    let w = if manor { 6.2 } else { 4.8 };
    let d = if manor { 4.6 } else { 3.6 };
    let wall_h = if manor { 3.1 } else { 2.7 };

    let mut modules = Vec::new();
    let mut footprints = Vec::new();

    // 1. Main Timber-Framed Stone-Plinth House
    let mut main_house = modules::build_cottage_house("Main_House", w, d, wall_h);
    validate_module_plan(&mut main_house)?;
    modules.push(PlacedScenePlan {
        instance_name: "Main_House".into(),
        world_position: [0.0, 1.2, 0.0],
        yaw_deg: 0.0,
        plan: main_house,
    });
    footprints.push(Footprint2D { cx: 0.0, cy: 1.2, hx: w * 0.56, hy: d * 0.56 });

    // 2. Low Stone Courtyard Perimeter Walls
    let mut wall_left = modules::build_curtain_wall("GardenWall_Left", 5.8, 1.15, 0.42);
    validate_module_plan(&mut wall_left)?;
    modules.push(PlacedScenePlan {
        instance_name: "GardenWall_Left".into(),
        world_position: [-4.2, 0.5, 0.0],
        yaw_deg: 90.0,
        plan: wall_left,
    });
    footprints.push(Footprint2D { cx: -4.2, cy: 0.5, hx: 0.3, hy: 3.0 });

    let mut wall_right = modules::build_curtain_wall("GardenWall_Right", 5.8, 1.15, 0.42);
    validate_module_plan(&mut wall_right)?;
    modules.push(PlacedScenePlan {
        instance_name: "GardenWall_Right".into(),
        world_position: [4.2, 0.5, 0.0],
        yaw_deg: -90.0,
        plan: wall_right,
    });
    footprints.push(Footprint2D { cx: 4.2, cy: 0.5, hx: 0.3, hy: 3.0 });

    // 3. AI-Generated Exterior Yard Furniture & Props
    let prop_specs = [
        ("Patio_Table", "a medium oak round bistro dining table", -1.9, -1.6, 0.0, 0.65, 0.65),
        ("Patio_Chair_1", "a rustic oak wooden dining chair", -2.65, -1.6, -90.0, 0.35, 0.35),
        ("Patio_Chair_2", "a rustic oak wooden dining chair", -1.15, -1.6, 90.0, 0.35, 0.35),
        ("Porch_Barrel", "a sturdy oak tavern barrel with darkiron hoops", 2.2, -1.1, 0.0, 0.38, 0.38),
        ("Porch_Crate", "a rustic pine slatted wooden storage crate", 2.85, -1.25, 20.0, 0.42, 0.38),
        ("Porch_Chest", "a medium walnut treasure chest with warmbrass lock", 1.85, -1.95, -15.0, 0.55, 0.35),
    ];

    let mut props = Vec::new();
    for (pname, p_prompt, px, py, yaw, hx, hy) in prop_specs {
        let candidate = Footprint2D { cx: px, cy: py, hx, hy };
        if footprints.iter().any(|fp| fp.overlaps(&candidate, 0.08)) {
            continue;
        }
        let plan = generate_ai_prop_plan(p_prompt, ckpt_dir, pname)?;
        footprints.push(candidate);
        props.push(PlacedScenePlan {
            instance_name: pname.into(),
            world_position: [px, py, 0.0],
            yaw_deg: yaw,
            plan,
        });
    }

    Ok(EnvironmentBridgeRequest {
        protocol_version: 1,
        request_id: out_name.into(),
        output_paths: OutputPaths {
            blend_path: format!("generated/{}.blend", out_name),
            glb_path: format!("generated/{}.glb", out_name),
            preview_path: format!("generated/{}.png", out_name),
        },
        modules,
        props,
    })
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