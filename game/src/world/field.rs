use crate::{
    draw::*,
    sim::{
        Actor, BEAM_WINDUP, Body, Kind, Natural, Snapshot,
        Spell::*,
        beasts::{Animal, Boss, Clip, What},
    },
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

pub const LANTERNS: [Vec2; 4] = [
    vec2(-4.51, -2.65),
    vec2(5.34, 1.04),
    vec2(-7.62, 3.74),
    vec2(8.05, -4.18),
];

impl Frame {
    fn reputation(&mut self, at: Vec2, score: i8) {
        let red = score < 0;
        let color = rgb(if red { 0xff3426 } else { 0x55f5ed }).extend(0.96);
        let count = score.unsigned_abs();
        for i in 0..count {
            let axis = circle(TAU * i as f32 / count as f32 - TAU * 0.25);
            let point = |x: f32, y: f32| pos(at + axis * y + axis.perp() * x, 0.055);
            let left = point(-0.19, 0.65);
            let right = point(0.19, 0.65);
            let tip = point(0., 0.89);
            self.line(left, tip, 0.043, color);
            self.line(right, tip, 0.043, color);
            if !red {
                let base = point(0., 0.46);
                self.line(left, base, 0.043, color);
                self.line(right, base, 0.043, color);
            }
        }
    }
    fn rare_effects(&mut self, state: &Snapshot, play: &crate::sim::Play) {
        use crate::sim::{Action, CueKind, Natural};
        for e in &play.embers {
            if self.covered(e.at, e.lift) || !self.shows(e.at, 1., 1.) {
                continue;
            }
            self.sloped(e.at, e.lift);
            let color = rgb(0xff6121);
            let fade = (1. - e.age as f32 / 90.).sqrt();
            self.glow(e.at, e.at, color * fade, 0.74);
            for k in 0..9 {
                let u = (self.time * 2.8 + rand(k)).fract();
                let at = pos(
                    e.at + circle(2.4 * k as f32) * rand(k + 22) * 0.36,
                    0.09 + u * 0.46,
                );
                self.flare(at, UP * 0.19, 0.07, color.extend(fade * (1. - u)));
                self.mote(at, 0.08 * (1. - u), rgb(0xffd870), fade);
            }
        }
        for c in &play.cues {
            if c.age >= 16 || self.covered(c.at, c.lift) || !self.shows(c.at, 3., 2.) {
                continue;
            }
            let CueKind::Slash(a) = c.kind else { continue };
            if state.actors[c.owner].kind != Body::Person {
                continue;
            }
            let u = c.age as f32 / 16.;
            self.sloped(c.at, c.lift);
            match a {
                Action::Natural(Natural::Slam) => {
                    self.ring(
                        pos(c.at, 0.08),
                        2.45 * u.sqrt(),
                        0.115,
                        color(0xffbf76, 1. - u),
                        2.,
                    );
                    for k in 0..26 {
                        let at = c.at + circle(k as f32 * 2.4) * u.sqrt() * 2.45;
                        self.mote(
                            pos(at, 0.1 + u * (1. - u) * rand(k) * 2.),
                            0.075,
                            rgb(0xd89e66),
                            1. - u,
                        );
                    }
                }
                Action::Natural(Natural::Butt) | Action::Punch if c.height < 0. => {
                    let claw = a == Action::Punch;
                    let d = c.end - c.at;
                    let tint = if claw { 0xabcaff } else { 0xffca7e };
                    for n in -1..=1 {
                        let at = c.at + d * (0.42 + u) + d.perp() * (n as f32 * 0.14);
                        self.flare(
                            pos(at, 1.4 - u),
                            pos(d * 0.28, -0.41),
                            0.038,
                            color(tint, 1. - u),
                        );
                    }
                }
                _ => {}
            }
        }
    }
    pub fn field(&mut self, state: &Snapshot) {
        let focus = self.cam.center;
        let limit = self
            .cam
            .width
            .hypot(self.cam.width / self.cam.ratio / self.cam.eye.y)
            * 0.55
            + 1.7;
        // An uninitialized camera looks horizontally and has no ground projection.
        if !limit.is_finite() {
            return;
        }
        let extent = limit.ceil() as i32;
        if let Some(play) = &state.play {
            // The training field holds a handful of bodies, the world many hundreds.
            let wide = state.actors.len() > 200;
            if wide != self.world.wide {
                self.renew(wide);
            }
            if self.underground {
                self.cavern(state, extent as f32);
            } else {
                self.ground(state, extent);
            }
            self.landscape(state);
            self.level(0.);
            if wide && !play.balance.harvest.is_empty() {
                self.shoals();
            }
            if wide && !self.underground {
                self.features(state);
                self.mine();
                self.weather(state);
            } else if !wide {
                self.lanterns();
            }
            if !self.underground {
                self.air();
            }
            #[cfg(feature = "native")]
            if wide {
                self.foresee(state);
            }
            let first = self.solid.len();
            #[cfg(feature = "native")]
            {
                self.loose_items(play, &state.actors[state.you()]);
                self.arrows(play);
                self.circles(state, play);
            }
            self.settle(first);
            #[cfg(feature = "native")]
            self.returns(play);
            for h in &play.summons {
                self.level(h.lift);
                if !self.covered(h.at, h.lift) && self.shows(h.at, 1., 2.) {
                    self.helper(h, &state.actors[h.owner]);
                }
            }
            self.rare_effects(state, play);
            for shot in &play.missiles {
                self.sloped(shot.at, shot.lift);
                if self.covered(shot.at, shot.lift) || !self.shows(shot.at, 1., 4.) {
                    continue;
                }
                let u = 1. - shot.left / shot.range;
                let arc = if shot.with == Natural::Boulder {
                    4.
                } else {
                    0.55
                };
                let y = shot.height + (0.85 - shot.height) * u + arc * u * (1. - u);
                let p = pos(shot.at, y);
                let way = pos(shot.way, 0.);
                match shot.with {
                    Natural::Boulder => self.flying_stone(p),
                    Natural::ThrownKnife => {
                        self.stick(p - way * 0.14, p + way * 0.18, 0.053, 0.002, rgb(0xe0e7ef));
                        self.stick(p - way * 0.26, p - way * 0.14, 0.03, 0.03, rgb(0x654124));
                    }
                    Natural::FireDart => {
                        for k in 0..8 {
                            let tail = k as f32 / 8.;
                            self.mote(
                                p - way * tail * 0.6,
                                0.12 * (1. - tail),
                                rgb(0xffdd69).lerp(rgb(0xfa4914), tail),
                                1. - tail,
                            );
                        }
                        self.halo(p, 0.35, rgb(0xff7830).extend(0.5));
                    }
                    _ => {}
                }
            }
            for w in &play.webs {
                self.sloped(w.at, w.lift);
                if self.covered(w.at, w.lift) || !self.shows(w.at, 1., 3.) {
                    continue;
                }
                let Some((height, range)) = w.spit else {
                    self.web(w, play.land.solid);
                    continue;
                };
                for k in 0..5 {
                    let tail = k as f32 * 0.095;
                    let u = 1. - (w.left + tail) / range;
                    if u < 0. {
                        break;
                    }
                    let y = height + (0.85 - height) * u + 1.3 * u * (1. - u);
                    let p = pos(w.at - w.way * tail, y);
                    self.mote(p, 0.105 - 0.018 * k as f32, rgb(0xc7e8ad), 0.9);
                    self.mote(p + UP * 0.04, 0.034, rgb(0xfffeed), 0.92);
                }
            }
            for (i, f) in play.fighters.iter().enumerate() {
                #[cfg(feature = "native")]
                if !self.figures.selected(i) {
                    continue;
                }
                let a = &state.actors[i];
                if let Some(wisp) = f.wisp {
                    if (i == 0 || !wisp.dark) && !self.covered(a.at, a.lift) {
                        self.level(a.lift);
                        if self.shows(a.at, 1., 1.5) {
                            let wave = (self.time * 3.4 + i as f32).sin();
                            let p = pos(a.at, 1.05 + 0.07 * wave);
                            let warm = rgb(0xffce7d);
                            self.mote(p, 0.066, rgb(0xfff5cf), 0.95);
                            self.halo(p, 0.26 + 0.028 * wave, warm.extend(0.32));
                            self.glow(a.at, a.at, warm * 0.18, 0.86);
                        }
                    }
                    continue;
                }
                // A dead animal is still seen while it goes.
                let going = f.beast.as_ref().is_some_and(|b| b.left > 0.);
                if a.kind == Body::Gone && !going || self.covered(a.at, a.lift) {
                    continue;
                }
                self.level(a.lift);
                // A herd out of the picture costs nothing. The reach leaves room for shadows.
                if f.beast.is_some() && !self.shows(a.at, 5., 3.) {
                    continue;
                }
                if let Some(b) = &f.beast {
                    if a.hp > 0.
                        && let Some(What::Boss(skill)) = b.current().map(|m| m.what)
                    {
                        self.boss_effect(a, b, skill);
                    } else if let Some(act) = b.act {
                        let m = b.model();
                        match act.clip {
                            Clip::Mist => {
                                let strength = (act.time.min(m.length(act.clip) - act.time) * 3.)
                                    .clamp(0., 1.);
                                for k in 0..50 {
                                    let at = a.at
                                        + circle(2.4 * k as f32 + self.time * 2.)
                                            * (rand(k) * 0.68);
                                    self.mote(
                                        pos(at, 0.1 + rand(k + 55) * 0.85),
                                        0.31 * strength,
                                        rgb(0xbac3da),
                                        0.76 * strength,
                                    );
                                }
                            }
                            Clip::Boulder
                                if act.time >= 0.6
                                    && act.time + 0.5 * crate::sim::DT < m.hits(act.clip)[0] =>
                            {
                                let (joint, local) = m.by(act.clip);
                                self.flying_stone(f.limbs(a)[joint].point(local));
                            }
                            Clip::Wail | Clip::Burst | Clip::Slam => {
                                let age = act.time - m.hits(act.clip)[0];
                                if (0. ..0.5).contains(&age) {
                                    let (range, tone, y) = match act.clip {
                                        Clip::Wail => (6., 0xb3e5fd, 1.),
                                        Clip::Burst => (3., 0xff8e35, 0.5),
                                        _ => (3.8, 0xb29571, 0.15),
                                    };
                                    for k in 0..48 {
                                        let at = a.at
                                            + circle(k as f32 * TAU / 48.) * (age * 2. * range);
                                        self.mote(
                                            pos(at, y + 0.25 * rand(k)),
                                            0.17,
                                            rgb(tone),
                                            1. - age * 2.,
                                        );
                                    }
                                }
                            }
                            Clip::Unearth => self.rock(a.at, 0.8, 71, rgb(0x765038)),
                            _ => {}
                        }
                    }
                    if b.buried() {
                        if state.controlled().reveals(
                            &state.actors[state.you()],
                            a.at,
                            a.lift,
                            play.land.solid,
                        ) {
                            let c = rgb(0xffda82);
                            self.ring(
                                pos(a.at, 0.06),
                                a.radius().max(0.42),
                                0.034,
                                c.extend(0.9),
                                2.,
                            );
                            for side in [-1., 1.] {
                                self.mote(
                                    pos(a.at + a.dir.perp() * side * 0.09, 0.15),
                                    0.052,
                                    c,
                                    1.,
                                );
                            }
                        }
                        continue;
                    }
                    if let Some(act) = b
                        .act
                        .filter(|act| matches!(act.clip, Clip::Dig | Clip::Emerge))
                    {
                        let progress = act.time / b.model().length(act.clip);
                        for k in 0..40 {
                            let u = progress * 2. - rand(k);
                            if !(0. ..1.).contains(&u) {
                                continue;
                            }
                            let dir = circle(k as f32 * 2.4);
                            let at = a.at + dir * (0.24 + u * (0.45 + rand(k + 40)));
                            let y = 0.05 + u * (1. - u) * (0.7 + rand(k + 80));
                            self.mote(pos(at, y), 0.04 + 0.055 * u, rgb(0xf5cb88), 0.95 - u * 0.9);
                        }
                    }
                }
                if f.bats() {
                    #[cfg(feature = "native")]
                    self.bats(i, f, a);
                    #[cfg(not(feature = "native"))]
                    self.mote(pos(a.at, 1.), 0.28, rgb(0x411833), 0.9);
                    continue;
                }
                if a.kind == Body::Person && f.reputation != 0 && self.shows(a.at, 1., 2.) {
                    self.reputation(a.at, f.reputation);
                }
                let joints = f.joints(a, state.tick);
                self.posed[i] = true;
                let first = self.solid.len();
                if f.trance.is_some() {
                    for k in 0..3 {
                        let t = self.time * 1.6 + k as f32 * TAU / 3.;
                        let p = pos(a.at + circle(t) * 0.22, 1.95 + 0.055 * t.sin());
                        let c = rgb(0xffda8a);
                        self.mote(p, 0.025, c, 0.82);
                        self.halo(p, 0.09, c.extend(0.2));
                    }
                }
                if f.clips().is_some() {
                    self.beast(i, f, a);
                } else {
                    self.equipment(i, &joints, f, a);
                    #[cfg(feature = "native")]
                    self.dress(i, &joints, f, a);
                }
                self.burning_character(state, i, &joints);
                self.rime(state, i, &joints);
                self.lance_grip(state, i, &joints);
                self.character_impact(state, i, &joints);
                // Most characters are out of sight, and their shadows with them.
                if self.shows(a.at, 4., 2.5) {
                    self.settle(first);
                }
            }
            #[cfg(feature = "native")]
            {
                if !self.underground {
                    self.graves(play);
                    self.stations(state, play);
                }
                self.ghosts(state, play);
                self.teleports(state, play);
            }
            self.level(0.);
            return;
        }
        let forward = flat(self.cam.eye).normalize();
        let half_width = self.cam.width * 0.5;
        let half_depth = half_width / (self.cam.ratio * self.cam.eye.y);
        let grid = |i: i32, j: i32| {
            let key = ((i + 100) * 237 + j + 100) as usize;
            vec3(
                i as f32 + rand(key) * 0.68,
                0.,
                j as f32 + rand(key + 722) * 0.68,
            )
        };
        for i in -extent..=extent {
            for j in -extent..=extent {
                let x = i + focus.x.floor() as i32;
                let z = j + focus.y.floor() as i32;
                let delta = vec2(x as f32 + 0.8, z as f32 + 0.8) - focus;
                if delta.dot(flat(self.cam.right)).abs() > half_width + 2.
                    || delta.dot(forward).abs() > half_depth + 3.
                {
                    continue;
                }
                let a = grid(x, z);
                let b = grid(x + 1, z);
                let c = grid(x + 1, z + 1);
                let d = grid(x, z + 1);
                let key = ((x + 100) * 237 + z + 100) as usize;
                let base = rgb(0x757e33) * (0.86 + rand(key + 321) * 0.14);
                let faces = if rand(key) < 0.5 {
                    [[a, b, c], [a, c, d]]
                } else {
                    [[a, b, d], [d, b, c]]
                };
                for (idx, p) in faces.into_iter().enumerate() {
                    self.face(p, base * (0.88 + rand(key * 3 + idx) * 0.23), 0.);
                }
                if rand(key + 217) < 0.39 && flat(a).length() > 1.5 {
                    let size = 0.09 + rand(key) * 0.21;
                    let wind = state.airflow(flat(a));
                    let bend = pos(wind, 0.) * (1.6 + 0.39 * (self.time * 27. + key as f32).sin());
                    for m in 0..9 {
                        let dir = pos(circle(m as f32 * 2.4), 0.);
                        let foot = a + dir * size * rand(key + m) * 0.76;
                        let tip = foot
                            + (UP * (1. - wind.length() * 0.72) + dir * 0.82 + bend)
                                * size
                                * (0.36 + rand(key + 55 * m));
                        let w = dir.cross(UP) * size * 0.188;
                        let middle = foot + dir * 0.035;
                        self.face([foot - w, middle, tip], rgb(0x485922), 1.);
                        self.face(
                            [foot + w, middle, tip],
                            rgb(0xb4bc43) * (0.5 + rand(key + 13 * m) * 0.63),
                            1.,
                        );
                        self.shadow([foot - w, foot + w, tip]);
                    }
                }
                if rand(key + 129) > 0.956 && flat(a).length() > 3.3 {
                    self.rock(flat(a), 0.08 + 0.21 * rand(key), key, rgb(0xa59682))
                }
            }
        }
        for (j, (x, z, r)) in [
            (-5.4, -2.9, 1.),
            (5.45, 4.25, 1.13),
            (-5.4, 4.42, 0.85),
            (5.3, -3.8, 0.86),
            (-6.3, -1.7, 0.7),
            (6.8, 1.7, 0.6),
            (-2., -5.8, 1.2),
            (1.3, 5.6, 1.),
            (-7., 5., 1.15),
            (6.6, -5., 1.18),
        ]
        .into_iter()
        .enumerate()
        {
            let mut p = vec2(x, z);
            if state.arcane_study && state.actors.len() == 1 && p.length() < 7.2 {
                p = p.normalize() * 7.2;
            }
            let clearance = if state.arcane_study { 2.97 } else { 1.5 };
            if state.effects.iter().any(|w| {
                matches!(w.kind, Kind::Ward(Dome))
                    && w.born == 0
                    && w.a.distance(p) < w.radius() + 1.2
            }) {
                continue;
            }
            if state.actors.iter().any(|a| a.at.distance(p) < clearance) {
                continue;
            }
            self.log(
                pos(p, 0.),
                pos(p, r * 1.5),
                0.18 * r,
                0.11 * r,
                rgb(0x74503c),
            );
            for row in 0..3 {
                let y = 0.65 + row as f32 * 0.55;
                let width = r * (1.34 - 0.29 * row as f32);
                let peak = pos(p, (y + 1.48) * r);
                let point = |k: usize| {
                    let a = (k % 16) as f32 * TAU / 16. + j as f32 + row as f32 * 0.55;
                    let size = if k.is_multiple_of(2) { 1. } else { 0.62 };
                    pos(p + circle(a) * width * size, (y - size * 0.27) * r)
                };
                for k in 0..16 {
                    let a = point(k);
                    let b = point(k + 1);
                    let n = (peak - a).cross(b - a).normalize_or_zero();
                    let base = rgb([0x355635, 0x507434, 0x719335][row]);
                    let face = [a, b, peak];
                    self.face(face, base * sun(n) * (0.8 + rand(k + j) * 0.38), 1.);
                    self.shadow(face);
                }
            }
        }
        for (i, p) in state.actors.iter().copied().enumerate() {
            match p.kind {
                Body::Rock => {
                    let stone = rgb(0x928789).lerp(rgb(0x9ed8fe), p.chill.min(1.) * 0.7);
                    let first = self.solid.len();
                    self.rock(p.at, 1.13, 55, stone);
                    self.arcane_fractures(state, p, first);
                    for j in 0..6 {
                        self.rock(
                            p.at + circle(1.65 * j as f32) * (0.83 + rand(j) * 0.53),
                            0.09 + 0.22 * rand(j + 2),
                            13 * j,
                            stone,
                        )
                    }
                }
                Body::Post => {
                    self.log(pos(p.at, 0.), pos(p.at, 1.23), 0.285, 0.23, rgb(0x684535));
                    for h in [0.32, 1.] {
                        self.log(
                            pos(p.at, h),
                            pos(p.at, h + 0.14),
                            0.285,
                            0.278,
                            rgb(0xa09983),
                        );
                    }
                }
                // Animals are only in games with characters.
                Body::Gone | Body::Beast(_) => {}
                Body::Person => {
                    let mut actor = p;
                    if state.beam_study && state.tick <= BEAM_WINDUP {
                        let reach = (state.tick as f32 / 14.).min(1.);
                        actor.pose = reach * reach * (3. - 2. * reach);
                    }
                    let shot = state
                        .effects
                        .iter()
                        .rev()
                        .find(|v| matches!(v.kind, Kind::OrbLaunch) && v.owner == i);
                    let recoil = if state.beam_study {
                        let dt = (self.time - (BEAM_WINDUP + 3) as f32 / 60.).max(0.);
                        (dt * 24.).sin() * (-dt * 9.).exp() * 0.21
                    } else if matches!(p.casting, Spark | Inferno | Fire | Breath) {
                        state
                            .effects
                            .iter()
                            .rev()
                            .find(|v| {
                                v.owner == i
                                    && matches!(v.kind,Kind::Shot(s)|Kind::Ray(s) if s==p.casting)
                            })
                            .map_or(0., |v| {
                                if matches!(p.casting, Fire | Breath) {
                                    0.063 + 0.018 * (self.time * 17.).sin()
                                } else {
                                    (v.age * 22.).sin()
                                        * (-v.age * 9.).exp()
                                        * if p.casting == Inferno { 0.43 } else { 0.21 }
                                }
                            })
                    } else if p.casting == Orb {
                        shot.map_or(0., |v| (v.age * 30.).sin() * (-v.age * 11.).exp() * 0.28)
                    } else if p.casting == Shield {
                        0.12 * crate::spells::ward::brace(i, state)
                    } else {
                        0.
                    };
                    self.mannequin(actor, i, recoil)
                }
            }
        }
    }
    fn helper(&mut self, h: &crate::sim::beasts::boss::Summon, _owner: &Actor) {
        let wave = (h.age as f32 * 0.55).sin();
        #[cfg(feature = "native")]
        let (yaw, time) = {
            let dir = h.at - _owner.at;
            (dir.x.atan2(dir.y), self.ticks(h.age) / 60.)
        };
        match h.kind {
            #[cfg(feature = "native")]
            Boss::Bats => self.flying_bat(pos(h.at, 1.5 + 0.13 * wave), yaw, time),
            #[cfg(feature = "native")]
            Boss::Eggs if h.age < 96 => self.egg(h.at, h.age >= 90, 1.),
            #[cfg(feature = "native")]
            Boss::Eggs | Boss::Brood => self.spiderling(h.at, yaw, time),
            #[cfg(not(feature = "native"))]
            Boss::Bats => {
                let p = pos(h.at, 1.5 + 0.13 * wave);
                self.mote(p, 0.12, rgb(0x271530), 1.);
                for side in [-1., 1.] {
                    self.line(
                        p,
                        p + vec3(side * 0.31, wave * 0.22, 0.),
                        0.07,
                        rgb(0x46214c).extend(0.95),
                    );
                }
            }
            Boss::Dead => {
                self.line(
                    pos(h.at, 0.1),
                    pos(h.at, 1.1),
                    0.17,
                    rgb(0x59796e).extend(0.7),
                );
                self.mote(pos(h.at, 1.28 + 0.04 * wave), 0.21, rgb(0xc6eada), 0.85);
            }
            #[cfg(not(feature = "native"))]
            Boss::Eggs if h.age < 90 => self.mote(pos(h.at, 0.2), 0.22, rgb(0xffeed1), 1.),
            #[cfg(not(feature = "native"))]
            Boss::Eggs | Boss::Brood => {
                let p = pos(h.at, 0.16);
                self.mote(p, 0.15, rgb(0x432637), 1.);
                for i in 0..8 {
                    let at = h.at + circle(i as f32 * TAU / 8. + wave * 0.12) * 0.33;
                    self.line(p, pos(at, 0.04), 0.024, rgb(0x432637).extend(1.));
                }
            }
            _ => {}
        }
    }
    fn boss_effect(&mut self, p: &Actor, b: &Animal, skill: Boss) {
        let Some(a) = b.act else { return };
        let model = b.model();
        let signal = model
            .hits(a.clip)
            .first()
            .copied()
            .or_else(|| model.hold(a.clip).map(|h| h[0]))
            .unwrap_or(0.);
        let age = a.time - signal;
        let (color, radius) = match skill {
            Boss::Ice => (0x8ae5ff, 14.),
            Boss::Spray => (0x98d347, 7.),
            Boss::Drink => (0x990219, 2.4),
            Boss::Gaze => (0xe72756, 11.),
            Boss::Roar => (0xffdfb8, 8.),
            Boss::Slam => (0xbba391, 5.),
            Boss::Mist => (0xbcbcd2, 0.6),
            Boss::Stone | Boss::Charge => (0x89867e, 0.85),
            _ => return,
        };
        let c = rgb(color);
        let held = b.boss_hold(a.clip);
        if age < 0. {
            if skill == Boss::Ice {
                self.mote(
                    pos(p.at + p.dir * 0.6, 2.),
                    0.35 * (a.time / signal),
                    c,
                    0.95,
                );
            }
            return;
        }
        if age > 0.5 && !held && skill != Boss::Charge {
            return;
        }
        for i in 0..30 {
            let t = i as f32 / 30.;
            let u = (t + age * 2.).fract();
            let (off, y) = match skill {
                Boss::Slam | Boss::Roar => (circle(t * TAU) * radius * (age * 3.).min(1.), 0.1),
                Boss::Mist | Boss::Stone | Boss::Charge => {
                    (circle(t * TAU + age) * radius, rand(i) * 2.)
                }
                Boss::Spray => (
                    Vec2::from_angle(1.6 * (rand(i) - 0.5)).rotate(p.dir) * u * radius,
                    1.6 - u,
                ),
                Boss::Drink => (p.dir * (1. - u) * radius, 1.4),
                _ => (p.dir * t * radius, 1.4),
            };
            self.mote(
                pos(p.at + off, y),
                if skill == Boss::Gaze { 0.04 } else { 0.12 },
                c,
                0.76,
            );
        }
    }
    fn web(&mut self, w: &crate::sim::webs::Web, solid: Option<&crate::sim::Solid>) {
        let silk = rgb(0xe2e2da);
        if w.left > 0. {
            let tip = pos(w.at, 0.82);
            self.mote(tip, 0.13, silk, 0.85);
            for k in 0..6 {
                let d = circle(k as f32 * 2.4);
                let end = pos(w.at - w.way * 0.48 + d * 0.2, 0.84 + d.y * 0.15);
                self.line(tip, end, 0.012, silk.extend(0.65));
            }
            return;
        }
        let open = (w.age as f32 / 9.).min(1.);
        let radius = crate::sim::webs::WIDE * open;
        let strand = |i: usize, ring: f32| {
            let dir = circle((i % 9) as f32 * TAU / 9.);
            let at = w.at + dir * radius * ring * (0.82 + 0.18 * rand(i % 9));
            let ground = solid.map_or(w.lift, |s| s.floor(at, w.lift + 0.32));
            pos(at, (ground - w.lift).clamp(-0.28, 0.28) + 0.045)
        };
        for i in 0..9 {
            self.line(strand(i, 0.), strand(i, 1.), 0.012, silk.extend(0.75));
            for j in 1..4 {
                let r = j as f32 * 0.29;
                self.line(strand(i, r), strand(i + 1, r), 0.009, silk.extend(0.64));
            }
        }
    }

    fn lanterns(&mut self) {
        let [power, reach] = crate::world::ground::PALETTE.lantern;
        for (i, at) in LANTERNS.into_iter().enumerate() {
            if self.cam.center.distance(at) > self.cam.width + 3. {
                continue;
            }
            let p = pos(at, 0.);
            let t = self.time + i as f32;
            let flicker = 1. + 0.031 * (t * 6.).sin() + 0.02 * (t * 13.1).sin();
            let flame = vec3(1.48, 0.56, 0.133) * flicker;
            let iron = rgb(0x423530);
            self.log(p, p + UP * 0.46, 0.162, 0.084, rgb(0x57412e));
            let lamp = p + UP * 0.63;
            for (y, r, s) in [
                (-0.21, 0.107, 0.175),
                (-0.15, 0.176, 0.135),
                (0.14, 0.192, 0.128),
                (0.20, 0.128, 0.034),
            ] {
                self.log(lamp + UP * y, lamp + UP * (y + 0.062), r, s, iron);
            }
            for j in 0..4 {
                let side = pos(circle(j as f32 * TAU / 4.), 0.) * 0.134;
                let post = lamp + side;
                let q = lamp + side.cross(UP);
                self.log(post - UP * 0.14, post + UP * 0.16, 0.016, 0.016, iron);
                self.face(
                    [post - UP * 0.125, q - UP * 0.125, post + UP * 0.14],
                    flame * 1.4,
                    42.,
                );
                self.face(
                    [post + UP * 0.14, q - UP * 0.125, q + UP * 0.14],
                    flame * 1.4,
                    42.,
                );
            }
            self.halo(lamp + self.cam.eye * 0.19, 0.9, flame.extend(0.38));
            // What it sheds is paler than the flame, so clay and stone do not turn orange.
            let shed = vec3(1.16, 0.62, 0.27) * flicker;
            self.glow(at, at, shed * 0.78 * power, 2.25 * reach);
            for j in 0..7 {
                let f = (self.time * 0.3 + rand(j + i * 7)).fract();
                let q = lamp
                    + pos(
                        circle(f * 6. + j as f32 * 3.) * (0.28 + rand(j) * 0.63),
                        f * 1.2,
                    );
                self.halo(q, 0.045, flame.extend(0.75 * (f * TAU * 0.5).sin()));
            }
        }
    }
    fn flying_stone(&mut self, p: Vec3) {
        self.stick(p - UP * 0.34, p, 0.18, 0.39, rgb(0x706964));
        self.stick(p, p + UP * 0.31, 0.39, 0.19, rgb(0xa29682));
    }
    pub(crate) fn rock(&mut self, p: Vec2, r: f32, seed: usize, c: Vec3) {
        let point = |j: usize, row: usize| {
            let k = j % 8;
            let a = TAU * k as f32 / 8. + seed as f32 + row as f32 * 0.24;
            let s = rand(seed + k * 47 + row * 17);
            let scale = [1., 0.89, 0.51][row] * (0.82 + s * 0.24);
            pos(
                p + circle(a) * r * scale + Vec2::X * r * row as f32 * 0.07,
                r * [-0.015, 0.37 + s * 0.4, 0.95 + s * 0.31][row],
            )
        };
        for j in 0..8 {
            for row in 0..3 {
                let a = point(j, row);
                let b = point(j + 1, row);
                let (d, e) = if row == 2 {
                    let cap = pos(p, r * 1.32);
                    (cap, cap)
                } else {
                    (point(j, row + 1), point(j + 1, row + 1))
                };
                for face in [[a, d, b], [b, d, e]] {
                    let [a, b, d] = face;
                    let n = (b - a).cross(d - a).normalize_or_zero();
                    self.face(
                        face,
                        c * self.sun(n) * (0.85 + rand(j + row + seed) * 0.27),
                        1.,
                    );
                    self.shadow(face)
                }
            }
        }
    }
    pub(crate) fn log(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: Vec3) {
        let dir = (b - a).normalize_or(UP);
        let right = dir.any_orthonormal_vector();
        let forward = dir.cross(right);
        let unit = |j: usize| {
            let t = TAU * (j % 8) as f32 / 8.;
            right * t.cos() + forward * t.sin()
        };
        for j in 0..8 {
            let n = unit(j);
            let m = unit(j + 1);
            let [a0, a1, b0, b1] = [a + n * r, a + m * r, b + n * s, b + m * s];
            let shade = c * self
                .sun(((m + n) * 0.5 + dir * (r - s) / a.distance(b).max(0.01)).normalize_or_zero());
            for f in [[a0, b0, b1], [a0, b1, a1]] {
                self.face(f, shade, 1.);
                self.shadow(f);
            }
            self.face([a, a0, a1], c * self.sun(-dir), 1.);
            self.face([b, b0, b1], c * self.sun(dir), 1.);
        }
    }
    fn mannequin(&mut self, p: Actor, i: usize, kick: f32) {
        let forward = pos(p.dir, 0.);
        let right = forward.cross(UP);
        let pitch = p.down * 1.57;
        let up = UP * pitch.cos() + forward * pitch.sin();
        let f = forward * pitch.cos() - UP * pitch.sin();
        let origin = pos(p.at, 0.21 * p.down) - forward * p.down * 0.87;
        let pose = p.pose;
        let breathe = (self.time * 3.3 + i as f32).sin() * 0.016;
        let brace = if p.casting == Shield {
            0.035 * pose + kick
        } else if p.casting == Nova {
            0.18 * pose * pose
        } else {
            0.
        };
        let running = ((p.speed - 1.) * 1.5).clamp(0., 1.);
        let travel = pos(p.locomotion.normalize_or_zero(), 0.);
        let bob = p.stride.sin().abs() * p.speed * 0.065 + breathe
            - brace
            - running * 0.085
            - p.charge * 0.097;
        let hit = (p.flinch / 0.15 * std::f32::consts::PI).sin().max(0.);
        let hip = origin + up * (0.88 + bob) - f * kick * 0.4;
        let shoulders = hip
            + up * 0.54
            + travel * (0.04 * p.speed + 0.14 * running)
            + f * (0.16 * pose - 0.047 * hit - kick - 0.25 * p.charge)
            + right * (hit * 0.019 * (i as f32 * 2.4).sin());
        let head = shoulders + up * 0.27 + f * (0.03 - 0.022 * hit);
        let shade = |v| rgb(v).lerp(rgb(0x83c7fe), 0.48 * p.chill.min(1.));
        let cloth = shade([0xe79d28, 0xad4732, 0x397995, 0x878356][i % 4]);
        let skin = shade([0xd78f64, 0xae7056, 0xf0bc88, 0x9b5c45][i % 4]);
        let dark = shade(0x482b29);
        self.log(hip - up * 0.24, hip + up * 0.13, 0.33, 0.225, cloth * 0.89);
        self.log(hip, shoulders, 0.215, 0.29, cloth);
        self.log(hip + up * 0.064, hip + up * 0.153, 0.253, 0.25, dark);
        self.log(shoulders, head, 0.13, 0.123, skin);
        self.log(head - up * 0.14, head + up * 0.09, 0.147, 0.193, skin);
        self.log(
            head + up * 0.042 - f * 0.033,
            head + up * 0.18,
            0.223,
            0.144,
            shade(0x49292a),
        );
        self.log(
            head + up * 0.177 - f * 0.033,
            head + up * 0.214,
            0.145,
            0.08,
            shade(0x61352a),
        );
        self.log(
            head - f * 0.13 - up * 0.077,
            head - f * 0.11 + up * 0.085,
            0.143,
            0.164,
            shade(0x49292a),
        );
        for side in [-1., 1.] {
            let axis = side * right;
            let leg = hip + axis * 0.133;
            let step = side * (p.stride.sin() * p.speed.min(1.32) * 0.36);
            let ankle = origin
                + axis * (0.205 + 0.08 * pose)
                + up * (0.14 + (side * p.stride.cos()).max(0.) * p.speed * 0.25)
                + f * side * (0.09 + 0.26 * pose * (1. - p.speed.min(1.)))
                + travel * step;
            let knee = leg.lerp(ankle, 0.52) + f * 0.096;
            self.log(leg, knee, 0.136, 0.093, shade(0x594038));
            self.log(knee, ankle, 0.092, 0.071, shade(0x765343));
            self.log(ankle - up * 0.084, ankle + up * 0.18, 0.105, 0.12, dark);
            self.log(
                ankle - up * 0.052 - f * 0.04,
                ankle - up * 0.056 + f * 0.205,
                0.105,
                0.088,
                dark,
            );
            let shoulder = shoulders + axis * 0.233 - up * 0.028;
            let both = matches!(
                p.casting,
                Fire | Breath | Shield | Mend | Revive | Dome | Nova | Burst | Inferno
            );
            let reach = if side > 0. || both { pose } else { 0. };
            let target = if p.charge > 0. {
                origin
                    + up * (1.3 + p.charge * 0.16)
                    + f * (0.71 - 0.24 * p.charge)
                    + axis * (0.19 + 0.26 * p.charge)
            } else if matches!(p.casting, Nova | Burst) {
                shoulder + axis * 0.46 - up * 0.38 + f * 0.23
            } else if p.casting.radial() {
                shoulder + axis * 0.48 + up * 0.52
            } else {
                let wrist = if matches!(p.casting, Orb | Spark | Inferno) {
                    (up - f * 0.62) * kick
                } else {
                    Vec3::ZERO
                };
                origin
                    + wrist
                    + up * 1.34
                    + f * 0.766
                    + axis
                        * if matches!(p.casting, Fire | Breath) {
                            0.095
                        } else if both {
                            0.21
                        } else {
                            0.048
                        }
            };
            let idle = shoulder + axis * (0.135 + pose * 0.21)
                - up * (0.63 - pose * 0.29)
                - f * (step + pose * 0.68);
            let hand = idle.lerp(target, reach);
            let elbow = shoulder.lerp(hand, 0.51) + axis * (0.05 + reach * 0.056)
                - f * (0.1 - reach * 0.08)
                - up * reach * 0.08;
            self.log(shoulder, elbow, 0.13, 0.107, cloth);
            self.log(elbow, hand, 0.084, 0.054, skin);
            let palm = hand + (hand - elbow).normalize_or_zero() * 0.117;
            self.hands[i][usize::from(side > 0.)] = palm;
            self.log(hand, palm, 0.075, 0.055, skin);
        }
    }
}
