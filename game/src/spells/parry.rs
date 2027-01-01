//! Weapons in the air and on shields: the torn air behind a blade, what a shield throws off when it stops a
//! blow, the burst when it breaks the guard behind it, and the charge in the hands before a Strike.
use crate::{
    character::{stance, strokes},
    draw::*,
    sim::{
        DT, Snapshot,
        items::OFF,
        play::{Action, Cue, CueKind, Fighter},
    },
    spells::{air::STREAK, beam::smooth, weft::round},
};
use glam::{Quat, Vec2, Vec3, vec3, vec4};
use std::f32::consts::TAU;

/// Air takes the light of the night.
const AIR: Vec3 = vec3(0.74, 0.86, 0.95);
/// So many ticks before the contact the smear reaches back, and so many after it the blade still pulls it.
const BACK: u32 = 6;
const ON: u32 = 1;

/// What a shield is made of: how much wood and how much metal answers a blow.
fn made_of(f: &Fighter) -> ([f32; 2], Vec3) {
    match f.held(OFF).map(|i| i.id) {
        Some("H01") => ([1., 0.12], rgb(0xa8743f)),
        Some("H02") => ([0.7, 0.55], rgb(0xa8743f)),
        Some("H06") => ([0.5, 0.6], rgb(0xc9a892)),
        _ => ([0., 1.], rgb(0x9aa4ad)),
    }
}
/// Where the shield was when the guard broke. The arm drops at once, and what flies must not follow it.
fn broken_at(at: Vec2, out: Vec3) -> Vec3 {
    pos(at, 1.28) + out * 0.50
}
/// A point on a smooth line through `path`, `u` from 0 to 1.
fn on_path(path: &[[Vec3; 2]], u: f32, side: usize) -> Vec3 {
    let last = path.len() - 1;
    let x = (u.clamp(0., 1.) * last as f32)
        .min(last as f32 - 0.0001)
        .max(0.);
    let (i, t) = (x as usize, x.fract());
    let p = |k: isize| path[(i as isize + k).clamp(0, last as isize) as usize][side];
    let [a, b, c, d] = [p(-1), p(0), p(1), p(2)];
    let (t2, t3) = (t * t, t * t * t);
    0.5 * ((2. * b)
        + (c - a) * t
        + (2. * a - 5. * b + 4. * c - d) * t2
        + (3. * b - a - 3. * c + d) * t3)
}

impl Snapshot {
    /// This picture with every shield knocked back that has just stopped a blow. None if none has.
    /// Only the drawing moves: the arm gives way, the body a little, and both spring back.
    pub(crate) fn jarred(&self) -> Option<Self> {
        const LASTS: u32 = 16;
        let play = self.play.as_ref()?;
        let mut jars: Vec<(usize, ([Vec3; 17], f32))> = vec![];
        for c in &play.cues {
            if !matches!(c.kind, CueKind::Block)
                || c.age >= LASTS
                || jars.iter().any(|j| j.0 == c.owner)
            {
                continue;
            }
            let (Some(a), Some(f)) = (self.actors.get(c.owner), play.fighters.get(c.owner)) else {
                continue;
            };
            let bare = f.beast.is_none() && f.doll.is_none() && f.frozen <= 0. && a.hp > 0.;
            if !bare || f.held(OFF).is_none() {
                continue;
            }
            let t = (c.age as f32 - self.lag).max(0.) * DT;
            let push = 0.15 * (-13. * t).exp() * (23. * t).cos();
            let d = pos((c.at - c.end).normalize_or(-a.dir), 0.) * push;
            let mut j = f.joints(a, self.tick);
            let (upper, lower) = (j[15].distance(j[14]), j[16].distance(j[15]));
            for (i, share) in [(1, 0.08), (2, 0.18), (3, 0.28), (4, 0.34)] {
                j[i] += d * share;
            }
            for q in &mut j[8..=10] {
                *q += d * 0.28;
            }
            let root = j[14] + d * 0.28;
            let end = j[16] + d + UP * (0.25 * push);
            let pole = j[15] - j[14].lerp(j[16], 0.5);
            [j[14], j[15], j[16]] = stance::limb(root, end, pole, upper, lower);
            let nod = (f.shown).map_or_else(|| stance::plan_nod(a, f, self.tick), |s| s.1);
            jars.push((c.owner, (j, nod + 0.9 * push)));
        }
        if jars.is_empty() {
            return None;
        }
        let mut s = self.clone();
        let fighters = &mut s.play.as_mut()?.fighters;
        for (id, pose) in jars {
            fighters[id].shown = Some(pose);
        }
        Some(s)
    }
}

impl Frame {
    /// Where the blade was, tick by tick up to now, each as its middle and its point. It comes from the same
    /// strokes as the body, so the smear never runs ahead of the blade.
    fn swung(
        &self,
        cue: &Cue,
        tool: Action,
        blade: f32,
        state: &Snapshot,
    ) -> Option<Vec<[Vec3; 2]>> {
        let play = state.play.as_ref()?;
        let (a, f) = (state.actors.get(cue.owner)?, play.fighters.get(cue.owner)?);
        let h = f.gesture;
        if h.action != Some(tool) || f.beast.is_some() || f.doll.is_some() {
            return None;
        }
        let forward = pos((cue.end - cue.at).normalize_or(a.dir), 0.);
        let lead = h.lead();
        let out = UP.cross(forward) * if lead == 0 { 1. } else { -1. };
        let arm = [16, 10][lead];
        let mut f = f.clone();
        f.shown = None;
        let from = cue.age + BACK;
        let to = cue.age.saturating_sub(ON);
        let mut path = vec![];
        for ago in (to..=from).rev() {
            let back = ago.min(h.release);
            if ago - back > h.age {
                continue;
            }
            f.gesture.release = h.release - back;
            f.gesture.age = h.age - (ago - back);
            let way = strokes::act(&f, 0.).tip?;
            let way = (out * way.x + UP * way.y + forward * way.z).normalize_or(forward);
            let j = f.joints(a, state.tick);
            let palm = j[arm] + (j[arm] - j[arm - 1]).normalize_or_zero() * 0.105;
            path.push([palm + way * (0.35 * blade), palm + way * blade]);
        }
        (path.len() > 2).then_some(path)
    }

    /// Thin torn air right behind a blade. It is brightest at the point and where the blade is now, and it
    /// shows how far the blow reaches.
    pub(super) fn smeared(&mut self, cue: Cue, tool: Action, state: &Snapshot) {
        let (life, blade, span, wide) = match tool {
            Action::Knife => (6., 0.36, 1.5, 0.045),
            Action::Staff => (9., 1.10, 2.2, 0.075),
            Action::Wand => (6., 0.42, 0.8, 0.035),
            Action::Sword => (8., 0.92, 1.97, 0.070),
            Action::Axe | Action::Pick => (9., 0.85, 1.29, 0.085),
            _ => return,
        };
        let t = self.ticks(cue.age) / life;
        if t >= 1. {
            return;
        }
        let forward = cue.end - cue.at;
        let range = forward.length();
        let mut path = self.swung(&cue, tool, blade, state).unwrap_or_else(|| {
            let back = tool == Action::Knife || tool == Action::Sword && cue.height > 0.;
            let sign = if (cue.hand == 0) != back { 1. } else { -1. };
            (0..=8)
                .map(|i| {
                    let v = -0.62 + 0.70 * i as f32 / 8.;
                    let d = circle(v * span * sign).rotate(forward);
                    [0.55, 1.].map(|far| pos(cue.at + d * far, 1.03 - v * 0.36))
                })
                .collect()
        });
        // The point reaches as far as the rule.
        let far = (path.iter())
            .map(|p| flat(p[1]).distance(cue.at))
            .fold(0.1, f32::max);
        let more = (range / far).clamp(0.9, 1.3);
        for p in &mut path {
            let (q, high) = (cue.at + (flat(p[1]) - cue.at) * more, p[1].y);
            p[1] = pos(q, high);
        }
        // A stroke that comes straight at the foe hardly turns. The air still shows the side it came from
        // and how wide it takes: it lies on the arc of the rule and ends at the blade.
        let back = tool == Action::Knife || tool == Action::Sword && cue.height > 0.;
        let sign = if (cue.hand == 0) != back { 1. } else { -1. };
        let last = path[path.len() - 1];
        let front = (flat(last[1]) - cue.at).normalize_or(forward.normalize_or_zero());
        let turned = (flat(path[0][1]) - cue.at).angle_to(front).abs();
        let arc = 1. - smooth(turned / (0.75 * span) * 1.6 - 0.6);
        let n = path.len() - 1;
        for (i, p) in path.iter_mut().enumerate() {
            let u = i as f32 / n as f32;
            let d = circle(-0.85 * span * sign * (1. - u)).rotate(front);
            let (reach, rise) = (flat(last[1]).distance(cue.at), 0.30 * (1. - u));
            let on = [0.5, 1.].map(|far| pos(cue.at + d * (reach * far), last[1].y + rise));
            for side in 0..2 {
                p[side] = p[side].lerp(on[side], arc * smooth((1. - u) * 4.));
            }
        }
        self.torn_air(
            &path,
            wide,
            t,
            cue.owner * 211 + 31 * usize::from(cue.height > 0.),
        );
    }
    /// The air along the way of a blade, each step as its middle and its point. `t` from 0 to 1 is how much of
    /// it is over.
    pub(crate) fn torn_air(&mut self, path: &[[Vec3; 2]], wide: f32, t: f32, seed: usize) {
        let eye = self.cam.eye;
        // How far inward it lies, half its width, how strong, and where its tail begins. It is densest on the
        // way of the point and soon nothing toward the hand. Threads tear off its tail.
        let strands = [
            (0.02, 0.70, 1.00, 0.22),
            (0.09, 1.35, 0.46, 0.10),
            (0.22, 2.10, 0.17, 0.02),
        ];
        let threads = (0..5).map(|i| {
            let k = seed + 700 + i * 61;
            let inner = 0.42 * rand(k).powi(2);
            (
                inner,
                0.22 + 0.16 * rand(k + 1),
                0.62 - inner,
                0.34 * rand(k + 2),
            )
        });
        for (i, (inner, broad, strong, from)) in strands.into_iter().chain(threads).enumerate() {
            let k = seed + i * 97;
            // The tail catches up with the blade.
            let tail = (from + 0.12 * rand(k) + 0.75 * t).min(0.94);
            let fade = (1. - t).powf(0.8 + 0.5 * rand(k + 1)) * strong;
            let c = AIR.lerp(Vec3::ONE, 0.5) * 2.1;
            // What lies near the point follows right behind it, the rest stays back. So no edge runs along the blade.
            let head = 1. - (0.9 * inner + 0.12 * rand(k + 2) * inner.min(0.1) * 10.);
            self.weave(22, STREAK, 3. + (k % 41) as f32, |u| {
                let s = tail + (head.max(tail + 0.04) - tail) * u;
                let [base, tip] = [0, 1].map(|side| on_path(path, s, side));
                let way = on_path(path, (s + 0.04).min(1.), 1) - on_path(path, s - 0.04, 1);
                let across = (tip - base).normalize_or(UP);
                // Seen from its edge it turns to the viewer, or nobody sees it.
                let face = eye.cross(way).normalize_or(UP);
                let face = face * if face.dot(across) < 0. { -1. } else { 1. };
                let flat_on = across.dot(face).clamp(0., 1.);
                let w = (across * flat_on + face * (1. - flat_on)) * (wide * broad);
                // It runs out to a point at both ends.
                let w = w * (0.25 + 0.75 * u.sqrt()) * (0.30 + 0.70 * smooth((1. - u) * 4.));
                let light = fade * (0.12 + 0.88 * u * u) * smooth((1. - u) * 7. + 0.15);
                (tip.lerp(base, inner), w, c.extend(light), 0.04 + 0.86 * u)
            });
        }
    }

    /// A stab pulls short torn threads of air after the point.
    pub(super) fn stabbed(&mut self, cue: Cue) {
        let t = self.ticks(cue.age) / 6.;
        if t >= 1. {
            return;
        }
        let d = pos(cue.end - cue.at, 0.);
        let way = d.normalize_or(UP);
        let tip = self.hands[cue.owner][cue.hand] + way * 0.30;
        for i in 0..6 {
            let k = cue.owner * 173 + i * 59;
            let side = round(way, TAU * rand(k)) * (0.02 + 0.05 * rand(k + 1));
            let long = d.length() * (0.25 + 0.35 * rand(k + 2)) * (1. - 0.6 * t);
            let across = way.cross(self.cam.eye).normalize_or(UP);
            let a = 0.85 * (1. - t) * (0.4 + 0.6 * rand(k + 3));
            self.weave(10, 2., 0., |u| {
                let n = (u * 10.) as usize;
                let w = (0.004 + 0.012 * rand(k + 9 + n)) * u.sqrt() * smooth((1. - u) * 6. + 0.2);
                let p = tip + side - way * (long * (1. - u));
                (p, across * w, AIR.extend(a * u), u)
            });
        }
    }

    /// A shield stops a blow: hard sparks off metal, splinters and dull dust off wood. All of it flies back
    /// off the face of the shield, and no body lights up, so nobody takes it for a hit.
    pub(super) fn parries(&mut self, cue: Cue, seed: usize, state: &Snapshot) {
        let t = self.ticks(cue.age) * DT;
        let Some(play) = &state.play else { return };
        let Some(f) = play.fighters.get(cue.owner) else {
            return;
        };
        let out = pos(
            (cue.end - cue.at).normalize_or(state.actors[cue.owner].dir),
            0.,
        );
        let ([wood, metal], tint) = made_of(f);
        let broke = (play.cues.iter())
            .any(|c| matches!(c.kind, CueKind::Break) && (c.owner, c.age) == (cue.owner, cue.age));
        let c = if broke {
            broken_at(state.actors[cue.owner].at, out)
        } else if f.held(OFF).is_some() {
            self.hands[cue.owner][0] + out * 0.17
        } else {
            pos(cue.at, 1.1) + out * 0.12
        };
        let side = out.cross(UP);
        let c = c + side * (0.16 * (rand(seed) - 0.5)) + UP * (0.20 * (rand(seed + 1) - 0.3));
        let hard = (1. - t / 0.034).max(0.);
        self.blush(
            c,
            0.045 + 0.02 * metal,
            vec3(1.35, 1.18, 0.9),
            2.6 * hard * (0.35 + 0.65 * metal),
        );
        self.blush(c, 0.36, vec3(1.1, 0.7, 0.34), 0.20 * hard * metal);
        // Two uneven bundles along the face, and a few straight back at the attacker.
        let lean = TAU * rand(seed + 2);
        for i in 0..(46. * metal) as usize {
            let k = seed + 20 + i * 43;
            let turn = lean + if i % 3 == 0 { 2.7 } else { 0. } + 1.5 * (rand(k) - 0.5);
            let v = (round(out, turn) * (0.9 - 0.4 * rand(k + 1))
                + out * (0.25 + 0.5 * rand(k + 2)))
            .normalize()
                * (4. + 11. * rand(k + 3).powi(2));
            self.spark(
                c,
                v,
                t,
                0.10 + 0.26 * rand(k + 4).powi(2),
                0.012 + 0.014 * rand(k + 5),
            );
        }
        self.wreck(
            c,
            out,
            [(25. * wood) as usize, (14. * wood) as usize],
            1.70,
            [1., if broke { 0.36 } else { 1. }],
            t,
            tint,
            seed + 3000,
        );
        for i in 0..(5. * wood) as usize {
            let k = seed + 5000 + i * 67;
            let u = t / (0.22 + 0.12 * rand(k));
            if u < 1. {
                let way = round(out, TAU * rand(k + 1)) * 0.5 + out * 0.6;
                let p = c + way * (0.34 * (1. - (1. - u).powi(3)));
                self.dust(
                    p,
                    way,
                    0.11 + 0.10 * u,
                    tint.lerp(Vec3::splat(0.8), 0.45),
                    0.5 * (1. - u),
                    k,
                );
            }
        }
    }

    /// Splinters and crumbs off something that breaks. They fly toward `d` and fall. `fast` and `grown` are
    /// their speed and the length of the splinters, 1 off a shield that holds.
    #[allow(clippy::too_many_arguments)]
    fn wreck(
        &mut self,
        c: Vec3,
        d: Vec3,
        [long, small]: [usize; 2],
        s: f32,
        [fast, grown]: [f32; 2],
        t: f32,
        tint: Vec3,
        key: usize,
    ) {
        for i in 0..long + small {
            let k = key + i * 71;
            let left = smooth((0.30 + 0.35 * rand(k) * s - t) * 7.);
            if left <= 0. {
                continue;
            }
            let v = d * (1.2 + 2.6 * rand(k + 1))
                + round(d, TAU * rand(k + 2)) * (2.2 * rand(k + 3))
                + UP * (0.5 + 1.5 * rand(k + 4));
            let (p, _) = Self::thrown(c, v * (s.sqrt() * fast), t, 0.02);
            let tone = tint * (0.65 + 0.6 * rand(k + 5));
            if i >= long {
                self.crumb(p, (0.016 + 0.018 * rand(k + 6)) * s * left, tone, k);
                continue;
            }
            let turn = 14. * (rand(k + 7) - 0.5) * t + TAU * rand(k + 8);
            let axis = round(round(d, TAU * rand(k + 9)), turn);
            let half = axis * ((0.05 + 0.10 * rand(k + 10).powi(2)) * s * grown * left);
            self.stick(p - half, p + half, 0.013 * s * left, 0.002, tone);
        }
    }

    /// The guard behind a carried shield breaks. The shield itself stays on the arm, so only light, sparks and
    /// small chips fly, but much further and wider than off a block that holds.
    pub(super) fn breaks_up(&mut self, cue: Cue, seed: usize, state: &Snapshot) {
        let t = self.ticks(cue.age) * DT;
        let Some(f) = (state.play.as_ref()).and_then(|p| p.fighters.get(cue.owner)) else {
            return;
        };
        let ([wood, metal], tint) = made_of(f);
        let out = pos(
            (cue.end - cue.at).normalize_or(state.actors[cue.owner].dir),
            0.,
        );
        let c = broken_at(cue.at, out);
        let side = out.cross(UP) * if rand(seed + 7) < 0.5 { 1. } else { -1. };
        // Torn light breaks out in two uneven bundles, forward to one side and back past the rim on the other.
        // It is over before it can rise, or it would look like a flame.
        let ways = [
            (side * 0.5 + UP * 0.5 + out * 0.7).normalize(),
            (-side * 0.8 + UP * 0.25 - out * 0.55).normalize(),
        ];
        let hard = (1. - t / 0.05).max(0.);
        self.blush(c, 0.10, vec3(1.35, 1.12, 0.8), 3.2 * hard);
        for i in 0..24 {
            let k = seed + 8000 + i * 47;
            let u = (t + 0.008) / (0.05 + 0.055 * rand(k));
            if u >= 1. {
                continue;
            }
            let less = i % 3 == 2;
            let way = ways[usize::from(less)];
            let way = (way + round(way, TAU * rand(k + 1)) * (1.5 * rand(k + 2))).normalize();
            let long = 2.3 + 1.6 * rand(k + 3);
            let half =
                (0.085 + 0.095 * rand(k + 4)) * (0.7 + 0.8 * u) * if less { 0.75 } else { 1. };
            let from = c + round(out, TAU * rand(k + 5)) * (0.14 * rand(k + 6));
            let at = from + way * (half * long * (0.3 + 1.5 * u));
            let mut p = self.jet(k, at, way, half, long, 0.10 + 0.5 * u);
            (p.heat, p.cover) = (2.1 - 0.9 * u, 1. - u * u);
            (p.worn, p.deep) = (0.34 + 0.5 * u, 0.12);
            self.gas(p);
        }
        let lit = (1. - t / 0.17).max(0.);
        self.glow(flat(c), flat(c), vec3(1.45, 0.84, 0.42) * (0.95 * lit), 2.3);
        for i in 0..10 + (100. * metal) as usize {
            let k = seed + 20 + i * 43;
            let way = ways[usize::from(i % 3 == 2)];
            let v =
                (way + round(way, TAU * rand(k)) * (1.3 * rand(k + 1)) + out * (0.5 * rand(k + 2)))
                    .normalize()
                    * (4.5 + 15. * rand(k + 3).powi(2));
            self.spark(
                c,
                v,
                t,
                0.18 + 0.46 * rand(k + 4).powi(2),
                0.015 + 0.018 * rand(k + 5),
            );
        }
        // No chip is larger than a hand, or it would say that the shield is lost.
        for (n, way) in ways.into_iter().enumerate() {
            let share = [1., 0.6][n];
            self.wreck(
                c,
                way,
                [((84. * wood + 7.) * share) as usize, (16. * share) as usize],
                1.6,
                [2., 0.46],
                t,
                tint,
                seed + 3000 + 9000 * n,
            );
            for i in 0..[8, 5][n] {
                let k = seed + 9000 + 2000 * n + i * 83;
                let v = way * (2. + 3.5 * rand(k))
                    + round(way, TAU * rand(k + 1)) * (2.4 * rand(k + 2))
                    + UP * (0.8 * rand(k + 3));
                let of_wood = rand(k + 4) < wood / (wood + metal);
                self.small_chip(c, v, t, 0.024 + 0.019 * rand(k + 5), of_wood, tint, k);
            }
        }
        for i in 0..8 {
            let k = seed + 5000 + i * 67;
            let u = t / (0.34 + 0.16 * rand(k));
            if u < 1. {
                let way = round(out, TAU * rand(k + 1)) * 0.8 + out * 0.3;
                let p = c + way * (0.55 * (1. - (1. - u).powi(3)));
                let pale = tint.lerp(Vec3::splat(0.8), 0.5);
                self.dust(p, way, 0.13 + 0.14 * u, pale, 0.36 * (1. - u), k);
            }
        }
    }

    /// A small flat chip of wood or steel that tumbles, falls and is gone soon.
    #[allow(clippy::too_many_arguments)]
    fn small_chip(
        &mut self,
        from: Vec3,
        v: Vec3,
        t: f32,
        size: f32,
        wood: bool,
        tint: Vec3,
        k: usize,
    ) {
        const REST: f32 = 0.03;
        let left = smooth((0.80 - t) * 7.);
        if left <= 0. {
            return;
        }
        // It lies still from the moment it lands.
        let lands = (1..60).map(|n| n as f32 * 0.016);
        let lands = (lands.take_while(|&t| !Self::thrown(from, v, t, REST).1))
            .last()
            .unwrap_or(0.);
        let air = t.min(lands);
        let p = Self::thrown(from, v, air, REST).0;
        let spin = Quat::from_rotation_y(TAU * rand(k + 20) + 7. * (rand(k + 21) - 0.5) * air)
            * Quat::from_rotation_x(TAU * rand(k + 22) + (7. + 9. * rand(k + 23)) * air)
            * Quat::from_rotation_z(1.5 * (rand(k + 24) - 0.5));
        let down = smooth((t - lands) / 0.05);
        let flat_down = Quat::from_rotation_y(TAU * rand(k + 20));
        let spin = spin.slerp(flat_down, down);
        // Wood splits along its grain, steel tears into plates.
        let (long, broad, thick) = if wood {
            (1.7, 0.62, 0.020)
        } else {
            (1.15, 0.90, 0.012)
        };
        let n = 5 + k % 2;
        let rim = |i: usize, high: f32| {
            let i = i % n;
            let a = circle(TAU * (i as f32 + 0.6 * (rand(k + 30 + i) - 0.5)) / n as f32);
            let r = size * left * (0.62 + 0.55 * rand(k + 40 + i));
            p + spin * vec3(a.x * r * long, high * thick, a.y * r * broad)
        };
        let shade = |q: [Vec3; 3]| {
            let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(UP);
            let n = if n.dot(self.cam.eye) < 0. { -n } else { n };
            let gleam = if wood { 0. } else { 0.9 * n.y.max(0.).powi(8) };
            0.34 + 0.50 * n.y.max(0.) + 0.14 * n.x.max(0.) + gleam
        };
        let tone = tint * (0.68 + 0.42 * rand(k + 50));
        let mut faces = vec![];
        for i in 0..n {
            for high in [1., -1.] {
                let q = [rim(0, high), rim(i, high), rim(i + 1, high)];
                faces.push((q, tone * shade(q)));
            }
            // The break itself is fresh and pale.
            let (a, b, c, d) = (rim(i, 1.), rim(i + 1, 1.), rim(i, -1.), rim(i + 1, -1.));
            for q in [[a, b, c], [b, d, c]] {
                faces.push((q, tone.lerp(Vec3::ONE, 0.25) * shade(q)));
            }
        }
        for (q, c) in faces {
            self.face(q, c, 2.);
        }
        let dark = vec4(0.004, 0.003, 0.006, 0.8 * left / (1. + 1.6 * p.y));
        let r = 1.2 * size * left;
        self.card(
            pos(flat(p), 0.018),
            Vec3::X * r,
            Vec3::Z * (0.8 * r),
            dark,
            12.,
            0.,
        );
    }

    /// Before a Strike the charge gathers in the hands: short sparks jump up from them, few and thin at
    /// first, then taller and more often until it is ready. A stronger one has more of them.
    pub(super) fn charges(&mut self, id: usize, q: f32, level: u8, since: f32, head: Vec3) {
        let more = f32::from(level.clamp(1, 3));
        for hand in 0..2 {
            let palm = self.hands[id][hand];
            // A hand beside the head sends them away from the face, as one sees it.
            let eye = self.cam.eye;
            let away = palm - head;
            let away = away - eye * away.dot(eye);
            let beside = 1. - smooth((away.length() - 0.34) / 0.14);
            let away = away.normalize_or(self.cam.right);
            self.blush(
                palm + away * (0.05 * beside),
                (0.030 + 0.022 * q + 0.006 * more) * (1. - 0.4 * beside),
                vec3(0.75, 0.85, 1.5),
                0.50 + 0.60 * q,
            );
            for i in 0..2 + level as usize {
                let k = id * 307 + hand * 131 + i * 53;
                let beat = since * (5. + 5. * q) + rand(k);
                let key = k + beat as usize % 97 * 401;
                let u = beat.fract();
                if u > 0.55 || rand(key) > 0.60 + 0.40 * q {
                    continue;
                }
                let from = palm
                    + round(UP, TAU * rand(key + 1)) * (0.05 - 0.03 * beside)
                    + away * (0.07 * beside);
                let high = (0.10 + 0.22 * q) * (0.8 + 0.2 * more) * (0.6 + 0.7 * rand(key + 2));
                if beside > 0.3 {
                    let across = eye.cross(away) * (0.9 * (rand(key + 4) - 0.5));
                    let to = (away + across).normalize() * (0.75 * high);
                    self.answer_to(from, to, 1. - u, 0.3 + 0.7 * q, key + 3);
                } else {
                    self.answer(from, high, 1. - u, 0.3 + 0.7 * q, key + 3);
                }
            }
        }
    }
}
