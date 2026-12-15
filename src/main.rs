mod bridge;
mod compiler;
mod dataset;
mod neural;
mod planner;
mod schema;
mod spatial;
mod validator;

use schema::{ObjectCategory, OutputPaths};
use std::env;
use std::time::Instant;

fn run_acceptance_suite() {
    for (label, cat) in [
        ("test_01_chair", ObjectCategory::Chair),
        ("test_02_table", ObjectCategory::Table),
        ("test_03_cabinet", ObjectCategory::Cabinet),
    ] {
        let mut plan = planner::build_acceptance_prototype(cat);
        let outputs = OutputPaths {
            blend_path: format!("generated/{}.blend", label),
            glb_path: format!("generated/{}.glb", label),
            preview_path: format!("generated/{}.png", label),
        };
        match validator::build_and_validate(label, &mut plan, outputs) {
            Ok((res, _)) => println!("[{}] PASS ({} parts)", label, res.part_diagnostics.len()),
            Err(e) => eprintln!("[{}] FAIL: {}", label, e),
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("train_and_demo");

    match mode {
        "acceptance" => run_acceptance_suite(),
        "dataset" => {
            if let Err(e) = dataset::generate_synthetic_dataset(5_000, 2026_12_15, "datasets/v1") {
                eprintln!("Dataset Error: {}", e);
            }
        }
        "train" => {
            let start = Instant::now();
            if let Err(e) = neural::trainer::train_and_evaluate("datasets/v1", "checkpoints/v1") {
                eprintln!("Training Error: {}", e);
            } else {
                println!("Training completed in {:?}", start.elapsed());
            }
        }
        "generate" => {
            let prompt = args.get(2).map(|s| s.as_str())
                .unwrap_or("a compact walnut chair with a sandwool padded cushion and curved backrest");
            if let Err(e) = neural::inference::generate_3d_from_prompt(prompt, "checkpoints/v1", "ai_generated_asset") {
                eprintln!("Generation Error: {}", e);
            }
        }
        _ => {
            let start = Instant::now();
            if let Err(e) = neural::trainer::train_and_evaluate("datasets/v1", "checkpoints/v1") {
                eprintln!("Training Error: {}", e);
                return;
            }
            println!("Training completed in {:?}\n", start.elapsed());

            let demo_prompt = "a wide walnut wooden storage cabinet with two doors and warmbrass handles";
            if let Err(e) = neural::inference::generate_3d_from_prompt(demo_prompt, "checkpoints/v1", "ai_demo_cabinet") {
                eprintln!("Generation Error: {}", e);
            }
        }
    }
}