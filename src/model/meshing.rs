use glam::Vec2;

use crate::model::{EvaluatedPin, PinPoint, Triangle};

const LN_1E4: f32 = 9.21034037;
const TWO_LN_1E4: f32 = 2.0 * LN_1E4;

pub struct Mesh2D {
    pub triangles: Vec<Triangle>,
    pub p: Vec<Vec2>,
    pub rest: Vec<Vec2>,
    pub pin_weights: Vec<Vec<f32>>,
    pub pin_weight_sum: Vec<f32>,
    pub pin_delta: Vec<Vec2>,
    pub pin_points: Vec<PinPoint>,
}

impl Mesh2D {
    pub fn apply_eval_pins(&mut self, sampled: &[EvaluatedPin]) {
        for pin in &mut self.pin_points {
            if let Some(eval_pin) = sampled.iter().find(|s| s.pin_id == pin.id) {
                pin.p = eval_pin.position;
                pin.radius = eval_pin.radius;
            }
        }
        self.calculate_weights();
    }
    pub fn calculate_weights(&mut self) {
        let num_verts = self.p.len();
        let num_pins = self.pin_points.len();

        self.pin_weights.resize_with(num_verts, Vec::new);
        self.pin_weight_sum.resize(num_verts, 0.0);
        self.pin_delta.resize(num_verts, Vec2::ZERO);

        if num_pins == 0 {
            for i in 0..num_verts {
                self.pin_weights[i].clear();
                self.pin_weight_sum[i] = 0.0;
                self.pin_delta[i] = Vec2::ZERO;
                self.p[i] = self.rest[i];
            }
            return;
        }

        let mut inv_two_sigma_sq_list = Vec::with_capacity(num_pins);
        let mut max_dist_sq_list = Vec::with_capacity(num_pins);
        let mut pin_rest_list = Vec::with_capacity(num_pins);
        let mut pin_deltas = Vec::with_capacity(num_pins);

        for k in 0..num_pins {
            let pin = self.pin_points[k];
            let sigma = pin.radius.max(0.00001);
            let inv_two_sigma_sq = -1.0 / (2.0 * sigma * sigma);

            inv_two_sigma_sq_list.push(inv_two_sigma_sq);
            max_dist_sq_list.push(TWO_LN_1E4 / (-inv_two_sigma_sq));
            pin_rest_list.push(pin.rest);
            pin_deltas.push(pin.p - pin.rest);
        }

        let mut scratch_deltas = Vec::with_capacity(num_pins);

        for i in 0..num_verts {
            let rest_i = self.rest[i];
            let weights = &mut self.pin_weights[i];
            weights.clear();
            weights.resize(num_pins, 0.0);

            scratch_deltas.clear();
            let mut weight_sum: f32 = 0.0;

            for k in 0..num_pins {
                let delta_k = pin_deltas[k];
                scratch_deltas.push(delta_k);

                let dxy = rest_i - pin_rest_list[k];
                let dist_sq = dxy.length_squared();

                if dist_sq <= max_dist_sq_list[k] {
                    let w = (dist_sq * inv_two_sigma_sq_list[k]).exp();
                    if w >= 1e-4 {
                        weights[k] = w;
                        weight_sum += w;
                    }
                }
            }

            self.pin_weight_sum[i] = weight_sum;

            let mut blended_delta = Vec2::ZERO;
            if weight_sum > 1e-6 {
                let scale = if weight_sum > 1.0 {
                    1.0 / weight_sum
                } else {
                    1.0
                };
                for k in 0..num_pins {
                    let w = weights[k];
                    if w > 0.0 {
                        blended_delta += (w * scale) * scratch_deltas[k];
                    }
                }
            }

            self.pin_delta[i] = blended_delta;
            self.p[i] = blended_delta + rest_i;
        }
    }

    pub fn from_size(width: u32, height: u32, cols: u32, rows: u32) -> Mesh2D {
        let stride: u32 = cols + 1;
        let capacity: usize = (stride * (rows + 1)) as usize;

        let mut p: Vec<Vec2> = Vec::with_capacity(capacity);
        let mut rest: Vec<Vec2> = Vec::with_capacity(capacity);

        for gy in 0..=rows {
            let v = (gy as f32) / (rows as f32);
            let y = v * (height as f32);

            for gx in 0..=cols {
                let u = (gx as f32) / (cols as f32);
                let x = u * (width as f32);

                let pos = Vec2::new(x, y);
                p.push(pos);
                rest.push(pos);
            }
        }

        let mut triangles: Vec<Triangle> = Vec::with_capacity((cols * rows * 2) as usize);

        for gy in 0..rows {
            for gx in 0..cols {
                let i00 = gy * stride + gx;
                let i10 = i00 + 1;
                let i01 = (gy + 1) * stride + gx;
                let i11 = i01 + 1;
                triangles.push(Triangle::new(i00 as usize, i10 as usize, i11 as usize));
                triangles.push(Triangle::new(i00 as usize, i11 as usize, i01 as usize));
            }
        }

        Mesh2D {
            triangles,
            p,
            rest,
            pin_weights: vec![],
            pin_weight_sum: vec![],
            pin_delta: vec![],
            pin_points: vec![],
        }
    }
}
