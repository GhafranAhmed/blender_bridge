pub mod export_check;
pub mod geometric;
pub mod repair;
pub mod semantic;
pub mod structural;

use crate::bridge;
use crate::compiler;
use crate::schema::{BridgeRequest, BridgeResponse, ExportProfile, OutputPaths, ScenePlan};
use crate::spatial;

pub fn build_and_validate(
    request_id: &str,
    plan: &mut ScenePlan,
    output_paths: OutputPaths,
) -> Result<(BridgeResponse, Vec<String>), String> {
    build_and_validate_with_profile(
        request_id,
        plan,
        output_paths,
        ExportProfile::PrototypeEngineImportable,
    )
}

pub fn build_and_validate_with_profile(
    request_id: &str,
    plan: &mut ScenePlan,
    output_paths: OutputPaths,
    export_profile: ExportProfile,
) -> Result<(BridgeResponse, Vec<String>), String> {
    let mut repair_log = Vec::new();

    for attempt in 0..=2 {
        structural::validate_structural(plan)?;
        spatial::resolve_scene_constraints(plan)?;
        semantic::validate_semantic(plan)?;

        let req = BridgeRequest {
            protocol_version: 1,
            request_id: request_id.to_string(),
            mode: crate::schema::ExecutionMode::Headless,
            export_profile,
            complexity_budget: Default::default(),
            output_paths: output_paths.clone(),
            scene_plan: plan.clone(),
        };

        if let Err(err) = compiler::enforce_budget(&req) {
            if attempt < 2 {
                if let Some(msg) = repair::attempt_repair(plan) {
                    repair_log.push(msg);
                    continue;
                }
            }
            return Err(err);
        }

        let res = bridge::execute_headless(&req)?;
        if let Err(err) = geometric::validate_geometric(&req.scene_plan, &res) {
            if attempt < 2 {
                if let Some(msg) = repair::attempt_repair(plan) {
                    repair_log.push(msg);
                    continue;
                }
            }
            return Err(err);
        }

        export_check::validate_exports(&output_paths)?;
        return Ok((res, repair_log));
    }

    Err("Exceeded maximum bounded repair attempts (2)".into())
}