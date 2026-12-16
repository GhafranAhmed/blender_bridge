use crate::schema::{ObjectCategory, ScenePlan};
use crate::spatial::hierarchy::compute_world_poses;

pub fn validate_semantic(plan: &ScenePlan) -> Result<(), String> {
    if plan.parts.is_empty() {
        return Err("ScenePlan contains zero parts".into());
    }
    let poses = compute_world_poses(&plan.parts);

    match plan.category {
        ObjectCategory::Chair => {
            let seat = plan.parts.iter().find(|p| p.name.contains("SeatFrame"))
                .ok_or("Chair missing SeatFrame")?;
            let backrest = plan.parts.iter().find(|p| p.name.contains("Backrest"))
                .ok_or("Chair missing Backrest")?;
            let leg_count = plan.parts.iter().filter(|p| p.name.starts_with("Leg_")).count();
            if leg_count < 3 {
                return Err(format!("Chair requires >= 3 legs, found {}", leg_count));
            }
            let seat_z = poses[&seat.id].0[2];
            let back_pos = poses[&backrest.id].0;
            if back_pos[2] <= seat_z || back_pos[1] <= poses[&seat.id].0[1] {
                return Err("Chair backrest must sit above and behind the seat".into());
            }
        }
        ObjectCategory::Table => {
            let top = plan.parts.iter().find(|p| p.name.contains("TableTop"))
                .ok_or("Table missing TableTop")?;
            let leg_count = plan.parts.iter().filter(|p| p.name.starts_with("Leg_")).count();
            if leg_count < 3 {
                return Err(format!("Table requires >= 3 legs, found {}", leg_count));
            }
            if poses[&top.id].0[2] < 0.35 {
                return Err("TableTop height unrealistically low".into());
            }
        }
        ObjectCategory::Cabinet | ObjectCategory::Shelf => {
            let shelf_count = plan.parts.iter().filter(|p| p.name.contains("Shelf")).count();
            let drawer_count = plan.parts.iter().filter(|p| p.name.starts_with("Drawer_")).count();
            if shelf_count < 2 && drawer_count < 2 {
                return Err("Cabinet/Shelf requires >= 2 shelves or drawers".into());
            }
        }
        ObjectCategory::Chest => {
            if !plan.parts.iter().any(|p| p.name.contains("Lid") || p.name.contains("Arch")) {
                return Err("Chest missing top lid assembly".into());
            }
        }
        ObjectCategory::Lamp | ObjectCategory::Lantern => {
            if plan.parts.len() < 3 {
                return Err("Lamp/Lantern requires base, body/guard, and shade/cap".into());
            }
        }
        _ => {
            if plan.parts.len() < 2 {
                return Err(format!("{:?} requires multi-part structure", plan.category));
            }
        }
    }
    Ok(())
}