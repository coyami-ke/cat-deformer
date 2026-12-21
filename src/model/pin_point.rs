use glam::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PinPoint {
    pub id: u32,
    pub p: Vec2,
    pub rest: Vec2,
    pub radius: f32,
}

impl PinPoint {
    pub fn new(id: u32, p: Vec2, rest: Vec2, radius: f32) -> Self {
        Self {
            id,
            p,
            rest,
            radius,
        }
    }
}
