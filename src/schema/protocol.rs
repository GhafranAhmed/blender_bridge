use super::scene::ScenePlan;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    Headless,
    Interactive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportProfile {
    PrototypeEngineImportable,
    ProductionBaked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplexityBudget {
    pub max_parts: u32,
    pub max_evaluated_vertices: u32,
    pub max_evaluated_faces: u32,
    pub max_array_instances: u32,
    pub max_subdivision_level: u32,
    pub max_execution_ms: u64,
}

impl Default for ComplexityBudget {
    fn default() -> Self {
        Self {
            max_parts: 32,
            max_evaluated_vertices: 15_000,
            max_evaluated_faces: 15_000,
            max_array_instances: 16,
            max_subdivision_level: 2,
            max_execution_ms: 15_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputPaths {
    pub blend_path: String,
    pub glb_path: String,
    pub preview_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeRequest {
    pub protocol_version: u32,
    pub request_id: String,
    pub mode: ExecutionMode,
    pub export_profile: ExportProfile,
    pub complexity_budget: ComplexityBudget,
    pub output_paths: OutputPaths,
    pub scene_plan: ScenePlan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartDiagnostics {
    pub part_id: u32,
    pub name: String,
    pub vertex_count: usize,
    pub face_count: usize,
    pub non_manifold_edges: usize,
    pub boundary_edges: usize,
    pub degenerate_faces: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeError {
    pub code: String,
    pub operation_id: Option<u32>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeResponse {
    pub protocol_version: u32,
    pub request_id: String,
    pub status: String,
    pub blender_version: String,
    pub execution_ms: u128,
    pub part_diagnostics: Vec<PartDiagnostics>,
    pub error: Option<BridgeError>,
    pub warnings: Vec<String>,
}