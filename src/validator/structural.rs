use crate::schema::ScenePlan;
use std::collections::HashSet;

pub fn validate_structural(plan: &ScenePlan) -> Result<(), String> {
    if plan.parts.is_empty() {
        return Err("ScenePlan contains zero parts".into());
    }
    let mat_ids: HashSet<u32> = plan.materials.iter().map(|m| m.id).collect();
    if mat_ids.is_empty() {
        return Err("ScenePlan contains zero materials".into());
    }

    for part in &plan.parts {
        if !mat_ids.contains(&part.material_id) {
            return Err(format!("Part '{}' references unknown material {}", part.name, part.material_id));
        }
        let nums = part.transform.position.iter()
            .chain(part.transform.rotation.iter())
            .chain(part.transform.scale.iter());
        if nums.clone().any(|v| !v.is_finite()) {
            return Err(format!("Non-finite transform in part '{}'", part.name));
        }
        if part.transform.scale.iter().any(|&s| s <= 1e-4) {
            return Err(format!("Non-positive scale in part '{}'", part.name));
        }
    }
    Ok(())
}