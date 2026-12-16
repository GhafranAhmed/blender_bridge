use crate::dataset::parametric::{spec_to_scene_plan, AssetSpec, PartPrimitive};
use crate::neural::inference::clamp_dims_for_category;
use crate::neural::model::NeuroPlannerModel;
use crate::neural::tokenizer::{WordTokenizer, MAX_SEQ_LEN, NGRAM_BUCKETS};
use crate::schema::{Constraint, ObjectCategory};
use crate::spatial;
use crate::validator::{semantic, structural};
use burn::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

#[derive(Deserialize)]
struct RawRecord {
    prompt: String,
    spec: AssetSpec,
}

#[derive(Debug, Clone, Serialize)]
pub struct SplitEvalResult {
    pub split_name: String,
    pub sample_count: usize,
    pub category_acc_pct: f32,
    pub architecture_acc_pct: f32,
    pub wood_acc_pct: f32,
    pub dim_mae_cm: f32,
    pub pure_neural_pass_pct: f32,
    pub unclamped_solver_pass_pct: f32,
    pub neuro_symbolic_pass_pct: f32,
    pub avg_latency_ms: f32,
}

fn load_records(path: &str) -> Result<Vec<RawRecord>, String> {
    let f = File::open(path).map_err(|e| format!("Failed opening {}: {}", path, e))?;
    let mut records = Vec::new();
    for line in BufReader::new(f).lines() {
        let line = line.map_err(|e| e.to_string())?;
        if !line.trim().is_empty() {
            records.push(serde_json::from_str(&line).map_err(|e| e.to_string())?);
        }
    }
    Ok(records)
}

pub fn evaluate_all_splits(dataset_dir: &str, ckpt_dir: &str) -> Result<Vec<SplitEvalResult>, String> {
    let tokenizer = WordTokenizer::load(&format!("{}/vocab.json", ckpt_dir))?;
    let device = Device::default();
    let model = NeuroPlannerModel::new(tokenizer.vocab_size(), &device)
        .load_file(format!("{}/neuro_planner", ckpt_dir));

    let mut results = Vec::new();

    for split_name in ["val", "test_attr", "test_param", "test_lang"] {
        let records = load_records(&format!("{}/{}.jsonl", dataset_dir, split_name))?;
        let n = records.len();
        let start = Instant::now();

        let mut ids_flat = Vec::with_capacity(n * MAX_SEQ_LEN);
        let mut mask_flat = Vec::with_capacity(n * MAX_SEQ_LEN);
        let mut ngram_flat = Vec::with_capacity(n * NGRAM_BUCKETS);
        for rec in &records {
            let (ids, mask, ngrams) = tokenizer.encode(&rec.prompt);
            ids_flat.extend(ids);
            mask_flat.extend(mask);
            ngram_flat.extend(ngrams);
        }

        let tokens = Tensor::<2, Int>::from_data(TensorData::new(ids_flat, [n, MAX_SEQ_LEN]), &device);
        let mask_t = Tensor::<2>::from_data(TensorData::new(mask_flat, [n, MAX_SEQ_LEN]), &device);
        let ngram_t = Tensor::<2>::from_data(TensorData::new(ngram_flat, [n, NGRAM_BUCKETS]), &device);
        let out = model.forward(tokens, mask_t, ngram_t);

        let pred_cats: Vec<i64> = out.cat_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_vars: Vec<i64> = out.variant_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_shelves: Vec<i64> = out.shelves_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_woods: Vec<i64> = out.wood_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_accs: Vec<i64> = out.accent_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_cush: Vec<i64> = out.cushion_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_bp: Vec<i64> = out.base_prim_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_mp: Vec<i64> = out.body_prim_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_tp: Vec<i64> = out.top_prim_logits.argmax(1).reshape([n]).to_data().try_to_vec().unwrap();
        let pred_dims: Vec<f32> = out.dims_pred.to_data().try_to_vec().unwrap();

        let (mut cat_ok, mut var_ok, mut wood_ok) = (0usize, 0usize, 0usize);
        let (mut pure_ok, mut unclamped_ok, mut full_ok) = (0usize, 0usize, 0usize);
        let mut mae_cm_sum = 0.0f32;

        for (i, rec) in records.iter().enumerate() {
            let gt_cat = rec.spec.category.to_index() as i64;
            if pred_cats[i] == gt_cat { cat_ok += 1; }
            if pred_vars[i] == (rec.spec.variant_idx % 3) as i64 { var_ok += 1; }
            if pred_woods[i] == rec.spec.wood_idx as i64 { wood_ok += 1; }

            let raw_w = pred_dims[i * 4] * 2.0;
            let raw_d = pred_dims[i * 4 + 1] * 1.2;
            let raw_h = pred_dims[i * 4 + 2] * 1.6;
            let raw_splay = pred_dims[i * 4 + 3] * 12.0;

            let dw = (raw_w - rec.spec.width).abs() * 100.0;
            let dd = (raw_d - rec.spec.depth).abs() * 100.0;
            let dh = (raw_h - rec.spec.height).abs() * 100.0;
            mae_cm_sum += (dw + dd + dh) / 3.0;

            let pred_category = ObjectCategory::from_index(pred_cats[i].max(0) as usize);
            let var_idx = pred_vars[i].clamp(0, 2) as usize;
            let sh_cnt = (pred_shelves[i].clamp(0, 2) + 2) as usize;
            let bp = PartPrimitive::from_index(pred_bp[i].max(0) as usize);
            let mp = PartPrimitive::from_index(pred_mp[i].max(0) as usize);
            let tp = PartPrimitive::from_index(pred_tp[i].max(0) as usize);

            // Config A: Pure Neural (No Spatial Constraint Solver)
            let raw_spec = AssetSpec {
                category: pred_category,
                variant_idx: var_idx,
                shelf_count: sh_cnt,
                wood_idx: pred_woods[i].clamp(0, 4) as usize,
                accent_idx: pred_accs[i].clamp(0, 3) as usize,
                width: raw_w,
                depth: raw_d,
                height: raw_h,
                splay_deg: raw_splay,
                has_cushion: pred_cush[i] == 1,
                base_prim: bp,
                body_prim: mp,
                top_prim: tp,
            };
            let raw_plan = spec_to_scene_plan(&raw_spec, "ablation_a");
            let has_unsolved_anchors = raw_plan
                .constraints
                .iter()
                .any(|c| matches!(c, Constraint::AttachAnchor { .. }));
            if !has_unsolved_anchors
                && structural::validate_structural(&raw_plan).is_ok()
                && semantic::validate_semantic(&raw_plan).is_ok()
            {
                pure_ok += 1;
            }

            // Config B: Neural + Spatial Solver (Unclamped)
            let mut unclamped_plan = raw_plan;
            if structural::validate_structural(&unclamped_plan).is_ok()
                && spatial::resolve_scene_constraints(&mut unclamped_plan).is_ok()
                && semantic::validate_semantic(&unclamped_plan).is_ok()
                && raw_spec.splay_deg >= 0.0
                && raw_spec.width >= 0.14
                && raw_spec.depth >= 0.14
                && raw_spec.height >= 0.20
            {
                unclamped_ok += 1;
            }

            // Config C: Full NeuroForge-3D (Bounded Neural + Spatial Solver + 4-Stage Validator)
            let (bw, bd, bh, bsplay) = clamp_dims_for_category(pred_category, raw_w, raw_d, raw_h, raw_splay);
            let bounded_spec = AssetSpec {
                category: pred_category,
                variant_idx: var_idx,
                shelf_count: sh_cnt,
                wood_idx: pred_woods[i].clamp(0, 4) as usize,
                accent_idx: pred_accs[i].clamp(0, 3) as usize,
                width: bw,
                depth: bd,
                height: bh,
                splay_deg: bsplay,
                has_cushion: pred_cush[i] == 1,
                base_prim: bp,
                body_prim: mp,
                top_prim: tp,
            };
            let mut full_plan = spec_to_scene_plan(&bounded_spec, "ablation_c");
            if structural::validate_structural(&full_plan).is_ok()
                && spatial::resolve_scene_constraints(&mut full_plan).is_ok()
                && semantic::validate_semantic(&full_plan).is_ok()
            {
                full_ok += 1;
            }
        }

        let elapsed_ms = start.elapsed().as_secs_f32() * 1000.0;
        let nf = n.max(1) as f32;
        results.push(SplitEvalResult {
            split_name: split_name.to_string(),
            sample_count: n,
            category_acc_pct: 100.0 * cat_ok as f32 / nf,
            architecture_acc_pct: 100.0 * var_ok as f32 / nf,
            wood_acc_pct: 100.0 * wood_ok as f32 / nf,
            dim_mae_cm: mae_cm_sum / nf,
            pure_neural_pass_pct: 100.0 * pure_ok as f32 / nf,
            unclamped_solver_pass_pct: 100.0 * unclamped_ok as f32 / nf,
            neuro_symbolic_pass_pct: 100.0 * full_ok as f32 / nf,
            avg_latency_ms: elapsed_ms / nf,
        });
    }

    Ok(results)
}