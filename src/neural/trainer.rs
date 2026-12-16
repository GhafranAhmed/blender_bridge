use super::model::NeuroPlannerModel;
use super::tokenizer::{WordTokenizer, MAX_SEQ_LEN, NGRAM_BUCKETS};
use crate::dataset::parametric::AssetSpec;
use burn::{
    optim::{AdamConfig, GradientsParams},
    prelude::*,
    tensor::activation::log_softmax,
};
use serde::Deserialize;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};

#[derive(Deserialize)]
struct RawRecord {
    prompt: String,
    spec: AssetSpec,
}

struct Sample {
    prompt: String,
    cat: i64,
    variant: i64,
    shelves: i64,
    wood: i64,
    accent: i64,
    cushion: i64,
    base_prim: i64,
    body_prim: i64,
    top_prim: i64,
    dims: [f32; 4],
}

fn load_split(path: &str) -> Result<Vec<Sample>, String> {
    let f = File::open(path).map_err(|e| format!("Failed opening {}: {}", path, e))?;
    let mut out = Vec::new();
    for line in BufReader::new(f).lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let rec: RawRecord = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        out.push(Sample {
            prompt: rec.prompt,
            cat: rec.spec.category.to_index() as i64,
            variant: (rec.spec.variant_idx % 3) as i64,
            shelves: (rec.spec.shelf_count.clamp(2, 4) - 2) as i64,
            wood: rec.spec.wood_idx as i64,
            accent: (rec.spec.accent_idx % 4) as i64,
            cushion: if rec.spec.has_cushion { 1 } else { 0 },
            base_prim: rec.spec.base_prim.to_index() as i64,
            body_prim: rec.spec.body_prim.to_index() as i64,
            top_prim: rec.spec.top_prim.to_index() as i64,
            dims: [
                rec.spec.width / 2.0,
                rec.spec.depth / 1.2,
                rec.spec.height / 1.6,
                rec.spec.splay_deg / 12.0,
            ],
        });
    }
    Ok(out)
}

fn cross_entropy(logits: Tensor<2>, targets: Tensor<1, Int>) -> Tensor<1> {
    let [batch, _] = logits.dims();
    let log_probs = log_softmax(logits, 1);
    let picked = log_probs.gather(1, targets.reshape([batch, 1]));
    picked.neg().mean()
}

type BatchTensors = (
    Tensor<2, Int>,
    Tensor<2>,
    Tensor<2>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<1, Int>,
    Tensor<2>,
);

fn make_batch(slice: &[Sample], tok: &WordTokenizer, device: &Device) -> BatchTensors {
    let b = slice.len();
    let mut ids_flat = Vec::with_capacity(b * MAX_SEQ_LEN);
    let mut mask_flat = Vec::with_capacity(b * MAX_SEQ_LEN);
    let mut ngram_flat = Vec::with_capacity(b * NGRAM_BUCKETS);
    let (mut cats, mut vars, mut shelves, mut woods, mut accents, mut cushions) = (
        Vec::with_capacity(b),
        Vec::with_capacity(b),
        Vec::with_capacity(b),
        Vec::with_capacity(b),
        Vec::with_capacity(b),
        Vec::with_capacity(b),
    );
    let (mut bprims, mut mprims, mut tprims) = (
        Vec::with_capacity(b),
        Vec::with_capacity(b),
        Vec::with_capacity(b),
    );
    let mut dims_flat = Vec::with_capacity(b * 4);

    for s in slice {
        let (ids, mask, ngrams) = tok.encode(&s.prompt);
        ids_flat.extend(ids);
        mask_flat.extend(mask);
        ngram_flat.extend(ngrams);
        cats.push(s.cat);
        vars.push(s.variant);
        shelves.push(s.shelves);
        woods.push(s.wood);
        accents.push(s.accent);
        cushions.push(s.cushion);
        bprims.push(s.base_prim);
        mprims.push(s.body_prim);
        tprims.push(s.top_prim);
        dims_flat.extend_from_slice(&s.dims);
    }

    (
        Tensor::from_data(TensorData::new(ids_flat, [b, MAX_SEQ_LEN]), device),
        Tensor::from_data(TensorData::new(mask_flat, [b, MAX_SEQ_LEN]), device),
        Tensor::from_data(TensorData::new(ngram_flat, [b, NGRAM_BUCKETS]), device),
        Tensor::from_data(TensorData::new(cats, [b]), device),
        Tensor::from_data(TensorData::new(vars, [b]), device),
        Tensor::from_data(TensorData::new(shelves, [b]), device),
        Tensor::from_data(TensorData::new(woods, [b]), device),
        Tensor::from_data(TensorData::new(accents, [b]), device),
        Tensor::from_data(TensorData::new(cushions, [b]), device),
        Tensor::from_data(TensorData::new(bprims, [b]), device),
        Tensor::from_data(TensorData::new(mprims, [b]), device),
        Tensor::from_data(TensorData::new(tprims, [b]), device),
        Tensor::from_data(TensorData::new(dims_flat, [b, 4]), device),
    )
}

fn evaluate_split(
    model: &NeuroPlannerModel,
    samples: &[Sample],
    tok: &WordTokenizer,
    device: &Device,
) -> (f32, f32, f32, f32, f32) {
    let (tokens, mask, ngrams, _, _, _, _, _, _, _, _, _, _) = make_batch(samples, tok, device);
    let out = model.forward(tokens, mask, ngrams);

    let pred_cat: Vec<i64> = out.cat_logits.argmax(1).reshape([samples.len()]).to_data().try_to_vec().unwrap();
    let pred_var: Vec<i64> = out.variant_logits.argmax(1).reshape([samples.len()]).to_data().try_to_vec().unwrap();
    let pred_wood: Vec<i64> = out.wood_logits.argmax(1).reshape([samples.len()]).to_data().try_to_vec().unwrap();
    let pred_bp: Vec<i64> = out.base_prim_logits.argmax(1).reshape([samples.len()]).to_data().try_to_vec().unwrap();
    let pred_mp: Vec<i64> = out.body_prim_logits.argmax(1).reshape([samples.len()]).to_data().try_to_vec().unwrap();
    let pred_tp: Vec<i64> = out.top_prim_logits.argmax(1).reshape([samples.len()]).to_data().try_to_vec().unwrap();
    let pred_dims: Vec<f32> = out.dims_pred.to_data().try_to_vec().unwrap();

    let (mut cat_ok, mut var_ok, mut wood_ok, mut prim_ok) = (0usize, 0usize, 0usize, 0usize);
    let mut mae_cm = 0.0f32;

    for (i, s) in samples.iter().enumerate() {
        if pred_cat[i] == s.cat {
            cat_ok += 1;
        }
        if pred_var[i] == s.variant {
            var_ok += 1;
        }
        if pred_wood[i] == s.wood {
            wood_ok += 1;
        }
        if pred_bp[i] == s.base_prim && pred_mp[i] == s.body_prim && pred_tp[i] == s.top_prim {
            prim_ok += 1;
        }
        let dw = (pred_dims[i * 4] - s.dims[0]).abs() * 200.0;
        let dd = (pred_dims[i * 4 + 1] - s.dims[1]).abs() * 120.0;
        let dh = (pred_dims[i * 4 + 2] - s.dims[2]).abs() * 160.0;
        mae_cm += (dw + dd + dh) / 3.0;
    }

    let n = samples.len().max(1) as f32;
    (
        100.0 * cat_ok as f32 / n,
        100.0 * var_ok as f32 / n,
        100.0 * wood_ok as f32 / n,
        100.0 * prim_ok as f32 / n,
        mae_cm / n,
    )
}

pub fn train_and_evaluate(dataset_dir: &str, ckpt_dir: &str) -> Result<(), String> {
    let train_data = load_split(&format!("{}/train.jsonl", dataset_dir))?;
    let prompts: Vec<String> = train_data.iter().map(|s| s.prompt.clone()).collect();
    let tokenizer = WordTokenizer::fit_from_prompts(&prompts);
    tokenizer.save(&format!("{}/vocab.json", ckpt_dir))?;

    let train_device = Device::default().autodiff();
    let infer_device = Device::default();

    let mut model = NeuroPlannerModel::new(tokenizer.vocab_size(), &train_device);
    let mut optim = AdamConfig::new().init();
    let batch_size = 64;

    println!(
        "Training Multi-Architecture NeuroPlannerModel (vocab: {}, train samples: {})...",
        tokenizer.vocab_size(),
        train_data.len()
    );

    for epoch in 1..=40 {
        let mut epoch_loss = 0.0f32;
        let mut steps = 0usize;

        for chunk in train_data.chunks(batch_size) {
            let (
                tokens, mask, ngrams,
                y_cat, y_var, y_sh, y_wood, y_acc, y_cush,
                y_bp, y_mp, y_tp, y_dims,
            ) = make_batch(chunk, &tokenizer, &train_device);
            let out = model.forward(tokens, mask, ngrams);

            let l_cat = cross_entropy(out.cat_logits, y_cat);
            let l_var = cross_entropy(out.variant_logits, y_var);
            let l_sh = cross_entropy(out.shelves_logits, y_sh);
            let l_wood = cross_entropy(out.wood_logits, y_wood);
            let l_acc = cross_entropy(out.accent_logits, y_acc);
            let l_cush = cross_entropy(out.cushion_logits, y_cush);
            let l_bp = cross_entropy(out.base_prim_logits, y_bp);
            let l_mp = cross_entropy(out.body_prim_logits, y_mp);
            let l_tp = cross_entropy(out.top_prim_logits, y_tp);
            let l_dims = (out.dims_pred - y_dims).powf_scalar(2.0).mean() * 8.0;

            let total_loss = l_cat + l_var + l_sh + l_wood + l_acc + l_cush + l_bp + l_mp + l_tp + l_dims;
            epoch_loss += total_loss.clone().into_data().try_to_vec::<f32>().unwrap()[0];
            steps += 1;

            let grads = total_loss.backward();
            let grads_params = GradientsParams::from_grads(grads, &model);
            model = optim.step(3e-3, model, grads_params);
        }

        if epoch % 8 == 0 || epoch == 1 {
            println!("  Epoch {:02}/40 | Loss: {:.4}", epoch, epoch_loss / steps.max(1) as f32);
        }
    }

    fs::create_dir_all(ckpt_dir).map_err(|e| e.to_string())?;
    let infer_model = model.valid();
    infer_model
        .clone()
        .save_file(format!("{}/neuro_planner", ckpt_dir))
        .map_err(|e| format!("Failed saving checkpoint: {:?}", e))?;

    println!("\n=== Zero-Leakage Generalization Benchmark (33 Architectures) ===");
    for split_name in ["val", "test_attr", "test_param", "test_lang"] {
        let samples = load_split(&format!("{}/{}.jsonl", dataset_dir, split_name))?;
        let (cat_acc, var_acc, wood_acc, prim_acc, dim_mae) =
            evaluate_split(&infer_model, &samples, &tokenizer, &infer_device);
        println!(
            "  Split {:<10} (n={:<4}) | Cat: {:5.1}% | Arch: {:5.1}% | Prim: {:5.1}% | Wood: {:5.1}% | Dim MAE: {:.2} cm",
            split_name, samples.len(), cat_acc, var_acc, prim_acc, wood_acc, dim_mae
        );
    }
    Ok(())
}