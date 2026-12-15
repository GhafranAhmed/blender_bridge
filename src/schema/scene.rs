use super::constraints::Constraint;
use super::geometry::{GeometryType, Modifier};
use super::transform::{PivotMode, Transform3D};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectCategory {
    Chair, Table, Cabinet, Shelf, Crate, Barrel, Chest, Lamp, Lantern, Tool, Prop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetStyle {
    LowPoly, Stylized, CleanModern, Rustic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TopologyPolicy {
    ClosedSolid, OpenSurface, CurveGeometry, DecorativeMesh,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UvProjectionMode {
    SmartProject { angle_deg: f32, margin: f32 },
    BoxProject,
    Preserve,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    pub id: u32,
    pub name: String,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub alpha: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub id: u32,
    pub name: String,
    pub parent_id: Option<u32>,
    pub topology_policy: TopologyPolicy,
    pub geometry: GeometryType,
    pub transform: Transform3D,
    pub pivot: PivotMode,
    pub material_id: u32,
    pub uv_mode: UvProjectionMode,
    pub modifiers: Vec<Modifier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenePlan {
    pub plan_version: u32,
    pub asset_name: String,
    pub category: ObjectCategory,
    pub style: AssetStyle,
    pub materials: Vec<Material>,
    pub parts: Vec<Part>,
    pub constraints: Vec<Constraint>,
}