use super::model::NeuroPlannerModel;
use super::tokenizer::{WordTokenizer, MAX_SEQ_LEN};
use crate::dataset::parametric::{spec_to_scene_plan, AssetSpec};
use crate::schema::{ObjectCategory, OutputPaths};
use crate::validator;
use burn::prelude::*;

pub fn predict_spec(prompt: &str, ckpt_dir: &str) -> Result<AssetSpec, String> {
    let tokenizer = WordTokenizer::load(&format!("{}/vocab.json", ckpt_dir))?;
    let device = Device::default();

    let model = NeuroPlannerModel::new(tokenizer.vocab_size(), &device)
        .load_file(format!("{}/neuro_planner", ckpt_dir));

    let (ids, mask) = tokenizer.encode(prompt);
    let tokens = Tensor::<2, Int>::from_data(TensorData::new(ids, [1, MAX_SEQ_LEN]), &device);
    let mask_t = Tensor::<2>::from_data(TensorData::new(mask, [1, MAX_SEQ_LEN]), &device);

    let out = model.forward(tokens, mask_t);
    let cat_id: i64 = out.cat_logits.argmax(1).reshape([1]).to_data().to_vec().unwrap()[0];
    let wood_id: i64 = out.wood_logits.argmax(1).reshape([1]).to_data().to_vec().unwrap()[0];
    let acc_id: i64 = out.accent_logits.argmax(1).reshape([1]).to_data().to_vec().unwrap()[0];
    let cush_id: i64 = out.cushion_logits.argmax(1).reshape([1]).to_data().to_vec().unwrap()[0];
    let dims: Vec<f32> = out.dims_pred.to_data().to_vec().unwrap();

    let category = match cat_id {
        0 => ObjectCategory::Chair,
        1 => ObjectCategory::Table,
        _ => ObjectCategory::Cabinet,
    };

    Ok(AssetSpec {
        category,
        wood_idx: (wood_id.clamp(0, 4)) as usize,
        accent_idx: (acc_id.clamp(0, 3)) as usize,
        width: (dims[0] * 2.0).clamp(0.40, 1.85),
        depth: (dims[1] * 1.2).clamp(0.34, 1.05),
        height: (dims[2] * 1.4).clamp(0.40, 1.30),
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
        "3D Asset Validated (4/4 stages) | Verts: {} | Repairs: {} | Preview: {}",
        verts,
        repairs.len(),
        outputs.preview_path
    );
    Ok(())
}