use crate::schema::{Part, ScenePlan};
use std::collections::{HashMap, HashSet};

pub fn rotate_vec3(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let [qx, qy, qz, qw] = q;
    let [vx, vy, vz] = v;
    // t = 2 * cross(q.xyz, v)
    let tx = 2.0 * (qy * vz - qz * vy);
    let ty = 2.0 * (qz * vx - qx * vz);
    let tz = 2.0 * (qx * vy - qy * vx);
    // v' = v + qw * t + cross(q.xyz, t)
    [
        vx + qw * tx + (qy * tz - qz * ty),
        vy + qw * ty + (qz * tx - qx * tz),
        vz + qw * tz + (qx * ty - qy * tx),
    ]
}

pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

pub fn validate_acyclic(plan: &ScenePlan) -> Result<(), String> {
    let ids: HashSet<u32> = plan.parts.iter().map(|p| p.id).collect();
    if ids.len() != plan.parts.len() {
        return Err("Duplicate part IDs detected in ScenePlan".into());
    }

    let parent_map: HashMap<u32, Option<u32>> =
        plan.parts.iter().map(|p| (p.id, p.parent_id)).collect();

    for part in &plan.parts {
        let mut visited = HashSet::new();
        let mut curr = part.parent_id;
        while let Some(pid) = curr {
            if !ids.contains(&pid) {
                return Err(format!("Part {} references missing parent {}", part.id, pid));
            }
            if !visited.insert(pid) {
                return Err(format!("Cycle detected in hierarchy at part {}", part.id));
            }
            curr = *parent_map.get(&pid).unwrap_or(&None);
        }
    }
    Ok(())
}

pub fn compute_world_poses(parts: &[Part]) -> HashMap<u32, ([f32; 3], [f32; 4])> {
    let part_map: HashMap<u32, &Part> = parts.iter().map(|p| (p.id, p)).collect();
    let mut cache: HashMap<u32, ([f32; 3], [f32; 4])> = HashMap::new();

    fn resolve(
        id: u32,
        part_map: &HashMap<u32, &Part>,
        cache: &mut HashMap<u32, ([f32; 3], [f32; 4])>,
    ) -> ([f32; 3], [f32; 4]) {
        if let Some(&pose) = cache.get(&id) {
            return pose;
        }
        let part = part_map[&id];
        let pose = match part.parent_id {
            None => (part.transform.position, part.transform.rotation),
            Some(pid) => {
                let (p_pos, p_rot) = resolve(pid, part_map, cache);
                let rotated_local = rotate_vec3(p_rot, part.transform.position);
                let w_pos = [
                    p_pos[0] + rotated_local[0],
                    p_pos[1] + rotated_local[1],
                    p_pos[2] + rotated_local[2],
                ];
                let w_rot = quat_mul(p_rot, part.transform.rotation);
                (w_pos, w_rot)
            }
        };
        cache.insert(id, pose);
        pose
    }

    for part in parts {
        resolve(part.id, &part_map, &mut cache);
    }
    cache
}