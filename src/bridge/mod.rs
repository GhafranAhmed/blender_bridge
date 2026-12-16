use crate::schema::{BridgeRequest, BridgeResponse};
use std::fs;
use std::path::Path;
use std::process::Command;

pub const BLENDER_PATH: &str =
    r"C:\Users\PashaSpace\Downloads\blender-3.6.23-windows-x64\blender-3.6.23-windows-x64\blender.exe";

fn write_atomic_json<T: serde::Serialize>(path: &str, data: &T) -> std::io::Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = format!("{}.tmp", path);
    let json = serde_json::to_string_pretty(data).map_err(std::io::Error::other)?;
    fs::write(&tmp_path, json)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

pub fn execute_headless(req: &BridgeRequest) -> Result<BridgeResponse, String> {
    let req_path = format!("temp/{}_req.json", req.request_id);
    let res_path = format!("temp/{}_res.json", req.request_id);

    write_atomic_json(&req_path, req).map_err(|e| format!("Request write failed: {}", e))?;

    let output = Command::new(BLENDER_PATH)
        .args([
            "--background",
            "--python",
            "bridge/bridge_executor.py",
            "--",
            &req_path,
            &res_path,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn Blender: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "Blender error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let res_str =
        fs::read_to_string(&res_path).map_err(|e| format!("Response read failed: {}", e))?;
    serde_json::from_str(&res_str).map_err(|e| format!("Invalid response JSON: {}", e))
}
pub fn execute_environment(req: &crate::env::layout::EnvironmentBridgeRequest) -> Result<BridgeResponse, String> {
    let req_path = format!("temp/{}_env_req.json", req.request_id);
    let res_path = format!("temp/{}_env_res.json", req.request_id);

    write_atomic_json(&req_path, req).map_err(|e| format!("Env request write failed: {}", e))?;

    let output = Command::new(BLENDER_PATH)
        .args([
            "--background",
            "--python",
            "bridge/scene_assembler.py",
            "--",
            &req_path,
            &res_path,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn Blender for environment: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "Blender environment error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let res_str =
        fs::read_to_string(&res_path).map_err(|e| format!("Env response read failed: {}", e))?;
    serde_json::from_str(&res_str).map_err(|e| format!("Invalid env response JSON: {}", e))
}
pub fn execute_rigged_character(req: &crate::rig::planner::RigBridgeRequest) -> Result<BridgeResponse, String> {
    let req_path = format!("temp/{}_rig_req.json", req.request_id);
    let res_path = format!("temp/{}_rig_res.json", req.request_id);

    write_atomic_json(&req_path, req).map_err(|e| format!("Rig request write failed: {}", e))?;

    let output = Command::new(BLENDER_PATH)
        .args([
            "--background",
            "--python",
            "bridge/rig_animator.py",
            "--",
            &req_path,
            &res_path,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn Blender for rigging: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "Blender rig error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let res_str =
        fs::read_to_string(&res_path).map_err(|e| format!("Rig response read failed: {}", e))?;
    serde_json::from_str(&res_str).map_err(|e| format!("Invalid rig response JSON: {}", e))
}

pub fn execute_living_world(req: &crate::env::world::LivingWorldBridgeRequest) -> Result<BridgeResponse, String> {
    let req_path = format!("temp/{}_world_req.json", req.request_id);
    let res_path = format!("temp/{}_world_res.json", req.request_id);

    write_atomic_json(&req_path, req).map_err(|e| format!("World request write failed: {}", e))?;

    let output = Command::new(BLENDER_PATH)
        .args([
            "--background",
            "--python",
            "bridge/scene_assembler.py",
            "--",
            &req_path,
            &res_path,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn Blender for living world: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "Blender world error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let res_str =
        fs::read_to_string(&res_path).map_err(|e| format!("World response read failed: {}", e))?;
    serde_json::from_str(&res_str).map_err(|e| format!("Invalid world response JSON: {}", e))
}