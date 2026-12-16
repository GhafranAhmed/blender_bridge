use super::transform::Axis;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurveInterpolation {
    Poly,
    Bezier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TwistMode {
    Minimum,
    ZUp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "profile_type")]
pub enum SweepProfile {
    Circle { radius: f32, segments: u32 },
    Rectangle { width: f32, height: f32, corner_radius: f32 },
    Custom { vertices: Vec<[f32; 2]> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GeometryType {
    Box { width: f32, depth: f32, height: f32 },
    Cylinder { radius_top: f32, radius_bottom: f32, height: f32, segments: u32 },
    HollowCylinder { radius_top: f32, radius_bottom: f32, wall_thickness: f32, height: f32, segments: u32 },
    Sphere { radius: f32, rings: u32, segments: u32 },
    Cone { radius_bottom: f32, height: f32, segments: u32 },
    Torus { major_radius: f32, minor_radius: f32, major_segments: u32, minor_segments: u32 },
    Plane { width: f32, depth: f32 },
    CurveSweep {
        control_points: Vec<[f32; 3]>,
        interpolation: CurveInterpolation,
        profile: SweepProfile,
        twist_mode: TwistMode,
        cap_ends: bool,
        resolution: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MirrorOrigin {
    LocalPartOrigin,
    ParentOrigin,
    WorldOrigin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArrayOffsetMode {
    ConstantMeters,
    RelativeBounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoolOp {
    Union,
    Difference,
    Intersection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Modifier {
    Bevel { width: f32, segments: u32, angle_limit_deg: f32 },
    Mirror { axis_x: bool, axis_y: bool, mirror_origin: MirrorOrigin, use_clipping: bool },
    LinearArray { count: u32, offset_mode: ArrayOffsetMode, offset: [f32; 3] },
    Subdivision { levels: u32 },
    Taper { axis: Axis, factor: f32 },
    Inset { thickness: f32, depth: f32 },
    Extrude { distance: f32 },
    Boolean { operation: BoolOp, operand_part_id: u32, hide_operand: bool },
    SmoothByAngle { angle_deg: f32 },
}