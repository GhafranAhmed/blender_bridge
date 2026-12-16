use super::hierarchy::rotate_vec3;
use crate::schema::{AnchorPoint, Constraint, GeometryType, Part, ScenePlan};
use std::collections::HashMap;

pub fn part_half_extents(part: &Part) -> [f32; 3] {
    let s = part.transform.scale;
    let raw = match &part.geometry {
        GeometryType::Box { width, depth, height } => [width * 0.5, depth * 0.5, height * 0.5],
        GeometryType::Cylinder { radius_top, radius_bottom, height, .. }
        | GeometryType::HollowCylinder { radius_top, radius_bottom, height, .. } => {
            let r = radius_top.max(*radius_bottom);
            [r, r, height * 0.5]
        }
        GeometryType::Sphere { radius, .. } => [*radius, *radius, *radius],
        GeometryType::Cone { radius_bottom, height, .. } => [*radius_bottom, *radius_bottom, height * 0.5],
        GeometryType::Torus { major_radius, minor_radius, .. } => {
            [major_radius + minor_radius, major_radius + minor_radius, *minor_radius]
        }
        GeometryType::Plane { width, depth } => [width * 0.5, depth * 0.5, 0.002],
        GeometryType::CurveSweep { control_points, .. } => {
            let (mut max_x, mut max_y, mut max_z) = (0.02_f32, 0.02_f32, 0.08_f32);
            for pt in control_points {
                max_x = max_x.max(pt[0].abs());
                max_y = max_y.max(pt[1].abs() + 0.015);
                max_z = max_z.max(pt[2].abs() + 0.08);
            }
            [max_x, max_y, max_z]
        }
    };
    [raw[0] * s[0], raw[1] * s[1], raw[2] * s[2]]
}

fn anchor_offset(part: &Part, anchor: &AnchorPoint) -> [f32; 3] {
    let [hx, hy, hz] = part_half_extents(part);
    match anchor {
        AnchorPoint::Center => [0.0, 0.0, 0.0],
        AnchorPoint::BottomCenter => [0.0, 0.0, -hz],
        AnchorPoint::TopCenter => [0.0, 0.0, hz],
        AnchorPoint::FrontCenter => [0.0, -hy, 0.0],
        AnchorPoint::RearCenter => [0.0, hy, 0.0],
        AnchorPoint::LeftCenter => [-hx, 0.0, 0.0],
        AnchorPoint::RightCenter => [hx, 0.0, 0.0],
        AnchorPoint::BottomCorner { x_sign, y_sign, inset_x, inset_y } => [
            x_sign.signum() * (hx - inset_x).max(0.0),
            y_sign.signum() * (hy - inset_y).max(0.0),
            -hz,
        ],
        AnchorPoint::TopCorner { x_sign, y_sign, inset_x, inset_y } => [
            x_sign.signum() * (hx - inset_x).max(0.0),
            y_sign.signum() * (hy - inset_y).max(0.0),
            hz,
        ],
    }
}

pub fn solve_attachment_anchors(plan: &mut ScenePlan) -> Result<(), String> {
    let snapshot: HashMap<u32, Part> = plan.parts.iter().map(|p| (p.id, p.clone())).collect();

    for constraint in &plan.constraints {
        if let Constraint::AttachAnchor {
            child_part_id,
            parent_part_id,
            child_anchor,
            parent_anchor,
            penetration_allowance_m,
        } = constraint
        {
            let parent = snapshot
                .get(parent_part_id)
                .ok_or_else(|| format!("Missing parent part {}", parent_part_id))?;
            let child_snap = snapshot
                .get(child_part_id)
                .ok_or_else(|| format!("Missing child part {}", child_part_id))?;

            if child_snap.parent_id != Some(*parent_part_id) {
                return Err(format!(
                    "AttachAnchor conflict: part {} parent_id != {}",
                    child_part_id, parent_part_id
                ));
            }

            let p_off = anchor_offset(parent, parent_anchor);
            let c_off_local = anchor_offset(child_snap, child_anchor);
            let c_off_rotated = rotate_vec3(child_snap.transform.rotation, c_off_local);
            let dir_z = if c_off_local[2] > 0.0 { 1.0 } else if c_off_local[2] < 0.0 { -1.0 } else { 0.0 };

            if let Some(child_mut) = plan.parts.iter_mut().find(|p| p.id == *child_part_id) {
                child_mut.transform.position = [
                    p_off[0] - c_off_rotated[0],
                    p_off[1] - c_off_rotated[1],
                    p_off[2] - c_off_rotated[2] + dir_z * penetration_allowance_m,
                ];
            }
        }
    }
    Ok(())
}