mod bridge;
mod compiler;
mod planner;
mod schema;
mod spatial;
mod validator;

use schema::*;
use std::time::Instant;

fn run_acceptance_test(label: &str, category: ObjectCategory) {
    let start = Instant::now();
    let mut plan = planner::build_acceptance_prototype(category);
    let outputs = OutputPaths {
        blend_path: format!("generated/{}.blend", label),
        glb_path: format!("generated/{}.glb", label),
        preview_path: format!("generated/{}.png", label),
    };

    match validator::build_and_validate(label, &mut plan, outputs) {
        Ok((res, repairs)) => {
            let verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
            println!(
                "[{}] VALIDATED (4/4 stages) | Verts: {} | Repairs: {} | Time: {:?}",
                label,
                verts,
                repairs.len(),
                start.elapsed()
            );
        }
        Err(e) => eprintln!("[{}] FAILED: {}", label, e),
    }
}

fn main() {
    run_acceptance_test("test_01_chair", ObjectCategory::Chair);
    run_acceptance_test("test_02_table", ObjectCategory::Table);
    run_acceptance_test("test_03_cabinet", ObjectCategory::Cabinet);
}