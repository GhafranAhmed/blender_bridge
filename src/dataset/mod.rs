pub mod parametric;
pub mod prompts;
pub mod splits;
pub mod writer;

use crate::spatial;
use crate::validator::{semantic, structural};
use parametric::{sample_random_spec, spec_to_scene_plan, Rng};
use prompts::synthesize_english_prompt;
use splits::assign_split;
use std::collections::HashMap;
use std::fs;
use writer::{DatasetManifest, DatasetRecord, SplitWriters};

pub fn generate_synthetic_dataset(target_count: usize, seed: u64, out_dir: &str) -> Result<DatasetManifest, String> {
    let mut rng = Rng::new(seed);
    let mut writers = SplitWriters::new(out_dir).map_err(|e| e.to_string())?;
    let mut split_counts: HashMap<String, usize> = HashMap::new();

    let mut valid_count = 0usize;
    let mut rejected_count = 0usize;
    let mut attempts = 0usize;

    while valid_count < target_count && attempts < target_count * 3 {
        attempts += 1;
        let spec = sample_random_spec(&mut rng);
        let id = format!("nf3d_{:05}", valid_count);
        let mut plan = spec_to_scene_plan(&spec, &id);

        // Enforce structural, spatial constraint, and semantic validation
        if structural::validate_structural(&plan).is_err()
            || spatial::resolve_scene_constraints(&mut plan).is_err()
            || semantic::validate_semantic(&plan).is_err()
        {
            rejected_count += 1;
            continue;
        }

        let template_idx = rng.range_usize(4);
        let prompt = synthesize_english_prompt(&spec, template_idx);
        let split = assign_split(&spec, template_idx, valid_count);
        let split_name = split.as_str();

        let record = DatasetRecord { id, prompt, spec, scene_plan: plan };
        writers.write_record(split_name, &record).map_err(|e| e.to_string())?;

        *split_counts.entry(split_name.to_string()).or_insert(0) += 1;
        valid_count += 1;
    }

    writers.flush_all().map_err(|e| e.to_string())?;

    let manifest = DatasetManifest {
        dataset_version: 1,
        seed,
        total_valid_samples: valid_count,
        rejected_samples: rejected_count,
        split_counts,
    };
    let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(format!("{}/manifest.json", out_dir), manifest_json).map_err(|e| e.to_string())?;

    Ok(manifest)
}