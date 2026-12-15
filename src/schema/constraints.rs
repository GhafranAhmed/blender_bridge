use super::transform::Axis;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AnchorPoint {
    Center,
    BottomCenter,
    TopCenter,
    FrontCenter,
    RearCenter,
    LeftCenter,
    RightCenter,
    BottomCorner {
        x_sign: f32,
        y_sign: f32,
        inset_x: f32,
        inset_y: f32,
    },
    TopCorner {
        x_sign: f32,
        y_sign: f32,
        inset_x: f32,
        inset_y: f32,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Constraint {
    AttachAnchor {
        child_part_id: u32,
        parent_part_id: u32,
        child_anchor: AnchorPoint,
        parent_anchor: AnchorPoint,
        penetration_allowance_m: f32,
    },
    GroundContact {
        part_id: u32,
    },
    SymmetryPair {
        left_part_id: u32,
        right_part_id: u32,
        axis: Axis,
    },
    Clearance {
        part_a: u32,
        part_b: u32,
        min_distance_m: f32,
    },
    SupportRequired {
        supported_part_id: u32,
        supporter_part_id: u32,
    },
}