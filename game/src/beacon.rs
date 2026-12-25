//! The light of the wizard's lighthouse: two slow beams that turn over the land.
use crate::{
    build::TOWN,
    draw::{Frame, Vertex, flat, pos},
    sim::Snapshot,
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec4};
use std::{f32::consts::TAU, sync::LazyLock};

/// Seconds for one turn. With two beams each place is lit twice.
const TURN: f32 = 44.;
/// The beams come down to the ground this far from the lamp, and fade out at the end.
const TOUCH: f32 = 34.;
const END: f32 = 150.;
/// How far the shaft can be seen in the air.
const SHAFT: f32 = 46.;
/// The storey of the lamp.
const GALLERY: u8 = 6;
const TINT: Vec3 = Vec3::new(0.62, 0.56, 1.);

/// The strongest lamp of the tower.
pub static LAMP: LazyLock<Option<Vec3>> = LazyLock::new(|| {
    let tower = TOWN.iter().find(|p| p.label == "beacon")?;
    let lamps = tower.house.lamps.iter();
    let lamp = lamps.max_by(|a, b| a.power.total_cmp(&b.power))?;
    Some(pos(tower.site.to_world(lamp.at.xz()), lamp.at.y))
});
/// Which way the first beam points after this many seconds.
pub fn bearing(time: f32) -> Vec2 {
    Vec2::from_angle(time * TAU / TURN)
}
/// How bright the beam is on the ground, this far from the lamp.
fn strength(far: f32) -> f32 {
    let near = ((far - TOUCH * 0.6) / (TOUCH * 0.4)).clamp(0., 1.);
    near * (1. - far / END).clamp(0., 1.).sqrt()
}

impl Frame {
    pub(crate) fn beacon(&mut self, state: &Snapshot) {
        let Some(lamp) = *LAMP else { return };
        // From the gallery and the lamp room one sees the beams, from other rooms one does not.
        let indoors =
            (self.open).is_some_and(|(i, storey)| TOWN[i].label != "beacon" || storey < GALLERY);
        if state.actors.len() < 64 || indoors {
            // The small field has no lighthouse.
            return;
        }
        let (center, foot) = (self.cam.center, flat(lamp));
        let reach = self.cam.width;
        for way in [bearing(self.time), -bearing(self.time)] {
            let along = (center - foot).dot(way);
            let power = strength(along);
            let off = (center - foot).perp_dot(way).abs();
            if power > 0. && off < reach {
                let (a, b) = ((along - reach).max(TOUCH * 0.8), along + reach);
                let wide = 1.9 + along.max(0.) * 0.018;
                self.glow(foot + way * a, foot + way * b, TINT * 1.05 * power, wide);
            }
            self.shaft(lamp, way);
        }
    }
    /// Lit air near the lamp, soft at the rim and gone where the beam nears the ground.
    fn shaft(&mut self, lamp: Vec3, way: Vec2) {
        const STEPS: usize = 12;
        let at = |t: f32| lamp + pos(way, 0.) * (t * SHAFT) - Vec3::Y * (t * SHAFT * lamp.y / 90.);
        if !(0..=4).any(|k| {
            let p = at(k as f32 / 4.);
            self.shows(flat(p), 8., p.y)
        }) {
            return;
        }
        let side = self.cam.eye.cross(at(1.) - at(0.)).normalize_or_zero();
        // High things close to the camera would be cut off, so they move back along the view.
        let (eye, center) = (self.cam.eye, pos(self.cam.center, 0.8));
        let seen = |p: Vec3| p - eye * ((p - center).dot(eye) - 23.5).max(0.);
        let row = |t: f32| {
            let p = at(t);
            let wide = side * (0.35 + 1.5 * t);
            let alpha = 0.2 * (1. - t).powi(2);
            [(p - wide, 0.), (p, alpha), (p + wide, 0.)]
                .map(|(p, a)| Vertex::new(seen(p), (TINT * 1.3).extend(a), 2., 0., 0., 0.))
        };
        for k in 0..STEPS {
            let [a, b] = [k, k + 1].map(|k| row(k as f32 / STEPS as f32));
            for i in 0..2 {
                self.fx
                    .extend([a[i], a[i + 1], b[i], a[i + 1], b[i + 1], b[i]]);
            }
        }
        self.halo(seen(lamp), 3.4, vec4(TINT.x, TINT.y, TINT.z, 0.16));
    }
}

#[test]
fn the_beam_comes_from_the_tower_and_passes_every_place() {
    let lamp = LAMP.unwrap();
    assert!(lamp.y > 15., "{lamp}");
    assert!(flat(lamp).distance(Vec2::new(97., 61.)) < 8., "{lamp}");
    assert_eq!(strength(5.), 0.);
    assert!(strength(80.) > 0.5 && strength(END) == 0.);
    // Slow enough to follow with the eye.
    let pace = bearing(1.).distance(bearing(0.)) * 60.;
    assert!((5. ..10.).contains(&pace), "{pace}");
}
