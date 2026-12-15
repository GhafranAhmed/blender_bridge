pub mod cabinet_recipe;
pub mod chair_recipe;
pub mod table_recipe;

use crate::schema::{ObjectCategory, ScenePlan};

pub fn build_acceptance_prototype(category: ObjectCategory) -> ScenePlan {
    match category {
        ObjectCategory::Chair => chair_recipe::build_wooden_chair_test(),
        ObjectCategory::Table => table_recipe::build_dining_table_test(),
        ObjectCategory::Cabinet => cabinet_recipe::build_wooden_cabinet_test(),
        _ => chair_recipe::build_wooden_chair_test(),
    }
}