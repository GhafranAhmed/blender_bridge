use super::anchors::part_half_extents;
use super::hierarchy::{compute_world_poses, rotate_vec3};
use crate::schema::ScenePlan;

pub fn ground_to_floor(plan: &mut ScenePlan) {
    let world_poses = compute_world_poses(&plan.parts);
    let mut global_min_z = f32::INFINITY;

    for part in &plan.parts {
        let Some(&(w_pos, w_rot)) = world_poses.get(&part.id) else { continue };
        let [hx, hy, hz] = part_half_extents(part);

        // Evaluate all 8 local bounding corners transformed into world space
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                for sz in [-1.0_f32, 1.0] {
                    let corner = rotate_vec3(w_rot, [sx * hx, sy * hy, sz * hz]);
                    let wz = w_pos[2] + corner[2];
                    if wz < global_min_z {
                        global_min_z = wz;
                    }
                }
            }
        }
    }

    if global_min_z.is_finite() {
        for part in &mut plan.parts {
            if part.parent_id.is_none() {
                part.transform.position[2] -= global_min_z;
            }
        }
    }
}