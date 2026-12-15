use crate::schema::{Modifier, ScenePlan};

pub fn attempt_repair(plan: &mut ScenePlan) -> Option<String> {
    for part in &mut plan.parts {
        for m in &mut part.modifiers {
            match m {
                Modifier::Bevel { width, .. } if *width > 0.025 => {
                    *width = 0.012;
                    return Some(format!("Clamped excessive bevel on '{}'", part.name));
                }
                Modifier::Subdivision { levels } if *levels > 2 => {
                    *levels = 2;
                    return Some(format!("Clamped subdivision level to 2 on '{}'", part.name));
                }
                _ => {}
            }
        }
    }
    None
}