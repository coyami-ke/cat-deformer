use std::time::Instant;

use glam::Vec2;

use crate::model::{Mesh2D, PinPoint};

mod model;

fn main() {
    use std::hint::black_box;
    use std::time::Instant;

    let mut mesh = Mesh2D::from_size(512, 512, 32, 32);
    let pins = 16;
    for i in 0..pins {
        let t = (i as f32) / (pins as f32);
        mesh.pin_points.push(PinPoint::new(
            glam::Vec2::new(t * 512.0, 0.0),
            glam::Vec2::new(t * 512.0, 256.0),
            32.0,
        ));
    }

    let iters = 1_000;
    let start = Instant::now();
    for _ in 0..iters {
        mesh.calculate_weights();
        black_box(&mesh.p);
    }
    let elapsed = start.elapsed();
    println!("avg per call: {:?}", elapsed / (iters as u32));
}
