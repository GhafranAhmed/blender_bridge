use super::parametric::AssetSpec;
use crate::schema::ObjectCategory;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatasetSplit {
    Train,
    Val,
    TestAttr,
    TestParam,
    TestLang,
}

impl DatasetSplit {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Train => "train",
            Self::Val => "val",
            Self::TestAttr => "test_attr",
            Self::TestParam => "test_param",
            Self::TestLang => "test_lang",
        }
    }
}

pub fn assign_split(spec: &AssetSpec, template_idx: usize, sample_idx: usize) -> DatasetSplit {
    let is_unseen_attr = match spec.category {
        ObjectCategory::Chair => spec.wood_idx == 1 && (spec.accent_idx % 4) == 3,
        ObjectCategory::Table => spec.wood_idx == 3,
        ObjectCategory::Cabinet => spec.wood_idx == 4 && (spec.accent_idx % 3) == 2,
        _ => false,
    };
    if is_unseen_attr {
        return DatasetSplit::TestAttr;
    }

    let is_unseen_param = match spec.category {
        ObjectCategory::Table => spec.width >= 1.62,
        ObjectCategory::Cabinet => spec.height >= 1.38,
        ObjectCategory::Chair => spec.width >= 0.56,
        _ => false,
    };
    if is_unseen_param {
        return DatasetSplit::TestParam;
    }

    if template_idx % 4 == 3 {
        return DatasetSplit::TestLang;
    }

    if sample_idx % 10 == 0 {
        DatasetSplit::Val
    } else {
        DatasetSplit::Train
    }
}