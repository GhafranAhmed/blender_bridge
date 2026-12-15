pub mod anchors;
pub mod collision;
pub mod grounding;
pub mod hierarchy;

use crate::schema::ScenePlan;

pub fn resolve_scene_constraints(plan: &mut ScenePlan) -> Result<(), String> {
    hierarchy::validate_acyclic(plan)?;
    anchors::solve_attachment_anchors(plan)?;
    grounding::ground_to_floor(plan);
    collision::check_collisions(plan)?;
    Ok(())
}
