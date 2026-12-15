use super::ablation::SplitEvalResult;
use serde::Serialize;
use std::fs;

#[derive(Serialize)]
pub struct BenchmarkReport {
    pub system_name: String,
    pub architecture: String,
    pub total_evaluated_samples: usize,
    pub splits: Vec<SplitEvalResult>,
}

pub fn write_and_print_report(results: Vec<SplitEvalResult>, out_dir: &str) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let total: usize = results.iter().map(|r| r.sample_count).sum();

    let report = BenchmarkReport {
        system_name: "NeuroForge-3D v2.1".to_string(),
        architecture: "Pure-Rust Burn Neural Planner + Trigonometric Spatial Reasoner + 4-Stage Validator".to_string(),
        total_evaluated_samples: total,
        splits: results.clone(),
    };

    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    let json_path = format!("{}/benchmark_report.json", out_dir);
    fs::write(&json_path, json).map_err(|e| e.to_string())?;

    println!("\n=== NeuroForge-3D v2.1 Quantitative Ablation & OOD Benchmark (n = {}) ===\n", total);
    println!(
        "| {:<10} | {:>5} | {:>8} | {:>8} | {:>8} | {:>11} | {:>13} | {:>15} | {:>9} |",
        "Split", "N", "Cat Acc", "Wood Acc", "Dim MAE", "Pure Neural", "Solver Only", "Neuro-Symbolic", "ms/Asset"
    );
    println!("|------------|-------|----------|----------|----------|-------------|---------------|-----------------|-----------|");

    let mut md = String::from(
        "# NeuroForge-3D v2.1 — Ablation & OOD Generalization Benchmark\n\n\
         | Split | Samples | Category Acc | Wood Acc | Dim MAE | Pure Neural Pass | Solver-Only Pass | Full Neuro-Symbolic Pass | Latency |\n\
         | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |\n",
    );

    for r in &results {
        println!(
            "| {:<10} | {:>5} | {:>7.1}% | {:>7.1}% | {:>5.2} cm | {:>10.1}% | {:>12.1}% | {:>14.1}% | {:>6.3} ms |",
            r.split_name,
            r.sample_count,
            r.category_acc_pct,
            r.wood_acc_pct,
            r.dim_mae_cm,
            r.pure_neural_pass_pct,
            r.unclamped_solver_pass_pct,
            r.neuro_symbolic_pass_pct,
            r.avg_latency_ms,
        );
        md.push_str(&format!(
            "| `{}` | {} | {:.1}% | {:.1}% | {:.2} cm | {:.1}% | {:.1}% | **{:.1}%** | {:.3} ms |\n",
            r.split_name,
            r.sample_count,
            r.category_acc_pct,
            r.wood_acc_pct,
            r.dim_mae_cm,
            r.pure_neural_pass_pct,
            r.unclamped_solver_pass_pct,
            r.neuro_symbolic_pass_pct,
            r.avg_latency_ms,
        ));
    }

    let md_path = format!("{}/benchmark_summary.md", out_dir);
    fs::write(&md_path, md).map_err(|e| e.to_string())?;
    println!("\nSaved structured reports to:\n  - {}\n  - {}", json_path, md_path);
    Ok(())
}