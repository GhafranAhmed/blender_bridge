pub mod editor;
use crate::schema::{BridgeRequest, GeometryType, Modifier};

pub fn enforce_budget(req: &BridgeRequest) -> Result<(), String> {
    let plan = &req.scene_plan;
    let budget = &req.complexity_budget;

    if plan.parts.is_empty() || plan.parts.len() as u32 > budget.max_parts {
        return Err(format!(
            "Part count {} outside allowed range 1..={}",
            plan.parts.len(),
            budget.max_parts
        ));
    }

    let mut est_verts: u32 = 0;
    for part in &plan.parts {
        for v in part.transform.position.iter().chain(part.transform.rotation.iter()) {
            if !v.is_finite() {
                return Err(format!("Non-finite transform value in part '{}'", part.name));
            }
        }
        if part.transform.scale.iter().any(|&s| !s.is_finite() || s <= 1e-4) {
            return Err(format!("Invalid scale in part '{}'", part.name));
        }

        let mut part_verts = match &part.geometry {
            GeometryType::Box { .. } => 24,
            GeometryType::Cylinder { segments, .. } => segments * 4,
            GeometryType::HollowCylinder { segments, .. } => segments * 8,
            GeometryType::Sphere { rings, segments, .. } => rings * segments,
            GeometryType::Cone { segments, .. } => segments * 3,
            GeometryType::Torus { major_segments, minor_segments, .. } => major_segments * minor_segments,
            GeometryType::Plane { .. } => 4,
            GeometryType::CurveSweep { control_points, resolution, .. } => {
                (control_points.len() as u32) * resolution * 8
            }
        };

        for m in &part.modifiers {
            match m {
                Modifier::LinearArray { count, .. } if *count > budget.max_array_instances => {
                    return Err(format!("Array count {} exceeds budget {}", count, budget.max_array_instances));
                }
                Modifier::LinearArray { count, .. } => part_verts *= count,
                Modifier::Subdivision { levels } if *levels > budget.max_subdivision_level => {
                    return Err(format!("Subdivision {} exceeds budget {}", levels, budget.max_subdivision_level));
                }
                Modifier::Subdivision { levels } => part_verts *= 4_u32.pow(*levels),
                Modifier::Bevel { segments, .. } => part_verts *= segments + 1,
                _ => {}
            }
        }
        est_verts += part_verts;
    }

    if est_verts > budget.max_evaluated_vertices {
        return Err(format!(
            "Estimated vertices ({}) exceed budget ({})",
            est_verts, budget.max_evaluated_vertices
        ));
    }
    Ok(())
}