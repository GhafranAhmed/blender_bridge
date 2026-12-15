use super::parametric::AssetSpec;
use crate::schema::ScenePlan;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};

#[derive(Serialize)]
pub struct DatasetRecord {
    pub id: String,
    pub prompt: String,
    pub spec: AssetSpec,
    pub scene_plan: ScenePlan,
}

#[derive(Serialize)]
pub struct DatasetManifest {
    pub dataset_version: u32,
    pub seed: u64,
    pub total_valid_samples: usize,
    pub rejected_samples: usize,
    pub split_counts: HashMap<String, usize>,
}

pub struct SplitWriters {
    files: HashMap<&'static str, BufWriter<File>>,
}

impl SplitWriters {
    pub fn new(base_dir: &str) -> std::io::Result<Self> {
        fs::create_dir_all(base_dir)?;
        let mut files = HashMap::new();
        for name in ["train", "val", "test_attr", "test_param", "test_lang"] {
            let f = File::create(format!("{}/{}.jsonl", base_dir, name))?;
            files.insert(name, BufWriter::new(f));
        }
        Ok(Self { files })
    }

    pub fn write_record(&mut self, split: &'static str, rec: &DatasetRecord) -> std::io::Result<()> {
        if let Some(writer) = self.files.get_mut(split) {
            serde_json::to_writer(&mut *writer, rec).map_err(std::io::Error::other)?;
            writer.write_all(b"\n")?;
        }
        Ok(())
    }

    pub fn flush_all(&mut self) -> std::io::Result<()> {
        for writer in self.files.values_mut() {
            writer.flush()?;
        }
        Ok(())
    }
}