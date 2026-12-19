use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy)]
pub struct Prop {
    pub model: &'static str,
    pub p: Vec2,
    pub yaw: f32,
    pub scale: f32,
    pub plot: Option<usize>,
}

// Partition the castle footprint so each wall opens a continuous approach to the keep.
pub fn castle_side(p: Vec2) -> Option<usize> {
    let d = p.round() - KEEP;
    if d.x.abs() > 9. || d.y.abs() > 5. || (d.x.abs() <= 3. && (-3. ..=1.).contains(&d.y)) {
        return None;
    }
    Some(if d.x.abs() * 0.57 > d.y.abs() {
        if d.x > 0. { 1 } else { 2 }
    } else if d.y > 0. {
        0
    } else {
        3
    })
}

impl Valley {
    pub(super) fn dress(&mut self) {
        for (i, plot) in self.plots.iter().enumerate() {
            if plot.half.max_element() != 3. {
                continue;
            }
            let side = if plot.p.x > 0. { -1. } else { 1. };
            let rotate = Vec2::from_angle(-plot.yaw);
            for j in [-1., 1.] {
                self.props.push(Prop {
                    model: "fence",
                    p: plot.p + rotate.rotate(vec2(side * 3.3, j * 1.22)),
                    yaw: plot.yaw + FRAC_PI_2,
                    scale: 0.89,
                    plot: Some(i),
                });
            }
            self.props.push(Prop {
                model: if plot.model == "smithy" {
                    "barrel"
                } else {
                    "crate"
                },
                p: plot.p + rotate.rotate(vec2(-side * 2.4, 2.37)),
                yaw: plot.yaw + 0.28,
                scale: 0.92,
                plot: Some(i),
            });
        }
        for (model, x, z, yaw, scale) in [
            ("barrel", -8.42, 0.98, 0., 1.),
            ("crate", -8.67, -0.03, 0.14, 1.),
            ("crate", -9.6, 0.21, -0.4, 0.78),
            ("lamp", -3.63, 0.38, -PI, 0.94),
            ("banner", 3.56, -0.7, 0.3, 1.16),
            ("banner", -2.41, -0.91, 0.6, 1.16),
            ("cart", 9.95, 0., -0.45, 0.94),
            ("barrel", 10.64, 1.4, 0., 1.),
            ("lamp", 7.65, 6.48, PI, 1.),
            ("lamp", -7.67, 6.62, PI, 1.),
        ] {
            self.props.push(Prop {
                model,
                p: vec2(x, z),
                yaw,
                scale,
                plot: None,
            });
        }
    }

    pub(super) fn stamp(&mut self, which: usize) {
        let plot = self.plots[which];
        let r = plot.half.ceil().as_ivec2();
        for x in -r.x..=r.x {
            for z in -r.y..=r.y {
                let i = index(plot.p + vec2(x as f32, z as f32));
                let q = position(i);
                if !(q - plot.p)
                    .abs()
                    .cmple(plot.half + Vec2::splat(0.25))
                    .all()
                {
                    continue;
                }
                self.cells[i].solid = if which == 0 {
                    !castle_side(q).is_some_and(|side| self.openings[side])
                } else {
                    !self.wrecked.get(which).copied().unwrap_or(false)
                };
            }
        }
    }

    pub fn sync_damage(
        &mut self,
        houses: &[f32],
        walls: [f32; 4],
        bridges: [bool; 3],
        cuts: &[u16],
    ) -> bool {
        let openings = walls.map(|hp| hp <= 0.);
        let mut changed = self.openings != openings;
        if changed {
            self.openings = openings;
            self.stamp(0);
        }
        for (i, &hp) in houses.iter().enumerate().skip(1) {
            if self.wrecked[i] != (hp <= 0.) {
                self.wrecked[i] = hp <= 0.;
                self.stamp(i);
                changed = true;
            }
        }
        for t in &self.trees {
            let cell = &mut self.cells[index(t.p)];
            changed |= cell.solid != (t.fire >= 0.);
            cell.solid = t.fire >= 0.;
        }
        if self.cuts != cuts || self.bridges_down != bridges {
            self.bridges_down = bridges;
            for &i in &self.cuts {
                self.cells[i as usize].cliff = true;
            }
            for &i in cuts {
                self.cells[i as usize].cliff = false;
            }
            self.cuts = cuts.to_vec();
            self.grade();
            self.sculpt_damage();
            changed = true;
        }
        if changed {
            self.topology += 1;
            self.navigate();
        }
        changed
    }

    // Use the nearest cut so overlapping blasts and late joins produce identical ramps.
    pub(super) fn grade(&mut self) {
        let mut weights = vec![0.0_f32; self.cells.len()];
        for &k in &self.cuts {
            let center = position(k as usize);
            for x in -3..=3 {
                for z in -3..=3 {
                    let d = vec2(x as f32, z as f32);
                    let weight = smooth((3.8 - d.length()) / 3.);
                    let i = index(center + d);
                    weights[i] = weights[i].max(weight);
                }
            }
        }
        for (i, w) in weights.into_iter().enumerate() {
            let base = self.cells[i].base;
            self.cells[i].grade = base;
            if w == 0. {
                continue;
            }
            let p = position(i);
            let mut sum = 0.;
            for x in -3..=3 {
                for z in -3..=3 {
                    sum += self.cells[index(p + vec2(x as f32, z as f32))].base;
                }
            }
            self.cells[i].grade = base + (sum / 49. - 0.23 - base) * w * self.erodibility(p);
        }
    }
}
