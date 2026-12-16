use super::model::NeuroPlannerModel;
use super::tokenizer::{WordTokenizer, MAX_SEQ_LEN, NGRAM_BUCKETS};
use crate::dataset::parametric::{spec_to_scene_plan, AssetSpec, PartPrimitive};
use crate::schema::{ObjectCategory, OutputPaths};
use crate::validator;
use burn::prelude::*;

pub fn clamp_dims_for_category(
    category: ObjectCategory,
    raw_w: f32,
    raw_d: f32,
    raw_h: f32,
    raw_splay: f32,
) -> (f32, f32, f32, f32) {
    match category {
        ObjectCategory::Chair => (
            raw_w.clamp(0.42, 0.60),
            raw_d.clamp(0.42, 0.50),
            raw_h.clamp(0.42, 0.48),
            raw_splay.clamp(4.0, 8.5),
        ),
        ObjectCategory::Table => (
            raw_w.clamp(0.90, 1.80),
            raw_d.clamp(0.60, 0.98),
            raw_h.clamp(0.42, 0.80),
            raw_splay.clamp(0.0, 7.5),
        ),
        ObjectCategory::Cabinet => (
            raw_w.clamp(0.65, 1.10),
            raw_d.clamp(0.34, 0.48),
            raw_h.clamp(0.75, 1.55),
            0.0,
        ),
        ObjectCategory::Shelf => (
            raw_w.clamp(0.65, 1.05),
            raw_d.clamp(0.30, 0.42),
            raw_h.clamp(1.00, 1.55),
            0.0,
        ),
        ObjectCategory::Crate => (
            raw_w.clamp(0.42, 0.75),
            raw_d.clamp(0.34, 0.55),
            raw_h.clamp(0.30, 0.52),
            0.0,
        ),
        ObjectCategory::Barrel => {
            let diam = raw_w.clamp(0.42, 0.62);
            (diam, diam, raw_h.clamp(0.62, 0.92), 0.0)
        }
        ObjectCategory::Chest => (
            raw_w.clamp(0.68, 1.10),
            raw_d.clamp(0.38, 0.54),
            raw_h.clamp(0.44, 0.66),
            0.0,
        ),
        ObjectCategory::Lamp => (
            raw_w.clamp(0.28, 0.48),
            raw_d.clamp(0.28, 0.48),
            raw_h.clamp(0.38, 1.55),
            7.0,
        ),
        ObjectCategory::Lantern => (
            raw_w.clamp(0.18, 0.28),
            raw_d.clamp(0.18, 0.28),
            raw_h.clamp(0.28, 0.46),
            0.0,
        ),
        ObjectCategory::Tool => (0.22, 0.26, raw_h.clamp(0.34, 0.78), 0.0),
        ObjectCategory::Prop => (
            raw_w.clamp(0.24, 0.42),
            raw_d.clamp(0.24, 0.42),
            raw_h.clamp(0.24, 0.95),
            0.0,
        ),
    }
}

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
    let bp_id: i64 = out.base_prim_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let mp_id: i64 = out.body_prim_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let tp_id: i64 = out.top_prim_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let dims: Vec<f32> = out.dims_pred.to_data().try_to_vec().unwrap();

    let category = ObjectCategory::from_index(cat_id.max(0) as usize);
    let (width, depth, height, splay_deg) = clamp_dims_for_category(
        category,
        dims[0] * 2.0,
        dims[1] * 1.2,
        dims[2] * 1.6,
        dims[3] * 12.0,
    );

    Ok(AssetSpec {
        category,
        variant_idx: var_id.clamp(0, 2) as usize,
        shelf_count: (sh_id.clamp(0, 2) + 2) as usize,
        wood_idx: wood_id.clamp(0, 4) as usize,
        accent_idx: acc_id.clamp(0, 3) as usize,
        width,
        depth,
        height,
        splay_deg,
        has_cushion: cush_id == 1,
        base_prim: PartPrimitive::from_index(bp_id.max(0) as usize),
        body_prim: PartPrimitive::from_index(mp_id.max(0) as usize),
        top_prim: PartPrimitive::from_index(tp_id.max(0) as usize),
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

    let (res, repairs) = validator::build_and_validate_with_profile(
        out_name,
        &mut plan,
        outputs.clone(),
        crate::schema::ExportProfile::ProductionBaked,
    )?;
    let verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
    let glb_kb = std::fs::metadata(&outputs.glb_path).map(|m| m.len() / 1024).unwrap_or(0);
    println!(
        "3D Asset Validated (ProductionBaked | 4/4 stages) | Parts: {} | LOD0 Verts: {} | GLB: {} KB (PBR + LOD0-2 + UCX Colliders) | Repairs: {} | Preview: {}",
        res.part_diagnostics.len(),
        verts,
        glb_kb,
        repairs.len(),
        outputs.preview_path
    );
    crate::compiler::editor::save_asset_state(
      out_name,
      &crate::compiler::editor::SavedAssetState::Prop {
         prompt: prompt.into(),
         spec,
      },
    )?;
    Ok(())
}