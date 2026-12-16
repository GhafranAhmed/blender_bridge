use super::model::NeuroPlannerModel;
use super::tokenizer::{WordTokenizer, MAX_SEQ_LEN, NGRAM_BUCKETS};
use crate::dataset::parametric::{spec_to_scene_plan, AssetSpec};
use crate::schema::{ObjectCategory, OutputPaths};
use crate::validator;
use burn::prelude::*;

pub fn predict_spec(prompt: &str, ckpt_dir: &str) -> Result<AssetSpec, String> {
    let tokenizer = WordTokenizer::load(&format!("{}/vocab.json", ckpt_dir))?;
    let device = Device::default();

    let model = NeuroPlannerModel::new(tokenizer.vocab_size(), &device)
        .load_file(format!("{}/neuro_planner", ckpt_dir));

    let (ids, mask, ngrams) = tokenizer.encode(prompt);
    let tokens = Tensor::<2, Int>::from_data(TensorData::new(ids, [1, MAX_SEQ_LEN]), &device);
    let mask_t = Tensor::<2>::from_data(TensorData::new(mask, [1, MAX_SEQ_LEN]), &device);
    let ngram_t = Tensor::<2>::from_data(TensorData::new(ngrams, [1, NGRAM_BUCKETS]), &device);

    let out = model.forward(tokens, mask_t, ngram_t);
    let cat_id: i64 = out.cat_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let var_id: i64 = out.variant_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let sh_id: i64 = out.shelves_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let wood_id: i64 = out.wood_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let acc_id: i64 = out.accent_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let cush_id: i64 = out.cushion_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let dims: Vec<f32> = out.dims_pred.to_data().try_to_vec().unwrap();

    let category = match cat_id {
        0 => ObjectCategory::Chair,
        1 => ObjectCategory::Table,
        _ => ObjectCategory::Cabinet,
    };

    let (h_min, h_max) = match category {
        ObjectCategory::Chair => (0.41, 0.48),
        ObjectCategory::Table => (0.42, 0.80),
        _ => (0.75, 1.55),
    };

    Ok(AssetSpec {
        category,
        variant_idx: var_id.clamp(0, 2) as usize,
        shelf_count: (sh_id.clamp(0, 2) + 2) as usize,
        wood_idx: wood_id.clamp(0, 4) as usize,
        accent_idx: acc_id.clamp(0, 3) as usize,
        width: (dims[0] * 2.0).clamp(0.40, 1.85),
        depth: (dims[1] * 1.2).clamp(0.34, 1.05),
        height: (dims[2] * 1.6).clamp(h_min, h_max),
        splay_deg: (dims[3] * 12.0).clamp(0.0, 10.0),
        has_cushion: cush_id == 1,
    })
}

pub fn generate_3d_from_prompt(prompt: &str, ckpt_dir: &str, out_name: &str) -> Result<(), String> {
    let spec = predict_spec(prompt, ckpt_dir)?;
    println!("Prompt: \"{}\"", prompt);
    println!("Neural Prediction: {:?}", spec);

    let mut plan = spec_to_scene_plan(&spec, out_name);
    let outputs = OutputPaths {
        blend_path: format!("generated/{}.blend", out_name),
        glb_path: format!("generated/{}.glb", out_name),
        preview_path: format!("generated/{}.png", out_name),
    };

    let (res, repairs) = validator::build_and_validate(out_name, &mut plan, outputs.clone())?;
    let verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
    println!(
        "3D Asset Validated (4/4 stages) | Parts: {} | Verts: {} | Repairs: {} | Preview: {}",
        res.part_diagnostics.len(),
        verts,
        repairs.len(),
        outputs.preview_path
    );
    Ok(())
}