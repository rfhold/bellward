use crate::draw::*;

impl Frame {
    /// Chest height of a character, or just above the water for a swimmer.
    pub(crate) fn chest(&self, at: glam::Vec2, height: f32) -> f32 {
        if self.grounds {
            (height - self.depth(at)).max(0.34)
        } else {
            height
        }
    }
}
