use serde::{Deserialize, Serialize};

use crate::model::{KeyFrame, keyframe};

pub struct TimelineTrackData {
    pub pin_id: u32,
    pub label: Option<String>,
    pub keyframes: Vec<KeyFrame>,
}
impl TimelineTrackData {
    pub fn name(&self) -> String {
        self.label
            .clone()
            .unwrap_or_else(|| format!("Pin Point {}", self.pin_id))
    }

    pub fn upsert_keyframe(&mut self, keyframe: KeyFrame) {
        match self
            .keyframes
            .binary_search_by_key(&keyframe.frame, |k| k.frame)
        {
            Ok(idx) => self.keyframes[idx] = keyframe,
            Err(idx) => self.keyframes.insert(idx, keyframe),
        }
    }
}
