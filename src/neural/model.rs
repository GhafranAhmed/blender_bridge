use super::tokenizer::NGRAM_BUCKETS;
use crate::schema::ObjectCategory;
use burn::{
    module::Module,
    nn::{Embedding, EmbeddingConfig, Gelu, LayerNorm, LayerNormConfig, Linear, LinearConfig},
    prelude::*,
};

#[derive(Debug, Clone)]
pub struct ModelOutput {
    pub cat_logits: Tensor<2>,       // [B, 11]
    pub variant_logits: Tensor<2>,   // [B, 3]
    pub shelves_logits: Tensor<2>,   // [B, 3]
    pub wood_logits: Tensor<2>,      // [B, 5]
    pub accent_logits: Tensor<2>,    // [B, 4]
    pub cushion_logits: Tensor<2>,   // [B, 2]
    pub base_prim_logits: Tensor<2>, // [B, 4] (Block, Cylinder, HollowCylinder, Cone)
    pub body_prim_logits: Tensor<2>, // [B, 4]
    pub top_prim_logits: Tensor<2>,  // [B, 4]
    pub dims_pred: Tensor<2>,        // [B, 4] normalized [w, d, h, splay]
}

#[derive(Module, Debug)]
pub struct NeuroPlannerModel {
    embedding: Embedding,
    fc_word: Linear,
    fc_ngram: Linear,
    norm1: LayerNorm,
    fc2: Linear,
    norm2: LayerNorm,
    gelu: Gelu,
    head_cat: Linear,
    head_variant: Linear,
    head_shelves: Linear,
    head_wood: Linear,
    head_accent: Linear,
    head_cushion: Linear,
    head_base_prim: Linear,
    head_body_prim: Linear,
    head_top_prim: Linear,
    head_dims: Linear,
    d_model: usize,
}

impl NeuroPlannerModel {
    pub fn new(vocab_size: usize, device: &Device) -> Self {
        let d_model = 96;
        let hidden = 192;
        Self {
            embedding: EmbeddingConfig::new(vocab_size, d_model).init(device),
            fc_word: LinearConfig::new(d_model, hidden).init(device),
            fc_ngram: LinearConfig::new(NGRAM_BUCKETS, hidden).init(device),
            norm1: LayerNormConfig::new(hidden).init(device),
            fc2: LinearConfig::new(hidden, hidden).init(device),
            norm2: LayerNormConfig::new(hidden).init(device),
            gelu: Gelu::new(),
            head_cat: LinearConfig::new(hidden, ObjectCategory::ALL.len()).init(device),
            head_variant: LinearConfig::new(hidden, 3).init(device),
            head_shelves: LinearConfig::new(hidden, 3).init(device),
            head_wood: LinearConfig::new(hidden, 5).init(device),
            head_accent: LinearConfig::new(hidden, 4).init(device),
            head_cushion: LinearConfig::new(hidden, 2).init(device),
            head_base_prim: LinearConfig::new(hidden, 4).init(device),
            head_body_prim: LinearConfig::new(hidden, 4).init(device),
            head_top_prim: LinearConfig::new(hidden, 4).init(device),
            head_dims: LinearConfig::new(hidden, 4).init(device),
            d_model,
        }
    }

    pub fn forward(&self, tokens: Tensor<2, Int>, mask: Tensor<2>, ngrams: Tensor<2>) -> ModelOutput {
        let [batch, seq_len] = tokens.dims();
        let emb = self.embedding.forward(tokens);
        let mask_3d = mask.clone().reshape([batch, seq_len, 1]);
        let summed = (emb * mask_3d).sum_dim(1).reshape([batch, self.d_model]);
        let lengths = mask.sum_dim(1).reshape([batch, 1]).clamp_min(1.0);
        let pooled = summed / lengths;

        let fused = self.fc_word.forward(pooled) + self.fc_ngram.forward(ngrams);
        let h1 = self.gelu.forward(self.norm1.forward(fused));
        let h2 = self.gelu.forward(self.norm2.forward(self.fc2.forward(h1.clone()))) + h1;

        ModelOutput {
            cat_logits: self.head_cat.forward(h2.clone()),
            variant_logits: self.head_variant.forward(h2.clone()),
            shelves_logits: self.head_shelves.forward(h2.clone()),
            wood_logits: self.head_wood.forward(h2.clone()),
            accent_logits: self.head_accent.forward(h2.clone()),
            cushion_logits: self.head_cushion.forward(h2.clone()),
            base_prim_logits: self.head_base_prim.forward(h2.clone()),
            body_prim_logits: self.head_body_prim.forward(h2.clone()),
            top_prim_logits: self.head_top_prim.forward(h2.clone()),
            dims_pred: self.head_dims.forward(h2),
        }
    }
}