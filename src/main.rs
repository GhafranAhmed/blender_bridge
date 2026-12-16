mod bridge;
mod compiler;
mod dataset;
mod env;
mod eval;
mod neural;
mod planner;
mod rig;
mod schema;
mod spatial;
mod validator;

use dataset::parametric::{spec_to_scene_plan, AssetSpec, PartPrimitive};
use schema::{ObjectCategory, OutputPaths};
use std::time::Instant;

fn run_acceptance_suite() {
    let mut passed = 0usize;
    let total = ObjectCategory::ALL.len() * 3;

    for cat in ObjectCategory::ALL {
        for variant_idx in 0..3 {
            let label = format!("accept_{:?}_v{}", cat, variant_idx).to_lowercase();
            let spec = AssetSpec {
                category: cat,
                variant_idx,
                shelf_count: 3,
                wood_idx: variant_idx % 5,
                accent_idx: variant_idx % 3,
                width: match cat {
                    ObjectCategory::Table => 1.30,
                    ObjectCategory::Cabinet | ObjectCategory::Shelf | ObjectCategory::Chest => 0.82,
                    ObjectCategory::Crate => 0.56,
                    ObjectCategory::Barrel => 0.50,
                    ObjectCategory::Chair => 0.52,
                    ObjectCategory::Lamp => 0.36,
                    _ => 0.26,
                },
                depth: match cat {
                    ObjectCategory::Table => 0.78,
                    ObjectCategory::Chair => 0.46,
                    ObjectCategory::Cabinet | ObjectCategory::Shelf | ObjectCategory::Chest => 0.42,
                    ObjectCategory::Barrel => 0.50,
                    _ => 0.28,
                },
                height: match cat {
                    ObjectCategory::Chair => 0.45,
                    ObjectCategory::Table => if variant_idx == 1 { 0.46 } else { 0.75 },
                    ObjectCategory::Cabinet | ObjectCategory::Shelf => 1.18,
                    ObjectCategory::Chest => 0.54,
                    ObjectCategory::Crate => 0.40,
                    ObjectCategory::Barrel => 0.76,
                    ObjectCategory::Lamp => if variant_idx == 1 { 1.35 } else { 0.46 },
                    ObjectCategory::Lantern => 0.36,
                    ObjectCategory::Tool => 0.58,
                    ObjectCategory::Prop => 0.65,
                },
                splay_deg: 5.5,
                has_cushion: true,
                base_prim: match cat {
                    ObjectCategory::Barrel | ObjectCategory::Lamp => PartPrimitive::Cylinder,
                    _ => PartPrimitive::Block,
                },
                body_prim: match cat {
                    ObjectCategory::Barrel => {
                        if variant_idx == 1 {
                            PartPrimitive::HollowCylinder
                        } else {
                            PartPrimitive::Cylinder
                        }
                    }
                    ObjectCategory::Lamp => {
                        if variant_idx == 2 {
                            PartPrimitive::Block
                        } else {
                            PartPrimitive::Cylinder
                        }
                    }
                    ObjectCategory::Tool => {
                        if variant_idx == 0 {
                            PartPrimitive::Cylinder
                        } else {
                            PartPrimitive::Block
                        }
                    }
                    _ => PartPrimitive::Block,
                },
                top_prim: match cat {
                    ObjectCategory::Barrel => PartPrimitive::Cylinder,
                    ObjectCategory::Lamp => PartPrimitive::HollowCylinder,
                    ObjectCategory::Lantern => PartPrimitive::Cone,
                    _ => PartPrimitive::Block,
                },
            };

            let mut plan = spec_to_scene_plan(&spec, &label);
            let outputs = OutputPaths {
                blend_path: format!("generated/{}.blend", label),
                glb_path: format!("generated/{}.glb", label),
                preview_path: format!("generated/{}.png", label),
            };
            match validator::build_and_validate(&label, &mut plan, outputs) {
                Ok((res, _)) => {
                    passed += 1;
                    println!("[{:02}/{}] {} PASS ({} parts)", passed, total, label, res.part_diagnostics.len());
                }
                Err(e) => eprintln!("[FAIL] {}: {}", label, e),
            }
        }
    }
    println!("\nAcceptance Gate Summary: {}/{} architectures validated in Blender.", passed, total);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("eval");

    match mode {
        "acceptance" => run_acceptance_suite(),
        "dataset" => match dataset::generate_synthetic_dataset(15_000, 2026_12_16, "datasets/v2") {
            Ok(m) => println!("Generated {} validated samples across 33 architectures.", m.total_valid_samples),
            Err(e) => eprintln!("Dataset Error: {}", e),
        },
        "train" => {
            let start = Instant::now();
            if let Err(e) = neural::trainer::train_and_evaluate("datasets/v2", "checkpoints/v2") {
                eprintln!("Training Error: {}", e);
            } else {
                println!("Training completed in {:?}", start.elapsed());
            }
        }
        "train-char" => {
            let start = Instant::now();
            if let Err(e) = crate::rig::neural::train_character_model("checkpoints/char_v1") {
                eprintln!("Character Training Error: {}", e);
            } else {
                println!("Character Neural Model trained in {:?}", start.elapsed());
            }
        }
        "train-world" => {
            let start = Instant::now();
            if let Err(e) = crate::env::neural::train_world_model("checkpoints/world_v1") {
                eprintln!("World Training Error: {}", e);
            } else {
                println!("World Spatial Neural Model trained in {:?}", start.elapsed());
            }
        }
        "generate" => {
            let prompt = args.get(2).map(|s| s.as_str())
                .unwrap_or("a medium walnut arched-lid treasure chest with warmbrass lock");
            let out_name = args.get(3).map(|s| s.as_str()).unwrap_or("ai_generated_asset");
            if let Err(e) = neural::inference::generate_3d_from_prompt(prompt, "checkpoints/v2", out_name) {
                eprintln!("Generation Error: {}", e);
            }
        }
        "env" => {
            let prompt = args.get(2).map(|s| s.as_str())
                .unwrap_or("a grand medieval stone castle with watchtowers, gatehouse, inner keep and furnished courtyard");
            let out_name = args.get(3).map(|s| s.as_str()).unwrap_or("medieval_castle");
            if let Err(e) = crate::env::generate_environment_from_prompt(prompt, "checkpoints/v2", out_name) {
                eprintln!("Environment Error: {}", e);
            }
        }
        "rig" => {
            let prompt = args.get(2).map(|s| s.as_str())
                .unwrap_or("an armored medieval knight warrior with broadsword and shield");
            let out_name = args.get(3).map(|s| s.as_str()).unwrap_or("rigged_knight");
            if let Err(e) = crate::rig::generate_rigged_character_from_prompt(prompt, out_name) {
                eprintln!("Rigging Error: {}", e);
            }
        }
        "world" => {
            let prompt = args.get(2).map(|s| s.as_str())
                .unwrap_or("a grand medieval stone castle populated with knight guards, dire wolf and furnished courtyard");
            let out_name = args.get(3).map(|s| s.as_str()).unwrap_or("living_castle_world");
            if let Err(e) = crate::env::generate_living_world_from_prompt(prompt, "checkpoints/v2", out_name) {
                eprintln!("World Error: {}", e);
            }
        }
        "export-fbx" => {
            let asset_name = args.get(2).map(|s| s.as_str()).unwrap_or("custom_castle_world");
            match crate::bridge::export_approved_fbx(asset_name) {
                Ok(files) => println!("Approved FBX Exported: {:?}", files),
                Err(e) => eprintln!("FBX Export Error: {}", e),
            }
        }
        "edit" => {
         let source_name = args.get(2).map(|s| s.as_str()).unwrap_or("royal_banquet_citadel");
         let edit_prompt = args
             .get(3)
             .map(|s| s.as_str())
             .unwrap_or("change knights to obsidian dark and add 2 more wolves");
         let out_name = args.get(4).map(|s| s.as_str()).unwrap_or(source_name);
         if let Err(e) = crate::compiler::editor::edit_existing_asset(source_name, edit_prompt, out_name) {
             eprintln!("Edit Error: {}", e);
         }
        }
        "eval" | _ => {
            if let Err(e) = eval::run_full_benchmark("datasets/v2", "checkpoints/v2", "results") {
                eprintln!("Benchmark Error: {}", e);
            }
        }
    }
}