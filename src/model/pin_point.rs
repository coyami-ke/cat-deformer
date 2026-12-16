use glam::Vec2;

#[derive(Clone, Copy)]
pub struct PinPoint {
    pub p: Vec2,
    pub rest: Vec2,
    pub radius: f32,
}
impl PinPoint {
    pub fn new(p: Vec2, rest: Vec2, radius: f32) -> PinPoint {
        PinPoint {
            p: p,
            rest: rest,
            radius: radius,
        }
    }
}
