use super::anchors::part_half_extents;
use super::hierarchy::compute_world_poses;
use crate::schema::{Constraint, ScenePlan};
use std::collections::HashMap;

pub fn check_collisions(plan: &ScenePlan) -> Result<(), String> {
    let world_poses = compute_world_poses(&plan.parts);
    let mut joint_allowance: HashMap<(u32, u32), f32> = HashMap::new();

    for c in &plan.constraints {
        match c {
            Constraint::AttachAnchor {
                child_part_id,
                parent_part_id,
                penetration_allowance_m,
                ..
            } => {
                joint_allowance.insert((*child_part_id, *parent_part_id), *penetration_allowance_m + 0.005);
                joint_allowance.insert((*parent_part_id, *child_part_id), *penetration_allowance_m + 0.005);
            }
            Constraint::SupportRequired {
                supported_part_id,
                supporter_part_id,
            } => {
                joint_allowance.insert((*supported_part_id, *supporter_part_id), 0.045);
                joint_allowance.insert((*supporter_part_id, *supported_part_id), 0.045);
            }
            _ => {}
        }
    }

    for i in 0..plan.parts.len() {
        for j in (i + 1)..plan.parts.len() {
            let a = &plan.parts[i];
            let b = &plan.parts[j];
            let (pos_a, _) = world_poses[&a.id];
            let (pos_b, _) = world_poses[&b.id];
            let ext_a = part_half_extents(a);
            let ext_b = part_half_extents(b);

            let overlap_x = (ext_a[0] + ext_b[0]) - (pos_a[0] - pos_b[0]).abs();
            let overlap_y = (ext_a[1] + ext_b[1]) - (pos_a[1] - pos_b[1]).abs();
            let overlap_z = (ext_a[2] + ext_b[2]) - (pos_a[2] - pos_b[2]).abs();

            if overlap_x > 0.0 && overlap_y > 0.0 && overlap_z > 0.0 {
                let min_pen = overlap_x.min(overlap_y).min(overlap_z);
                let allowed = joint_allowance.get(&(a.id, b.id)).copied().unwrap_or(0.002);
                if min_pen > allowed {
                    return Err(format!(
                        "Prohibited intersection ({:.3}m > {:.3}m) between '{}' and '{}'",
                        min_pen, allowed, a.name, b.name
                    ));
                }
            }
        }
    }
    Ok(())
}