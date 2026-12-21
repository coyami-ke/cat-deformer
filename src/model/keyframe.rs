use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::eval::Ease;

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct KeyFrame {
    pub frame: u32,
    pub radius: f32,
    pub position: Vec2,
    pub id_pin_point: u32,
    pub ease: Ease,
}
pub const DEFAULT_KEYFRAME_RADIUS: f32 = 32.0;
