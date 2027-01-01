//! What a blow of a weapon, a fist, a claw, an arrow or a small missile looks like where it lands.
//! Metal, shell and stone throw sparks. In cloth and fur a blade opens a short torn light along its path,
//! and scraps in the color of what it hit fly on. Whatever is blunt knocks a small puff out of them.
//! Spells bring their own matter and get nothing here.
use crate::{
    draw::*,
    plume::{Plume, SMOKE},
    sim::{
        Action, Actor, BODIES, Body, DT, Natural, Snapshot,
        beasts::{Beast, Clip, What},
        items,
        play::{Cue, CueKind, Fighter, Play},
    },
    spells::{beam::smooth, weft::round},
};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::TAU;

/// Ticks for which something of a blow is left.
const LAST: u32 = 34;
const LINT: Vec3 = vec3(0.86, 0.72, 0.55);
const BONE: Vec3 = vec3(0.86, 0.80, 0.66);
pub(super) const PALE: Vec3 = vec3(0.56, 0.66, 0.76);

/// Cloth dye per human.
pub const DYES: [[f32; 3]; BODIES] = [
    [0.045, 0.43, 0.39],
    [0.68, 0.19, 0.074],
    [0.29, 0.40, 0.085],
    [0.16, 0.21, 0.52],
    [0.46, 0.053, 0.088],
    [0.86, 0.42, 0.043],
    [0.21, 0.105, 0.06],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum With {
    Edge,
    Point,
    Blunt,
    Bite,
    Fire,
    Mist,
    /// A spell, whose own matter is there already.
    Spell,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum On {
    Soft,
    Hard,
    Bone,
    Mist,
}
/// A blow that somebody took, as it was seen first. What the one who struck does later changes nothing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Landed {
    pub(crate) who: usize,
    pub(crate) tick: u32,
    pub(crate) with: With,
    pub(crate) on: On,
    way: Vec2,
    at: Vec2,
    lift: f32,
    high: f32,
    girth: f32,
    /// Damage of this blow, and of all that its cue has counted.
    pub(crate) amount: f32,
    total: f32,
    /// Color of the cloth or the fur.
    dye: Vec3,
}
/// What flew in the picture before. It is gone in the one in which it hits.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flown {
    at: Vec2,
    way: Vec2,
    with: With,
}

fn tool(a: Action) -> With {
    match a {
        Action::Sword | Action::Axe => With::Edge,
        Action::Knife | Action::Pick | Action::Bow => With::Point,
        Action::Natural(n) => natural(n),
        _ => With::Blunt,
    }
}
fn natural(n: Natural) -> With {
    use Natural::*;
    match n {
        Sting | Stab | ThrownKnife => With::Point,
        FireBurst | FireDart => With::Fire,
        ColdTouch | Drink | Wail => With::Mist,
        Bite | Peck => With::Bite,
        _ => With::Blunt,
    }
}

fn surface(p: &Actor, f: &Fighter) -> On {
    if let Some(b) = &f.beast {
        return match b.kind {
            Beast::Skeleton => On::Bone,
            Beast::Ghost => On::Mist,
            Beast::Crab | Beast::Scorpion | Beast::Dragon => On::Hard,
            Beast::Troll if b.act.is_some_and(|a| a.clip == Clip::StoneSkin) => On::Hard,
            _ => On::Soft,
        };
    }
    const PLATE: [&str; 6] = ["K01", "K02", "K03", "K04", "K05", "K09"];
    if p.kind == Body::Person && PLATE.iter().any(|id| f.wears(items::CHEST, id)) {
        On::Hard
    } else {
        On::Soft
    }
}

/// What color the scraps have that a blow tears off: of the coat, else of the cloth, or of the fur.
fn garb(p: &Actor, f: &Fighter) -> Vec3 {
    #[cfg(feature = "native")]
    {
        use crate::character::models::{Corner, models};
        use std::{collections::HashMap, sync::Mutex};
        static MEANS: Mutex<Option<HashMap<(bool, usize), Vec3>>> = Mutex::new(None);
        let mean = |key: (bool, usize), corners: &[Corner]| {
            let mut all = MEANS.lock().unwrap();
            *all.get_or_insert_default().entry(key).or_insert_with(|| {
                // The color that most of it has, without buckles and claws.
                let mut count: HashMap<[u32; 3], usize> = HashMap::new();
                for c in corners {
                    let [r, g, b, _] = c.color.map(f32::to_bits);
                    *count.entry([r, g, b]).or_default() += 1;
                }
                let most = count.into_iter().max_by_key(|(c, n)| (*n, *c));
                most.map_or(LINT, |(c, _)| Vec3::from(c.map(f32::from_bits)))
            })
        };
        if let Some(b) = &f.beast {
            return mean((true, b.kind as usize), &b.kind.look().mesh.corners);
        }
        if let Some(i) = f.gear.worn[items::CHEST].filter(|_| p.kind == Body::Person) {
            let i = usize::from(i);
            return mean((false, i), &models().items[i].mesh(f.human).corners);
        }
    }
    let _ = p;
    Vec3::from(DYES[f.human.min(BODIES - 1)])
}

/// Who struck at that moment: with what, and which way it went.
fn source(state: &Snapshot, play: &Play, cue: &Cue, flown: &[Flown]) -> Option<(With, Vec2)> {
    let since = cue.impact_age;
    let who = &state.actors[cue.owner];
    let toward = |from: Vec2, aim: Vec2| {
        let d = who.at - from;
        d.normalize_or(aim.normalize_or(Vec2::X))
    };
    let swings = play.cues.iter().filter_map(|c| {
        let CueKind::Slash(a) = c.kind else {
            return None;
        };
        let d = who.closest(c.at) - c.at;
        let aim = c.end - c.at;
        (c.owner != cue.owner
            && c.age.abs_diff(since) <= 1
            && d.length() < aim.length() + 0.8
            && (d.length() < 0.5 || d.dot(aim) > 0.))
            .then(|| (d.length(), tool(a), toward(c.at, aim)))
    });
    let claws = (play.fighters.iter().zip(&state.actors).enumerate()).filter_map(|(i, (f, a))| {
        let b = f.beast.as_ref()?;
        let act = b.act?;
        let What::Blow(blow) = b.current()?.what else {
            return None;
        };
        let then = act.time - since as f32 * DT;
        let d = who.closest(a.at) - a.at;
        let strikes = b.model().hits(act.clip).iter();
        (i != cue.owner
            && d.length() < blow.reach + a.radius() + 1.6
            && strikes.into_iter().any(|h| (then - h).abs() < 2.6 * DT))
        .then(|| (d.length(), natural(blow.with), toward(a.at, a.dir)))
    });
    let near = swings.chain(claws).min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, with, way)) = near {
        return Some((with, way));
    }
    (flown.iter())
        .map(|f| {
            let d = who.at - f.at;
            (f, d.perp_dot(f.way).abs(), d.dot(f.way))
        })
        .filter(|(_, aside, ahead)| *aside < who.radius() + 0.5 && (-0.8..1.8).contains(ahead))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(f, ..)| (f.with, f.way))
}

impl Frame {
    /// Takes note of the blows that are new in this picture, and shows all that are not over.
    pub(super) fn blows_land(&mut self, state: &Snapshot, by_spell: impl Fn(&Cue) -> bool) {
        let Some(play) = &state.play else { return };
        let now = state.tick;
        self.landed
            .retain(|l| l.tick <= now && now - l.tick < 2 * LAST);
        for cue in play.cues.iter().filter(|c| matches!(c.kind, CueKind::Hit)) {
            if cue.impact_age >= LAST || !self.posed(cue.owner) {
                continue;
            }
            let tick = now.saturating_sub(cue.impact_age);
            if (self.landed.iter()).any(|l| l.who == cue.owner && l.tick == tick) {
                continue;
            }
            let (Some(p), Some(f)) = (state.actors.get(cue.owner), play.fighters.get(cue.owner))
            else {
                continue;
            };
            let before = (self.landed.iter())
                .filter(|l| l.who == cue.owner && l.total < cue.amount && now - l.tick < 48)
                .map(|l| l.total)
                .fold(0., f32::max);
            let found = if by_spell(cue) {
                None
            } else {
                source(state, play, cue, &self.flown)
            };
            let (with, way) = found.unwrap_or((With::Spell, Vec2::ZERO));
            self.landed.push(Landed {
                who: cue.owner,
                tick,
                with,
                on: surface(p, f),
                way,
                at: cue.at,
                lift: cue.lift,
                high: if cue.height > 0.1 { cue.height } else { 1.75 },
                girth: p.radius(),
                amount: cue.amount - before,
                total: cue.amount,
                dye: garb(p, f),
            });
        }
        self.flown.clear();
        let arrows = play.arrows.iter().filter(|a| a.rest.is_none() && !a.spent);
        self.flown.extend(arrows.map(|a| Flown {
            at: flat(a.at),
            way: flat(a.dir).normalize_or(Vec2::X),
            with: With::Point,
        }));
        self.flown.extend(play.missiles.iter().map(|m| Flown {
            at: m.at,
            way: m.way.normalize_or(Vec2::X),
            with: natural(m.with),
        }));
        for l in self.landed.clone() {
            let t = self.ticks(now - l.tick) * DT;
            if l.with != With::Spell && now - l.tick < LAST && self.show_cast(l.at, l.lift) {
                self.blow_lands(&l, t);
            }
        }
    }

    fn blow_lands(&mut self, l: &Landed, t: f32) {
        // A tap still shows, and a heavy blow is twice as large.
        let s = 0.72 + 0.62 * smooth(l.amount / 42.);
        let d = pos(l.way, 0.);
        let y = self.chest(l.at, 0.62 * l.high);
        // On the side it came from, and before the body so that this does not hide it.
        let c = pos(l.at, y) - d * (0.62 * l.girth) + self.cam.eye * (0.30 + 0.5 * l.girth);
        let key = (l.tick as usize).wrapping_mul(131) % 65536 + l.who * 977;
        // Two pictures.
        let light = (1. - t / 0.034).max(0.).sqrt();
        match (l.with, l.on) {
            (With::Fire, _) => self.sears(c, d, s, t, key),
            (With::Mist, _) | (_, On::Mist) => self.pale_burst(c, d, s, t, key),
            (With::Edge | With::Point, On::Hard) => self.strikes_fire(c, d, s, t, key),
            (With::Edge, On::Soft) => {
                // A swing goes across, and a little down.
                let along = (round(d, 0.) * 0.62 - UP * 0.50 + d * 0.55).normalize();
                // On the body itself, where the blade goes through.
                let c = c + d * (0.66 * l.girth) - UP * (0.04 * l.high);
                self.rends(c, [d, along], true, s, t, l.dye, key)
            }
            (With::Point, On::Soft) => {
                self.rends(c + d * 0.16, [d, d], false, 0.88 * s, t, l.dye, key)
            }
            (With::Bite, On::Soft) => {
                let c = c - UP * (0.10 * l.high);
                self.nips(c, d, s, t, l.dye, key)
            }
            (_, On::Bone) => {
                self.knock(c, d, 0.85 * s, t, BONE, key);
                self.chips(c, d, 1.5 * s, t, BONE, 10, key + 400);
                if matches!(l.with, With::Edge | With::Point) {
                    self.rent(
                        c,
                        (round(d, 0.) - UP * 0.5).normalize(),
                        0.30 * s,
                        0.06 * s,
                        t,
                        false,
                        key,
                    );
                }
            }
            (_, On::Hard) => {
                self.knock(c, d, 0.9 * s, t, LINT * 0.8, key);
                self.chips(c, d, 0.8 * s, t, vec3(0.34, 0.33, 0.34), 5, key + 400);
            }
            _ => {
                // A fist is light, and must still be seen.
                let s = if l.amount > 9. { s } else { 1.42 * s };
                self.knock(c, d, s, t, LINT.lerp(l.dye, 0.25), key);
                // What is heavier than a fist takes a few threads along.
                if l.amount > 9. {
                    self.scraps(c, d, UP, 0.8 * s, t, l.dye, 5, key + 800);
                }
            }
        }
        if light > 0. && matches!(l.on, On::Soft | On::Bone) && l.with != With::Fire {
            self.flash[l.who] = 0.62 * light;
        } else if light > 0. && self.character_light[l.who][3] < 0.05 {
            let tone = if l.with == With::Fire {
                vec3(1.2, 0.5, 0.14)
            } else {
                vec3(0.95, 0.92, 0.86)
            };
            // Pale steel keeps its shape.
            let strong = if l.on == On::Hard { 0.13 } else { 0.30 };
            self.character_light[l.who] = tone.extend(strong * light).to_array();
        }
    }

    /// A torn piece of cold gas or dust that flies along `way`.
    pub(crate) fn rag(
        &self,
        key: usize,
        at: Vec3,
        way: Vec3,
        [half, long]: [f32; 2],
        u: f32,
        tint: Vec3,
    ) -> Plume {
        let mut p = self.jet(key, at, way, half, long, 0.10 + 0.80 * u);
        (p.heat, p.lit, p.tint) = (0., 0., tint);
        p
    }

    /// Steel on steel: one hard bundle along the blade, a few that go the other way, no star.
    fn strikes_fire(&mut self, c: Vec3, d: Vec3, s: f32, t: f32, key: usize) {
        let (eye, up) = (self.cam.eye, self.cam.up);
        let plane = |v: Vec3| (v - eye * v.dot(eye)).normalize_or(up);
        // The blade slides off upward, back past the one who holds it or on past the other.
        let back = if rand(key) < 0.6 { -0.75 } else { 0.55 };
        let side = plane(up * 0.85 + d * back);
        let hard = (1. - t / 0.04).max(0.);
        self.blush(c, 0.075 * s, vec3(1.3, 1.15, 0.9), 4. * hard);
        self.blush(c, 0.30 * s, vec3(1.1, 0.66, 0.30), 0.35 * hard);
        let n = (17. * s * s) as usize;
        for i in 0..n + 6 {
            let k = key + 10 + i * 41;
            let main = i < n;
            let to = if main {
                side
            } else {
                plane(up * 0.3 - d * back)
            };
            let wide = 0.95 * (rand(k) - 0.5) * (0.35 + rand(k + 1));
            let to = (to + eye.cross(to) * wide + eye * (0.5 * (rand(k + 5) - 0.5))).normalize();
            let fast = (5. + 13. * rand(k + 2).powi(2)) * s.sqrt() * if main { 1. } else { 0.5 };
            let life = 0.09 + 0.24 * rand(k + 3).powi(2);
            self.spark(c, to * fast, t, life, 0.013 + 0.014 * rand(k + 4));
        }
        for i in 0..3 {
            let k = key + 900 + i * 53;
            let u = t / (0.22 + 0.1 * rand(k));
            if u < 1. {
                let way = side * (0.9 - 0.7 * rand(k + 1)) + d * (rand(k + 2) - 0.5);
                let at = c + way * (0.10 + 0.40 * (1. - (1. - u).powi(2))) * s;
                let mut p = self.rag(k, at, way, [0.17 * s * (0.7 + 0.5 * u), 1.4], u, LINT * 0.5);
                (p.cover, p.worn) = (0.42 * (1. - u), 0.2 + 0.5 * u);
                self.gas(p);
            }
        }
    }

    /// A blade or a point tears cloth or fur open: for two or three pictures a bright rent along its
    /// path, narrow and ragged, and what it tore loose flies on.
    #[allow(clippy::too_many_arguments)]
    fn rends(
        &mut self,
        c: Vec3,
        [d, along]: [Vec3; 2],
        edge: bool,
        s: f32,
        t: f32,
        dye: Vec3,
        key: usize,
    ) {
        let (half, wide, wash) = if edge {
            (0.47, 0.125, 0.62)
        } else {
            (0.56, 0.085, 0.42)
        };
        self.rent(c, along, half * s, wide * s, t, edge, key);
        let tone = vec3(1.1, 0.86, 0.60);
        self.blush(c, 0.34 * s, tone, wash * (1. - t / 0.05).max(0.));
        self.scraps(c, d, along, s, t, dye, 12, key + 800);
        for i in 0..2 {
            let k = key + 20 + i * 61;
            let u = t / (0.11 + 0.03 * rand(k));
            if u < 1. {
                let way = (d + round(d, TAU * rand(k + 1)) * 0.4).normalize();
                let at = c + way * ((0.10 + 0.24 * (1. - (1. - u).powi(3))) * s);
                let tint = LINT.lerp(dye, 0.35);
                let mut p = self.rag(k, at, way, [0.13 * s, 1.9], u, tint);
                (p.cover, p.worn) = (0.34 * (1. - u), 0.3 + 0.5 * u);
                self.gas(p);
            }
        }
    }

    /// A ragged opening full of light, `half` to either side of `c`. It closes from its thin places,
    /// so it is in pieces before it is gone.
    #[allow(clippy::too_many_arguments)]
    fn rent(&mut self, c: Vec3, along: Vec3, half: f32, wide: f32, t: f32, edge: bool, key: usize) {
        // The cut of an edge is calmer, closes toward its middle and leaves no flake behind.
        let (life, rough, lean) = if edge {
            (0.062, 0.45, 0.45)
        } else {
            (0.075, 1., 1.5)
        };
        if t >= life {
            return;
        }
        let eye = self.cam.eye;
        let x = (along - eye * along.dot(eye) * 0.6).normalize_or(self.cam.right);
        let y = eye.cross(x).normalize_or(self.cam.up);
        let u = t / life;
        let open = 0.72 + 0.28 * (t / 0.02).min(1.);
        // The heavier half lies where the blade came in.
        let heavy = 0.30 + 0.18 * rand(key + 3);
        for (core, tone, more) in [
            (false, vec3(1.55, 1.02, 0.56), 1.),
            (true, vec3(3.4, 3.1, 2.5), 0.46),
        ] {
            let c = c + eye * if core { 0.02 } else { 0. };
            self.strip(17, tone.extend(1. - 0.5 * u * u), 2., 0., |v| {
                let i = (v * 17.).round() as usize;
                let hump = if v < heavy {
                    v / heavy
                } else {
                    ((1. - v) / (1. - heavy)).powf(1.4)
                };
                let ragged =
                    (0.30 + 0.34 * (1. - rough) / 0.55) + rough * rand(key + 300 + i * 17).powi(2);
                let shut = if edge {
                    0.90 * u * (0.35 + 0.45 * rand(key + 500 + i * 29) + 1.3 * (v - heavy).abs())
                } else {
                    0.72 * u * (0.5 + rand(key + 500 + i * 29))
                };
                let w = (wide * more * (hump * ragged - shut)).max(0.);
                let off =
                    wide * (0.34 * (rand(key + 700 + i * 13) - 0.5) + 1.3 * (v - 0.5).powi(2));
                let drift = 0.16 * half * u;
                (
                    c + x * ((2. * v - 1.) * half * open + drift) + y * off,
                    (y + x * (lean * (rand(key + 900 + i * 11) - 0.5))) * w,
                )
            });
        }
    }

    /// Torn bits of cloth or fur. They fly on with the blow, tumble, fall and lie for a moment.
    #[allow(clippy::too_many_arguments)]
    fn scraps(
        &mut self,
        c: Vec3,
        d: Vec3,
        along: Vec3,
        s: f32,
        t: f32,
        dye: Vec3,
        n: usize,
        key: usize,
    ) {
        for i in 0..n {
            let k = key + i * 73;
            let left = 1. - t / (0.24 + 0.34 * rand(k).powi(2));
            if left <= 0. {
                continue;
            }
            let from = c + along * (0.45 * s * (rand(k + 9) - 0.5));
            let v = d * (1.6 + 3.2 * rand(k + 1))
                + round(d, TAU * rand(k + 2)) * (1.5 * rand(k + 3))
                + UP * (0.5 + 1.3 * rand(k + 4));
            let (p, landed) = Self::thrown(from, v, t, 0.03);
            let r = (0.025 + 0.033 * rand(k + 5).powi(2)) * s.sqrt() * (left * 5.).min(1.);
            let turn = if landed {
                0.
            } else {
                (9. + 14. * rand(k + 6)) * t
            } + TAU * rand(k + 7);
            let spin = glam::Quat::from_axis_angle(round(UP, TAU * rand(k + 8)), turn);
            let corner = |x: f32, z: f32, j: usize| {
                p + spin
                    * vec3(x, 0.35 * (rand(k + 20 + j) - 0.5), z)
                    * (r * (0.6 + 0.7 * rand(k + 30 + j)))
            };
            // A strip that runs to a point, with a notch where it tore.
            let q = [
                corner(-1.9, -0.2, 0),
                corner(0.2, -0.75, 1),
                corner(1.3, 0.1, 2),
                corner(-0.1, 0.45, 3),
            ];
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(UP);
            // Lit like the cloth it comes from, never black on dark ground.
            let shade = 0.50 + 0.38 * n.y.abs() + 0.14 * rand(k + 10);
            let tone = (dye * 1.05 + LINT * 0.075) * shade;
            self.face([q[0], q[1], q[2]], tone, 2.);
            self.face([q[0], q[2], q[3]], tone * 0.84, 2.);
        }
    }

    /// Something blunt knocks a small puff out of cloth. It is largest at once, goes along with the
    /// blow and is gone after eight pictures.
    fn knock(&mut self, c: Vec3, d: Vec3, s: f32, t: f32, tint: Vec3, key: usize) {
        self.blush(
            c,
            0.11 * s,
            vec3(1., 0.90, 0.76),
            1.3 * (1. - t / 0.04).max(0.),
        );
        for i in 0..7 {
            let k = key + 30 + i * 67;
            let u = t / (0.115 * (0.75 + 0.45 * rand(k)));
            if u >= 1. {
                continue;
            }
            let run = 1. - (1. - u).powi(3);
            let turn = TAU * (0.382 * i as f32 + 0.3 * rand(k + 1));
            let way = (round(d, turn) * (0.9 * rand(k + 2)) + d * 0.75).normalize_or(UP);
            let at =
                c + way * ((0.05 + 0.34 * rand(k + 4)) * s * (0.35 + 0.65 * run)) + d * (1.5 * t);
            let full = (t / 0.03).min(1.);
            let half = (0.12 + 0.10 * rand(k + 5)) * s * (0.6 + 0.4 * full);
            let tone = tint * (1.25 + 0.6 * rand(k + 6));
            let mut p = self.rag(
                k,
                at,
                way,
                [half, 1.5 + 0.6 * rand(k + 7)],
                0.15 + 0.7 * u,
                tone,
            );
            (p.cover, p.worn) = (0.90 * (1. - u * u), 0.20 + 0.60 * u);
            self.gas(p);
        }
    }

    /// Teeth nip two short rents and pull scraps out. No dust.
    fn nips(&mut self, c: Vec3, d: Vec3, s: f32, t: f32, dye: Vec3, key: usize) {
        let up = (UP + d * 0.35).normalize();
        for (i, side) in [-1.0f32, 1.].into_iter().enumerate() {
            let k = key + i * 1300;
            let at = c + round(d, 0.) * (0.085 * side * s) + UP * (0.09 * (rand(k) - 0.5));
            self.rent(
                at,
                up + round(d, 0.) * (0.35 * side),
                0.17 * s,
                0.058 * s,
                t,
                false,
                k,
            );
        }
        self.blush(
            c,
            0.26 * s,
            vec3(1.1, 0.86, 0.60),
            0.40 * (1. - t / 0.05).max(0.),
        );
        self.scraps(c, d * 0.45, UP, s, t, dye, 8, key + 800);
    }

    /// Small solid bits that fly on, fall and lie for a moment.
    #[allow(clippy::too_many_arguments)]
    fn chips(&mut self, c: Vec3, d: Vec3, s: f32, t: f32, tint: Vec3, n: usize, key: usize) {
        for i in 0..n {
            let k = key + i * 73;
            let left = 1. - t / (0.36 + 0.2 * rand(k));
            if left <= 0. {
                continue;
            }
            let v = d * (1.1 + 2.4 * rand(k + 1))
                + round(d, TAU * rand(k + 2)) * (1.6 * rand(k + 3))
                + UP * (0.6 + 1.2 * rand(k + 4));
            let (p, _) = Self::thrown(c, v, t, 0.03);
            let r = (0.016 + 0.026 * rand(k + 5).powi(2)) * s * (left * 4.).min(1.);
            self.crumb(p, r, tint * (0.8 + 0.4 * rand(k + 6)), k);
        }
    }

    /// A small burning missile goes out on somebody.
    fn sears(&mut self, c: Vec3, d: Vec3, s: f32, t: f32, key: usize) {
        self.fire_glow(
            flat(c),
            flat(c),
            Vec3::X * (0.5 * (1. - t / 0.3).max(0.)),
            0.9,
        );
        for i in 0..8 {
            let k = key + 40 + i * 71;
            let u = t / (0.26 + 0.20 * rand(k));
            if u >= 1. {
                continue;
            }
            let run = 1. - (1. - u).powi(2);
            let way = (d * 0.7 + round(d, TAU * rand(k + 1)) * (0.9 * rand(k + 2)) + UP * 0.35)
                .normalize();
            let at = c + way * ((0.12 + 0.42 * rand(k + 3)) * s * run) + UP * (0.25 * u * u);
            let half = (0.17 + 0.15 * rand(k + 4)) * s * (0.7 + 0.5 * run);
            let mut p = self.jet(k, at, way, half, 1.35, 0.08 + 0.86 * u);
            (p.heat, p.tint) = (1.05 - 0.5 * u, SMOKE);
            (p.cover, p.worn) = (0.9 * (1. - u.powi(4)), 0.1 + 0.5 * u);
            self.gas(p);
        }
        for i in 0..7 {
            let k = key + 1200 + i * 43;
            let v =
                (round(d, TAU * rand(k)) * 0.9 + d * 0.5 + UP * 0.6) * (1.2 + 2.4 * rand(k + 1));
            self.spark(c, v, t, 0.2 + 0.3 * rand(k + 2), 0.013);
        }
    }

    /// The touch of a ghost, or a blow into one.
    fn pale_burst(&mut self, c: Vec3, d: Vec3, s: f32, t: f32, key: usize) {
        self.blush(c, 0.34 * s, PALE, 0.45 * (1. - t / 0.12).max(0.));
        for i in 0..8 {
            let k = key + 50 + i * 59;
            let u = t / (0.36 + 0.18 * rand(k));
            if u >= 1. {
                continue;
            }
            let run = 1. - (1. - u).powi(3);
            let way =
                (d + round(d, TAU * rand(k + 1)) * (0.8 * rand(k + 2)) + UP * 0.1).normalize();
            let at = c + way * ((0.2 + 0.7 * rand(k + 3)) * s * run);
            let half = (0.17 + 0.15 * rand(k + 4)) * s * (0.6 + 0.6 * run);
            let mut p = self.rag(k, at, way, [half, 2.1], u, PALE * (0.7 + 0.5 * rand(k + 5)));
            (p.cover, p.worn) = (0.66 * (1. - u * u), 0.2 + 0.55 * u);
            self.gas(p);
        }
    }
}
