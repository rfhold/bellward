//! Silk of spiders, on its way, on the ground and round whoever it holds, and the dead that
//! Dracula calls.
use super::breath::{DUSK, LUMP};
#[cfg(feature = "native")]
use crate::sim::beasts::boss::Summon;
use crate::{
    draw::*,
    sim::{
        Actor, Snapshot, Solid,
        ails::Ail,
        play::{Action, Fighter, Natural},
        webs::{WIDE, Web},
    },
    spells::beam::smooth,
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec3};
use std::f32::consts::TAU;

/// Where the dead came up: the owner, the tick and which of those of that tick.
#[cfg(feature = "native")]
pub(crate) type Grave = ((usize, u32, usize), Vec2);

const SILK: Vec3 = vec3(0.50, 0.52, 0.51);
/// Threads that run out from the middle.
const SPOKES: usize = 11;
/// Ticks in which a web spreads out. After that it lies still.
const SPREADS: u32 = 9;

/// The corners of a web that lies still, and from where the picture looked at it.
pub(crate) struct Sheet {
    at: Vec2,
    lift: f32,
    eye: Vec3,
    corners: Vec<Vertex>,
}
/// Threads between the ground and whoever is caught.
const THREADS: usize = 11;

impl Frame {
    pub(super) fn web(&mut self, w: &Web, solid: Option<&Solid>) {
        let seed = ((w.at.x * 13.7 + w.at.y * 7.3).abs() * 17.) as usize % 9973;
        if w.left > 0. {
            self.wad(w);
            return;
        }
        let still = w.age >= SPREADS;
        let eye = self.cam.eye;
        let mut sheets = std::mem::take(&mut self.world.sheets);
        let old = (sheets.iter()).position(|s| still && (s.at, s.lift) == (w.at, w.lift));
        if let Some(sheet) = old.map(|k| &sheets[k]).filter(|s| s.eye == eye) {
            self.fx.extend_from_slice(&sheet.corners);
            self.world.sheets = sheets;
            return;
        }
        let mark = self.fx.len();
        let ground = |at: Vec2| {
            let floor = solid.map_or(w.lift, |s| s.floor(at, w.lift + 0.32));
            (floor - w.lift).clamp(-0.28, 0.28)
        };
        self.torn_web(
            w.at,
            WIDE * smooth(w.age as f32 / SPREADS as f32).max(0.15),
            1.,
            seed,
            ground,
        );
        if still {
            let sheet = Sheet {
                at: w.at,
                lift: w.lift,
                eye,
                corners: self.fx[mark..].to_vec(),
            };
            match old {
                Some(k) => sheets[k] = sheet,
                None => sheets.push(sheet),
            }
        }
        self.world.sheets = sheets;
    }
    /// Forgets the webs that are gone.
    pub(super) fn webs_swept(&mut self, webs: &[Web]) {
        if self.world.sheets.len() > webs.len() {
            let lies = |s: &Sheet| webs.iter().any(|w| (s.at, s.lift) == (w.at, w.lift));
            self.world.sheets.retain(lies);
        }
    }
    /// Silk in the air: a loose wad that unrolls behind itself.
    fn wad(&mut self, w: &Web) {
        // Each of a volley has its own shape, and keeps it on the way.
        let seed = w.owner * 7 + ((w.way.x * 41. + w.way.y * 23.).abs() * 29.) as usize;
        let heart = pos(w.at, 0.82);
        let back = pos(-w.way, 0.);
        let side = pos(w.way.perp(), 0.);
        for k in 0..6 {
            let s = seed + k * 11;
            let off = vec3(rand(s) - 0.5, rand(s + 1) - 0.5, rand(s + 2) - 0.5) * 0.2;
            let tint = SILK * (1.1 + 0.5 * rand(s + 3));
            let at = heart + off + back * (0.07 * k as f32);
            let r = (0.15 + 0.06 * rand(s + 4)) * (1. - 0.09 * k as f32);
            self.dust(at, back, r, tint, 0.9, s);
        }
        for k in 0..6 {
            let s = seed + 100 + k * 13;
            let long = 0.3 + 0.8 * rand(s);
            let out = side * (rand(s + 1) - 0.5) + UP * (0.7 * (rand(s + 2) - 0.5));
            let wave = (self.time * 17. + 2.3 * k as f32).sin();
            let bend = (side * (rand(s + 3) - 0.5) + UP * (rand(s + 4) - 0.5)) * 0.5;
            let tip = heart + back * long + out * 0.4 - bend * 0.5;
            let mid = heart + back * (long * 0.5) + bend + (side + UP) * (0.06 * wave);
            self.silk_thread([tip, mid, heart], [0.007, 0.014], 0.85, s);
        }
    }
    /// One sticky thread along a bent line, pointed where it begins and thickest soon after.
    fn silk_thread(&mut self, [a, b, c]: [Vec3; 3], r: [f32; 2], alpha: f32, key: usize) {
        /// Metres by which the straight pieces may leave the line, half a dot on the usual screen.
        const MISS: f32 = 0.009;
        // There are hundreds of these, so each has as many pieces as its bend needs, and no more.
        let steps = ((a - 2. * b + c).length() / (4. * MISS)).sqrt().ceil();
        let steps = steps.clamp(2., 7.) as usize;
        let (eye, up) = (self.cam.eye, self.cam.up);
        let tint = (SILK * (0.82 + 0.36 * rand(key))).extend(alpha);
        let mut last = [a; 2];
        for k in 1..=steps {
            let u = k as f32 / steps as f32;
            let at = a.lerp(b, u).lerp(b.lerp(c, u), u);
            let way = (b - a).lerp(c - b, u);
            let half = eye.cross(way).normalize_or(up) * (r[0] + (r[1] - r[0]) * u);
            let next = [at - half, at + half];
            if k > 1 {
                self.tri([last[0], last[1], next[0]], tint);
            }
            self.tri([last[1], next[0], next[1]], tint);
            last = next;
        }
    }
    /// A torn sheet of silk on the ground: threads that are glued down at uneven ends, others that
    /// sag between them, and thin skin in some of the gaps. `thick` fades it.
    fn torn_web(
        &mut self,
        at: Vec2,
        wide: f32,
        thick: f32,
        seed: usize,
        ground: impl Fn(Vec2) -> f32,
    ) {
        let hub = at + circle(TAU * rand(seed)) * (0.14 * wide);
        let tips: [Vec2; SPOKES] = std::array::from_fn(|i| {
            let turn = (i as f32 + 0.75 * (rand(seed + i) - 0.5)) / SPOKES as f32;
            // Every third one goes all the way, to show how far it holds.
            let far = if i % 3 == 0 {
                1.
            } else {
                0.72 + 0.26 * rand(seed + i + 20)
            };
            at + circle(TAU * turn) * (wide * far)
        });
        // It hangs a little above the ground in the middle.
        let point = |i: usize, u: f32| {
            let p = hub.lerp(tips[i % SPOKES], u);
            pos(p, ground(p) + 0.045 + 0.07 * (1. - u))
        };
        for k in 0..4 {
            let s = seed + 60 + k * 7;
            let p = at + circle(k as f32 * 2.4 + rand(s)) * (0.42 * wide * rand(s + 1));
            let x = pos(circle(TAU * rand(s + 2)), 0.);
            let r = wide * (0.5 + 0.2 * rand(s + 3));
            let c = (SILK * 0.9).extend(0.34 * thick);
            self.card(
                pos(p, ground(p) + 0.1),
                x * r,
                x.cross(UP) * (r * 0.8),
                c,
                LUMP,
                rand(s) * 60.,
            );
        }
        // Where a thread between two spokes begins and ends. The ends never meet, so it is no ring.
        let height = |i: usize, j: usize, end: usize| {
            0.24 + 0.215 * j as f32 + 0.17 * (rand(seed + 100 + i * 31 + j * 7 + end * 3) - 0.5)
        };
        for i in 0..SPOKES {
            for j in 0..4 {
                let s = seed + 300 + i * 17 + j * 5;
                if rand(s) < 0.2 {
                    continue;
                }
                let (a, b) = (point(i, height(i, j, 0)), point(i + 1, height(i, j, 1)));
                let mid = (a + b) * 0.5;
                let sag = mid.lerp(pos(hub, mid.y), 0.3 + 0.2 * rand(s + 1));
                if rand(s + 2) < 0.42 {
                    let low = (height(i, j, 0) - 0.25).max(0.);
                    let (c, d) = (point(i, low), point(i + 1, low));
                    let skin = SILK.extend(thick * (0.2 + 0.26 * rand(s + 3)));
                    for t in [[a, sag, c], [sag, b, d], [c, sag, d]] {
                        self.tri(t, skin);
                    }
                }
                let r = 0.006 + 0.007 * rand(s + 4);
                self.silk_thread([a, sag, b], [r, r], 0.8 * thick, s);
            }
        }
        for i in 0..SPOKES {
            let s = seed + 700 + i * 11;
            let (a, b) = (point(i, 1.), point(i, 0.));
            let bend = pos(circle(TAU * rand(s)), 0.) * (0.17 * wide);
            self.silk_thread([a, (a + b) * 0.5 + bend, b], [0.02, 0.008], 0.95 * thick, s);
        }
    }
    /// Whoever a web holds: it lies round their feet, pulls at their limbs and winds about them, all
    /// on the body as it moves. Threads tear while they get free, and the rest goes as the hold ends.
    pub(super) fn webbed(&mut self, state: &Snapshot, i: usize, a: &Actor) {
        let f = &state.play.as_ref().unwrap().fighters[i];
        let Some(held) = f.ails.get(Ail::Hold) else {
            return;
        };
        if held.with != Action::Natural(Natural::Web) || a.hp <= 0. {
            return;
        }
        let seed = i * 97 + 11;
        let wide = WIDE.max(a.radius() * 1.6);
        self.torn_web(a.at, wide, 1., seed, |_| 0.);
        let bones = self.bones(a, f);
        if bones.is_empty() {
            return;
        }
        let bone = |k: usize| bones[k * bones.len() / THREADS % bones.len()];
        for k in 0..THREADS {
            // More than half of them give way one after the other toward the end.
            if k % 9 > 3 && held.left < 9 * (k as u32 % 9 - 3) {
                continue;
            }
            let s = seed + 40 + k * 13;
            let ([p, q], r) = bone(k);
            let grip = p.lerp(q, rand(s));
            let out = circle(k as f32 * 2.4 + rand(s + 1));
            let foot = a.at.lerp(grip.xz(), 0.7) + out * (wide * (0.6 + 0.3 * rand(s + 2)));
            let (foot, grip) = (pos(foot, 0.05), grip + pos(out, 0.) * (r * 0.9));
            let mid = (foot + grip) * 0.5 - UP * 0.07;
            self.silk_thread([foot, mid, grip], [0.018, 0.011], 0.95, s);
        }
        // Bands of a few loose strands, each only part of the way round one limb.
        for (k, &([p, q], r)) in bones.iter().enumerate() {
            let axis = (q - p).normalize_or(UP);
            let x = axis.any_orthonormal_vector();
            let y = axis.cross(x);
            let s = seed + 400 + k * 61;
            let (from, low) = (TAU * rand(s), 0.1 + 0.4 * rand(s + 1));
            for n in 0..4 {
                let s = s + 5 + n * 9;
                let from = from + 1.5 * (rand(s) - 0.5);
                let long = 1.7 + 2.2 * rand(s + 1);
                let low = low + 0.3 * (rand(s + 2) - 0.3);
                let high = low + 0.5 * (rand(s + 3) - 0.2);
                let half = (0.006 + 0.012 * rand(s + 4)) * (r / 0.12).clamp(1., 1.8);
                let c = (SILK * (0.8 + 0.35 * rand(s + 5))).extend(0.92);
                self.strip(10, c, 2., 0., |u| {
                    let (sin, cos) = (from + long * u).sin_cos();
                    let at = p.lerp(q, low + (high - low) * u) + (x * cos + y * sin) * (r + 0.02);
                    (at, axis * (half * (5. * u * (1. - u)).clamp(0.12, 1.)))
                });
            }
        }
    }
    /// The lower limbs of a body as it stands in this picture, with the metres to their skin.
    fn bones(&self, a: &Actor, f: &Fighter) -> Vec<([Vec3; 2], f32)> {
        let Some(b) = &f.beast else {
            let j = f.joints(a, (self.time * 60.) as u32);
            let all = [
                (6, 7, 0.1),
                (12, 13, 0.1),
                (5, 6, 0.13),
                (11, 12, 0.13),
                (0, 2, 0.27),
                (0, 2, 0.29),
            ];
            return all.map(|(p, q, r)| ([j[p], j[q]], r)).to_vec();
        };
        let (m, limbs) = (b.model(), f.limbs(a));
        let long = |p: Vec3, q: Vec3| p.distance(q) > 0.12 * m.shoulder;
        let low = |p: Vec3, q: Vec3| (p.y + q.y) * 0.5 < 0.7 * m.shoulder;
        let all = m.joints.iter().enumerate().filter_map(|(i, joint)| {
            let j = joint.parent?;
            let (p, q) = (limbs[j].at, limbs[i].at);
            (long(p, q) && low(p, q)).then_some(([p, q], m.girth[j].min(m.girth[i])))
        });
        let mut all: Vec<_> = all.collect();
        // Eight legs need no more bands than four.
        while all.len() > 10 {
            let mut k = 0;
            all.retain(|_| {
                k += 1;
                k % 2 == 1
            });
        }
        all
    }

    /// One of the dead that Dracula calls. It climbs out of the ground, walks at whoever is
    /// nearest, reaches back before each blow and sinks again as its time ends.
    #[cfg(feature = "native")]
    pub(super) fn risen(&mut self, state: &Snapshot, h: &Summon) {
        use crate::{
            dress::NOBODY,
            sim::{Beast, DT, beasts::Clip},
        };
        use glam::{Mat4, Quat};
        /// Ticks that it lives and that lie between two blows, metres that it walks in a second,
        /// and the gap at which it stops to bite, all as in the rules.
        const LIVES: f32 = 480.;
        const BLOW: u32 = 60;
        const PACE: f32 = 2.5;
        const BITES: f32 = 0.45;
        /// Seconds in which it comes up, and in which it goes.
        const RISES: f32 = 0.85;
        let m = Beast::Zombie.model();
        let now = self.ticks(h.age) * DT;
        let up = (now / RISES).min((LIVES * DT - now) / RISES).clamp(0., 1.);
        self.broken_ground(state, h, now);
        // The same choice as in the rules.
        let play = state.play.as_ref().unwrap();
        let owner = &play.fighters[h.owner];
        let foe = (state.actors.iter().zip(&play.fighters).enumerate())
            .filter(|(j, (q, f))| {
                *j != h.owner
                    && owner.ridden != Some(*j)
                    && q.hp > 0.
                    && q.kind.living()
                    && f.doll.is_none()
                    && f.wisp.is_none()
                    && !(owner.party != 0 && f.party == owner.party)
                    && !(Beast::wild(f) && Beast::wild(owner))
            })
            .map(|(_, (q, _))| (q.at.distance(h.at), q))
            .filter(|(far, _)| *far < 14.)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(far, q)| (far - q.radius() - BITES, q.at));
        let way = foe.map_or(state.actors[h.owner].dir, |(_, at)| at - h.at);
        let turn = Quat::from_rotation_y(way.x.atan2(way.y));
        let stands = m.round(Clip::Standing, now + h.owner as f32);
        let mut pose = stands;
        if let Some((gap, _)) = foe {
            // The gait that is nearer to its pace, with feet that do not slide.
            let off = |speed: f32| (speed - PACE).abs();
            let (clip, gait) = if off(m.walk.speed) < off(m.run.speed) {
                (Clip::Walking, m.walk)
            } else {
                (Clip::Running, m.run)
            };
            let walks = m.round(clip, now * PACE / gait.stride * m.length(clip));
            // It bites on every sixtieth tick. The clip is led to its hit there.
            let (hit, ends) = (m.hits(Clip::Striking)[0], m.length(Clip::Striking));
            let since = ((h.age % BLOW) as f32 + self.ticks(h.age) - h.age as f32) * DT;
            let before = hit + since - BLOW as f32 * DT;
            let (time, on) = if before >= 0. {
                (before, smooth(before / 0.15))
            } else {
                let time = hit + since;
                (time, smooth((ends - time) / 0.2) * smooth(-before / 0.12))
            };
            let bites = stands.mix(&m.sample(Clip::Striking, time), on);
            pose = bites.mix(&walks, smooth((gap - 0.05) / 0.5));
        }
        if up < 1. {
            // From where the head comes through the ground to the end of the clip.
            let ends = m.length(Clip::Unearth);
            let out = |t: &f32| m.sample(Clip::Unearth, *t).hips.y > -0.5 * m.height;
            let starts = (0..40)
                .map(|k| ends * k as f32 / 40.)
                .find(out)
                .unwrap_or(0.);
            let climbs = m.sample(Clip::Unearth, starts + (ends - starts) * up);
            pose = climbs.mix(&pose, smooth((up - 0.45) / 0.5));
        }
        let mats: Vec<_> = (m.limbs(&pose, pos(h.at, 0.), turn).iter().zip(&m.joints))
            .map(|(l, j)| {
                let place = Mat4::from_rotation_translation(l.turn, l.at);
                [place * Mat4::from_translation(-j.rest), Mat4::IDENTITY]
            })
            .collect();
        self.skin(NOBODY, Beast::Zombie, 1., &mats);
        // The same dark mist as his own tells them from wild ones. It is thickest as they rise.
        for k in 0..9 {
            let s = k * 23 + h.owner * 5;
            let u = (rand(s) + now * 0.8).fract();
            let at = h.at + circle(k as f32 * 2.4 + u) * (0.15 + 0.4 * rand(s + 1));
            let thick = (0.55 + 0.2 * (1. - up)) * smooth(u * 4.) * smooth((1. - u) * 3.);
            let r = 0.28 + 0.18 * rand(s + 2);
            self.dust(
                pos(at, 0.14 + 0.3 * u),
                UP,
                r,
                super::bosses::CLOAK * 0.3,
                thick,
                s,
            );
        }
    }
    /// The place where one of the dead came up: split ground that closes again, and a low breath of
    /// dust. They walk from their first tick on, so the picture remembers where it was.
    #[cfg(feature = "native")]
    fn broken_ground(&mut self, state: &Snapshot, h: &Summon, age: f32) {
        const CLOSES: f32 = 2.2;
        let all = &state.play.as_ref().unwrap().summons;
        let twin = |o: &&Summon| o.owner == h.owner && o.age == h.age;
        let place = all.iter().filter(twin).position(|o| std::ptr::eq(o, h));
        let key = (h.owner, state.tick.wrapping_sub(h.age), place.unwrap_or(0));
        // A window shows others a little behind its own clock, and not always by as much.
        let same = |g: &&Grave| (g.0.0, g.0.2) == (key.0, key.2) && g.0.1.abs_diff(key.1) < 20;
        let known = self.graves.iter().find(same).map(|g| g.1);
        // Whoever comes into the picture later finds the ground closed.
        let Some(at) = known.or((h.age < 8).then_some(h.at)) else {
            return;
        };
        if known.is_none() {
            let recent = |born: u32| state.tick.wrapping_sub(born) < 200;
            self.graves.retain(|g| recent(g.0.1));
            self.graves.push((key, at));
        }
        if age >= CLOSES {
            return;
        }
        let seed = h.owner * 37 + key.2 * 113 + 5;
        let [tint, dark] = super::blows::ground(self.base, at);
        let bright = smooth((tint.x - 1.) / 0.4);
        let tint = (DUSK * tint.y * 0.7).lerp(tint * 0.85, bright);
        let shut = 1. - smooth((age - 1.1) / (CLOSES - 1.1));
        let open = smooth(age / 0.22);
        // One long rip, no star: all of it runs roughly the same way.
        let along = circle(TAU * rand(seed + 1));
        for k in 0..6 {
            let s = seed + k * 17;
            let u = (k as f32 + rand(s)) / 3. - 1.;
            let p = at + along * (0.42 * u) + along.perp() * (0.16 * (rand(s + 1) - 0.5));
            let x = pos(
                Vec2::from_angle(0.8 * (rand(s + 2) - 0.5)).rotate(along),
                0.,
            );
            let r = (0.34 + 0.16 * rand(s + 3)) * (1. - 0.4 * u.abs()) * open;
            let c = dark.extend(0.6 * shut);
            let y = x.cross(UP) * (r * 0.55);
            self.card(pos(p, 0.05), x * r, y, c, LUMP, rand(s) * 60.);
        }
        const STEPS: usize = 5;
        for k in 0..5 {
            let s = seed + 200 + k * 19;
            // Each crack has a root of its own beside the others.
            let side = if k % 2 == 0 { 1. } else { -1. };
            let root =
                at + along * (side * 0.3 * rand(s)) + along.perp() * (0.11 * (k as f32 - 2.));
            let way = Vec2::from_angle(0.9 * (rand(s + 1) - 0.5)).rotate(along) * side;
            let long = (0.45 + 0.5 * rand(s + 2)) * open;
            let bend = |j: usize| {
                let u = j as f32 / STEPS as f32;
                root + way * (long * u)
                    + way.perp() * (0.15 * u.min(0.4) * (rand(s + 3 + j) - 0.5) * 4.)
            };
            let wide = (0.03 + 0.022 * rand(s + 9)) * (0.35 + 0.65 * shut);
            let half = |j: usize| way.perp() * (wide * (1. - j as f32 / STEPS as f32).powf(0.7));
            let c = dark.extend(0.9 * shut);
            for j in 0..STEPS {
                let (p, q, n, m) = (bend(j), bend(j + 1), half(j), half(j + 1));
                self.tri([pos(p - n, 0.035), pos(p + n, 0.035), pos(q + m, 0.035)], c);
                self.tri([pos(p - n, 0.035), pos(q + m, 0.035), pos(q - m, 0.035)], c);
            }
        }
        for k in 0..5 {
            let s = seed + 400 + k * 23;
            let way = circle(k as f32 * 2.4 + rand(s));
            let p = at + way * (0.2 + 0.5 * smooth(age / 0.9) * (0.5 + 0.5 * rand(s + 1)));
            let r = 0.26 + 0.14 * rand(s + 2) + 0.12 * age;
            let thin = smooth(age / 0.15) * (1. - smooth((age - 0.3) / 0.8));
            self.dust(pos(p, 0.12), pos(way, 0.3), r, tint, 0.3 * thin, s);
        }
    }
}
