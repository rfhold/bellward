//! Rock with weight: masses that stand shoulder to shoulder in rows, each in layers with ledges and
//! chipped edges, and broken blocks at their foot. A region needs only a row of numbers and its colors.
use super::{
    super::super::draw::*,
    STONE, blend,
    form::Form,
    rock::{Block, ROCK, thick},
};
use crate::terrain::cave::{self, FLOOR, Look, PLAN};
use glam::{Vec2, Vec3, vec2};
use std::{f32::consts::TAU, sync::LazyLock};

#[derive(Clone, Copy)]
pub(super) struct Crag {
    pub form: Form,
    /// Metres to a mass along the wall.
    pub wide: f32,
    /// Metres to its top before the eye, and on the far side.
    pub tall: [f32; 2],
    /// Metres to a layer, and how far each stands back behind the one below it.
    pub layer: f32,
    pub step: f32,
    /// How often a layer juts out instead, a wall has a buttress, and blocks lie at its foot.
    pub juts: f32,
    pub big: f32,
    pub broken: f32,
    /// How often one great mass stands in the wall.
    pub great: f32,
    /// Metres the rock rises from row to row on the far side.
    pub back: f32,
}
/// The rock of the region here.
pub(super) fn crag(p: Vec2) -> Crag {
    let slab = Crag {
        form: Form::Slab,
        wide: 1.95,
        tall: [0.8, 3.3],
        layer: 1.25,
        step: 0.11,
        juts: 0.28,
        big: 0.42,
        broken: 0.5,
        great: 0.2,
        back: 0.75,
    };
    let of = |form: Form, wide: f32, tall: [f32; 2], back: f32| Crag {
        form,
        wide,
        tall,
        back,
        ..slab
    };
    match cave::look(p) {
        Look::Web => slab,
        Look::Ember => Crag {
            broken: 0.35,
            great: 0.3,
            ..of(Form::Basalt, 2.2, [0.85, 3.2], 0.6)
        },
        Look::Ice => Crag {
            big: 0.35,
            broken: 0.35,
            great: 0.25,
            ..of(Form::Ice, 2.3, [0.85, 3.3], 0.55)
        },
        Look::Snow => Crag {
            big: 0.3,
            broken: 0.55,
            great: 0.15,
            ..of(Form::Snow, 2.6, [0.8, 2.6], 0.5)
        },
        Look::Quarry => Crag {
            big: 0.15,
            broken: 0.35,
            great: 0.,
            ..of(Form::Sawn, 1.9, [0.8, 1.7], 0.95)
        },
        Look::Yard => Crag {
            big: 0.1,
            broken: 0.5,
            great: 0.,
            ..of(Form::Sawn, 1.35, [0.8, 2.3], 0.6)
        },
        Look::Deep => Crag {
            broken: 0.12,
            great: 0.,
            ..of(Form::Cut, 2.4, [0.8, 2.9], 0.85)
        },
        Look::Pool => Crag {
            big: 0.5,
            broken: 0.3,
            great: 0.3,
            ..of(Form::Wet, 2.3, [0.8, 2.9], 0.5)
        },
        Look::Cove => Crag {
            big: 0.35,
            broken: 0.6,
            great: 0.2,
            ..of(Form::Wet, 1.9, [0.75, 2.3], 0.4)
        },
        Look::Burrow => Crag {
            big: 0.4,
            broken: 0.45,
            great: 0.12,
            ..of(Form::Earth, 2.1, [0.75, 2.3], 0.35)
        },
        Look::Mine => Crag {
            big: 0.25,
            broken: 0.55,
            great: 0.12,
            ..of(Form::Hewn, 2.2, [0.8, 2.8], 0.5)
        },
        Look::Cinder => Crag {
            big: 0.35,
            broken: 0.8,
            great: 0.25,
            ..of(Form::Slag, 1.8, [0.75, 2.9], 0.55)
        },
        Look::River => Crag {
            big: 0.55,
            broken: 0.2,
            great: 0.2,
            ..of(Form::Strata, 2.6, [0.8, 2.9], 0.3)
        },
        Look::Fungus => Crag {
            big: 0.35,
            broken: 0.3,
            great: 0.25,
            ..of(Form::Bracket, 2.1, [0.8, 3.0], 0.5)
        },
        Look::Sink => Crag {
            big: 0.4,
            broken: 0.4,
            great: 0.25,
            ..of(Form::Green, 2.3, [0.85, 3.1], 0.5)
        },
        Look::Camp => Crag {
            broken: 0.2,
            great: 0.,
            ..of(Form::Stakes, 2.2, [0.8, 2.3], 0.4)
        },
        Look::Tomb => Crag {
            broken: 0.06,
            great: 0.,
            ..of(Form::Royal, 2.6, [0.8, 2.5], 0.35)
        },
    }
}
/// The place of her funnel, from its mouth into the rock.
pub(super) const LAIR: [Vec2; 2] = [vec2(-337.6, -207.6), vec2(-342., -212.6)];
pub(super) fn at_lair(p: Vec2) -> f32 {
    crate::terrain::to_segment(p, LAIR[0], LAIR[1]).0
}
/// The largest skin hangs over the rock here, which is low round it.
const SHELL: Vec2 = vec2(-293.3, -214.6);
/// The most the rock may rise, for things that lean over it.
fn under(p: Vec2) -> f32 {
    if at_lair(p) < 4. {
        0.9
    } else {
        1.5 + (p.distance(SHELL) - 4.2).max(0.) * 1.2
    }
}
/// Slow rise and fall along the walls, from 0 to 1.
fn swell(p: Vec2) -> f32 {
    let a = (p.x * 0.31 + p.y * 0.17).sin() + (p.y * 0.37 - p.x * 0.11 + 1.7).sin();
    0.5 + 0.25 * a
}
impl Block {
    /// Metres to the top of its first row, for an eye in this direction.
    pub(super) fn rise(&self, c: &Crag, eye: Vec2) -> f32 {
        let middle = (self.a + self.b) / 2.;
        let t = ((0.35 - self.into.dot(eye)) / 0.9).clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        let swell = swell(middle);
        let mut tall = c.tall[0] * (0.85 + 0.3 * swell);
        tall += (c.tall[1] * (0.62 + 0.62 * swell) - tall) * t;
        // The wall is highest round her funnel, and open where that stands.
        let lair = at_lair(middle);
        tall *= 1. + 0.35 * t * (1. - (lair - 8.).abs() / 6.).max(0.);
        tall.min(under(middle)).min(self.room(eye, 0.)).max(0.6)
    }
    /// How high a row this deep in the rock may be, so that the floor behind it stays in sight.
    fn room(&self, eye: Vec2, deep: f32) -> f32 {
        let from = (self.a + self.b) / 2. + self.into * deep;
        (thick(from, -eye, 9.) + 0.6) / 0.9
    }
}

/// The same for all of a mass: nobody may disappear behind one of its ends.
fn hides(m: &Mass, eye: Vec2) -> f32 {
    let room =
        |t: f32| (thick(m.at + m.along * m.half.x * t, -eye, 9.) - m.half.y * 0.5 + 0.6) / 0.9;
    [-0.8, 0., 0.8]
        .map(room)
        .into_iter()
        .fold(f32::MAX, f32::min)
}

/// One mass: its middle, the way of the wall, half its size along and across, foot and top.
pub(super) struct Mass {
    pub at: Vec2,
    pub along: Vec2,
    pub half: Vec2,
    pub foot: f32,
    pub top: f32,
}

impl Frame {
    pub(super) fn rock_mass(&mut self, m: &Mass, c: &Crag, tones: (Vec3, Vec3), key: usize) {
        match c.form {
            Form::Ice | Form::Snow => return self.iced(m, c, tones, key),
            Form::Sawn | Form::Royal => return self.sawn(m, tones, key),
            Form::Earth | Form::Stakes => return self.earth(m, tones, key),
            Form::Hewn => return self.hewn(m, tones, key),
            Form::Slag => return self.slag(m, tones, key),
            Form::Basalt => return self.six_sided(m, tones, key),
            Form::Wet => return self.wet(m, tones, key),
            Form::Strata => return self.strata(m, tones, key),
            Form::Bracket => return self.bracket(m, tones, key),
            Form::Green => return self.green(m, c, tones, key),
            // Behind the dressed wall the rock is raw.
            Form::Slab | Form::Cut => {}
        }
        let n = 6 + key % 2;
        let turn = 0.5 * rand(key + 1);
        let corners: Vec<Vec2> = (0..n)
            .map(|k| {
                let d =
                    circle((k as f32 + turn + 0.5 * (rand(key + k + 3) - 0.5)) * TAU / n as f32);
                // Between a circle and a box, so that neighbours close up.
                let d = d / (d.x.abs().powi(3) + d.y.abs().powi(3)).cbrt();
                d * (0.90 + 0.16 * rand(key + k + 23))
            })
            .collect();
        let high = m.top - m.foot;
        let layer = c.layer * (0.72 + 0.7 * rand(key + 45));
        let layers = ((high / layer).round() as usize).max(1);
        let tip = circle(rand(key + 41) * TAU) * (0.05 + 0.09 * rand(key + 43)) * high.min(1.5);
        let place = |k: usize, size: f32, y: f32| {
            let d = corners[k % n] * m.half * size;
            let share = ((y - m.foot) / high).clamp(0., 1.);
            pos(
                m.at + m.along * d.x + m.along.perp() * d.y,
                y + corners[k % n].dot(tip) * share,
            )
        };
        let (dark, pale) = tones;
        let middle = pos(m.at, 0.);
        let mut size = 1.04;
        let mut low = m.foot;
        for j in 0..layers {
            let k = key + j * 71;
            let next = if j + 1 == layers {
                m.top
            } else {
                m.foot + high * (j as f32 + 1. + 0.4 * (rand(k + 5) - 0.5)) / layers as f32
            };
            let bevel = 0.13_f32.min((next - low) * 0.3);
            let tone = dark.lerp(pale, 0.15 + 0.6 * rand(k + 7));
            let (inner, after) = if j + 1 == layers {
                (size - 0.13, 0.)
            } else {
                let step = if rand(k + 11) < c.juts {
                    0.05
                } else {
                    -c.step * (0.5 + rand(k + 13))
                };
                (size - 0.10, size + step)
            };
            for i in 0..n {
                let side = tone * (0.80 + 0.30 * rand(k + i + 17));
                let [a, b] = [place(i, size * 1.03, low), place(i + 1, size * 1.03, low)];
                let [e, d] = [i, i + 1].map(|i| place(i, size, next - bevel));
                let [g, f] = [i, i + 1].map(|i| place(i, inner, next));
                let out = ((a + b) / 2. - middle).with_y(0.05);
                let foot = side * 0.62;
                self.plane([a, b, d, e], [foot, foot, side, side], out, STONE);
                self.plane([e, d, f, g], [tone * 1.55; 4], out + UP * 1.5, STONE);
                if after > 0. && after < inner {
                    let [p, q] = [i, i + 1].map(|i| place(i, after * 1.02, next));
                    let (rim, near) = (tone * 1.25, tone * 0.7);
                    self.plane([g, f, q, p], [rim, rim, near, near], UP, STONE);
                }
            }
            if j + 1 == layers {
                let peak = pos(m.at, m.top + 0.05);
                for i in 0..n {
                    let [a, b] = [i, i + 1].map(|i| place(i, inner, next));
                    let c = tone * (1.02 + 0.16 * rand(k + i + 31));
                    self.plane([a, b, peak, peak], [c, c, c * 0.86, c * 0.86], UP, STONE);
                }
            }
            (size, low) = (if after > 0. { after } else { size }, next);
        }
    }
    /// A block that broke off.
    pub(super) fn broken(&mut self, at: Vec2, r: f32, tones: (Vec3, Vec3), key: usize) {
        let c = Crag {
            form: Form::Slab,
            wide: 1.,
            tall: [1.; 2],
            layer: 9.,
            step: 0.,
            juts: 0.,
            big: 0.,
            broken: 0.,
            great: 0.,
            back: 0.,
        };
        let m = Mass {
            at,
            along: circle(rand(key) * TAU),
            half: vec2(r, r * (0.6 + 0.4 * rand(key + 2))),
            foot: FLOOR - 0.05,
            top: FLOOR + r * (0.7 + 0.7 * rand(key + 4)),
        };
        self.rock_mass(&m, &c, tones, key);
    }
    pub(super) fn cave_crag(&mut self, i: usize, c: &Crag, eye: Vec2) {
        let b = &ROCK.blocks[i];
        let middle = (b.a + b.b) / 2.;
        let long = b.a.distance(b.b);
        let along = (b.b - b.a).normalize_or_zero();
        let (dark, pale) = blend(middle);
        let foot = b.foot();
        let tones = |dim: f32| (dark * 0.82 * dim, pale * 1.12 * dim);
        // Blocks at the foot, in heaps with gaps between them.
        if foot > FLOOR - 0.1 && rand(b.key + 61) < c.broken {
            for n in 0..2 + b.key % 4 {
                let k = b.key + 200 + n * 13;
                let r = 0.10 + 0.24 * rand(k) * rand(k + 1);
                let t = 0.3 + 0.55 * rand(b.key + 63) + 0.35 * (rand(k + 2) - 0.5);
                let at = b.a.lerp(b.b, t.clamp(0.05, 0.95)) - b.into * (0.32 - r) * rand(k + 3);
                self.broken(at, r, tones(1.1), k);
            }
        }
        if let Some(m) = b.stump {
            let far = middle.distance(m);
            let half = vec2(long * 0.6, (far * 0.42).max(0.4));
            let at = middle + b.into * (half.y - 0.06);
            let top = FLOOR + 0.8 + 0.75 * rand(b.key + 9);
            let side = Mass {
                at,
                along,
                half,
                foot,
                top,
            };
            self.rock_mass(&side, c, tones(1.), b.key);
            // The heart of the rock, drawn by the first of its sides.
            if b.next[0] > i {
                let half = Vec2::splat((far * 0.72).max(0.5));
                let heart = Mass {
                    at: m,
                    along,
                    half,
                    foot,
                    top: FLOOR + 1.75,
                };
                self.rock_mass(&heart, c, tones(1.), b.key + 5);
            }
            return;
        }
        let high = b.rise(c, eye);
        let ends = [b.a, b.b];
        let row = |far: f32, h: [f32; 2]| {
            [0, 1].map(|j| pos(ends[j] + b.ends[j] * far.min(b.deep[j].max(0.1)), h[j]))
        };
        // What closes the gaps between the masses: a dark back, a lid, and an end in thin rock.
        let beside = b.next.map(|n| {
            let other = &ROCK.blocks[n];
            other.rise(&other.crag, eye)
        });
        // Behind the flat walls of the kings the lid shows, so it is the top of the rock there.
        let royal = c.form == Form::Royal;
        let lid = beside.map(|h| FLOOR + h.min(high) * if royal { 0.93 } else { 0.7 });
        let shut = match c.form {
            Form::Royal => dark * 0.8,
            // Round stones leave a view between them.
            Form::Wet => dark.lerp(pale, 0.35) * 0.72,
            _ => dark * 0.34,
        };
        let front = pos(-b.into, 0.2);
        let [a0, b0] = row(0.3, [foot; 2]);
        let [a1, b1] = row(0.4, lid);
        let [a2, b2] = row(3.2, lid);
        let [a3, b3] = row(7., lid);
        self.plane([a0, b0, b1, a1], [shut; 4], front, STONE);
        self.plane(
            [a1, b1, b2, a2],
            [shut, shut, shut * 0.6, shut * 0.6],
            UP,
            STONE,
        );
        self.plane(
            [a2, b2, b3, a3],
            [shut * 0.6, shut * 0.6, dark * 0.13, dark * 0.13],
            UP,
            STONE,
        );
        let [a4, b4] = row(7., [foot; 2]);
        self.plane([a3, b3, b4, a4], [dark * 0.13; 4], -front, STONE);

        let deep = b.deep[0].min(b.deep[1]);
        let far_side = b.into.dot(eye) < -0.15;
        let lair = at_lair(middle) < 4.;
        // The first row makes the edge.
        let big = long > 1.6 && rand(b.key + 9) < c.big;
        let n = if big {
            1
        } else {
            ((long / c.wide).round() as usize).max(1)
        };
        // What people and goblins built stands before the rock.
        match c.form {
            Form::Cut => self.dressed(i, eye, tones(1.)),
            Form::Royal => self.royal(i, eye, tones(1.)),
            Form::Stakes => self.stakes(i, eye),
            _ => {}
        }
        let built = matches!(c.form, Form::Cut | Form::Royal);
        for k in 0..if built { 0 } else { n } {
            let key = b.key * 3 + k * 97;
            let t = (k as f32 + 0.5 + 0.16 * (rand(key + 51) - 0.5)) / n as f32;
            let deep = (0.6 + 0.45 * rand(key + 53)).min(deep.max(0.3));
            let out = if c.form == Form::Stakes {
                -0.30
            } else if big {
                0.24
            } else {
                0.10 * rand(key + 55)
            };
            let half = vec2(long / n as f32 * (0.56 + 0.08 * rand(key + 57)), deep);
            let grown = if big {
                1.24
            } else {
                0.76 + 0.38 * rand(key + 59)
            };
            // Benches of a quarry differ by whole courses.
            let more = if c.form == Form::Sawn && rand(key + 81) < 0.36 {
                0.64
            } else {
                0.
            };
            let top = (high * grown + more).min(b.room(eye, 0.)).max(0.5);
            let one = Mass {
                at: b.a.lerp(b.b, t) + b.into * (half.y - out),
                along,
                half,
                foot,
                top: FLOOR + top,
            };
            let one = Mass {
                top: one.top.min(FLOOR + hides(&one, eye).max(0.5)),
                ..one
            };
            self.rock_mass(&one, c, tones(1.), key);
        }
        // Between round stones a corner with one thin end would stay open, so one more lies there.
        let far = b.deep[0].max(b.deep[1]).min(2.6);
        if c.form == Form::Wet && deep < 1.9 && far > deep + 0.12 {
            let j = usize::from(b.deep[1] > b.deep[0]);
            let tip = ends[j] + b.ends[j] * far;
            let one = Mass {
                at: (b.a + b.b + tip) / 3.,
                along: (tip - ends[1 - j]).normalize_or(along),
                half: vec2(ends[1 - j].distance(tip) * 0.46, far.min(long) * 0.40),
                foot,
                top: FLOOR + (high * 1.04).min(b.room(eye, 0.)).max(0.5),
            };
            let top = one.top.min(FLOOR + hides(&one, eye).max(0.5));
            self.rock_mass(&Mass { top, ..one }, c, tones(0.92), b.key * 11 + 5);
        }
        // Here and there one great mass carries the roof.
        if deep > 2.2 && !lair && rand(b.key + 13) < c.great {
            let half = vec2(1.7 + 0.7 * rand(b.key + 14), 1.5);
            let top = (high * 1.32 + 0.2)
                .min(b.room(eye, 0.))
                .min(under(middle) + 0.3);
            let one = Mass {
                at: middle + b.into * (half.y - 0.27),
                along,
                half,
                foot,
                top: FLOOR + top,
            };
            if hides(&one, eye) > high * 0.9 {
                let one = Mass {
                    top: one.top.min(FLOOR + hides(&one, eye)),
                    ..one
                };
                self.rock_mass(&one, c, tones(1.12), b.key * 7 + 3);
            }
        }
        // The rows behind it get higher, wider and darker.
        for (r, (far, dim)) in [(1.95, 0.70), (3.7, 0.42), (5.6, 0.22)]
            .into_iter()
            .enumerate()
        {
            if deep < far + 0.3 || lair {
                break;
            }
            let [p, q] = row(far, [0.; 2]).map(flat);
            let wide = p.distance(q);
            let n = ((wide / (c.wide * (1.5 + 0.35 * r as f32))).round() as usize).max(1);
            if wide < 0.5 {
                continue;
            }
            for k in 0..n {
                let key = b.key * 5 + k * 89 + (r + 1) * 1009;
                let t = (k as f32 + 0.5 + 0.2 * (rand(key + 51) - 0.5)) / n as f32;
                let up = if far_side {
                    c.back * (r as f32 + 0.35 + 0.8 * rand(key + 59))
                } else {
                    0.12 * rand(key + 59)
                };
                let limit = b.room(eye, far).min(under(p.lerp(q, t)));
                let top = (high + up).min(limit).max(0.55);
                let one = Mass {
                    at: p.lerp(q, t),
                    along: (q - p).normalize_or(along),
                    half: vec2(wide / n as f32 * 0.62, 1.05 + 0.25 * rand(key + 53)),
                    foot: FLOOR + (high * 0.45).min(top - 0.3),
                    top: FLOOR + top,
                };
                self.rock_mass(&one, c, tones(dim), key);
            }
        }
        match c.form {
            Form::Ice if deep > 1.2 && rand(b.key + 71) < 0.30 => {
                self.spears(b, high, b.room(eye, 0.).min(high * 1.5), pale);
            }
            Form::Earth => self.roots(b, high),
            Form::Hewn => self.timber(b, high),
            Form::Basalt => self.cracks(b, 0.45),
            Form::Slag => self.cracks(b, 0.16),
            Form::Wet => self.drips(b, pale),
            _ => {}
        }
        self.curtain(b, c, eye);
    }
}

impl Frame {
    /// The inside of thick rock, which sinks into the dark.
    pub(super) fn cave_heart(&mut self, id: (i32, i32), eye: Vec2) {
        const N: i32 = 5;
        let size = super::rock::TILE / N as f32;
        // Under all of it lies a dark bed, so that no gap shows nothing at all.
        let low = vec2(id.0 as f32, id.1 as f32) * super::rock::TILE;
        for i in 0..16 * 16 {
            let a = low + vec2((i % 16) as f32, (i / 16) as f32);
            let open = |i: i32| PLAN.under(a + vec2((i % 3) as f32, (i / 3) as f32) * 0.48 + 0.02);
            if (0..9).any(open) {
                continue;
            }
            let c = blend(a).0 * 0.30;
            let q = [a, a + Vec2::X, a + 1., a + Vec2::Y];
            self.plane(q.map(|p| pos(p, FLOOR + 0.25)), [c; 4], UP, STONE);
        }
        for i in 0..N * N {
            let c = glam::ivec2(id.0 * N + i % N, id.1 * N + i / N);
            let key = super::seed(c.as_vec2() * size);
            let own = vec2(rand(key + 1), rand(key + 2)) * 0.5 + 0.25;
            let p = (c.as_vec2() + own) * size;
            if PLAN.under(p) {
                continue;
            }
            let ring =
                |far: f32| (0..14).any(|k| PLAN.under(p + circle(k as f32 * TAU / 14.) * far));
            if let Some(k) = (1..11).find(|&k| ring(k as f32 * 0.6)) {
                // Lower rock between the rows, which is seen only where these leave a gap.
                let far = k as f32 * 0.6;
                if far > 1.5 && at_lair(p) > 4. {
                    self.filling(p, size, far, eye, key);
                }
                continue;
            }
            let Some(far) = (0..8).map(|k| 7. + k as f32).find(|far| ring(*far)) else {
                continue;
            };
            let (dark, pale) = blend(p);
            let dim = 0.24 * (1. - (far - 7.) / 8.);
            let top = (1.2 + 0.7 * rand(key + 3)).min(under(p));
            let one = Mass {
                at: p,
                along: circle(turned(p, key)),
                half: vec2(size * 0.74, size * 0.66),
                foot: FLOOR + 0.2,
                top: FLOOR + top.min((far - 1.) / 0.9),
            };
            let layers = Crag {
                layer: 9.,
                ..crag(p)
            };
            self.rock_mass(&one, &layers, (dark * dim, pale * dim), key);
        }
    }
    fn filling(&mut self, p: Vec2, size: f32, far: f32, eye: Vec2, key: usize) {
        let off = |b: &Block| crate::terrain::to_segment(p, b.a, b.b).0;
        let near = |x: &&Block, y: &&Block| off(x).total_cmp(&off(y));
        let wall = ROCK.blocks.iter().min_by(near).unwrap();
        let c = wall.crag;
        let (dark, pale) = blend(p);
        let dim = 0.56 - 0.06 * far;
        let one = Mass {
            at: p,
            along: circle(turned(p, key)),
            // Never wider than the rock round it, or it stands out of the wall.
            half: Vec2::splat((size * 0.74).min((far - 0.7) / 1.25)),
            foot: FLOOR + 0.1,
            top: FLOOR + wall.rise(&c, eye) * (0.80 + 0.12 * rand(key + 3)),
        };
        let top = one.top.min(FLOOR + hides(&one, eye).min(under(p)).max(0.5));
        let c = Crag { layer: 9., ..c };
        self.rock_mass(&Mass { top, ..one }, &c, (dark * dim, pale * dim), key);
    }
}

/// Which way a mass inside the rock turns. What was sawn lies in line with the rest.
fn turned(p: Vec2, key: usize) -> f32 {
    match crag(p).form {
        Form::Sawn | Form::Royal => 0.,
        _ => rand(key + 4) * TAU,
    }
}

/// Metres to the side of the nearest rock that stands alone.
pub(super) fn to_stump(p: Vec2) -> f32 {
    static STUMPS: LazyLock<Vec<(Vec2, Vec2)>> = LazyLock::new(|| {
        let alone = ROCK.blocks.iter().filter(|b| b.stump.is_some());
        alone.map(|b| (b.a, b.b)).collect()
    });
    let far = |s: &(Vec2, Vec2)| crate::terrain::to_segment(p, s.0, s.1).0;
    STUMPS.iter().map(far).fold(f32::MAX, f32::min)
}
/// Metres from here to the nearest wall, up to `most`.
pub(super) fn to_wall(p: Vec2, most: f32) -> f32 {
    let rock = to_rock(p, most);
    if rock >= most || to_stump(p) > rock + 0.6 {
        return rock;
    }
    // A rock that stands alone is no wall, so look past it.
    let mut near = most;
    for b in ROCK.blocks.iter().filter(|b| b.stump.is_none()) {
        near = near.min(crate::terrain::to_segment(p, b.a, b.b).0);
    }
    near
}
/// Metres from here to the nearest rock, up to `most`.
pub(super) fn to_rock(p: Vec2, most: f32) -> f32 {
    let mut far = 0.25;
    while far < most {
        let n = (far * 5.) as usize + 6;
        if (0..n).any(|i| !PLAN.under(p + circle(i as f32 * TAU / n as f32) * far)) {
            return far;
        }
        far += 0.35;
    }
    most
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sim::WORLD, terrain::cave};
    use std::collections::HashMap;

    /// Rock, silk and skins may cover somebody in passing, but never hide him for longer.
    #[test]
    fn nobody_disappears_behind_the_rock() {
        // Behind the statues of the masons a few places more are out of sight, and under the root, the
        // caps and the tree yet more. There the outline of a body shows through.
        let mut bad = vec![];
        for (name, most, low, high) in [
            ("queen", 100, vec2(-346., -219.), vec2(-256., -159.)),
            ("troll", 100, vec2(-276., -400.), vec2(-226., -348.)),
            ("gate", 25, vec2(-441., -237.), vec2(-401., -198.)),
            ("quarry", 60, vec2(-524., -263.), vec2(-442., -212.)),
            ("hollow", 10, vec2(192., -199.), vec2(220., -170.)),
            ("workings", 60, vec2(-186., -75.), vec2(-153., -44.)),
            ("cinder", 60, vec2(-233., -123.), vec2(-202., -85.)),
            ("underfire", 60, vec2(-276., -165.), vec2(-232., -121.)),
            ("cold fork", 30, vec2(-313., -272.), vec2(-293., -250.)),
            ("frost watch", 60, vec2(-274., -341.), vec2(-252., -320.)),
            ("pool", 60, vec2(-405., -229.), vec2(-370., -196.)),
            ("grove", 15, vec2(-401., -131.), vec2(-344., -72.)),
            ("camp", 40, vec2(-425., -70.), vec2(-406., -49.)),
            ("sinkhole", 35, vec2(-469., -44.), vec2(-432., -4.)),
            ("river", 60, vec2(-312., -89.), vec2(-229., -29.)),
            ("tombs", 60, vec2(-291., 18.), vec2(-250., 96.)),
            ("sunken", 45, vec2(-339., 99.), vec2(-313., 124.)),
            ("goblins", 60, vec2(48., -196.), vec2(76., -173.)),
            ("cove", 60, vec2(-134., 132.), vec2(-104., 152.)),
            ("den", 60, vec2(-163., -379.), vec2(-138., -357.)),
        ] {
            hides_nobody(name, most, low, high, &mut bad);
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    fn hides_nobody(name: &str, most: usize, from: Vec2, to: Vec2, bad: &mut Vec<String>) {
        let mut f = Frame::default();
        let (low, high) = (
            super::super::rock::tile(from - 4.),
            super::super::rock::tile(to + 4.),
        );
        for side in 0..8 {
            let flat_eye = circle(side as f32 * TAU / 8.);
            let eye = pos(flat_eye * 0.66913, 0.74314);
            // Everything is laid on the floor along the view, in bins of half a metre.
            let fall = |p: Vec3| flat(p) - flat(eye) / eye.y * (p.y - FLOOR);
            let mut faces = 0;
            let mut bins: HashMap<(i32, i32), Vec<[Vec3; 3]>> = HashMap::new();
            for z in low.1..=high.1 {
                for x in low.0..=high.0 {
                    for part in [-1, side] {
                        let patch = f.cave_tile((x, z, part), flat_eye);
                        faces += patch.still.len() / 3;
                        for t in patch.still.chunks(3) {
                            let t = [0, 1, 2].map(|i| Vec3::from(t[i].position));
                            if t.iter().all(|p| p.y < FLOOR + 0.3) {
                                continue;
                            }
                            let q = t.map(|p| fall(p) * 2.);
                            let a = q[0].min(q[1]).min(q[2]).floor().as_ivec2();
                            let b = q[0].max(q[1]).max(q[2]).floor().as_ivec2();
                            for z in a.y..=b.y {
                                for x in a.x..=b.x {
                                    bins.entry((x, z)).or_default().push(t);
                                }
                            }
                        }
                    }
                }
            }
            let hidden = |p: Vec3| {
                let q = fall(p);
                let bin = (q * 2.).floor().as_ivec2();
                bins.get(&bin.into()).into_iter().flatten().any(|t| {
                    let [a, b, c] = t.map(fall);
                    let all = (b - a).perp_dot(c - a);
                    let (u, v) = ((q - a).perp_dot(c - a) / all, (b - a).perp_dot(q - a) / all);
                    let y = t[0].y + (t[1].y - t[0].y) * u + (t[2].y - t[0].y) * v;
                    all.abs() > 1e-6 && u >= 0. && v >= 0. && u + v <= 1. && y > p.y + 0.02
                })
            };
            let (mut all, mut lost) = (0, vec![]);
            let size = (to - from).as_ivec2();
            for i in 0..size.x * size.y {
                let p = from + vec2((i % size.x) as f32, (i / size.x) as f32);
                let room = PLAN.under(p) && WORLD.room(p, WORLD.stand(p, FLOOR));
                if !room || cave::drop(p) > 0. {
                    continue;
                }
                all += 1;
                if [0.3, 0.9, 1.55].iter().all(|h| hidden(pos(p, FLOOR + h))) {
                    lost.push(p);
                }
            }
            println!(
                "HIDDEN {name} side {side}: {} of {all}, {faces} faces",
                lost.len()
            );
            if lost.len() * most >= all {
                bad.push(format!("{name} side {side}: {lost:?}"));
            }
        }
    }
}
