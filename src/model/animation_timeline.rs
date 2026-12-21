use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::{
    eval::{self, easing},
    model::{DEFAULT_KEYFRAME_RADIUS, TimelineTrackData},
};

pub struct EvaluatedPin {
    pub pin_id: u32,
    pub position: Vec2,
    pub radius: f32,
}
pub struct AnimationTimeline {
    pub total_frames: u32,
    pub fps: u32,
    pub tracks: Vec<TimelineTrackData>,
}
impl AnimationTimeline {
    pub fn eval(&self, current_frame: u32) -> Vec<EvaluatedPin> {
        let frame = current_frame.min(self.total_frames);
        let mut pins = Vec::with_capacity(self.tracks.len());

        for track in &self.tracks {
            let kfs = &track.keyframes;

            let (position, radius) = match kfs.as_slice() {
                [] => (Vec2::ZERO, DEFAULT_KEYFRAME_RADIUS),
                [only] => (only.position, only.radius),
                [first, .., last] if frame <= first.frame => (first.position, first.radius),
                [.., last] if frame >= last.frame => (last.position, last.radius),
                _ => {
                    let mut sampled = (kfs[0].position, kfs[0].radius);
                    for pair in kfs.windows(2) {
                        let (a, b) = (&pair[0], &pair[1]);
                        if frame >= a.frame && frame <= b.frame {
                            let span = (b.frame - a.frame).max(1) as f32;
                            let t = ((frame - a.frame) as f32 / span).clamp(0.0, 1.0);
                            let eased_t = a.ease.sample(t);
                            let pos = a.position.lerp(b.position, eased_t);
                            let rad = a.radius + (b.radius - a.radius) * eased_t;
                            sampled = (pos, rad);
                            break;
                        }
                    }
                    sampled
                }
            };

            pins.push(EvaluatedPin {
                pin_id: track.pin_id,
                position,
                radius,
            });
        }

        pins
    }
}
