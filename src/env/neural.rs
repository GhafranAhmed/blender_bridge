use crate::neural::tokenizer::{WordTokenizer, MAX_SEQ_LEN, NGRAM_BUCKETS};
use burn::{
    module::Module,
    nn::{Embedding, EmbeddingConfig, Gelu, LayerNorm, LayerNormConfig, Linear, LinearConfig},
    optim::{AdamConfig, GradientsParams},
    prelude::*,
    tensor::activation::log_softmax,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSpec {
    pub archetype_idx: usize,    // 0 = Castle, 1 = Homestead/House
    pub scale_idx: usize,        // 0 = Compact, 1 = Standard, 2 = Grand/Manor
    pub formation_idx: usize,    // 0 = Banquet, 1 = MilitaryGarrison, 2 = SupplyDepot, 3 = WolfPatrol
    pub knight_theme_idx: usize, // 0 = Steel/Crimson, 1 = RoyalGold, 2 = ObsidianDark, 3 = EmeraldMithril
    pub wolf_theme_idx: usize,   // 0 = SlateAmber, 1 = ArcticFrost, 2 = ShadowCrimson, 3 = TimberEmerald
    pub n_tables: usize,
    pub n_chairs: usize,
    pub n_chests: usize,
    pub n_barrels: usize,
    pub n_knights: usize,
    pub n_wolves: usize,
}

#[derive(Debug, Clone)]
pub struct WorldModelOutput {
    pub arch_logits: Tensor<2>,      // [B, 2]
    pub scale_logits: Tensor<2>,     // [B, 3]
    pub formation_logits: Tensor<2>, // [B, 4]
    pub ktheme_logits: Tensor<2>,    // [B, 4]
    pub wtheme_logits: Tensor<2>,    // [B, 4]
    pub counts_pred: Tensor<2>,      // [B, 6] normalized [tables, chairs, chests, barrels, knights, wolves]
}

#[derive(Module, Debug)]
pub struct NeuroWorldModel {
    embedding: Embedding,
    fc_word: Linear,
    fc_ngram: Linear,
    norm1: LayerNorm,
    fc2: Linear,
    norm2: LayerNorm,
    gelu: Gelu,
    head_arch: Linear,
    head_scale: Linear,
    head_formation: Linear,
    head_ktheme: Linear,
    head_wtheme: Linear,
    head_counts: Linear,
    d_model: usize,
}

impl NeuroWorldModel {
    pub fn new(vocab_size: usize, device: &Device) -> Self {
        let d_model = 64;
        let hidden = 128;
        Self {
            embedding: EmbeddingConfig::new(vocab_size, d_model).init(device),
            fc_word: LinearConfig::new(d_model, hidden).init(device),
            fc_ngram: LinearConfig::new(NGRAM_BUCKETS, hidden).init(device),
            norm1: LayerNormConfig::new(hidden).init(device),
            fc2: LinearConfig::new(hidden, hidden).init(device),
            norm2: LayerNormConfig::new(hidden).init(device),
            gelu: Gelu::new(),
            head_arch: LinearConfig::new(hidden, 2).init(device),
            head_scale: LinearConfig::new(hidden, 3).init(device),
            head_formation: LinearConfig::new(hidden, 4).init(device),
            head_ktheme: LinearConfig::new(hidden, 4).init(device),
            head_wtheme: LinearConfig::new(hidden, 4).init(device),
            head_counts: LinearConfig::new(hidden, 6).init(device),
            d_model,
        }
    }

    pub fn forward(&self, tokens: Tensor<2, Int>, mask: Tensor<2>, ngrams: Tensor<2>) -> WorldModelOutput {
        let [batch, seq_len] = tokens.dims();
        let emb = self.embedding.forward(tokens);
        let mask_3d = mask.clone().reshape([batch, seq_len, 1]);
        let summed = (emb * mask_3d).sum_dim(1).reshape([batch, self.d_model]);
        let lengths = mask.sum_dim(1).reshape([batch, 1]).clamp_min(1.0);
        let pooled = summed / lengths;

        let fused = self.fc_word.forward(pooled) + self.fc_ngram.forward(ngrams);
        let h1 = self.gelu.forward(self.norm1.forward(fused));
        let h2 = self.gelu.forward(self.norm2.forward(self.fc2.forward(h1.clone()))) + h1;

        WorldModelOutput {
            arch_logits: self.head_arch.forward(h2.clone()),
            scale_logits: self.head_scale.forward(h2.clone()),
            formation_logits: self.head_formation.forward(h2.clone()),
            ktheme_logits: self.head_ktheme.forward(h2.clone()),
            wtheme_logits: self.head_wtheme.forward(h2.clone()),
            counts_pred: self.head_counts.forward(h2),
        }
    }
}

struct WorldSample {
    prompt: String,
    spec: WorldSpec,
}

fn generate_world_dataset() -> Vec<WorldSample> {
    let arches = [
        (0, &["medieval stone castle", "fortress", "citadel", "walled keep", "castle"][..]),
        (1, &["timber cottage homestead", "village house", "country manor", "outpost cabin", "homestead"][..]),
    ];

    let scales = [
        (0, &["small", "compact", "outpost", "modest"][..]),
        (1, &["medieval", "sturdy", "classic", "standard"][..]),
        (2, &["grand", "massive", "royal", "colossal", "great"][..]),
    ];

    let formations = [
        (0, &["banquet courtyard with dining tables and chairs", "feast hall courtyard", "tavern dining yard"][..], (2, 6, 1, 2, 2, 1)),
        (1, &["heavily guarded military garrison", "flanking royal guards and war hounds", "patrol barracks"][..], (1, 2, 1, 2, 4, 2)),
        (2, &["merchant supply depot with treasure chests and barrels", "armory storage courtyard", "treasure vault yard"][..], (1, 2, 3, 4, 3, 1)),
        (3, &["fierce dire wolf pack hunting grounds", "beast den courtyard with wolves", "wild predator outpost"][..], (0, 0, 1, 2, 2, 4)),
    ];

    let knight_themes = [
        (0, &["steel armored knights", "iron guards", "plate soldiers"][..]),
        (1, &["golden royal paladins", "gold armored knights", "gilded champions"][..]),
        (2, &["obsidian dark knights", "shadow steel guards", "blackened warriors"][..]),
        (3, &["emerald mithril knights", "jade armored paladins", "verdant guards"][..]),
    ];

    let wolf_themes = [
        (0, &["slate dire wolves", "amber-eyed wolves", "ash war hounds"][..]),
        (1, &["arctic white frost wolves", "snow wolves with cyan eyes", "ice beasts"][..]),
        (2, &["shadow black wolves with crimson eyes", "midnight hounds", "dark beasts"][..]),
        (3, &["timber brown forest wolves", "tawny hounds", "emerald-eyed wolves"][..]),
    ];

    let mut samples = Vec::new();
    let mut seed: u64 = 135792468;
    let mut next_rand = || -> usize {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 33) as usize
    };

    for i in 0..2400 {
        let (a_idx, a_words) = arches[i % 2];
        let (s_idx, s_words) = scales[next_rand() % scales.len()];
        let (f_idx, f_words, (tb, ch, cs, br, kn, wl)) = formations[next_rand() % formations.len()];
        let (kt_idx, kt_words) = knight_themes[next_rand() % knight_themes.len()];
        let (wt_idx, wt_words) = wolf_themes[next_rand() % wolf_themes.len()];

        let aw = a_words[next_rand() % a_words.len()];
        let sw = s_words[next_rand() % s_words.len()];
        let fw = f_words[next_rand() % f_words.len()];
        let ktw = kt_words[next_rand() % kt_words.len()];
        let wtw = wt_words[next_rand() % wt_words.len()];

        let scale_bonus = if s_idx == 2 { 1 } else { 0 };
        let spec = WorldSpec {
            archetype_idx: a_idx,
            scale_idx: s_idx,
            formation_idx: f_idx,
            knight_theme_idx: kt_idx,
            wolf_theme_idx: wt_idx,
            n_tables: if a_idx == 1 && tb > 1 { 1 } else { tb },
            n_chairs: if a_idx == 1 && ch > 4 { 4 } else { ch },
            n_chests: cs + scale_bonus,
            n_barrels: br + scale_bonus,
            n_knights: if a_idx == 1 { (kn / 2).max(1) } else { kn + scale_bonus },
            n_wolves: if a_idx == 1 { (wl / 2).max(1) } else { wl },
        };

        let prompt = if i % 3 == 0 {
            format!("a {} {} featuring {} guarded by {} and {}", sw, aw, fw, ktw, wtw)
        } else if i % 3 == 1 {
            format!("{} {} with {}, {} and {}", sw, aw, ktw, wtw, fw)
        } else {
            format!("populated {} {} ({}) with {} and {}", sw, aw, fw, ktw, wtw)
        };

        samples.push(WorldSample { prompt, spec });
    }
    samples
}

fn cross_entropy(logits: Tensor<2>, targets: Tensor<1, Int>) -> Tensor<1> {
    let [batch, _] = logits.dims();
    let log_probs = log_softmax(logits, 1);
    let picked = log_probs.gather(1, targets.reshape([batch, 1]));
    picked.neg().mean()
}

fn infer_with_model(
    model: &NeuroWorldModel,
    tokenizer: &WordTokenizer,
    prompt: &str,
    device: &Device,
) -> WorldSpec {
    let (ids, mask, ngrams) = tokenizer.encode(prompt);
    let out = model.forward(
        Tensor::from_data(TensorData::new(ids, [1, MAX_SEQ_LEN]), device),
        Tensor::from_data(TensorData::new(mask, [1, MAX_SEQ_LEN]), device),
        Tensor::from_data(TensorData::new(ngrams, [1, NGRAM_BUCKETS]), device),
    );

    let arch_id: i64 = out.arch_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let scale_id: i64 = out.scale_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let form_id: i64 = out.formation_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let kt_id: i64 = out.ktheme_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let wt_id: i64 = out.wtheme_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let cnt: Vec<f32> = out.counts_pred.to_data().try_to_vec().unwrap();

    WorldSpec {
        archetype_idx: arch_id.clamp(0, 1) as usize,
        scale_idx: scale_id.clamp(0, 2) as usize,
        formation_idx: form_id.clamp(0, 3) as usize,
        knight_theme_idx: kt_id.clamp(0, 3) as usize,
        wolf_theme_idx: wt_id.clamp(0, 3) as usize,
        n_tables: (cnt[0] * 4.0).round().clamp(0.0, 3.0) as usize,
        n_chairs: (cnt[1] * 8.0).round().clamp(0.0, 8.0) as usize,
        n_chests: (cnt[2] * 6.0).round().clamp(0.0, 5.0) as usize,
        n_barrels: (cnt[3] * 6.0).round().clamp(0.0, 6.0) as usize,
        n_knights: (cnt[4] * 8.0).round().clamp(1.0, 8.0) as usize,
        n_wolves: (cnt[5] * 6.0).round().clamp(0.0, 6.0) as usize,
    }
}

pub fn train_world_model(ckpt_dir: &str) -> Result<(), String> {
    let all = generate_world_dataset();
    let (train_data, val_data) = all.split_at(2000);

    let prompts: Vec<String> = train_data.iter().map(|s| s.prompt.clone()).collect();
    let tokenizer = WordTokenizer::fit_from_prompts(&prompts);
    fs::create_dir_all(ckpt_dir).map_err(|e| e.to_string())?;
    tokenizer.save(&format!("{}/vocab.json", ckpt_dir))?;

    let train_device = Device::default().autodiff();
    let infer_device = Device::default();

    let mut model = NeuroWorldModel::new(tokenizer.vocab_size(), &train_device);
    let mut optim = AdamConfig::new().init();
    let batch_size = 64;

    println!(
        "Training NeuroWorldModel (vocab: {}, train: {}, val: {})...",
        tokenizer.vocab_size(),
        train_data.len(),
        val_data.len()
    );

    for epoch in 1..=25 {
        let mut total_loss = 0.0f32;
        let mut steps = 0usize;

        for chunk in train_data.chunks(batch_size) {
            let b = chunk.len();
            let (mut ids_f, mut mask_f, mut ng_f) = (Vec::new(), Vec::new(), Vec::new());
            let (mut ya, mut ys, mut yf, mut ykt, mut ywt, mut yc) =
                (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());

            for s in chunk {
                let (ids, mask, ng) = tokenizer.encode(&s.prompt);
                ids_f.extend(ids);
                mask_f.extend(mask);
                ng_f.extend(ng);
                ya.push(s.spec.archetype_idx as i64);
                ys.push(s.spec.scale_idx as i64);
                yf.push(s.spec.formation_idx as i64);
                ykt.push(s.spec.knight_theme_idx as i64);
                ywt.push(s.spec.wolf_theme_idx as i64);
                yc.extend_from_slice(&[
                    s.spec.n_tables as f32 / 4.0,
                    s.spec.n_chairs as f32 / 8.0,
                    s.spec.n_chests as f32 / 6.0,
                    s.spec.n_barrels as f32 / 6.0,
                    s.spec.n_knights as f32 / 8.0,
                    s.spec.n_wolves as f32 / 6.0,
                ]);
            }

            let out = model.forward(
                Tensor::from_data(TensorData::new(ids_f, [b, MAX_SEQ_LEN]), &train_device),
                Tensor::from_data(TensorData::new(mask_f, [b, MAX_SEQ_LEN]), &train_device),
                Tensor::from_data(TensorData::new(ng_f, [b, NGRAM_BUCKETS]), &train_device),
            );

            let l_a = cross_entropy(out.arch_logits, Tensor::from_data(TensorData::new(ya, [b]), &train_device));
            let l_s = cross_entropy(out.scale_logits, Tensor::from_data(TensorData::new(ys, [b]), &train_device));
            let l_f = cross_entropy(out.formation_logits, Tensor::from_data(TensorData::new(yf, [b]), &train_device));
            let l_kt = cross_entropy(out.ktheme_logits, Tensor::from_data(TensorData::new(ykt, [b]), &train_device));
            let l_wt = cross_entropy(out.wtheme_logits, Tensor::from_data(TensorData::new(ywt, [b]), &train_device));
            let l_c = (out.counts_pred - Tensor::from_data(TensorData::new(yc, [b, 6]), &train_device))
                .powf_scalar(2.0)
                .mean()
                * 8.0;

            let loss = l_a + l_s + l_f + l_kt + l_wt + l_c;
            total_loss += loss.clone().into_data().try_to_vec::<f32>().unwrap()[0];
            steps += 1;

            let grads = loss.backward();
            let grads_params = GradientsParams::from_grads(grads, &model);
            model = optim.step(4e-3, model, grads_params);
        }

        if epoch % 5 == 0 || epoch == 1 {
            println!("  World Epoch {:02}/25 | Loss: {:.4}", epoch, total_loss / steps.max(1) as f32);
        }
    }

    let infer_model = model.valid();
    infer_model
        .clone()
        .save_file(format!("{}/world_planner", ckpt_dir))
        .map_err(|e| format!("Failed saving world_planner: {:?}", e))?;

    let mut ok = 0usize;
    for s in val_data {
        let pred = infer_with_model(&infer_model, &tokenizer, &s.prompt, &infer_device);
        if pred.archetype_idx == s.spec.archetype_idx
            && pred.scale_idx == s.spec.scale_idx
            && pred.formation_idx == s.spec.formation_idx
            && pred.knight_theme_idx == s.spec.knight_theme_idx
        {
            ok += 1;
        }
    }
    println!(
        "World Spatial Neural Validation Exact-Match (n={}): {:.1}%",
        val_data.len(),
        100.0 * ok as f32 / val_data.len() as f32
    );
    Ok(())
}

pub fn predict_world_spec(prompt: &str, ckpt_dir: &str) -> Result<WorldSpec, String> {
    let vocab_file = format!("{}/vocab.json", ckpt_dir);
    if !Path::new(&vocab_file).exists() {
        train_world_model(ckpt_dir)?;
    }

    let tokenizer = WordTokenizer::load(&vocab_file)?;
    let device = Device::default();
    let model = NeuroWorldModel::new(tokenizer.vocab_size(), &device)
        .load_file(format!("{}/world_planner", ckpt_dir));

    Ok(infer_with_model(&model, &tokenizer, prompt, &device))
}