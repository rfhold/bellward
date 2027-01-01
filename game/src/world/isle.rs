//! The island in the sky, the air round it, and the fall. The view has no perspective, so all depth is made
//! here: the land below is a small pale picture that follows the view slowly, and clouds lie in layers that
//! follow it at their own speed. `isle/land.rs` builds the island itself. In a fall the view sinks past the
//! rock into a cloud, and comes out of it wide and high above the real place of the landing.
use crate::{
    draw::*,
    sim::{
        Actor, Snapshot,
        bell::{self, Step},
        isle,
        play::Fighter,
    },
    terrain::{Area, FALLS, Site, TERRAIN},
    world::kept::{Patch, Rooted},
};
use glam::{Mat4, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::{f32::consts::TAU, sync::LazyLock};

mod land;
use land::{HAZE, LAND, SUN};

/// Kind of a plain color that no lamp changes.
const PLAIN: f32 = 184.;
/// Size of the land below against the real one.
const SMALL: f32 = 0.030;
/// The place of the world that lies under the middle of the island.
const UNDER: Vec2 = vec2(60., -120.);
const CELL: f32 = 9.;
/// Metres along the eye from the player to the land and to the clouds. The picture ends 40 m behind.
const DEEP: f32 = -38.4;
const CLOUD: f32 = -36.5;

/// Depth, share of the way of the view, size of a cloud and pace in the wind: three layers of cloud, and
/// the shadow of the island on the second.
const BANKS: [(f32, f32, f32, f32); 4] = [
    (95., 0.08, 1.25, 1.),
    (60., 0.18, 2.3, 2.),
    (60., 0.18, 0., 0.),
    (30., 0.38, 3.9, 3.),
];
/// Metres that the view can go before a kept bank shows its end, and seconds that its shape is good for.
const SLACK: f32 = 1.5;
const LASTS: f32 = 2.;
/// A layer on the graphics card, and what the view was when it was built.
pub(crate) struct Bank {
    solid: u64,
    soft: u64,
    here: Vec3,
    spot: Vec2,
    time: f32,
    view: Vec2,
}
#[derive(Default)]
pub(crate) struct Banks {
    look: Option<(f32, f32, f32, Vec3)>,
    all: [Option<Bank>; BANKS.len()],
}

/// A square of the land below with the colors of its corners. The last number is how much there is of it.
struct Field {
    at: Vec2,
    colors: [Vec4; 4],
}
/// The color, and how much of it there is: the sea ends in haze.
fn paint(p: Vec2) -> Option<Vec4> {
    let ocean = TERRAIN.ocean(p);
    if ocean > FALLS {
        return None;
    }
    let shore = TERRAIN.shore(p);
    let key = (p.x * 7. + p.y * 131.).abs() as usize;
    let c = if ocean > 0. || shore > 0. {
        let deep = (ocean / FALLS).clamp(0., 1.);
        rgb(0x7fb4bd).lerp(rgb(0x5f8fb4), deep.sqrt())
    } else {
        let c = rgb(match TERRAIN.area(p) {
            Area::Road => 0xb3a878,
            Area::Beach => 0xdcca9c,
            Area::Meadows => 0x96ad66,
            Area::Hills => 0x84a062,
            Area::Desert => 0xdcb87c,
            Area::Swamp => 0x6f8a66,
            Area::Tundra => 0xdbe4ea,
            Area::Haunted => 0x7b7894,
            Area::Waste => 0x8d6a60,
        });
        let wood = TERRAIN.wood(p).map_or(0., |w| w.share.min(1.));
        c.lerp(rgb(0x55785a), 0.6 * wood) * (0.94 + 0.12 * rand(key))
    };
    let rim = 1. - ((ocean / FALLS - 0.25) / 0.75).clamp(0., 1.);
    Some((c * rim).extend(rim))
}
/// Coarse while it is far away and pale, fine for a fall.
static BELOW: LazyLock<[Vec<Field>; 2]> = LazyLock::new(|| [2. * CELL, CELL].map(fields));
fn fields(cell: f32) -> Vec<Field> {
    let n = ((TERRAIN.high - TERRAIN.low) / cell).ceil().as_ivec2() + 1;
    let place = |x: i32, y: i32| TERRAIN.low + vec2(x as f32, y as f32) * cell;
    // Far land has soft borders, so each corner takes the mean of what is round it.
    let corners: Vec<Vec4> = (0..n.x * n.y)
        .map(|i| {
            let p = place(i % n.x, i / n.x);
            let round = (0..9).map(|k| {
                let q = p + vec2((k % 3) as f32 - 1., (k / 3) as f32 - 1.) * cell * 0.6;
                let color = (!TERRAIN.sky(q)).then(|| paint(q)).flatten();
                color.unwrap_or(Vec4::ZERO)
            });
            round.sum::<Vec4>() / 9.
        })
        .collect();
    let mut out = vec![];
    for i in 0..(n.x - 1) * (n.y - 1) {
        let (x, y) = (i % (n.x - 1), i / (n.x - 1));
        let colors = [(0, 0), (1, 0), (1, 1), (0, 1)]
            .map(|(a, b)| corners[((y + b) * n.x + x + a) as usize]);
        if colors.iter().any(|c| c.w > 0.) {
            out.push(Field {
                at: place(x, y),
                colors,
            });
        }
    }
    out
}
struct Part {
    low: Vec3,
    high: Vec3,
    all: Vec<Vertex>,
}
/// The island in squares of ten metres, and after them the loose rocks.
static PARTS: LazyLock<Vec<Part>> = LazyLock::new(|| {
    let mut squares = std::collections::BTreeMap::<[i32; 2], Vec<Vertex>>::new();
    for t in LAND.core.chunks(3).chain(LAND.fine.chunks(3)) {
        let [x, _, z] = t[0].position;
        let square = [x, z].map(|v| (v / 10.).floor() as i32);
        squares.entry(square).or_default().extend(t);
    }
    let lumps = LAND.lumps.iter().map(|l| l.1.clone());
    let parts = squares.into_values().chain(lumps).map(|all| {
        let points = || all.iter().map(|v| Vec3::from(v.position));
        Part {
            low: points().fold(Vec3::MAX, Vec3::min),
            high: points().fold(Vec3::MIN, Vec3::max),
            all,
        }
    });
    parts.collect()
});
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Width of the picture in the air, and the one of the first look at the land below the cloud.
const CLOSE: [f32; 2] = [12., 15.5];
pub(crate) const AFAR: f32 = 80.;
/// Share of the height below the cloud that one's own view shows. The rest is made by its width.
const KEEP: f32 = 0.35;
/// What a fall does to one's own view.
pub(crate) struct View {
    pub width: f32,
    pub lift: f32,
    /// How far the body is drawn toward the eye, and how much larger.
    pub push: f32,
    pub grow: f32,
}
pub(crate) fn view(leap: &isle::Leap, lag: f32, lift: f32, own: f32) -> View {
    let time = leap.time(lag);
    let air = own.clamp(CLOSE[0], CLOSE[1]);
    if !leap.below() {
        return View {
            width: own + (air - own) * ease(0., 34., time),
            // The view comes after the body.
            lift: leap.height((time - 4.).max(0.)),
            push: up(leap.height(time)).max(14. * ease(-38., -24., time - leap.change as f32)),
            grow: 1.,
        };
    }
    if leap.down == 0 {
        let left = leap.left(lift);
        let grow = 1. + (AFAR / air - 1.) * left;
        return View {
            width: air * grow,
            lift: leap.ground + KEEP * (lift - leap.ground),
            // No more than the picture is deep.
            push: (0.36 * air * grow).min(26.) * (left * 3.).min(1.),
            grow,
        };
    }
    // It stays close until the body is up again.
    let back = ease(50., 104., leap.down as f32 - lag);
    View {
        width: air + (own - air) * back,
        lift,
        push: 0.,
        grow: 1.,
    }
}
/// Metres toward the eye that bring a body so far under the turf back to its height. The figures are
/// drawn as if they were in water below it. In the picture it stays at its place.
fn up(high: f32) -> f32 {
    1.35 * (1.2 - high).max(0.) * ease(0.4, -1.2, high)
}
/// The view turns so that the island lies beside or behind the falling body and not before it.
pub(crate) fn swing(leap: &isle::Leap, lag: f32, yaw: f32) -> f32 {
    if leap.below() {
        return 0.;
    }
    let cost = |turn: f32| {
        let eye = circle(yaw + turn).perp() * 0.9;
        let mut hidden = 0.;
        for i in 1..10 {
            let ticks = i as f32 * 8.;
            let out = 1. - (-ticks / 36.).exp();
            let at = leap.from + leap.way * (leap.far * out);
            let high = leap.height(ticks) + 0.8;
            for low in [0., -2., -4.] {
                if low > high && TERRAIN.shore(at + eye * (low - high)) < -0.2 + 0.4 * low {
                    hidden += 1. / 9.;
                }
            }
        }
        // Rock that rushes past behind the body shows how fast it falls.
        let behind = circle(yaw + turn).perp().dot(leap.way);
        hidden + turn.abs() * 0.32 - 0.72 * behind
    };
    let all: [f32; 17] = std::array::from_fn(|i| i as f32 * 0.25 - 2.);
    let turn = all.into_iter().min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
    turn.unwrap_or(0.) * ease(3., 38., leap.time(lag))
}
/// How the air is now. It is all at rest on the island.
struct Air {
    /// Share of the fall as far as the cloud.
    share: f32,
    /// Metres that the player has fallen.
    fallen: f32,
}
type Tinted = (Vec3, Vec3);
/// The parts of a triangle above and below this height, as fans.
fn halves(all: [Tinted; 3], y: f32) -> [Vec<Tinted>; 2] {
    let mut out = [vec![], vec![]];
    for i in 0..3 {
        let (a, b) = (all[i], all[(i + 1) % 3]);
        out[usize::from(a.0.y < y)].push(a);
        if (a.0.y < y) != (b.0.y < y) {
            let t = (y - a.0.y) / (b.0.y - a.0.y);
            let cut = (a.0.lerp(b.0, t), a.1.lerp(b.1, t));
            out[0].push(cut);
            out[1].push(cut);
        }
    }
    out
}
impl Air {
    /// Size of the land below. Under the cloud it is `CLOSE / AFAR`.
    fn land(&self) -> f32 {
        let t = self.share * self.share;
        SMALL.powf(1. - t) * 0.17_f32.powf(t)
    }
}
impl Frame {
    /// Seen from the player: metres to the right, up in the picture, and toward the eye.
    fn seen(&self, p: Vec3) -> Vec3 {
        let d = p - self.here();
        vec3(
            d.dot(self.cam.right),
            d.dot(self.cam.up),
            d.dot(self.cam.eye),
        )
    }
    fn unseen(&self, q: Vec3) -> Vec3 {
        self.here() + self.cam.right * q.x + self.cam.up * q.y + self.cam.eye * q.z
    }
    /// The feet of whoever the view follows.
    fn here(&self) -> Vec3 {
        pos(self.cam.center, 0.) + self.cam.eye * (self.cam.lift / self.cam.eye.y)
    }
    fn on_screen(&self, w: Vec2) -> Vec2 {
        vec2(w.dot(flat(self.cam.right)), w.dot(flat(self.cam.up)))
    }
    /// The height at which a body is drawn.
    pub(crate) fn high(&self, f: &Fighter, a: &Actor, mine: bool) -> f32 {
        match f.leap {
            Some(l) if !l.below() => a.lift + l.height(l.time(self.lag)),
            Some(l) if mine => l.ground + KEEP * (a.lift - l.ground),
            _ => a.lift,
        }
    }
    /// Brings one's own body before everything else in a fall, and another one that nothing covers.
    /// `from` counts what was drawn before it.
    pub(crate) fn nearer(&mut self, from: [usize; 3], f: &Fighter, at: Vec2, mine: bool) {
        let [push, grow] = match f.leap.filter(|l| !l.below()) {
            _ if mine => self.cam.near,
            Some(l) => {
                let high = l.height(l.time(self.lag));
                let to = flat(self.cam.eye) / self.cam.eye.y;
                let mut rock = (0..5).map(|i| -1.5 * i as f32).filter(|low| *low > high);
                let covered = rock.any(|low| TERRAIN.shore(at + to * (low - high)) < 0.4 * low);
                [if covered { 0. } else { up(high) }, 1.]
            }
            None => return,
        };
        if push == 0. && grow == 1. {
            return;
        }
        let middle = pos(at, 0.8);
        let to = middle + self.cam.eye * push;
        let [solid, fx, mats] = from;
        for v in self.solid[solid..].iter_mut().chain(&mut self.fx[fx..]) {
            v.position = (to + (Vec3::from(v.position) - middle) * grow).to_array();
        }
        let whole = Mat4::from_translation(to)
            * Mat4::from_scale(Vec3::splat(grow))
            * Mat4::from_translation(-middle);
        for m in &mut self.figures.mats[mats..] {
            m[0] = whole * m[0];
        }
    }
    pub(crate) fn sky(&mut self, state: &Snapshot) {
        let me = state.you();
        let people = state.play.iter().flat_map(|p| &p.fighters);
        let leap = people.clone().nth(me).and_then(|f| f.leap);
        let half = vec2(self.cam.width, self.cam.width / self.cam.ratio) * 0.5;
        let up = leap.filter(|l| !l.below());
        if TERRAIN.sky(self.cam.spot()) {
            let time = up.map_or(0., |l| l.time(self.lag));
            let air = Air {
                share: up.map_or(0., |l| time / l.change as f32),
                fallen: up.map_or(0., |l| -l.height(time)).max(0.),
            };
            self.below(&air, half);
            self.clouds(&air, half);
            self.birds(&air, half);
            self.island(state);
            // It is day up there, also on faces and clothes.
            let at = self.cam.spot();
            self.glow(at, at, vec3(1.02, 0.86, 0.66), 16.);
        }
        for (i, (a, f)) in state.actors.iter().zip(people).enumerate() {
            let Some(l) = f.leap else { continue };
            let time = l.time(self.lag);
            if l.off == isle::Off::Bell {
                let lift = if l.below() { a.lift } else { l.height(time) };
                self.gilded(&l, pos(a.at, lift), time);
                if l.below() {
                    self.shadow_of(&l, a, i == me);
                }
                continue;
            }
            if !l.below() {
                self.crumbs(&l, time);
                if i != me {
                    self.lost(&l, a.at, time);
                }
            } else if l.down == 0 {
                self.shadow_of(&l, a, i == me);
            } else {
                self.thump(pos(a.at, l.ground), l.face, l.down as f32 - self.lag, i);
            }
        }
        if let Some(l) = leap.filter(|l| l.down == 0) {
            let left = if l.below() {
                l.left(state.actors[me].lift)
            } else {
                1.
            };
            let time = l.time(self.lag);
            if l.below() {
                self.evening(left, half);
                self.scatter(time - l.change as f32 - 12., half);
            }
            self.cloud_mist(time, l.change as f32, half);
            if l.off != isle::Off::Bell {
                self.rush(time, left, half);
            }
        }
    }
    /// Haze, and the land far down.
    fn below(&mut self, air: &Air, half: Vec2) {
        // Deep blue at the foot of the picture and pale light at its head: air, not water.
        let haze = |y: f32| {
            let y = y / half.y;
            let low = rgb(HAZE).lerp(rgb(0x8d9fd6), ease(0.1, -1.1, y));
            low.lerp(rgb(0xefd9d4), 0.85 * ease(-0.1, 1.15, y))
        };
        let bands = [-1.2, -0.6, 0., 0.6, 1.2].map(|y| (y * half.y, haze(y * half.y)));
        for w in bands.windows(2) {
            let [(a, c), (b, d)] = [w[0], w[1]];
            let x = half.x * 1.1;
            let q = [(-x, a, c), (x, a, c), (x, b, d), (-x, b, d)].map(|(x, y, c)| {
                let p = self.unseen(vec3(x, y, DEEP - 0.6));
                Vertex::new(p, c.extend(1.), PLAIN, 0., 0., 0.)
            });
            self.solid.extend([0, 1, 2, 0, 2, 3].map(|i| q[i]));
        }
        let k = air.land();
        let fine = usize::from(air.share > 0.);
        let cell = [2. * CELL, CELL][fine];
        // On the island the view moves over the land. In a fall the landing place comes to the middle.
        let middle = TERRAIN.isle.as_ref().map_or(Vec2::ZERO, |i| i.middle());
        let home = UNDER + (self.cam.spot() - middle);
        let start = self.on_screen(isle::LANDING - home) * SMALL;
        // Under the cloud it lies a little lower than the body.
        let to = start * (1. - air.share).powi(2) - vec2(0., 1.9 * air.share);
        let clear = 0.20 + 0.22 * ease(0.1, 0.7, air.share);
        let warm = Vec3::ONE.lerp(vec3(1.18, 1.2, 1.14), ease(0.1, 0.6, air.share));
        let (b, d) = (
            self.on_screen(vec2(cell, 0.)) * k,
            self.on_screen(vec2(0., cell)) * k,
        );
        for p in &BELOW[fine] {
            let a = to + self.on_screen(p.at - isle::LANDING) * k;
            let (m, r) = (a + (b + d) * 0.5, (b.abs() + d.abs()) * 0.5);
            if (m.abs() - r).cmpgt(half * 1.1).any() || self.hidden(m.extend(DEEP), r.length()) {
                continue;
            }
            let at = [a, a + b, a + b + d, a + d];
            let v: [Vertex; 4] = std::array::from_fn(|i| {
                let c = p.colors[i];
                let c = haze(at[i].y) * (1. - clear * c.w) + c.truncate() * warm * clear;
                let p = self.unseen(at[i].extend(DEEP));
                Vertex::new(p, c.extend(1.), PLAIN, 0., 0., 0.)
            });
            self.solid.extend([0, 1, 2, 0, 2, 3].map(|i| v[i]));
        }
    }
    /// One round head of a cloud, bright toward the sun. It thins out below `base`. The full part of a
    /// thick one is drawn like a solid thing, so that nothing behind it costs time.
    #[allow(clippy::too_many_arguments)]
    fn head(
        &mut self,
        at: Vec3,
        r: f32,
        tint: [Vec3; 2],
        base: f32,
        a: f32,
        key: usize,
        nearer: &[(Vec2, f32)],
    ) {
        const MOST: usize = 36;
        // A large one needs more corners to be round, by its size in the picture.
        let n = (((r / self.cam.width).sqrt() * 74.) as usize).clamp(9, MOST);
        let sun = vec2(SUN.dot(self.cam.right), SUN.dot(self.cam.up)).normalize_or(Vec2::Y);
        let sun = sun * 0.8 + vec2(0., 0.35);
        let full = base + r * 0.9;
        let tone = |lit: f32| tint[0].lerp(tint[1], ease(0., 1., lit));
        let thin = |f: &Self, (q, c): Tinted, a: f32| {
            let a = a * ease(base, full, q.y);
            Vertex::new(f.unseen(q), c.extend(a), 2., 0., 0., 0.)
        };
        // Kind 184 darkens what does not look straight up.
        let shade = 1. / (0.86 + 0.14 * self.cam.eye.y);
        let thick = |f: &Self, (q, c): Tinted| {
            Vertex::new(f.unseen(q), (c * shade).extend(1.), PLAIN, 0., 0., 0.)
        };
        let phase = rand(key) * 9.;
        // Each corner is worked out once: its place, and its vertices on the rim and past it.
        let mut rim = [(Vec3::ZERO, Vec3::ZERO); MOST];
        for (i, corner) in rim.iter_mut().take(n).enumerate() {
            let turn = i as f32 * TAU / n as f32 + key as f32;
            let bent = 0.05 * (turn * 3. + phase).sin() + 0.03 * (turn * 5.).cos();
            let d = Vec2::from_angle(turn) * vec2(1., 0.88);
            let c = tone(0.46 + 0.62 * d.dot(sun));
            *corner = (at + (d * r * (1. + bent)).extend(0.), c);
        }
        let ring = rim.map(|q| {
            [
                thin(self, q, a),
                thin(self, (at + (q.0 - at) * 1.07, q.1), 0.),
            ]
        });
        let solid = rim.map(|q| thick(self, q));
        let middle = (at, tone(0.46));
        let core = [thin(self, middle, a), thick(self, middle)];
        // Under the full part of a nearer head, less its dents and the chords between its corners.
        let under = |all: &[Vec3]| {
            nearer.iter().any(|(c, r)| {
                all.iter().all(|q| {
                    let d = (q.truncate() - *c) / vec2(1., 0.88);
                    q.y > base + r * 0.9 && d.length_squared() < (r * 0.86).powi(2)
                })
            })
        };
        let past = rim.map(|q| at + (q.0 - at) * 1.07);
        for i in 0..n {
            let j = (i + 1) % n;
            let lowest = middle.0.y.min(rim[i].0.y).min(rim[j].0.y);
            let highest = middle.0.y.max(rim[i].0.y).max(rim[j].0.y);
            // A piece of it can be out of sight too, and right at its foot it is all air.
            let (b, c) = (past[i], past[j]);
            if b.y.max(c.y).max(at.y) <= base {
                continue;
            }
            let middle_of = (at + b + c) / 3.;
            let reach = [at, b, c].map(|q| q.distance(middle_of));
            if self.hidden(middle_of, reach[0].max(reach[1]).max(reach[2])) {
                continue;
            }
            if under(&[at, rim[i].0, rim[j].0]) {
                // Nothing of it is seen.
            } else if a < 1. || highest <= full {
                self.fx.extend([core[0], ring[i][0], ring[j][0]]);
            } else if lowest >= full {
                self.solid.extend([core[1], solid[i], solid[j]]);
            } else {
                let [up, low] = halves([middle, rim[i], rim[j]], full);
                for k in 2..up.len() {
                    let face = [up[0], up[k - 1], up[k]].map(|q| thick(self, q));
                    self.solid.extend(face);
                }
                for k in 2..low.len() {
                    let face = [low[0], low[k - 1], low[k]].map(|q| thin(self, q, a));
                    self.fx.extend(face);
                }
            }
            let foot = rim[i].0.y.max(rim[j].0.y) <= base;
            let off = self.hidden((b + c) / 2., b.distance(c) * 0.5 + 0.08 * r);
            if !foot && !off && !under(&[rim[i].0, rim[j].0, b, c]) {
                let ([b, c], [d, e]) = (ring[i], ring[j]);
                self.fx.extend([b, d, e, b, e, c]);
            }
        }
    }
    /// Is a round thing so far down out of the picture, or all behind the turf of the island?
    fn hidden(&self, at: Vec3, r: f32) -> bool {
        let half = vec2(self.cam.width, self.cam.width / self.cam.ratio) * 0.5;
        let slack = self.world.slack;
        if (at.truncate().abs() - r).cmpgt(half + slack).any() {
            return true;
        }
        if self.cam.lift != 0. {
            return false;
        }
        let q = self.unseen(at);
        let ground = q - self.cam.eye * (q.y / self.cam.eye.y);
        // Half a metre more, for the turf ends in teeth and a way has gaps.
        TERRAIN.shore(flat(ground)) < -(r / self.cam.eye.y + 0.5 + slack / self.cam.eye.y)
    }
    /// A soft dark or pale patch.
    fn blot(&mut self, at: Vec3, size: Vec2, c: Vec4) {
        const N: usize = 14;
        let v = |f: &Self, k: f32, i: usize, a: f32| {
            let d = Vec2::from_angle(i as f32 * TAU / N as f32) * size * k;
            let p = f.unseen(at + d.extend(0.));
            Vertex::new(p, c.truncate().extend(c.w * a), 2., 0., 0., 0.)
        };
        let middle = v(self, 0., 0, 1.);
        for i in 0..N {
            let (a, b) = (v(self, 0.55, i, 0.72), v(self, 0.55, i + 1, 0.72));
            let (d, e) = (v(self, 1., i + 1, 0.), v(self, 1., i, 0.));
            self.fx.extend([middle, a, b, a, b, d, a, d, e]);
        }
    }
    /// Banks of cloud under the island, and the shadow that it throws on them.
    fn clouds(&mut self, air: &Air, half: Vec2) {
        let mut banks = std::mem::take(&mut self.world.banks);
        let cam = self.cam;
        let look = (cam.yaw, cam.width, cam.ratio, cam.eye);
        // While the view turns, zooms or falls, all of it is new in every frame.
        let still = banks.look == Some(look) && air.share == 0. && self.kept.on;
        banks.look = Some(look);
        if !still {
            for id in banks.all.iter_mut().filter_map(Option::take) {
                self.kept.drop(Some(id.solid));
                self.kept.drop(Some(id.soft));
            }
            for i in 0..BANKS.len() {
                self.bank(i, air, half);
            }
            self.world.banks = banks;
            return;
        }
        let spot = self.on_screen(cam.spot());
        // Of the banks that are good for a while, the one that has least time left is built anew.
        let wear = |b: &Option<Bank>| {
            b.as_ref().map_or(f32::MAX, |b| {
                (b.spot.distance(spot) / SLACK).max((self.time - b.time).abs() / LASTS)
            })
        };
        let wear = banks.all.each_ref().map(wear);
        let next = (0..wear.len()).max_by(|a, b| wear[*a].total_cmp(&wear[*b]));
        for (i, bank) in banks.all.iter_mut().enumerate() {
            if wear[i] >= 1. || wear[i] >= 0.6 && next == Some(i) {
                let (solid, fx) = (self.solid.len(), self.fx.len());
                self.world.slack = SLACK;
                self.bank(i, air, half);
                self.world.slack = 0.;
                let rooted = |v: Vertex| Rooted {
                    corner: v,
                    bend: [0., 1., 0., 1.],
                };
                let solid = self.solid.split_off(solid).into_iter().map(rooted);
                let soft = self.fx.split_off(fx).into_iter().map(rooted);
                let new = Bank {
                    solid: self.kept.send(solid.collect()),
                    soft: self.kept.send_soft(soft.collect(), i as u64),
                    here: self.here(),
                    spot,
                    time: self.time,
                    view: self.over(i),
                };
                if let Some(old) = bank.replace(new) {
                    self.kept.drop(Some(old.solid));
                    self.kept.drop(Some(old.soft));
                }
            }
            let Some(b) = bank else { continue };
            // It went with the view, less what it stays behind.
            let by = b.view - self.over(i);
            let shift = self.here() - b.here + self.cam.right * by.x + self.cam.up * by.y;
            self.kept.shown.extend([(b.solid, shift), (b.soft, shift)]);
        }
        self.world.banks = banks;
    }
    /// How far the view has gone over a bank.
    fn over(&self, i: usize) -> Vec2 {
        let (_, follows, _, drift) = BANKS[i];
        self.on_screen(self.cam.spot()) * follows + vec2(self.time * 0.07 * drift, 0.)
    }
    /// One layer of cloud, thickest below the middle of the island, or the shadow. A near one follows the
    /// view faster.
    fn bank(&mut self, i: usize, air: &Air, half: Vec2) {
        let (deep, follows, wide, pace) = BANKS[i];
        if wide == 0. {
            if air.share == 0. {
                self.shadow_below(follows);
            }
            return;
        }
        let isle = TERRAIN.isle.as_ref().map_or(Vec2::ZERO, |i| i.middle());
        let from = self.solid.len();
        // The shadow lies between the second and the third.
        let i = i.min(2);
        let half = half + self.world.slack;
        {
            // A layer that has been passed is above and thins out.
            let left = deep - 2.4 * air.fallen;
            let near = 26. / (26. + left.max(-18.));
            let grow = near / (26. / (26. + deep));
            let gone = ease(-16., -2., left);
            if gone == 0. {
                return;
            }
            let drift = vec2(self.time * 0.07 * pace, 0.);
            let view = self.on_screen(self.cam.spot()) * follows + drift;
            let under = self.on_screen(isle) * follows + drift;
            let gap = vec2(wide * 4.6, wide * 2.7);
            let reach = half / grow + wide * 3.;
            let low = ((view - reach) / gap).floor().as_ivec2();
            let high = ((view + reach) / gap).ceil().as_ivec2();
            let wide_as = (high.x - low.x + 1) as f32;
            let all = wide_as * (high.y - low.y + 1) as f32;
            // Far ones first, which are high in the picture. Each lies a little before the last.
            for y in (low.y..=high.y).rev() {
                for x in low.x..=high.x {
                    let key = (x * 73 + y * 3761 + i as i32 * 911).unsigned_abs() as usize * 7;
                    let at =
                        (vec2(x as f32, y as f32) + 0.9 * vec2(rand(key + 1), rand(key + 2))) * gap;
                    let off = (at - under) / vec2(24., 14.);
                    let share = 0.24 + 0.52 * (-off.length_squared()).exp();
                    let there = ease(0., 0.12, share - rand(key));
                    if there == 0. {
                        continue;
                    }
                    let nth = (high.y - y) as f32 * wide_as + (x - low.x) as f32;
                    let q = ((at - view) * grow).extend(CLOUD + i as f32 * 0.9 + 0.8 * nth / all);
                    let big = wide * grow * (0.75 + 0.5 * rand(key + 3));
                    let c = [0x9ca6d6, 0xa9acd6, 0xb4b2d8][i];
                    let top = [0xf0ecee, 0xfff4e6, 0xfff8ea][i];
                    if i < 2 {
                        let low = q + vec3(big * 0.5, -big * 0.9, -0.0005);
                        let shade = rgb(0x6d7fbe).extend(0.16 * there * gone);
                        if !self.hidden(low, 2.6 * big) {
                            self.blot(low, vec2(2.6, 1.0) * big, shade);
                        }
                    }
                    self.cumulus(q, big, [rgb(c), rgb(top)], gone * there, key);
                }
            }
        }
        // The near ones hide much of the others, which then cost nothing.
        for i in 0..(self.solid.len() - from) / 6 {
            let i = i * 3;
            let last = self.solid.len() - 3 - i;
            for k in 0..3 {
                self.solid.swap(from + i + k, last + k);
            }
        }
    }
    fn cumulus(&mut self, at: Vec3, wide: f32, tint: [Vec3; 2], a: f32, key: usize) {
        const N: usize = 11;
        let mut heads: [(Vec2, f32, usize); N] = std::array::from_fn(|j| {
            let k = key + 11 + j * 5;
            let x = (j as f32 + 0.5) / N as f32 * 2. - 1. + 0.2 * (rand(k) - 0.5);
            let tall = (1. - x * x).max(0.);
            let r = wide * (0.34 + 0.34 * tall * (0.5 + 0.5 * rand(k + 1)));
            let y = wide * (tall * 0.85 * rand(k + 2) - 0.1);
            (vec2(x * wide * 1.9, y), r, k)
        });
        // The tall ones stand behind.
        heads.sort_by(|a, b| b.0.y.total_cmp(&a.0.y));
        let base = at.y - wide * 0.62;
        // Only a thick one covers what is behind it.
        let nearer = heads.map(|(off, r, _)| (at.truncate() + off, r));
        for (j, (off, r, k)) in heads.into_iter().enumerate() {
            let nearer = if a < 1. { &[] } else { &nearer[j + 1..] };
            let p = at + off.extend(j as f32 * 0.0006);
            // With its soft rim and its bumps.
            if !self.hidden(p, r * 1.16) {
                self.head(p, r, tint, base, a, k, nearer);
            }
        }
    }
    /// The island throws a soft shadow on the clouds.
    fn shadow_below(&mut self, follows: f32) {
        let Some(isle) = &TERRAIN.isle else { return };
        let middle = isle.middle();
        for p in &isle.pieces {
            let to = self.on_screen(middle - self.cam.spot()) * follows;
            let at = to + self.on_screen(p.middle - middle) * 0.62 + vec2(2.6, -3.4);
            let wide = p.rim.iter().map(|q| q.distance(p.middle)).sum::<f32>() / p.rim.len() as f32;
            let c = rgb(0x5c68aa).extend(0.26);
            self.blot(at.extend(CLOUD + 1.75), vec2(0.95, 0.66) * wide, c);
        }
    }
    /// Birds circle far below.
    fn birds(&mut self, air: &Air, half: Vec2) {
        let a = 1. - ease(0., 0.3, air.share);
        for i in 0..7 {
            let turn = self.time * (0.10 + 0.03 * rand(i)) + rand(i + 9) * TAU;
            let to = Vec2::from_angle(turn) * vec2(4.5, 2.4) * (0.7 + 0.8 * rand(i + 19));
            let home = [vec2(-0.45, -0.35), vec2(0.6, 0.25)][i % 2] * half;
            let at = (home + to).extend(CLOUD + 5.);
            let way = vec2(-turn.sin(), turn.cos() * 0.55).normalize_or(Vec2::X);
            let beat = (self.time * 7. + i as f32).sin() * 0.10;
            for s in [-1., 1.] {
                let wing = way.perp() * s * 0.30 + vec2(0., 0.10 + beat) - way * 0.06;
                let p = [Vec2::ZERO, wing, -way * 0.13].map(|v| self.unseen(at + v.extend(0.)));
                self.tri(p, rgb(0xfffaf0).extend(0.9 * a));
            }
        }
    }
    fn island(&mut self, state: &Snapshot) {
        let Some(isle) = &TERRAIN.isle else { return };
        let bob = |i: usize, t: f32| Vec3::Y * 0.16 * (t * (0.5 + 0.3 * rand(i)) + i as f32).sin();
        let mut kept = std::mem::take(&mut self.world.isle);
        if kept.is_empty() {
            kept.extend(PARTS.iter().map(|p| Patch::new(p.all.clone(), vec![])));
        }
        let half = vec2(self.cam.width, self.cam.width / self.cam.ratio) * 0.5;
        for (i, (p, part)) in kept.iter_mut().zip(PARTS.iter()).enumerate() {
            // Only what lies in the picture is drawn.
            let corners = (0..8).map(|k| {
                let far = [k & 1, k & 2, k & 4].map(|b| b != 0);
                let p = Vec3::select(far.into(), part.high, part.low);
                self.seen(p).truncate()
            });
            let none = (Vec2::MAX, Vec2::MIN);
            let (low, high) = corners.fold(none, |(a, b), q| (a.min(q), b.max(q)));
            if low.cmpgt(half + 1.).any() || high.cmplt(-half - 1.).any() {
                continue;
            }
            let lump = (i + LAND.lumps.len()).checked_sub(PARTS.len());
            if lump.is_some() && self.kept.on && p.sent.is_none() {
                // The gust lifts the whole piece.
                let still = p.still.iter().map(|v| Rooted {
                    corner: *v,
                    bend: [0., 1., 0., 0.],
                });
                p.sent = Some((self.kept.send(still.collect()), vec![]));
            }
            self.patch(state, p);
            if let Some(lump) = lump
                && self.kept.on
                && let Some(last) = self.kept.shown.last_mut()
            {
                last.1 = bob(lump + 1, self.time);
            }
        }
        self.world.isle = kept;
        for (i, w) in isle.waters.iter().enumerate() {
            self.brook(w.0, &w.1, i);
        }
        let play = state.play.as_ref();
        if let Some(pupil) = play.and_then(|p| p.fighters[state.you()].pupil) {
            self.kindled(&pupil);
        }
    }
    /// What this pupil has lit: the bowls, and the lanterns along the ways that it has earned.
    fn kindled(&mut self, pupil: &bell::Pupil) {
        for (i, at) in bell::braziers().enumerate() {
            if pupil.lit & 1 << i != 0 && self.shows(at, 3., 3.) {
                self.bowl_fire(pos(at, 1.12), i * 31);
            }
        }
        // Two lanterns stand at each way, in the order of the path.
        const WAYS: [&[Step]; 5] = [
            &[],
            &[Step::Gather, Step::Cook],
            &[Step::Craft, Step::Trade, Step::Store],
            &[Step::Block, Step::Roll, Step::Hit],
            &Step::ALL,
        ];
        let lamps = (TERRAIN.landmarks.iter()).filter(
            |m| matches!(m.site, Site::Local(k, _) if TERRAIN.models[k].name == "isle-lamp"),
        );
        let lit = WAYS.iter().flat_map(|w| [w, w]);
        for (i, (m, steps)) in lamps.zip(lit).enumerate() {
            if !steps.iter().all(|s| pupil.has(*s)) || !self.shows(m.at, 3., 3.) {
                continue;
            }
            let t = self.time + i as f32 * 1.7;
            let flicker = 1. + 0.04 * (t * 5.).sin() + 0.03 * (t * 12.3).sin();
            let gold = vec3(1.5, 0.78, 0.22) * flicker;
            let lamp = pos(m.place(vec2(0.52, 0.)), 1.42 * m.size);
            self.halo(lamp + self.cam.eye * 0.3, 1.5, gold.extend(0.72));
            self.halo(
                lamp + self.cam.eye * 0.32,
                0.5,
                vec3(2.6, 2.0, 1.1).extend(0.85),
            );
            self.glow(m.at, m.at, vec3(1.0, 0.56, 0.2) * flicker, 3.);
            for j in 0..5 {
                let f = (t * 0.22 + rand(j + i * 7)).fract();
                let out = circle(f * 5. + j as f32 * 2.6) * (0.2 + 0.5 * rand(j));
                let a = 0.8 * (f * TAU * 0.5).sin();
                self.halo(lamp + pos(out, f * 1.3), 0.04, gold.extend(a));
            }
        }
    }
    fn bowl_fire(&mut self, p: Vec3, key: usize) {
        let t = self.time + key as f32;
        let beat = 1. + 0.05 * (t * 7.).sin() + 0.04 * (t * 15.7).sin();
        let coats = [
            (0.92, 0.34, vec4(1.35, 0.30, 0.05, 0.85)),
            (0.66, 0.24, vec4(1.6, 0.68, 0.12, 0.9)),
            (0.40, 0.14, vec4(1.9, 1.45, 0.62, 0.95)),
        ];
        for (c, (high, wide, color)) in coats.into_iter().enumerate() {
            for i in 0..5 {
                let k = key + i * 7 + c * 41;
                let u = (t * (0.9 + 0.5 * rand(k)) + rand(k + 1)).fract();
                let foot = p
                    + self.cam.right * ((i as f32 - 2.) * 0.42 * wide)
                    + self.cam.eye * (0.05 * c as f32);
                let lean = ((t * 3.1 + i as f32 * 2.).sin()) * 0.12;
                let tip = high
                    * beat
                    * (0.55 + 0.45 * (u * TAU * 0.5).sin())
                    * (1. - 0.16 * (i as f32 - 2.).abs());
                let side = self.cam.right * wide * 0.5;
                self.strip(7, color, 2., 0., |s| {
                    let sway = lean * s * s + 0.04 * (t * 9. + s * 5. + i as f32).sin() * s;
                    let thin = (1. - s).powf(0.7) * (0.55 + 1.3 * s * (1. - s));
                    (
                        foot + UP * (tip * s) + side * (sway / wide * 1.4),
                        side * thin,
                    )
                });
            }
        }
        self.halo(
            p + UP * 0.35 + self.cam.eye * 0.4,
            1.5,
            vec3(1.2, 0.42, 0.1).extend(0.34),
        );
        self.glow(flat(p), flat(p), vec3(1.3, 0.55, 0.16) * beat, 4.6);
        for j in 0..8 {
            let f = (t * 0.55 + rand(key + j)).fract();
            let out = circle(j as f32 * 2.4 + f * 2.) * (0.1 + 0.3 * f);
            let q = p + pos(out, 0.3 + 1.5 * f);
            self.halo(q, 0.035, vec3(1.8, 0.8, 0.2).extend(0.9 * (1. - f)));
        }
    }
    /// The light in which the bell carries somebody down. `time` counts from its stroke.
    fn gilded(&mut self, l: &isle::Leap, at: Vec3, time: f32) {
        let end = (l.change + isle::RUNG[1]) as f32;
        let a = ease(0., 26., time) * (1. - ease(end - 14., end + 6., time));
        let t = self.time;
        let gold = vec3(1.45, 0.92, 0.32);
        let chest = at + UP * 0.95;
        self.halo(chest - self.cam.eye * 0.5, 2.1, gold.extend(0.34 * a));
        self.halo(
            chest - self.cam.eye * 0.4,
            1.05,
            vec3(1.7, 1.35, 0.7).extend(0.3 * a),
        );
        self.glow(flat(at), flat(at), gold * a, 5.);
        // Soft bands wind up round the body.
        for i in 0..3 {
            let turn = t * 1.5 + i as f32 * TAU / 3.;
            let color = vec3(1.7, 1.15, 0.45).extend(0.75 * a);
            self.strip(26, color, 2., 0., |s| {
                let r = 0.62 + 0.16 * (s * 3.).sin();
                let way = pos(circle(turn + s * 3.4), 0.);
                let thin = 0.05 * (s * TAU * 0.5).sin();
                (at + way * r + UP * (0.05 + 1.9 * s), UP * thin + way * 0.01)
            });
        }
        // Grains of light stay behind above, for the body sinks.
        for j in 0..26 {
            let f = (t * (0.35 + 0.3 * rand(j)) + rand(j + 50)).fract();
            let out = circle(rand(j + 9) * TAU + f * 1.4) * (0.25 + 0.75 * rand(j + 20));
            let y = -0.1 + (1.2 + 2.2 * rand(j + 31)) * f;
            let size = 0.03 + 0.035 * rand(j + 70);
            let c = vec3(1.9, 1.4, 0.6).extend(a * (f * TAU * 0.5).sin());
            self.halo(at + pos(out, y), size, c);
        }
        if l.below() {
            // A ring of light waits on the ground.
            let ground = pos(flat(at), l.ground + 0.03);
            let near = 1. - l.left(at.y);
            let r = 1.5 - 0.6 * near;
            self.ring(ground, r, 0.09, gold.extend(0.8 * a * near), 2.);
            self.halo(ground + UP * 0.1, r * 1.3, gold.extend(0.3 * a * near));
        }
    }
    /// Water that runs over the edge, breaks up, and is mist before it is far down.
    fn brook(&mut self, half: f32, line: &[Vec2], key: usize) {
        let Some(&[from, lip]) = line.last_chunk::<2>() else {
            return;
        };
        let way = (lip - from).normalize_or(Vec2::Y);
        let mut run = 0.;
        let water = |p, x, y| Vertex::new(p, Vec4::ONE, 183., x, y, 0.);
        let mut rows: Vec<([Vec3; 2], f32)> = vec![];
        // On the turf it is flat water with light on it.
        let flat = |p: Vec3, c: Vec3| Vertex::new(p, c.extend(1.), PLAIN, 0., 0., 0.);
        let (deep, thin) = (rgb(0x3f7f93), rgb(0x8fb9ae));
        let place = |t: f32| {
            let t = t.clamp(0., 1.) * (line.len() - 1) as f32;
            let i = (t as usize).min(line.len() - 2);
            let way = (line[i + 1] - line[i]).normalize_or(way);
            (line[i].lerp(line[i + 1], t - i as f32), way)
        };
        let mut bed: Vec<[Vec3; 4]> = vec![];
        for (i, p) in line.iter().enumerate() {
            let a = line[i.saturating_sub(1)];
            let b = line[(i + 1).min(line.len() - 1)];
            run += a.distance(*p);
            // A round pool at the spring, then a bed that is nowhere the same.
            let pool = 1. + 0.55 * (-run * run * 0.9).exp();
            let wide = half
                * pool
                * (0.86 + 0.13 * (run * 2.3 + key as f32).sin() + 0.10 * (run * 5.9).sin());
            let side = (b - a).normalize_or(way).perp() * wide;
            bed.push([-1., -0.55, 0.55, 1.].map(|s| pos(*p + side * s, 0.03)));
            if i + 1 == line.len() {
                rows.push(([-1., 1.].map(|s| pos(*p + side * s, 0.03)), -run * 0.6));
            }
        }
        for w in bed.windows(2) {
            for (j, tone) in [[thin, deep], [deep, deep], [deep, thin]]
                .into_iter()
                .enumerate()
            {
                let q = [
                    flat(w[0][j], tone[0]),
                    flat(w[0][j + 1], tone[1]),
                    flat(w[1][j + 1], tone[1]),
                    flat(w[1][j], tone[0]),
                ];
                self.solid.extend([0, 1, 2, 0, 2, 3].map(|i| q[i]));
            }
        }
        for i in 0..14 {
            let k = key * 53 + i * 11 + 900;
            let t = (self.time * (0.16 + 0.05 * rand(k)) + rand(k + 1)).fract();
            let (p, way) = place(t);
            let p = p + way.perp() * half * (rand(k + 2) * 1.4 - 0.7);
            let long = way * (0.16 + 0.22 * rand(k + 3));
            let q = [
                p - long,
                p + way.perp() * 0.028,
                p + long,
                p - way.perp() * 0.028,
            ];
            let q = q.map(|q| pos(q, 0.045));
            let c = rgb(0xf2fbff).extend(0.75 * (t * TAU / 2.).sin());
            self.tri([q[0], q[1], q[2]], c);
            self.tri([q[0], q[2], q[3]], c);
        }
        // It bends over the turf before it falls.
        for i in 0..5 {
            let t = i as f32 / 4.;
            let side = way.perp() * half * (1. - 0.28 * t);
            let p = lip + way * (0.22 + 0.42 * t.sqrt());
            let y = 0.02 - 2.3 * t * t;
            rows.push((
                [-1., 1.].map(|s| pos(p + side * s, y)),
                -run * 0.6 - 0.4 - 2.3 * t,
            ));
        }
        for w in rows.windows(2) {
            let (([a, b], y), ([d, c], z)) = (w[0], w[1]);
            let [a, b, c, d] = [a, b, c, d].map(|p| p);
            let q = [
                water(a, 0., y),
                water(b, 1., y),
                water(c, 1., z),
                water(d, 0., z),
            ];
            self.solid.extend([0, 1, 2, 0, 2, 3].map(|i| q[i]));
        }
        let foot = lip + way * 0.62;
        let white = rgb(0xeef6fb);
        // Strands that tear apart.
        for i in 0..11 {
            let k = key * 131 + i * 17;
            let speed = 0.55 + 0.25 * rand(k);
            let t = (self.time * speed + rand(k + 1)).fract();
            let low = |t: f32| -1.0 - 6.4 * t * t - 1.4 * t;
            let x = (rand(k + 2) * 2. - 1.) * half * (0.75 + 0.9 * t);
            let at = |t: f32| pos(foot + way.perp() * x + way * 0.35 * t, low(t));
            let (a, b) = (at(t), at((t + 0.20).min(1.1)));
            let r = self.cam.right * (0.05 + 0.05 * rand(k + 3));
            let c = |s: f32| white.extend(s * ease(0., 0.15, t) * (1. - ease(0.55, 1., t)));
            let v = |p, c| Vertex::new(p, c, 2., 0., 0., 0.);
            let m = a.lerp(b, 0.6);
            self.fx.extend([
                v(a, c(0.)),
                v(m - r, c(0.75)),
                v(m + r, c(0.75)),
                v(m - r, c(0.75)),
                v(m + r, c(0.75)),
                v(b, c(0.1)),
            ]);
        }
        for i in 0..16 {
            let k = key * 97 + i * 13 + 500;
            let t = (self.time * (0.20 + 0.05 * rand(k)) + i as f32 / 16.).fract();
            let y = -1.6 - 8.5 * t.powf(1.3);
            let x = (rand(k + 2) * 2. - 1.) * (half * 0.6 + 1.5 * t);
            let p = pos(foot + way.perp() * x + way * 0.5 * t, y);
            let r = 0.34 + 1.35 * t;
            let a = 0.42 * ease(0., 0.15, t) * (1. - ease(0.35, 1., t));
            let (x, y) = (self.cam.right * r * 1.15, self.cam.up * r);
            self.card(p, x, y, (white * 1.1).extend(a), 178., rand(k + 3) * 6.);
        }
    }
    /// A flat piece of the picture before or behind the body.
    /// `lean` turns it like the ground, whose near part lies closer to the eye.
    fn haze_sheet(&mut self, half: Vec2, z: f32, lean: f32, low: Vec4, high: Vec4) {
        // Nothing nearer than this is drawn.
        let near = 0.40 * self.cam.width;
        let half = half * 1.15;
        let at = [
            (-1., -1., low),
            (1., -1., low),
            (1., 1., high),
            (-1., 1., high),
        ];
        let q = at.map(|(x, y, c)| {
            Vertex::new(
                self.unseen((half * vec2(x, y)).extend((z - lean * half.y * y).min(near))),
                c,
                2.,
                0.,
                0.,
                0.,
            )
        });
        self.fx.extend([0, 1, 2, 0, 2, 3].map(|i| q[i]));
    }
    /// Lines of wind beside the falling body.
    fn rush(&mut self, time: f32, left: f32, half: Vec2) {
        let speed = ease(16., 52., time) * ease(0.02, 0.16, left);
        if speed == 0. {
            return;
        }
        let [push, grow] = self.cam.near;
        let half = half / grow;
        let v = |p, a: f32| Vertex::new(p, rgb(0xfffaf2).extend(a), 2., 0., 0., 0.);
        for i in 0..34 {
            let t = time / 60. * (2.1 + 1.3 * rand(i * 9 + 1)) + rand(i * 9 + 2);
            let (turn, share) = (t.floor() as usize, t.fract());
            let k = i * 131 + turn * 17;
            // Most of them are close to the body.
            let near = i < 20;
            let side = if i % 2 == 0 { 1. } else { -1. };
            let x = if near {
                side * (0.40 + 1.7 * rand(k + 3))
            } else {
                side * half.x * rand(k + 3)
            };
            let tall = if near { 3.8 } else { half.y * 1.3 };
            let y = 0.6 + (share * 2. - 1.) * tall;
            let long = (0.9 + 1.5 * rand(k + 4)) * if near { 1. } else { 2.2 } * speed;
            let a = speed * (share * TAU / 2.).sin() * if near { 0.60 } else { 0.28 };
            let w = if near { 0.022 } else { 0.045 };
            let z = if i % 3 == 0 { 2. } else { -2. };
            let at = |x: f32, y: f32| {
                let q = vec2(x, y) * grow;
                self.unseen(q.extend(push + z * grow))
            };
            let (up, low) = (at(x, y + long * 0.5), at(x, y - long * 0.5));
            let (l, r) = (at(x - w, y), at(x + w, y));
            let line = [v(up, 0.), v(l, a), v(r, a), v(low, 0.), v(l, a), v(r, a)];
            self.fx.extend(line);
        }
    }
    /// One soft torn cloud: day above it and evening below. The body stays dark before it.
    fn cloud_mist(&mut self, time: f32, c: f32, half: Vec2) {
        let there = ease(c - 32., c - 12., time) * (1. - ease(c + 6., c + 32., time));
        if there == 0. {
            return;
        }
        let [push, grow] = self.cam.near;
        let thick = ease(c - 20., c - 5., time) * (1. - ease(c + 1., c + 20., time));
        let dusk = ease(c - 26., c + 14., time);
        let tone = |day: u32, night: u32| rgb(day).lerp(rgb(night), dusk);
        let (low, high) = (tone(0xb4b6da, 0x383c62), tone(0xf4eaea, 0x6d6a94));
        self.haze_sheet(
            half,
            push - 3. * grow,
            if time < c { 0. } else { 0.9 },
            low.extend(thick),
            high.extend(thick),
        );
        let unit = half.y / grow;
        for i in 0..30 {
            let t = time / 60. * (1.5 + 1.1 * rand(i * 7 + 3)) + rand(i * 7 + 4);
            let (turn, share) = (t.floor() as usize, t.fract());
            let k = i * 97 + turn * 31 + 700;
            let front = i % 5 == 4;
            let r = unit * (0.26 + 0.40 * rand(k));
            let x = (rand(k + 1) * 2. - 1.) * unit * self.cam.ratio;
            let y = (share * 2. - 1.) * (unit + r * 1.6);
            let z = if front { 2.4 } else { -2.4 };
            let p = self.unseen((vec2(x, y) * grow).extend(push + z * grow));
            let a = there * if front { 0.26 } else { 0.62 };
            let c = low.lerp(high, 0.25 + 0.75 * rand(k + 2)) * 1.25;
            // Torn upward by the wind.
            let (x, y) = (self.cam.right * r * grow, self.cam.up * r * 1.7 * grow);
            self.card(p, x, y, c.extend(a), 178., rand(k + 3) * 9.);
        }
    }
    /// The air of the evening between the body and the ground.
    fn evening(&mut self, left: f32, half: Vec2) {
        let [push, grow] = self.cam.near;
        let a = 0.56 * ease(0., 0.9, left);
        let (low, high) = (rgb(0x3a3f68), rgb(0x64628e));
        self.haze_sheet(half, push - 3.4 * grow, 0.9, low.extend(a), high.extend(a));
    }
    /// Birds that were on their way under the cloud fly apart.
    fn scatter(&mut self, age: f32, half: Vec2) {
        let t = age / 60.;
        if !(0. ..1.3).contains(&t) {
            return;
        }
        let [push, grow] = self.cam.near;
        let a = 0.85 * ease(0., 0.12, t) * (1. - ease(0.9, 1.3, t));
        for i in 0..11 {
            let turn = -0.35 + (i as f32 + rand(i + 5)) / 11. * (TAU * 0.5 + 0.7);
            let way = Vec2::from_angle(turn);
            let from = vec2(rand(i + 31) - 0.5, -0.45 + 0.3 * rand(i + 41)) * half * 0.5;
            let at = from + way * half.x * (0.10 + 0.75 * t.powf(1.4)) * (0.7 + 0.6 * rand(i));
            let beat = (self.time * 21. + i as f32 * 2.).sin() * 0.16;
            let r = 0.8 * grow;
            for s in [-1., 1.] {
                let wing = way.perp() * s * 0.34 + vec2(0., 0.10 + beat) - way * 0.08;
                let p = [way * 0.10, wing, -way * 0.14];
                let p = p.map(|v| self.unseen((at + v * r).extend(push - 2. * grow)));
                self.tri(p, rgb(0x2a2c48).extend(a));
            }
        }
    }
    /// The shadow of a falling body, small and pale at first.
    fn shadow_of(&mut self, l: &isle::Leap, a: &Actor, mine: bool) {
        let left = l.left(a.lift);
        let grow = if mine { self.cam.near[1].sqrt() } else { 1. };
        let r = (0.34 + 0.42 * left) * grow;
        let dark = 0.16 + 0.42 * (1. - left).powi(2);
        let v = |k: f32, i: usize, a: f32| {
            let d = Vec2::from_angle(i as f32 * TAU / 16.) * r * k;
            let p = pos(Vec2::ZERO, l.ground + 0.05) + pos(d, 0.);
            Vertex::new(p, vec3(0.010, 0.012, 0.030).extend(a), 2., 0., 0., 0.)
        };
        let to = pos(a.at, 0.);
        let put = |mut v: Vertex| {
            v.position = (Vec3::from(v.position) + to).to_array();
            v
        };
        for i in 0..16 {
            let (p, q) = (v(0.6, i, dark), v(0.6, i + 1, dark));
            let (d, e) = (v(1.2, i + 1, 0.), v(1.2, i, 0.));
            let all = [v(0., 0, dark), p, q, p, q, d, p, d, e];
            self.fx.extend(all.map(put));
        }
    }
    /// Stones and blades of grass that go over the edge with somebody.
    fn crumbs(&mut self, l: &isle::Leap, time: f32) {
        let t = time / 60.;
        if t > 1.3 {
            return;
        }
        for i in 0..16 {
            let k = i * 13 + (l.from.x * 31.).abs() as usize % 97;
            let t = (t - 0.10 * rand(k)).max(0.);
            let side = l.way.perp() * (rand(k + 1) - 0.5) * (0.9 + 1.4 * t);
            let out = l.way * (0.05 + (0.5 + 1.7 * rand(k + 2)) * t);
            let y = 0.04 + (0.6 + 2. * rand(k + 3)) * t - 9. * t * t;
            let p = pos(l.from + side + out, y);
            let turn = t * (5. + 9. * rand(k + 4)) + i as f32;
            let stone = i % 3 == 0;
            let (long, wide) = if stone {
                (0.07 + 0.06 * rand(k + 5), 0.06)
            } else {
                (0.15, 0.018)
            };
            let c = rgb(if stone { 0xa08c78 } else { 0x7ea04c });
            self.cloud_crumb(p, turn, long, wide, c);
        }
    }
    /// A small flat thing that turns in the air.
    fn cloud_crumb(&mut self, p: Vec3, turn: f32, long: f32, wide: f32, c: Vec3) {
        let (x, y) = (self.cam.right, self.cam.up);
        let (sin, cos) = turn.sin_cos();
        let (a, b) = ((x * cos + y * sin) * long, (y * cos - x * sin) * wide);
        let q =
            [p - a, p - b, p + a, p + b].map(|p| Vertex::new(p, c.extend(1.), PLAIN, 0., 0., 0.));
        self.solid.extend([0, 1, 2, 0, 2, 3].map(|i| q[i]));
    }
    /// Somebody else is lost in the haze under the island.
    fn lost(&mut self, l: &isle::Leap, at: Vec2, time: f32) {
        let c = l.change as f32;
        let a = ease(c - 40., c - 8., time);
        if a == 0. {
            return;
        }
        for i in 0..5 {
            let off = vec2(rand(i) - 0.5, rand(i + 9) - 0.5) * 1.6;
            let p = pos(at, l.height(time) + 0.8)
                + self.cam.right * off.x
                + self.cam.up * off.y
                + self.cam.eye * 1.6;
            let (x, y) = (self.cam.right * 1.3, self.cam.up * 1.5);
            self.card(
                p,
                x,
                y,
                rgb(0xd9dcf0).extend(0.75 * a),
                178.,
                i as f32 * 1.7,
            );
        }
    }
    /// A small puff from under the belly, more of it at the sides, and a few blades of grass.
    fn thump(&mut self, at: Vec3, way: Vec2, age: f32, id: usize) {
        let t = ((age - 1.) / 34.).clamp(0., 1.);
        for i in (0..16).filter(|_| t < 1.) {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let along = way * (1.5 * rand(i + id) - 0.6);
            let out =
                way.perp() * side * (0.16 + (0.35 + 0.45 * rand(i + 40)) * (1. - (1. - t).powi(3)));
            let p = at + pos(along + out, 0.08 + 0.22 * t * rand(i + 60));
            let r = (0.13 + 0.26 * t) * (0.7 + 0.6 * rand(i + 80));
            let a = 0.55 * (1. - t) * ease(0., 0.08, t + 0.02);
            self.dust(
                p,
                pos(out.normalize(), 0.2) * (1. - t),
                r,
                rgb(0xa99a88),
                a,
                i * 7 + 5,
            );
        }
        let t = age / 60.;
        for i in 0..6 {
            let turn = i as f32 * 2.4 + rand(i + 3);
            let y = 0.05 + (1.1 + 0.9 * rand(i + 17)) * t - 5. * t * t;
            if y < 0. {
                continue;
            }
            let p = at + pos(way * 0.5 + Vec2::from_angle(turn) * (0.3 + 0.9 * t), y);
            let c = rgb([0x4a5a3a, 0x5d5a3c, 0x6e5238][i % 3]);
            self.cloud_crumb(p, t * 11. + i as f32, 0.08, 0.025, c);
        }
    }
}
