mod bridge;
mod compiler;
mod planner;
mod schema;
mod spatial;

use schema::*;
use std::time::Instant;

fn run_prototype(label: &str, category: ObjectCategory) {
    let start = Instant::now();
    let mut plan = planner::build_acceptance_prototype(category);

    if let Err(e) = spatial::resolve_scene_constraints(&mut plan) {
        eprintln!("[{}] Spatial Error: {}", label, e);
        return;
    }

    let request = BridgeRequest {
        protocol_version: 1,
        request_id: label.to_string(),
        mode: ExecutionMode::Headless,
        export_profile: ExportProfile::PrototypeEngineImportable,
        complexity_budget: ComplexityBudget::default(),
        output_paths: OutputPaths {
            blend_path: format!("generated/{}.blend", label),
            glb_path: format!("generated/{}.glb", label),
            preview_path: format!("generated/{}.png", label),
        },
        scene_plan: plan,
    };

    if let Err(e) = compiler::enforce_budget(&request) {
        eprintln!("[{}] Compiler Error: {}", label, e);
        return;
    }

    match bridge::execute_headless(&request) {
        Ok(res) => {
            let total_verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
            let non_manifold: usize = res.part_diagnostics.iter().map(|d| d.non_manifold_edges).sum();
            println!(
                "[{}] Status: {} | Verts: {} | Non-manifold: {} | Time: {:?}",
                label,
                res.status,
                total_verts,
                non_manifold,
                start.elapsed()
            );
        }
        Err(e) => eprintln!("[{}] Bridge Error: {}", label, e),
    }
}

fn main() {
    run_prototype("test_01_chair", ObjectCategory::Chair);
    run_prototype("test_02_table", ObjectCategory::Table);
    run_prototype("test_03_cabinet", ObjectCategory::Cabinet);
}