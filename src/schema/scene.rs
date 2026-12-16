use super::constraints::Constraint;
use super::geometry::{GeometryType, Modifier};
use super::transform::{PivotMode, Transform3D};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ObjectCategory {
    Chair,
    Table,
    Cabinet,
    Shelf,
    Crate,
    Barrel,
    Chest,
    Lamp,
    Lantern,
    Tool,
    Prop,
}

impl ObjectCategory {
    pub const ALL: [ObjectCategory; 11] = [
        Self::Chair,
        Self::Table,
        Self::Cabinet,
        Self::Shelf,
        Self::Crate,
        Self::Barrel,
        Self::Chest,
        Self::Lamp,
        Self::Lantern,
        Self::Tool,
        Self::Prop,
    ];

    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx.min(Self::ALL.len() - 1)]
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&c| c == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetStyle {
    LowPoly,
    Stylized,
    CleanModern,
    Rustic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TopologyPolicy {
    ClosedSolid,
    OpenSurface,
    CurveGeometry,
    DecorativeMesh,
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
pub enum UvProjectionMode {
    SmartProject { angle_deg: f32, margin: f32 },
    BoxProject,
    Preserve,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LegStyle {
    Straight,
    AngledOutward,
    Tapered,
    Pedestal,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackStyle {
    Flat,
    Curved,
    Slatted,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialClass {
    Wood,
    Metal,
    Plastic,
    Fabric,
    Glass,
    Stone,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticIR {
    pub category: ObjectCategory,
    pub template_id: u32,
    pub style: AssetStyle,
    pub leg_style: LegStyle,
    pub back_style: BackStyle,
    pub has_armrests: bool,
    pub compartment_count: u8,
    pub primary_material: MaterialClass,
    pub secondary_material: MaterialClass,
    pub proportions: [f32; 8],
}