//! Shader kinds of arcane matter that lies on the ground, and a helper to go round an axis.
use crate::draw::UP;
use glam::Vec3;

pub(crate) const LIP: f32 = 188.;
pub(crate) const CALM: f32 = 191.;

/// Flat vector for a direction round `axis`.
pub(crate) fn round(axis: Vec3, turn: f32) -> Vec3 {
    let side = axis.cross(UP).normalize_or(Vec3::X);
    side * turn.cos() + side.cross(axis) * turn.sin()
}
