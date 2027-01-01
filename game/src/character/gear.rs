//! Where a character's hands are, which is where spells start, and the shadow of the body.
use crate::{
    draw::*,
    sim::{Action, Actor, Fighter},
};
use glam::Vec3;

impl Frame {
    pub(crate) fn equipment(&mut self, i: usize, j: &[Vec3; 17], f: &Fighter, a: &Actor) {
        let j = &self.carried(i, j, f, a);
        let forward = pos(a.dir, 0.);
        let left = UP.cross(forward);
        let palms = [16, 10].map(|idx| j[idx] + (j[idx] - j[idx - 1]).normalize_or_zero() * 0.105);
        self.hands[i] = palms;
        if let Some(Action::Cast(s)) = f.gesture.action
            && s.braced()
        {
            self.hands[i][0] = palms[0].lerp(palms[1], 0.5);
        }
        // The bones of a mob cast their own shadow.
        if f.beast.is_some() || self.moon_shadows {
            return;
        }
        #[cfg(feature = "native")]
        if !self.figures.selected(i) || !self.shows(a.at, 4., 2.5) {
            return;
        }
        for (u, v, r) in [
            (0, 3, 0.236),
            (3, 4, 0.146),
            (8, 14, 0.134),
            (0, 6, 0.153),
            (0, 12, 0.153),
            (5, 6, 0.118),
            (6, 7, 0.095),
            (11, 12, 0.115),
            (12, 13, 0.094),
            (8, 9, 0.089),
            (9, 10, 0.07),
            (14, 15, 0.089),
            (15, 16, 0.07),
        ] {
            let x = j[u];
            let y = j[v]
                + if v == 4 {
                    (j[3] - j[2]).normalize_or(UP) * 0.135
                } else {
                    Vec3::ZERO
                };
            let d = (y - x)
                .cross(UP - pos(crate::world::ground::shadow_slope(), 0.))
                .normalize_or(left)
                * r;
            self.shadow([x - d, x + d, y + d]);
            self.shadow([x - d, y + d, y - d]);
            for center in [x, y] {
                for i in 0..8 {
                    let point =
                        |i| center + pos(circle(i as f32 * std::f32::consts::FRAC_PI_4) * r, 0.);
                    self.shadow([center, point(i), point(i + 1)]);
                }
            }
        }
    }
}
