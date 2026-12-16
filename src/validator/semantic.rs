use crate::schema::{ObjectCategory, ScenePlan};
use crate::spatial::hierarchy::compute_world_poses;

pub fn validate_semantic(plan: &ScenePlan) -> Result<(), String> {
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
            let top_z = poses[&top.id].0[2];
            if top_z < 0.35 {
                return Err(format!("TableTop height {:.2}m is unrealistically low", top_z));
            }
        }
        ObjectCategory::Cabinet => {
            let door_count = plan.parts.iter().filter(|p| p.name.starts_with("Door_")).count();
            let shelf_count = plan.parts.iter().filter(|p| p.name.starts_with("Shelf_")).count();
            let drawer_count = plan.parts.iter().filter(|p| p.name.starts_with("Drawer_")).count();
            let valid_enclosed = door_count >= 1 && shelf_count >= 1;
            let valid_bookshelf = shelf_count >= 2;
            let valid_chest = drawer_count >= 2;
            if !valid_enclosed && !valid_bookshelf && !valid_chest {
                return Err("Cabinet must be a door+shelf cabinet, multi-shelf bookcase, or drawer chest".into());
            }
        }
        _ => {}
    }
    Ok(())
}