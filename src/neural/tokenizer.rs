use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub const MAX_SEQ_LEN: usize = 20;
pub const PAD_ID: i64 = 0;
pub const UNK_ID: i64 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordTokenizer {
    pub word_to_id: HashMap<String, i64>,
}

impl WordTokenizer {
    pub fn split_words(text: &str) -> Vec<String> {
        text.to_lowercase()
            .replace(['-', ',', '.', '!', '?', '(', ')'], " ")
            .split_whitespace()
            .map(|s| s.to_string())
            .collect()
    }

    pub fn fit_from_prompts(prompts: &[String]) -> Self {
        let mut word_to_id = HashMap::new();
        word_to_id.insert("<PAD>".to_string(), PAD_ID);
        word_to_id.insert("<UNK>".to_string(), UNK_ID);

        let mut next_id = 2i64;
        for prompt in prompts {
            for tok in Self::split_words(prompt) {
                if !word_to_id.contains_key(&tok) {
                    word_to_id.insert(tok, next_id);
                    next_id += 1;
                }
            }
        }
        Self { word_to_id }
    }

    pub fn vocab_size(&self) -> usize {
        self.word_to_id.len()
    }

    pub fn encode(&self, prompt: &str) -> (Vec<i64>, Vec<f32>) {
        let mut ids = vec![PAD_ID; MAX_SEQ_LEN];
        let mut mask = vec![0.0f32; MAX_SEQ_LEN];

        for (i, tok) in Self::split_words(prompt).into_iter().take(MAX_SEQ_LEN).enumerate() {
            ids[i] = *self.word_to_id.get(&tok).unwrap_or(&UNK_ID);
            mask[i] = 1.0;
        }
        (ids, mask)
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        if let Some(parent) = Path::new(path).parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load(path: &str) -> Result<Self, String> {
        let json = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }
}