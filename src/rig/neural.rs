use super::archetypes::CharacterSpec;
use crate::neural::tokenizer::{WordTokenizer, MAX_SEQ_LEN, NGRAM_BUCKETS};
use burn::{
    module::Module,
    nn::{Embedding, EmbeddingConfig, Gelu, LayerNorm, LayerNormConfig, Linear, LinearConfig},
    optim::{AdamConfig, GradientsParams},
    prelude::*,
    tensor::activation::log_softmax,
};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CharModelOutput {
    pub archetype_logits: Tensor<2>,   // [B, 2]
    pub build_logits: Tensor<2>,       // [B, 3]
    pub primary_logits: Tensor<2>,     // [B, 5]
    pub accent_logits: Tensor<2>,      // [B, 4]
    pub gear_logits: Tensor<2>,        // [B, 3]
    pub temperament_logits: Tensor<2>, // [B, 4]
    pub motion_pred: Tensor<2>,        // [B, 2] normalized [speed_mult, swing_amp]
}

#[derive(Module, Debug)]
pub struct NeuroCharacterModel {
    embedding: Embedding,
    fc_word: Linear,
    fc_ngram: Linear,
    norm1: LayerNorm,
    fc2: Linear,
    norm2: LayerNorm,
    gelu: Gelu,
    head_arch: Linear,
    head_build: Linear,
    head_primary: Linear,
    head_accent: Linear,
    head_gear: Linear,
    head_temp: Linear,
    head_motion: Linear,
    d_model: usize,
}

impl NeuroCharacterModel {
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
            head_build: LinearConfig::new(hidden, 3).init(device),
            head_primary: LinearConfig::new(hidden, 5).init(device),
            head_accent: LinearConfig::new(hidden, 4).init(device),
            head_gear: LinearConfig::new(hidden, 3).init(device),
            head_temp: LinearConfig::new(hidden, 4).init(device),
            head_motion: LinearConfig::new(hidden, 2).init(device),
            d_model,
        }
    }

    pub fn forward(&self, tokens: Tensor<2, Int>, mask: Tensor<2>, ngrams: Tensor<2>) -> CharModelOutput {
        let [batch, seq_len] = tokens.dims();
        let emb = self.embedding.forward(tokens);
        let mask_3d = mask.clone().reshape([batch, seq_len, 1]);
        let summed = (emb * mask_3d).sum_dim(1).reshape([batch, self.d_model]);
        let lengths = mask.sum_dim(1).reshape([batch, 1]).clamp_min(1.0);
        let pooled = summed / lengths;

        let fused = self.fc_word.forward(pooled) + self.fc_ngram.forward(ngrams);
        let h1 = self.gelu.forward(self.norm1.forward(fused));
        let h2 = self.gelu.forward(self.norm2.forward(self.fc2.forward(h1.clone()))) + h1;

        CharModelOutput {
            archetype_logits: self.head_arch.forward(h2.clone()),
            build_logits: self.head_build.forward(h2.clone()),
            primary_logits: self.head_primary.forward(h2.clone()),
            accent_logits: self.head_accent.forward(h2.clone()),
            gear_logits: self.head_gear.forward(h2.clone()),
            temperament_logits: self.head_temp.forward(h2.clone()),
            motion_pred: self.head_motion.forward(h2),
        }
    }
}

struct CharSample {
    prompt: String,
    spec: CharacterSpec,
}

fn generate_character_dataset() -> Vec<CharSample> {
    let builds = [
        (0, &["slim", "agile", "lean", "lightweight"][..]),
        (1, &["medium", "standard", "armored", "veteran"][..]),
        (2, &["heavy", "massive", "colossal", "giant", "muscular"][..]),
    ];

    let knight_primaries = [
        (0, &["steel", "iron", "silvered", "plate"][..]),
        (1, &["golden", "royal gold", "gilded", "sunforged"][..]),
        (2, &["obsidian", "dark black", "shadow steel", "blackened"][..]),
        (3, &["bronze", "copper", "burnished", "brass"][..]),
        (4, &["emerald", "mithril", "jade", "viridian"][..]),
    ];

    let wolf_primaries = [
        (0, &["slate", "grey", "ash-furred", "stone"][..]),
        (1, &["arctic white", "snow", "frost", "pale white"][..]),
        (2, &["shadow black", "midnight", "obsidian", "dark furred"][..]),
        (3, &["timber brown", "forest", "tawny", "chestnut"][..]),
        (4, &["silver", "moonlit", "platinum", "winter"][..]),
    ];

    let knight_accents = [
        (0, &["crimson tunic", "red crest", "scarlet cloak"][..]),
        (1, &["royal blue tunic", "sapphire crest", "cobalt trim"][..]),
        (2, &["forest green tunic", "emerald trim", "verdant crest"][..]),
        (3, &["imperial purple tunic", "violet crest", "amethyst trim"][..]),
    ];

    let wolf_accents = [
        (0, &["amber eyes", "golden eyes", "fiery eyes"][..]),
        (1, &["ice cyan eyes", "blue glowing eyes", "frost eyes"][..]),
        (2, &["crimson eyes", "red glowing eyes", "blood eyes"][..]),
        (3, &["emerald eyes", "green glowing eyes", "jade eyes"][..]),
    ];

    let knight_gears = [
        (0, &["broadsword and kite shield", "sword and shield", "blade and buckler"][..]),
        (1, &["greatsword and tower shield", "heavy claymore and bulwark", "two-handed greatsword"][..]),
        (2, &["shortblade without shield", "light dagger and no shield", "scout blade"][..]),
    ];

    let wolf_gears = [
        (0, &["sharp fangs", "wild pack hunter", "lean prowler"][..]),
        (1, &["alpha dorsal mane", "spiked war beast", "alpha pack leader"][..]),
        (2, &["sleek tracker", "swift stalker", "silent hunter"][..]),
    ];

    let temperaments = [
        (0, &["disciplined guard", "steady sentinel", "patrol"][..], 1.00f32, 1.00f32),
        (1, &["aggressive berserker", "furious raging", "ferocious"][..], 1.42f32, 1.38f32),
        (2, &["heavy juggernaut", "slow unstoppable", "armored tank"][..], 0.72f32, 1.24f32),
        (3, &["swift agile", "fast nimble", "quick-striking"][..], 1.52f32, 0.88f32),
    ];

    let mut samples = Vec::new();
    let mut seed: u64 = 987654321;
    let mut next_rand = || -> usize {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 33) as usize
    };

    for i in 0..2400 {
        let is_wolf = i % 2 == 1;
        let (b_idx, b_words) = builds[next_rand() % builds.len()];
        let (t_idx, t_words, spd, amp) = temperaments[next_rand() % temperaments.len()];

        let bw = b_words[next_rand() % b_words.len()];
        let tw = t_words[next_rand() % t_words.len()];

        if !is_wolf {
            let (p_idx, p_words) = knight_primaries[next_rand() % knight_primaries.len()];
            let (a_idx, a_words) = knight_accents[next_rand() % knight_accents.len()];
            let (g_idx, g_words) = knight_gears[next_rand() % knight_gears.len()];

            let pw = p_words[next_rand() % p_words.len()];
            let aw = a_words[next_rand() % a_words.len()];
            let gw = g_words[next_rand() % g_words.len()];
            let noun = ["knight", "warrior", "paladin", "soldier", "champion"][next_rand() % 5];

            let prompt = if i % 3 == 0 {
                format!("a {} {} {} {} with {} and {}", tw, bw, pw, noun, aw, gw)
            } else if i % 3 == 1 {
                format!("{} {} {} {} wielding {} with {}", bw, pw, tw, noun, gw, aw)
            } else {
                format!("medieval {} {} {} with {} ({})", pw, noun, gw, aw, tw)
            };

            samples.push(CharSample {
                prompt,
                spec: CharacterSpec {
                    archetype_idx: 0,
                    build_idx: b_idx,
                    primary_mat_idx: p_idx,
                    accent_mat_idx: a_idx,
                    gear_idx: g_idx,
                    temperament_idx: t_idx,
                    speed_mult: spd,
                    swing_amp: amp,
                },
            });
        } else {
            let (p_idx, p_words) = wolf_primaries[next_rand() % wolf_primaries.len()];
            let (a_idx, a_words) = wolf_accents[next_rand() % wolf_accents.len()];
            let (g_idx, g_words) = wolf_gears[next_rand() % wolf_gears.len()];

            let pw = p_words[next_rand() % p_words.len()];
            let aw = a_words[next_rand() % a_words.len()];
            let gw = g_words[next_rand() % g_words.len()];
            let noun = ["dire wolf", "wolf", "war hound", "beast", "predator"][next_rand() % 5];

            let prompt = if i % 3 == 0 {
                format!("a {} {} {} {} with {} and {}", tw, bw, pw, noun, aw, gw)
            } else if i % 3 == 1 {
                format!("{} {} {} {} ({}) with {}", bw, pw, tw, noun, gw, aw)
            } else {
                format!("fierce {} {} {} with {} and {}", pw, noun, gw, aw, tw)
            };

            samples.push(CharSample {
                prompt,
                spec: CharacterSpec {
                    archetype_idx: 1,
                    build_idx: b_idx,
                    primary_mat_idx: p_idx,
                    accent_mat_idx: a_idx,
                    gear_idx: g_idx,
                    temperament_idx: t_idx,
                    speed_mult: spd,
                    swing_amp: amp,
                },
            });
        }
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
    model: &NeuroCharacterModel,
    tokenizer: &WordTokenizer,
    prompt: &str,
    device: &Device,
) -> CharacterSpec {
    let (ids, mask, ngrams) = tokenizer.encode(prompt);
    let out = model.forward(
        Tensor::from_data(TensorData::new(ids, [1, MAX_SEQ_LEN]), device),
        Tensor::from_data(TensorData::new(mask, [1, MAX_SEQ_LEN]), device),
        Tensor::from_data(TensorData::new(ngrams, [1, NGRAM_BUCKETS]), device),
    );

    let arch_id: i64 = out.archetype_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let build_id: i64 = out.build_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let prim_id: i64 = out.primary_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let acc_id: i64 = out.accent_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let gear_id: i64 = out.gear_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let temp_id: i64 = out.temperament_logits.argmax(1).reshape([1]).to_data().try_to_vec().unwrap()[0];
    let mot: Vec<f32> = out.motion_pred.to_data().try_to_vec().unwrap();

    CharacterSpec {
        archetype_idx: arch_id.clamp(0, 1) as usize,
        build_idx: build_id.clamp(0, 2) as usize,
        primary_mat_idx: prim_id.clamp(0, 4) as usize,
        accent_mat_idx: acc_id.clamp(0, 3) as usize,
        gear_idx: gear_id.clamp(0, 2) as usize,
        temperament_idx: temp_id.clamp(0, 3) as usize,
        speed_mult: (mot[0] * 2.0).clamp(0.65, 1.65),
        swing_amp: (mot[1] * 2.0).clamp(0.70, 1.45),
    }
}

pub fn train_character_model(ckpt_dir: &str) -> Result<(), String> {
    let all = generate_character_dataset();
    let split_idx = 2000;
    let (train_data, val_data) = all.split_at(split_idx);

    let prompts: Vec<String> = train_data.iter().map(|s| s.prompt.clone()).collect();
    let tokenizer = WordTokenizer::fit_from_prompts(&prompts);
    fs::create_dir_all(ckpt_dir).map_err(|e| e.to_string())?;
    tokenizer.save(&format!("{}/vocab.json", ckpt_dir))?;

    let train_device = Device::default().autodiff();
    let infer_device = Device::default();

    let mut model = NeuroCharacterModel::new(tokenizer.vocab_size(), &train_device);
    let mut optim = AdamConfig::new().init();
    let batch_size = 64;

    println!(
        "Training NeuroCharacterModel (vocab: {}, train: {}, val: {})...",
        tokenizer.vocab_size(),
        train_data.len(),
        val_data.len()
    );

    for epoch in 1..=25 {
        let mut total_loss_val = 0.0f32;
        let mut steps = 0usize;

        for chunk in train_data.chunks(batch_size) {
            let b = chunk.len();
            let (mut ids_f, mut mask_f, mut ng_f) = (Vec::new(), Vec::new(), Vec::new());
            let (mut ya, mut yb, mut yp, mut yac, mut yg, mut yt, mut ym) =
                (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());

            for s in chunk {
                let (ids, mask, ng) = tokenizer.encode(&s.prompt);
                ids_f.extend(ids);
                mask_f.extend(mask);
                ng_f.extend(ng);
                ya.push(s.spec.archetype_idx as i64);
                yb.push(s.spec.build_idx as i64);
                yp.push(s.spec.primary_mat_idx as i64);
                yac.push(s.spec.accent_mat_idx as i64);
                yg.push(s.spec.gear_idx as i64);
                yt.push(s.spec.temperament_idx as i64);
                ym.push(s.spec.speed_mult / 2.0);
                ym.push(s.spec.swing_amp / 2.0);
            }

            let out = model.forward(
                Tensor::from_data(TensorData::new(ids_f, [b, MAX_SEQ_LEN]), &train_device),
                Tensor::from_data(TensorData::new(mask_f, [b, MAX_SEQ_LEN]), &train_device),
                Tensor::from_data(TensorData::new(ng_f, [b, NGRAM_BUCKETS]), &train_device),
            );

            let l_arch = cross_entropy(out.archetype_logits, Tensor::from_data(TensorData::new(ya, [b]), &train_device));
            let l_build = cross_entropy(out.build_logits, Tensor::from_data(TensorData::new(yb, [b]), &train_device));
            let l_prim = cross_entropy(out.primary_logits, Tensor::from_data(TensorData::new(yp, [b]), &train_device));
            let l_acc = cross_entropy(out.accent_logits, Tensor::from_data(TensorData::new(yac, [b]), &train_device));
            let l_gear = cross_entropy(out.gear_logits, Tensor::from_data(TensorData::new(yg, [b]), &train_device));
            let l_temp = cross_entropy(out.temperament_logits, Tensor::from_data(TensorData::new(yt, [b]), &train_device));
            let l_mot = (out.motion_pred - Tensor::from_data(TensorData::new(ym, [b, 2]), &train_device))
                .powf_scalar(2.0)
                .mean()
                * 6.0;

            let loss = l_arch + l_build + l_prim + l_acc + l_gear + l_temp + l_mot;
            total_loss_val += loss.clone().into_data().try_to_vec::<f32>().unwrap()[0];
            steps += 1;

            let grads = loss.backward();
            let grads_params = GradientsParams::from_grads(grads, &model);
            model = optim.step(4e-3, model, grads_params);
        }

        if epoch % 5 == 0 || epoch == 1 {
            println!("  Char Epoch {:02}/25 | Loss: {:.4}", epoch, total_loss_val / steps.max(1) as f32);
        }
    }

    let infer_model = model.valid();
    infer_model
        .clone()
        .save_file(format!("{}/char_planner", ckpt_dir))
        .map_err(|e| format!("Failed saving char_planner: {:?}", e))?;

    let mut ok = 0usize;
    for s in val_data {
        let pred = infer_with_model(&infer_model, &tokenizer, &s.prompt, &infer_device);
        if pred.archetype_idx == s.spec.archetype_idx
            && pred.build_idx == s.spec.build_idx
            && pred.primary_mat_idx == s.spec.primary_mat_idx
            && pred.gear_idx == s.spec.gear_idx
        {
            ok += 1;
        }
    }
    println!(
        "Character Neural Validation Exact-Match (n={}): {:.1}%",
        val_data.len(),
        100.0 * ok as f32 / val_data.len() as f32
    );
    Ok(())
}

pub fn predict_character_spec(prompt: &str, ckpt_dir: &str) -> Result<CharacterSpec, String> {
    let vocab_file = format!("{}/vocab.json", ckpt_dir);
    if !Path::new(&vocab_file).exists() {
        train_character_model(ckpt_dir)?;
    }

    let tokenizer = WordTokenizer::load(&vocab_file)?;
    let device = Device::default();
    let model = NeuroCharacterModel::new(tokenizer.vocab_size(), &device)
        .load_file(format!("{}/char_planner", ckpt_dir));

    Ok(infer_with_model(&model, &tokenizer, prompt, &device))
}