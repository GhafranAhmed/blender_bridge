pub mod ablation;
pub mod report;

pub fn run_full_benchmark(dataset_dir: &str, ckpt_dir: &str, out_dir: &str) -> Result<(), String> {
    let results = ablation::evaluate_all_splits(dataset_dir, ckpt_dir)?;
    report::write_and_print_report(results, out_dir)
}