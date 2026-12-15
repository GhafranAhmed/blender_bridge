use crate::schema::{BridgeResponse, ScenePlan, TopologyPolicy};
use std::collections::HashMap;

pub fn validate_geometric(plan: &ScenePlan, res: &BridgeResponse) -> Result<(), String> {
    if res.status != "success" {
        let msg = res.error.as_ref().map(|e| e.message.as_str()).unwrap_or("Unknown error");
        return Err(format!("Blender execution failed: {}", msg));
    }

    let policy_map: HashMap<u32, TopologyPolicy> =
        plan.parts.iter().map(|p| (p.id, p.topology_policy)).collect();

    for diag in &res.part_diagnostics {
        if diag.vertex_count == 0 || diag.face_count == 0 {
            return Err(format!("Part '{}' produced empty geometry", diag.name));
        }
        if diag.degenerate_faces > 0 {
            return Err(format!("Part '{}' has {} degenerate faces", diag.name, diag.degenerate_faces));
        }
        if matches!(policy_map.get(&diag.part_id), Some(TopologyPolicy::ClosedSolid))
            && diag.non_manifold_edges > 0
        {
            return Err(format!(
                "ClosedSolid part '{}' has {} non-manifold edges",
                diag.name, diag.non_manifold_edges
            ));
        }
    }
    Ok(())
}