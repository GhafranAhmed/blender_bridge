use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PivotMode {
    BottomCenter,
    Center,
    TopCenter,
    RearCenter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform3D {
    pub position: [f32; 3], // Meters (Z-up, -Y forward)
    pub rotation: [f32; 4], // Unit quaternion [x, y, z, w]
    pub scale: [f32; 3],    // Strictly positive (> 1e-4)
}

impl Transform3D {
    pub fn from_pos(x: f32, y: f32, z: f32) -> Self {
        Self {
            position: [x, y, z],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0, 1.0, 1.0],
        }
    }

    pub fn from_pos_euler_deg(pos: [f32; 3], euler_deg: [f32; 3]) -> Self {
        let (rx, ry, rz) = (
            euler_deg[0].to_radians() * 0.5,
            euler_deg[1].to_radians() * 0.5,
            euler_deg[2].to_radians() * 0.5,
        );
        let (sx, cx) = rx.sin_cos();
        let (sy, cy) = ry.sin_cos();
        let (sz, cz) = rz.sin_cos();

        let qx = sx * cy * cz - cx * sy * sz;
        let qy = cx * sy * cz + sx * cy * sz;
        let qz = cx * cy * sz - sx * sy * cz;
        let qw = cx * cy * cz + sx * sy * sz;
        let norm = (qx * qx + qy * qy + qz * qz + qw * qw).sqrt().max(1e-6);

        Self {
            position: pos,
            rotation: [qx / norm, qy / norm, qz / norm, qw / norm],
            scale: [1.0, 1.0, 1.0],
        }
    }
}