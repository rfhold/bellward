use crate::{
    build::{STOREY, TOWN},
    lamps::{self, Lamp, Rows},
    sim::{GUARD_BASE, GUARD_HEIGHT, Kind, Snapshot, Spell, WARD_FLOOR, level},
};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::TAU;

pub const UP: Vec3 = Vec3::Y;
pub fn pos(p: Vec2, h: f32) -> Vec3 {
    vec3(p.x, h, p.y)
}
pub fn flat(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}
pub fn circle(a: f32) -> Vec2 {
    Vec2::from_angle(a)
}
pub fn rand(i: usize) -> f32 {
    let mut x = (i as u32)
        .wrapping_add(137)
        .wrapping_mul(747796405)
        .wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / 4294967296.
}
pub fn rgb(h: u32) -> Vec3 {
    let v = vec3((h >> 16) as f32, ((h >> 8) & 255) as f32, (h & 255) as f32) / 255.;
    v * v
}
pub fn color(h: u32, a: f32) -> Vec4 {
    rgb(h).extend(a)
}
pub fn sun(n: Vec3) -> f32 {
    let f = n.dot(vec3(-0.47, 0.8, 0.37));
    if f < -0.25 {
        0.36
    } else if f < 0.12 {
        0.5
    } else if f < 0.48 {
        0.75
    } else {
        0.88 + f * 0.25
    }
}
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub ink: [f32; 4],
}
impl Vertex {
    pub fn new(p: Vec3, c: Vec4, k: f32, x: f32, y: f32, phase: f32) -> Self {
        Self {
            position: p.to_array(),
            color: c.to_array(),
            ink: [x, y, k, phase],
        }
    }
}
#[derive(Clone, Copy)]
pub struct Camera {
    pub yaw: f32,
    pub zoom: f32,
    pub ratio: f32,
    pub center: Vec2,
    pub right: Vec3,
    pub up: Vec3,
    pub eye: Vec3,
    pub width: f32,
    /// Height that the view follows, and when it did so last, in seconds, and where the player was.
    pub lift: f32,
    pub seen: f32,
    pub was: Vec2,
    /// How far the own body is drawn toward the eye in a fall, and how much larger.
    pub near: [f32; 2],
    /// Metres beside the player at which a film looks.
    pub aside: Vec2,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.,
            zoom: 1.,
            ratio: 1.6,
            center: Vec2::ZERO,
            right: Vec3::X,
            up: UP,
            eye: Vec3::Z,
            width: 12.,
            lift: 0.,
            seen: 0.,
            was: Vec2::ZERO,
            near: [0., 1.],
            aside: Vec2::ZERO,
        }
    }
}
/// How fast the view closes in on the height of the player, per second.
const FOLLOW: f32 = 9.;
/// Nobody moves as fast as this without a teleport, in metres per second.
const LEAP: f32 = 60.;
impl Camera {
    pub fn update(&mut self, scene: usize, state: &Snapshot) {
        // Whoever falls from the island in the sky is seen from where nothing hides it.
        let you = state.you();
        let leap = (state.play.as_ref()).and_then(|p| Some((p.fighters.get(you)?.leap?, you)));
        #[cfg(feature = "native")]
        let swing = leap.map_or(0., |(l, _)| {
            crate::world::isle::swing(&l, state.lag, self.yaw)
        });
        #[cfg(not(feature = "native"))]
        let swing = 0.;
        let horiz = circle(self.yaw + swing - if scene == 9 { 0.12 } else { 0. });
        self.right = pos(horiz, 0.);
        self.eye = pos(horiz.perp() * 0.66913, 0.74314).normalize();
        self.up = self.eye.cross(self.right);
        let radial = matches!(scene, 2 | 7 | 11 | 12 | 14 | 16 | 18);
        let (w, h) = match scene {
            0 | 1 => (12.3, 7.24),
            2 => (12.1, 10.05),
            3..=5 => (13.4, 7.96),
            6 => (10.5, 8.4),
            7 => (11.9, 9.7),
            8 | 22 => (11.3, 7.2),
            32 => (11.1, 8.7),
            33 => (9.3, 7.2),
            34..=36 => (10.3, 7.6),
            14 | 16 | 18 => (11.8, 9.6),
            13 | 17 => (12., 7.6),
            11 => (7.9, 5.9),
            12 => (11.5, 9.35),
            crate::LIVE if state.play.is_some() => (18.9, 11.3),
            crate::LIVE => (14.65, 9.12),
            25 | 28 | 31 => (12.8, 9.9),
            26 | 27 => (10.3, 7.85),
            29 | 30 => (11.8, 8.95),
            9 => (9.75, 8.35),
            19 | 23 => (9.75, 7.1),
            24 => (11.6, 9.1),
            37 | 38 => (14.5, 9.9),
            20 => (10., 7.9),
            21 => (12.8, 9.7),
            10 => (9., 7.3),
            15 => (11.6, 7.4),
            _ => (11.1, 6.6),
        };
        let orbit = if radial || scene == crate::LIVE {
            0.
        } else {
            self.yaw.sin().abs() * 3.
        };
        self.width = (w as f32).max((h + orbit) * self.ratio) / self.zoom;
        self.near = [0., 1.];
        #[cfg(feature = "native")]
        if let Some((l, id)) = leap {
            let view = crate::world::isle::view(&l, state.lag, state.actors[id].lift, self.width);
            (self.width, self.lift) = (view.width, view.lift);
            self.near = [view.push, view.grow];
        }
        self.center = match scene {
            _ if state.play.is_some() => {
                state.self_of(state.you()).at + self.aside
                    - flat(self.eye) * (self.lift / self.eye.y)
            }
            crate::LIVE => state.actors[0].at * 0.64,
            9 => flat(self.eye) * 0.83,
            25 | 28 => state.actors[0].at - flat(self.eye) * 0.42,
            31 => state.actors[0].at * 0.48 - flat(self.eye) * 0.44,
            29 | 30 => state.actors[1].at * 0.28,
            10 => vec2(-0.5, 0.),
            6 => vec2(-0.34, -0.75),
            32 | 33 => -flat(self.eye) * 0.66,
            11 => state.actors[0].at + flat(self.eye) * 0.4,
            2 => -flat(self.eye) * 0.51,
            3..=5 => vec2(0.72, -0.45),
            12 | 14 | 16 | 18 => flat(self.eye) * 0.33,
            20 => vec2(0., -1.01),
            21 => vec2(0., -1.46),
            37 | 38 => vec2(0.6, -0.61),
            24 => vec2(-0.7, -0.8),
            15 => vec2(0.16, -0.44),
            _ => Vec2::ZERO,
        };
        if let Some(play) = &state.play {
            let p = state.self_of(you);
            if let Some((l, _)) = leap.filter(|(l, _)| l.down > 1 && l.down < 10) {
                let t = (l.down as f32 - 1. - state.lag).max(0.);
                // One short dull nudge.
                self.center.y += 0.05 * (t * 1.4).cos() * (1. - t / 9.).powi(2);
            }
            if p.lift < -1.75 {
                for b in play.fighters.iter().filter_map(|f| f.beast.as_ref()) {
                    if b.kind == crate::sim::Beast::Troll
                        && let Some(c) = b.coming
                        && c.wait < 360
                        && c.age < 35
                        && level(p.lift, c.lift)
                    {
                        let near = (1. - p.at.distance(c.at) / 24.).max(0.);
                        let tremor = (1. - c.wait as f32 / 360.) * (1. - c.age as f32 / 35.);
                        let t = (state.tick as f32 - state.lag) * 0.71;
                        self.center += vec2(t.sin(), (1.7 * t).cos()) * (0.055 * near * tremor);
                    }
                }
            }
        }
    }
    /// How far the ground in a corner of the picture lies from its middle.
    pub fn reach(&self) -> f32 {
        let half = self.width * 0.5;
        half.hypot(half / self.ratio / flat(self.up).length())
    }
    /// Lets the view rise and sink with the player. Call it once for each picture.
    pub fn follow(&mut self, state: &Snapshot) {
        let now = (state.tick as f32 - state.lag) / 60.;
        let me = state.self_of(state.you());
        let (gap, dt) = (me.lift - self.lift, now - self.seen);
        let leap = me.at.distance(self.was) > 1. + LEAP * dt.max(0.);
        (self.seen, self.was) = (now, me.at);
        if gap.abs() < 0.002 || gap.abs() > 4. || leap || !(0. ..0.5).contains(&dt) {
            self.lift += gap;
        } else {
            self.lift += gap * (1. - (-FOLLOW * dt).exp());
        }
    }
    /// The place that the view follows, whatever its height.
    pub fn spot(&self) -> Vec2 {
        self.center + flat(self.eye) * (self.lift / self.eye.y)
    }
    /// The place at this height above ground 0 that lies under the cursor.
    pub fn mouse(&self, uv: Vec2, height: f32) -> Vec2 {
        self.center
            + flat(self.right) * uv.x * self.width * 0.5
            + flat(self.eye).normalize()
                * (uv.y * self.width * 0.5 / self.ratio + (height - 0.8) * self.up.y)
                / self.eye.y
    }
    pub fn walk(&self, v: Vec2) -> Vec2 {
        flat(self.right) * v.x + flat(self.eye).normalize() * v.y
    }
    pub fn strike_aim(&self, uv: Vec2, state: &Snapshot) -> Vec2 {
        let lift = state.actors[state.you()].lift;
        let ground = self.mouse(uv, lift);
        let along = self.mouse(uv, lift + 1.) - ground;
        let mut highest = 0.;
        for &ward in &state.effects {
            if !level(ward.lift, lift) {
                continue;
            }
            if matches!(ward.kind, Kind::Ward(Spell::Shield)) {
                // Both sides of the open shell are visible. Its cut edges are not a roof.
                let (width, height) = (GUARD_BASE * ward.size(), GUARD_HEIGHT * ward.size());
                let base = (ground + along * WARD_FLOOR - ward.a) / width;
                let slope = along * (height / width);
                let a = 1. + slope.length_squared();
                let b = base.dot(slope);
                let discriminant = b * b - a * (base.length_squared() - 1.);
                if discriminant >= 0. {
                    for sign in [1., -1.] {
                        let h = WARD_FLOOR + height * (-b + sign * discriminant.sqrt()) / a;
                        if h >= WARD_FLOOR && h > highest && ward.roof(ground + along * h).is_some()
                        {
                            highest = h;
                        }
                    }
                }
                continue;
            }
            if !matches!(ward.kind, Kind::Ward(Spell::Dome)) {
                continue;
            }
            // Trace down the cursor ray to the visible side of the curved roof.
            let inside = |h: f32| ward.roof(ground + along * h).is_some_and(|roof| h <= roof);
            for i in (0..96).rev() {
                let mut low = i as f32 / 32.;
                if low + 1. / 32. < highest {
                    break;
                }
                if !inside(low) {
                    continue;
                }
                let mut high = low + 1. / 32.;
                for _ in 0..12 {
                    let h = (low + high) * 0.5;
                    if inside(h) { low = h } else { high = h }
                }
                highest = highest.max(low);
                break;
            }
        }
        ground + along * highest
    }
}
#[derive(Default)]
pub struct Frame {
    pub solid: Vec<Vertex>,
    pub fx: Vec<Vertex>,
    /// Gas, sparks and hot air for the effects pass.
    pub plumes: Vec<crate::plume::Plume>,
    /// People inside a blast: middle and how far its gas opens round them.
    pub spared: Vec<Vec4>,
    /// Blasts whose smoke and scorched ground outlive their effect.
    pub(crate) ashes: Vec<crate::spells::fire::Ash>,
    /// The wind that takes hold of each body's cloth: its force, and where the body stands.
    pub gusts: Vec<[f32; 4]>,
    /// The wind that somebody lets run over themselves. It stays apart from `gusts`.
    pub whirls: Vec<[f32; 2]>,
    /// Sand that a scorpion has turned over: whose run, when, where, and how strongly.
    pub(crate) furrows: Vec<(usize, u32, glam::Vec2, f32)>,
    /// Short even brightening of a struck body in its own colors, on top of the one in the snapshot.
    pub flash: Vec<f32>,
    /// Pushes whose leaves still fly.
    pub(crate) gales: Vec<crate::spells::gale::Past>,
    pub(crate) turf: crate::spells::gale::Turf,
    /// Broken ice that still lies about.
    pub(crate) rubble: Vec<crate::spells::crystal::Rubble>,
    pub(crate) bitten: Vec<crate::spells::crystal::Bitten>,
    /// Frost of a breath that a shield stopped: when it came and where, a place on the shield, and its front.
    /// Blows that somebody took, and what flew in the picture before.
    pub(crate) landed: Vec<crate::spells::blow::Landed>,
    pub(crate) flown: Vec<crate::spells::blow::Flown>,
    /// Where in `fx` the land and its water end.
    pub(crate) under: usize,
    pub(crate) lee: Vec<(u32, [glam::Vec2; 3])>,
    pub(crate) settling: crate::spells::gale::Settling,
    pub uniforms: Rows,
    pub cam: Camera,
    pub time: f32,
    /// How far this picture lies before its tick, 0 to 1.
    pub(crate) lag: f32,
    /// All lights of this picture. The shader gets the ones that `lamps::share` picks.
    lamps: Vec<Lamp>,
    /// The caster of each light, and of the lights to come. `NOBODY` if it is not known.
    whose: Vec<usize>,
    pub(crate) by: usize,
    /// How many of them, from the first, belong to the world and not to a spell.
    pub(crate) steady: usize,
    /// Height of the floor that the current thing stands on, and where its pieces begin.
    pub(crate) base: f32,
    /// Where the base height was measured, for what follows the slope of a hill from there.
    pub(crate) slope: Option<Vec2>,
    raised: [usize; 6],
    /// The building that the player is in, by its place in `TOWN`, and the storey.
    pub open: Option<(usize, u8)>,
    pub underground: bool,
    /// Every building that is drawn without what is above a storey, with that storey.
    pub cut: Vec<(usize, u8)>,
    /// The lamps along the roads shine from the list in `src/range/sky.rs`.
    pub lamplit: bool,
    /// The native window casts the models themselves into the moon's map.
    pub moon_shadows: bool,
    /// Width multiplier for lightning, so strong bolts thicken without wider zigzags.
    pub(crate) bulk: f32,
    pub(crate) arcane_study: bool,
    pub(crate) grounds: bool,
    pub(crate) world: crate::world::ground::World,
    pub kept: crate::world::kept::Kept,
    pub(crate) hands: Vec<[Vec3; 2]>,
    pub(crate) posed: Vec<bool>,
    pub character_light: Vec<[f32; 4]>,
    /// How much healing goes into each body, and 1 if it is gold. Below 0 nothing does.
    pub soothed: Vec<[f32; 2]>,
    /// Who gets a circle in the next picture, and whether it is the one of the party.
    #[cfg(feature = "native")]
    pub company: Vec<(usize, bool)>,
    /// Where the player walks to after a tap, with the height of the ground there.
    #[cfg(feature = "native")]
    pub goal: Option<(Vec2, f32)>,
    /// Where there is no way for them, with the height, and how much of its time the sign is over.
    #[cfg(feature = "native")]
    pub sign: Option<(Vec2, f32, f32)>,
    /// Characters and items, drawn from their own meshes.
    #[cfg(feature = "native")]
    pub figures: crate::dress::Figures,
    /// How the animals in view carry themselves, from one picture to the next.
    #[cfg(feature = "native")]
    pub(crate) bearings: crate::character::beast::Bearings,
    /// Where the ground broke under the dead that somebody called.
    #[cfg(feature = "native")]
    pub(crate) graves: Vec<crate::world::silk::Grave>,
}
/// Whoever stands higher than this is above the storey.
fn ceiling(storey: u8) -> f32 {
    f32::from(storey) * STOREY + 2.2
}
impl Frame {
    /// Only bodies posed this frame have hands for attached effects.
    pub(crate) fn posed(&self, id: usize) -> bool {
        self.posed.is_empty() || self.posed.get(id).copied().unwrap_or(false)
    }
    /// A count of ticks as this picture shows it.
    pub(crate) fn ticks(&self, count: u32) -> f32 {
        (count as f32 - self.lag).max(0.)
    }
    /// Seconds left of something that runs out, as this picture shows them.
    pub(crate) fn left(&self, seconds: f32) -> f32 {
        seconds + self.lag / 60.
    }
    pub fn paint(&mut self, state: &Snapshot) {
        let bent = state.recoiled();
        let state = bent.as_ref().unwrap_or(state);
        let jarred = state.jarred();
        let state = jarred.as_ref().unwrap_or(state);
        self.solid.clear();
        self.fx.clear();
        self.plumes.clear();
        self.spared.clear();
        self.keep_people(state);
        #[cfg(feature = "native")]
        self.figures.clear();
        self.lamps.clear();
        self.by = lamps::NOBODY;
        (self.base, self.slope, self.raised) = (0., None, [0; 6]);
        self.enter(state);
        #[cfg(feature = "native")]
        self.bearings.heed(state, self.cam.center);
        self.bulk = 1.;
        self.hands.clear();
        self.hands.resize(state.actors.len(), [Vec3::ZERO; 2]);
        self.posed.clear();
        if let Some(play) = &state.play {
            self.posed.resize(play.fighters.len(), false);
        }
        self.character_light.clear();
        self.soothed.clear();
        self.gusts.clear();
        self.whirls.clear();
        self.flash.clear();
        self.flash.resize(state.actors.len(), 0.);
        self.gusts.resize(state.actors.len(), [0.; 4]);
        self.whirls.resize(state.actors.len(), [0.; 2]);
        self.soothed.resize(state.actors.len(), [-1., 0.]);
        (self.character_light).resize(state.actors.len(), [0.; 4]);
        self.lag = state.lag;
        self.time = (state.tick as f32 - state.lag) / 60.;
        self.arcane_study = state.arcane_study;
        self.grounds = state.play.is_some();
        let cam = self.cam;
        let (x, y) = self.jolt(state).into();
        let center = pos(cam.center, 0.8) + cam.right * x + cam.up * y;
        // Depths count from the player. High on a tower they leave room for the ground far below.
        let high = cam.lift / cam.eye.y;
        let high = high.min(10.).max(high - 15.);
        // Under the island in the sky there is more to see.
        let above = crate::terrain::TERRAIN.sky(cam.spot());
        let deep = if above {
            0.0125
        } else {
            0.02f32.min(1.04 / cam.width)
        };
        for (i, (dir, s, off)) in [
            (cam.right, 2. / cam.width, 0.),
            (cam.up, 2. * cam.ratio / cam.width, 0.),
            (cam.eye, deep, 0.5 - high * deep),
        ]
        .into_iter()
        .enumerate()
        {
            self.uniforms[i] = (dir * s).extend(off - center.dot(dir) * s).to_array();
        }
        self.field(state);
        self.steady = self.lamps.len();
        if let Some(play) = &state.play {
            for (id, f) in play.fighters.iter().enumerate() {
                let Some(r) = f.rope.filter(|_| self.posed(id)) else {
                    continue;
                };
                let Some(target) = state.actors.get(r.target) else {
                    continue;
                };
                let t = (self.ticks(r.age) / crate::sim::mounts::THROW as f32).min(1.);
                let start = self.hands[id][1];
                let neck = target.kind.beast().map_or(1., |b| b.model().shoulder);
                let aim = if t < 1. {
                    r.end
                } else {
                    target.at + target.dir * 0.32
                };
                let end =
                    start.lerp(pos(aim, target.lift + neck), t) + Vec3::Y * (4. * t * (1. - t));
                self.level(state.actors[id].lift);
                let hemp = color(0xeebc73, 1.);
                self.line(start, end, 0.02, hemp);
                let loop_at = |i: i32| {
                    let d = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.);
                    end + vec3(d.x, 0.28 * d.y, d.y) * if t < 1. { 0.59 } else { 0.36 }
                };
                for i in 0..24 {
                    self.line(loop_at(i), loop_at(i + 1), 0.021, hemp);
                }
            }
        }
        self.magic(state);
        self.level(0.);
        // Frozen ground lies under everything else, also under the ice on those who stand on it.
        let ground = |v: &Vertex| matches!(v.ink[2], 166. | 197. | 198.);
        let from = self.under.min(self.fx.len());
        if self.fx[from..].iter().any(ground) {
            // The wide crusts first, then the small patches on them.
            let layer = |v: &Vertex| match ground(v) {
                true if v.ink[2] == 198. && v.color[2] <= 1.5 => 1,
                true => 0,
                false => 2,
            };
            self.fx[from..].sort_by_key(layer);
        }
        self.share_silk();
        lamps::level(&mut self.lamps[self.steady..], &self.whose[self.steady..]);
        self.beacon(state);
        let shown = lamps::share(&self.lamps, self.steady, self.light_limit(), &cam);
        for (i, [span, light]) in shown.iter().enumerate() {
            (self.uniforms[4 + i * 2], self.uniforms[5 + i * 2]) = (*span, *light);
        }
        self.uniforms[3] = [
            self.time,
            (self.time * 12.).floor() / 12.,
            shown.len() as f32,
            if self.underground {
                3.
            } else if state.play.is_some() {
                2.
            } else {
                u8::from(self.arcane_study) as f32
            },
        ];
    }
    /// Finds the building and storey that lie open. A margin on both keeps them from flickering.
    pub(crate) fn enter(&mut self, state: &Snapshot) {
        // A bound ghost keeps the building of its body open.
        let ghost = state
            .play
            .as_ref()
            .and_then(|p| p.fighters[state.you()].ghost.as_ref());
        let me = ghost
            .filter(|g| !g.bound)
            .map_or(&state.actors[state.you()], |g| &g.me);
        self.underground = state.solid().is_some() && crate::terrain::cave::below(me.at, me.lift);
        if self.underground || state.solid().is_none() {
            self.open = None;
            self.cut.clear();
            return;
        }
        let lift = crate::terrain::TERRAIN.over(me.at, me.lift);
        let mut storey = match self.open {
            Some((_, storey)) => storey,
            None => crate::build::storey_at(lift),
        };
        while lift > f32::from(storey) * STOREY + 1.9 {
            storey += 1;
        }
        while storey > 0 && lift < f32::from(storey) * STOREY - 1.4 {
            storey -= 1;
        }
        let inside = |p: Vec2| {
            let mut all = TOWN.iter();
            all.position(|b| b.is_building() && b.inside(p, storey.into()))
        };
        let found = inside(me.at).or_else(|| {
            let (last, _) = self.open?;
            [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .iter()
                .any(|way| TOWN[last].inside(me.at + *way * 0.4, storey.into()))
                .then_some(last)
        });
        self.open = found.map(|i| (i, storey));
    }
    /// Whether this place is on a storey that is taken off, because the player is below it.
    pub fn covered(&self, at: Vec2, lift: f32) -> bool {
        if self.world.wide && self.underground != crate::terrain::cave::below(at, lift) {
            return true;
        }
        self.open.iter().chain(&self.cut).any(|&(i, s)| {
            let s = usize::from(s);
            lift > ceiling(s as u8) && (TOWN[i].inside(at, s) || TOWN[i].inside(at, s + 1))
        })
    }
    /// All triangles but those on a storey that is taken off.
    fn uncovered(&self, all: &[Vertex], from: usize) -> Vec<Vertex> {
        let mut left = all[..from].to_vec();
        for t in all[from..].chunks(3) {
            let [x, _, z] = t[0].position;
            if !self.covered(vec2(x, z), self.base) {
                left.extend_from_slice(t);
            }
        }
        left
    }
    /// What is drawn from here on stands on a floor at this height. All drawing code works as if
    /// that floor were at 0.
    pub(crate) fn level(&mut self, lift: f32) {
        self.rebase(lift, None);
    }
    /// The same for what reaches far from `at`, where the floor has this height. It keeps to the
    /// ground of a hill.
    pub(crate) fn sloped(&mut self, at: Vec2, lift: f32) {
        let land = &crate::terrain::TERRAIN;
        let near = lift > -0.2
            && (land.hills.iter().any(|h| h.at.distance(at) < h.foot + 32.)
                || land.pit.as_ref().is_some_and(|b| b.near(at, 32.)));
        self.rebase(lift, (self.world.wide && near).then_some(at));
    }
    /// How far this floor lies above the one that things are drawn on now.
    pub(crate) fn rise(&self, at: Vec2, lift: f32) -> f32 {
        let land = &crate::terrain::TERRAIN;
        match self.slope {
            Some(from) => land.over(at, lift) - land.over(from, self.base),
            None => lift - self.base,
        }
    }
    fn rebase(&mut self, lift: f32, slope: Option<Vec2>) {
        if lift == self.base && slope == self.slope {
            return;
        }
        let [solid, fx, _mats, lights, plumes, spared] = self.raised;
        let mut cut = self.open.iter().chain(&self.cut);
        if cut.any(|&(_, s)| self.base > ceiling(s)) {
            self.solid = self.uncovered(&self.solid, solid);
            self.fx = self.uncovered(&self.fx, fx);
            let late = self.plumes.split_off(plumes);
            let left = late
                .into_iter()
                .filter(|p| !self.covered(flat(p.at), self.base));
            let left: Vec<_> = left.collect();
            self.plumes.extend(left);
            let first = self.lamps.get(lights).map(|l| vec2(l[0][0], l[0][1]));
            if first.is_some_and(|at| self.covered(at, self.base)) {
                self.lamps.truncate(lights);
            }
        }
        if self.base != 0. || self.slope.is_some() {
            // As `Terrain::follow`, but what is the same for every corner is asked once.
            let land = &crate::terrain::TERRAIN;
            let base = self.base;
            let over = (self.slope.filter(|_| base >= -0.2)).map(|at| land.over(at, base));
            let rise = |x: f32, z: f32| over.map_or(base, |over| over + land.hill(vec2(x, z)));
            for v in self.solid[solid..].iter_mut().chain(&mut self.fx[fx..]) {
                v.position[1] += rise(v.position[0], v.position[2]);
            }
            for p in &mut self.plumes[plumes..] {
                if p.wired() {
                    // Every joint rises by itself, so that neighbours still meet on a slope.
                    let up = |d: Vec3| rise(p.at.x + d.x, p.at.z + d.z);
                    let (a, b, y, tint) = (up(-p.x), up(p.x), up(p.y), up(p.tint));
                    let middle = 0.5 * (a + b);
                    p.at.y += middle;
                    p.x.y += 0.5 * (b - a);
                    p.y.y += y - middle;
                    p.tint.y += tint - middle;
                    continue;
                }
                if p.woven() {
                    let up = |x: f32, y: f32| {
                        let q = p.at + p.x * x + p.y * y + p.hollow * (x * y);
                        rise(q.x, q.z)
                    };
                    let (a, b, c, d) = (up(-1., -1.), up(1., -1.), up(-1., 1.), up(1., 1.));
                    p.at.y += 0.25 * (a + b + c + d);
                    p.x.y += 0.25 * (b + d - a - c);
                    p.y.y += 0.25 * (c + d - a - b);
                    p.hollow.y += 0.25 * (a + d - b - c);
                    continue;
                }
                p.at.y += rise(p.at.x, p.at.z);
                p.hollow.y += rise(p.hollow.x, p.hollow.z);
            }
            for p in &mut self.spared[spared..] {
                p.y += rise(p.x, p.z);
            }
            #[cfg(feature = "native")]
            for m in &mut self.figures.mats[_mats..] {
                m[0].w_axis.y += rise(m[0].w_axis.x, m[0].w_axis.z);
            }
        }
        self.raised = [
            self.solid.len(),
            self.fx.len(),
            0,
            self.lamps.len(),
            self.plumes.len(),
            self.spared.len(),
        ];
        #[cfg(feature = "native")]
        {
            self.raised[2] = self.figures.mats.len();
        }
        (self.base, self.slope) = (lift, slope);
    }
    /// Depth of the water here, for something on the current floor.
    pub(crate) fn depth(&self, at: Vec2) -> f32 {
        crate::sim::land::depth_at(at, self.base)
    }
    /// Whether no grass grows here: in water, on paving and on floors.
    pub(crate) fn bare(&self, at: Vec2) -> bool {
        self.base > 0.03 || self.depth(at) > 0.
    }
    pub fn glow(&mut self, a: Vec2, b: Vec2, c: Vec3, r: f32) {
        if r > 0. {
            let span = [a.x, a.y, b.x, b.y];
            self.lamp([span, c.extend(r).to_array()]);
        }
    }
    fn lamp(&mut self, l: Lamp) {
        // Lights may have been taken back since the last one.
        self.whose.truncate(self.lamps.len());
        self.whose.push(self.by);
        self.lamps.push(l);
    }
    /// Tone of a plane. In the training grounds the shader lights every plane instead.
    pub(crate) fn sun(&self, n: Vec3) -> f32 {
        if self.grounds { 0.86 } else { sun(n) }
    }
    /// Whether something at `p`, this wide and tall, can reach the screen.
    pub fn shows(&self, p: Vec2, reach: f32, tall: f32) -> bool {
        let cam = &self.cam;
        let d = pos(p - cam.center, self.base - 0.8);
        let half = cam.width * 0.5;
        let (x, y) = (d.dot(cam.right), d.dot(cam.up));
        x.abs() < half + reach
            && y < half / cam.ratio + reach
            && y + tall * cam.up.y > -half / cam.ratio - reach
    }
    /// Forget the lights added since `mark`.
    pub(crate) fn rewind(&mut self, lights: usize) {
        self.lamps.truncate(lights);
    }
    /// Remember where the next effect starts, for `swell`.
    pub(crate) fn mark(&self) -> (usize, usize) {
        (self.fx.len(), self.lamps.len())
    }
    /// Widen everything drawn since the mark around the line from `a` to `b`.
    /// Pass the same point twice to grow evenly around it.
    pub(crate) fn swell(&mut self, (fx, lights): (usize, usize), a: Vec3, b: Vec3, s: f32) {
        if s == 1. {
            return;
        }
        let axis = b - a;
        let span = axis.length_squared().max(0.000001);
        for v in &mut self.fx[fx..] {
            let p = Vec3::from_array(v.position);
            let q = a + axis * ((p - a).dot(axis) / span).clamp(0., 1.);
            let mut out = q + (p - q) * s;
            out.y = out.y.max(p.y.min(0.012));
            v.position = out.to_array();
        }
        self.widen_lights(lights, s);
    }
    pub(crate) fn widen_lights(&mut self, since: usize, s: f32) {
        for l in &mut self.lamps[since..] {
            l[1][3] *= s;
        }
    }
    /// A halo pulled toward the camera until the ground no longer slices it.
    pub(crate) fn clear_halo(&mut self, p: Vec3, r: f32, c: Vec4) {
        let lift = ((r * self.cam.up.y - p.y) / self.cam.eye.y).max(0.);
        self.halo(p + self.cam.eye * lift, r, c);
    }
    #[cfg(test)]
    pub(crate) fn casters(&self) -> &[usize] {
        &self.whose[self.steady..self.whose.len().min(self.lamps.len())]
    }
    #[cfg(test)]
    pub(crate) fn every_lamp(&self) -> &[Lamp] {
        &self.lamps
    }
    fn light_limit(&self) -> usize {
        if self.grounds { lamps::MOST } else { 8 }
    }
    pub(crate) fn wave_light(&mut self, center: Vec2, radius: f32, color: Vec3) {
        // A negative width distinguishes a ring from a segment in the light buffer.
        if radius > 0. {
            let span = [center.x, center.y, radius, 0.];
            self.lamp([span, color.extend(-1.55).to_array()]);
        }
    }
    pub fn face(&mut self, p: [Vec3; 3], c: Vec3, k: f32) {
        self.solid
            .extend(p.map(|v| Vertex::new(v, c.extend(1.), k, 0., 0., 0.)));
    }
    pub fn tri(&mut self, p: [Vec3; 3], c: Vec4) {
        self.fx.extend(p.map(|v| Vertex::new(v, c, 2., 0., 0., 0.)));
    }
    pub fn shadow(&mut self, p: [Vec3; 3]) {
        let points = p.map(|v| {
            if self.grounds {
                return Self::cast(v);
            }
            let dir = if self.arcane_study {
                let from_center = flat(v);
                from_center / from_center.length().max(2.) * 1.12
            } else {
                vec2(0.62, -0.45)
            };
            pos(flat(v) + dir * v.y, 0.007)
        });
        self.face(points, rgb(0x323627), 14.);
    }
    pub fn panel(&mut self, p: [Vec3; 4], c: Vec4, k: f32, phase: f32) {
        let [a, b, d, e] = p;
        let make = |v, x, y| Vertex::new(v, c, k, x, y, phase);
        let l = make(a, 0., -1.);
        let r = make(d, 1., 1.);
        self.fx
            .extend([l, make(b, 0., 1.), r, l, r, make(e, 1., -1.)]);
    }
    pub fn card(&mut self, p: Vec3, x: Vec3, y: Vec3, c: Vec4, k: f32, phase: f32) {
        self.panel([p - x - y, p - x + y, p + x + y, p + x - y], c, k, phase);
    }
    pub fn halo(&mut self, p: Vec3, r: f32, c: Vec4) {
        self.card(p, self.cam.right * r, self.cam.up * r, c, 12., 0.);
    }
    pub fn strip(
        &mut self,
        n: usize,
        c: Vec4,
        k: f32,
        phase: f32,
        mut f: impl FnMut(f32) -> (Vec3, Vec3),
    ) {
        let mut prev = None;
        for j in 0..=n {
            let t = j as f32 / n as f32;
            let (p, w) = f(t);
            let l = Vertex::new(p - w, c, k, t, -1., phase);
            let r = Vertex::new(p + w, c, k, t, 1., phase);
            if let Some((a, b)) = prev {
                self.fx.extend([a, b, l, b, r, l])
            }
            prev = Some((l, r))
        }
    }
    pub fn line(&mut self, a: Vec3, b: Vec3, r: f32, c: Vec4) {
        let w = self.cam.eye.cross(b - a).normalize_or_zero() * r;
        self.panel([a - w, a + w, b + w, b - w], c, 2., 0.);
    }
    pub fn ring(&mut self, p: Vec3, r: f32, w: f32, c: Vec4, k: f32) {
        self.strip(96, c, k, 0., |t| {
            let d = pos(circle(TAU * t), 0.);
            (p + d * r, d * w)
        });
    }
    pub fn flare(&mut self, p: Vec3, d: Vec3, w: f32, c: Vec4) {
        let n = self.cam.eye.cross(d).normalize_or_zero() * w;
        self.tri([p - n, p + n, p + d], c);
    }
    pub fn glint(&mut self, p: Vec3, r: f32, c: Vec4) {
        let x = self.cam.right * r;
        let y = self.cam.up * r;
        for d in [x, -x, y * 1.45, -y * 1.45] {
            self.flare(p, d, r * 0.19, c);
        }
    }
    pub fn burst(&mut self, p: Vec3, r: f32, col: Vec3, count: usize, seed: usize) {
        let cam = self.cam;
        for j in 0..count {
            let a = TAU * (j as f32 + rand(j + seed) * 0.61) / count as f32;
            let d = cam.right * a.cos() + cam.up * a.sin();
            let h = r * (0.36 + rand(11 * j + seed) * 0.82);
            let n = cam.eye.cross(d) * r * (0.037 + 0.07 * rand(j + 77));
            self.tri([p - n, p + n, p + d * h], (col * 1.45).extend(0.95));
            self.tri(
                [p - n * 0.65, p + n * 0.2, p + d * h * 0.83],
                vec4(2., 2., 2.5, 1.),
            );
            if j % 3 == 1 {
                self.flare(p + d * h * 1.15, d * h * 0.27, r * 0.026, col.extend(0.9));
            }
        }
        self.halo(p, r * 0.63, (col * 2. + Vec3::splat(0.5)).extend(0.88));
    }
}
