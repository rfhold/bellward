//! Healing: a held current of light into a patient, folds of it over the ground under a Mend, and the raising
//! of the dead. What it is made of lives in `cloth.rs` and `veil.rs`.
use crate::{
    draw::*,
    plume::{Plume, Show},
    sim::{
        self, DT, Effect,
        Kind::*,
        REVIVE_TICKS, Snapshot,
        Spell::*,
        play::{Cue, CueKind},
    },
    spells::balm::breath as calm,
    spells::beam::smooth,
    spells::cloth::{Stream, Trail},
    spells::magic::{stream_contact, stream_end},
    spells::veil::{Guest, Length, Spring},
};
use glam::{Vec2, Vec3, Vec4, vec3};
use std::f32::consts::PI;

const REVIVE_TIME: f32 = REVIVE_TICKS as f32 * DT;
/// Reach of a power 1 Mend or Revive, and the time its front takes to get there.
pub(crate) const REACH: f32 = 4.1;
const SPREAD: f32 = 0.67;
/// How long the ribbons of a Mend or Revive take to sink away.
const SINK: f32 = 0.5;
/// How long the strands of a Heal take to let go, in ticks. The history keeps 20.
const RELEASE: f32 = 20.;

/// Green rim a healed character keeps, against the full wash of the old look.
pub const HEAL_WASH: f32 = 0.85;
/// Light on the ground, light inside a body, and the gold that raises the dead.
pub(super) const LIGHT: Vec3 = vec3(0.270, 0.660, 0.260);
const INNER: Vec3 = vec3(0.420, 0.760, 0.240);
pub(super) const HONEY: Vec3 = vec3(0.980, 0.600, 0.170);
const PALE: Vec3 = vec3(1.3, 1.05, 0.55);
const DAWN: Vec3 = vec3(1.00, 0.76, 0.38);

#[cfg(all(test, feature = "native"))]
#[test]
fn crowd_boundary_hides_the_cast_but_keeps_the_beam() {
    use crate::sim::{Action, Command, Server};
    let mut s = Server::grounds(35);
    let (actors, play) = s.stage();
    actors[0].at = Vec2::ZERO;
    actors.truncate(1);
    actors.resize(102, actors[0]);
    play.fighters.resize(102, play.fighters[0].clone());
    for a in &mut actors[1..] {
        a.at = Vec2::X * 2.;
    }
    actors[1].at = Vec2::X;
    let h = &mut play.fighters[1].gesture;
    h.action = Some(Action::Cast(Orb));
    h.age = 8;
    h.due = 30;
    let mut frame = Frame::default();
    let draw = |frame: &mut Frame, state: &Snapshot| {
        frame.cam.update(crate::LIVE, state);
        frame.figures.select(state, 0, 0);
        frame.paint(state);
        frame.fx.clear();
        frame.plumes.clear();
        frame.flourish(state);
    };
    draw(&mut frame, s.snapshot());
    assert!(frame.figures.selected(1));
    assert!(!frame.fx.is_empty() || !frame.plumes.is_empty());
    s.stage().0[1].at = Vec2::X * 4.;
    draw(&mut frame, s.snapshot());
    assert!(!frame.figures.selected(1));
    assert!(frame.fx.is_empty() && frame.plumes.is_empty());

    let mut demo = Server::new(13);
    demo.step(
        Command::idle(Link, Vec2::ZERO),
        Some(Command {
            pressed: true,
            ..Command::idle(Link, Vec2::ZERO)
        }),
    );
    let mut ray = *demo
        .snapshot()
        .effects
        .iter()
        .find(|v| v.kind == Ray(Link) && v.owner == 1)
        .unwrap();
    ray.age = 0.35;
    ray.a = s.snapshot().actors[1].hand();
    assert_eq!(frame.thread(ray).start, pos(ray.a, 1.33));
    frame.heal_beam(ray, s.snapshot());
    assert!(frame.plumes.iter().any(|p| p.cover > 0.));
    s.stage().0[1].at = -Vec2::X;
    draw(&mut frame, s.snapshot());
    assert_eq!(frame.thread(ray).start, frame.hands[1][ray.hand]);
    assert!(!frame.fx.is_empty() || !frame.plumes.is_empty());
}

/// Geometry shared by every version of the held beam.
#[derive(Clone, Copy)]
struct Thread {
    start: Vec3,
    end: Vec3,
    dir: Vec3,
    run: f32,
    contact: bool,
    age: f32,
    /// How long the front has been touching its target, up to about 0.4 seconds.
    settled: f32,
}

/// Seconds until a Mend or Revive front crosses this distance.
fn front_delay(distance: f32, reach: f32) -> f32 {
    SPREAD * (1. - (1. - (distance / reach).min(1.)).max(0.).sqrt())
}

/// 0 while a Mend or Revive lasts, then up to 1 as it sinks away.
fn wave_end(v: Effect) -> f32 {
    let start = if v.kind == Wave(Revive) {
        REVIVE_TIME
    } else {
        v.life - SINK
    };
    ((v.age - start) / SINK).clamp(0., 1.)
}
pub(super) fn wave_fade(v: Effect) -> f32 {
    smooth(v.radius() * 1.6) * smooth(1. - wave_end(v))
}

fn fallen(frame: &Frame, v: Effect, state: &Snapshot) -> Vec<(usize, Vec3, f32)> {
    let Some(play) = &state.play else {
        return vec![];
    };
    let reach = REACH * v.size();
    state
        .actors
        .iter()
        .enumerate()
        .zip(&play.fighters)
        .filter(|((i, a), _)| {
            frame.posed(*i) && a.kind.living() && a.hp <= 0. && a.at.distance(v.a) <= reach
        })
        .map(|((i, a), f)| {
            let j = f.joints(a, state.tick);
            let middle = (j[0] + j[3]) * 0.5 + UP * (a.lift - v.lift);
            let since = v.age - front_delay(a.at.distance(v.a), reach);
            (i, middle, since)
        })
        .collect()
}

/// Whether a beam reaches a person.
fn locked(v: &Effect, state: &Snapshot) -> bool {
    let person = |i: usize| state.actors[i].kind.living();
    stream_contact(*v) && v.direct.is_some_and(person)
}
/// Tick a held beam began.
fn began(e: &Effect) -> u32 {
    e.born.saturating_sub((e.age / DT).round() as u32)
}

pub(crate) fn hump(u: f32) -> f32 {
    (PI * u.clamp(0., 1.)).sin().max(0.)
}

/// Rune power 1 to 3: a count for added pieces and the size of the real hit area.
#[derive(Clone, Copy)]
struct Rank {
    n: usize,
    size: f32,
}
impl Rank {
    fn of(power: u8) -> Self {
        let n = power.clamp(1, 3) as usize;
        Self {
            n,
            size: sim::size(power),
        }
    }
    /// Gentler growth, for things that should not swell with the full reach.
    fn mild(self) -> f32 {
        self.size.sqrt()
    }
    /// Weight of the main shapes, so that more power reads as bigger and not only as busier.
    fn bold(self) -> f32 {
        self.size.powf(0.8)
    }
    /// Runes beyond the first.
    fn extra(self) -> usize {
        self.n - 1
    }
    /// Width of a stream. Beyond the first rune it grows a little more than what it hits, to be told apart.
    fn broad(self) -> f32 {
        self.size * (1. + 0.05 * self.extra() as f32)
    }
}

/// How a held strand is drawn: whole, let go at the hand and running on into the patient, or
/// falling apart in the middle. The number runs from 0 to 1.
#[derive(Clone, Copy)]
enum Hold {
    Whole,
    Release(f32),
    Break(f32),
}

/// Smooth paths wound over a character's real pose, standing or lying.
#[derive(Clone, Copy)]
pub(crate) struct Body([Vec3; 17]);

impl Body {
    pub(crate) fn of(state: &Snapshot, id: usize) -> Option<Self> {
        let f = state.play.as_ref()?.fighters.get(id)?;
        Some(Self(f.joints(&state.actors[id], state.tick)))
    }
    pub(crate) fn head(self) -> Vec3 {
        self.0[4]
    }
    pub(crate) fn chest(self) -> Vec3 {
        self.0[2].lerp(self.0[3], 0.3)
    }
    /// Foot to crown for `u` in 0..1, at `angle` round the body and `swell` times its girth.
    pub(crate) fn wrap(self, side: usize, u: f32, angle: f32, swell: f32) -> Vec3 {
        let j = &self.0;
        let (a, b) = if side.is_multiple_of(2) {
            (7, 13)
        } else {
            (13, 7)
        };
        let axis = (j[4] - j[3]).normalize_or(UP);
        let points = [
            j[a].lerp(j[b], 0.30),
            j[a - 1].lerp(j[b - 1], 0.35),
            j[0],
            j[2],
            j[3],
            j[4] + axis * 0.20,
        ];
        let girth = [0.30, 0.37, 0.36, 0.35, 0.29, 0.22];
        let x = u.clamp(0., 1.) * 4.999;
        let i = x as usize;
        let f = x - i as f32;
        let p = |k: isize| points[(i as isize + k).clamp(0, 5) as usize];
        let (p0, p1, p2, p3) = (p(-1), p(0), p(1), p(2));
        let centre = 0.5
            * (2. * p1
                + (p2 - p0) * f
                + (2. * p0 - 5. * p1 + 4. * p2 - p3) * f * f
                + (3. * p1 - p0 - 3. * p2 + p3) * f * f * f);
        // One frame for the whole body keeps the windings from kinking at a joint.
        let along = (j[3] - points[0]).normalize_or(UP);
        let across = (j[14] - j[8]).reject_from(along).normalize_or(Vec3::X);
        let out = across * angle.cos() + along.cross(across) * angle.sin();
        let q = centre + out * ((girth[i] + (girth[i + 1] - girth[i]) * f) * swell);
        vec3(q.x, q.y.max(0.05), q.z)
    }
}

/// 0 to 1 as a strong beam gets too short for its own width.
fn crowd(t: Thread, rank: Rank) -> f32 {
    0.5 * (rank.n - 1) as f32 * (1. - smooth((t.run - 0.6) / 1.9))
}
/// Grass leans away as a healing front passes, and stirs round a patient.
pub(crate) fn breeze(state: &Snapshot, at: Vec2) -> Vec2 {
    let mut sum = Vec2::ZERO;
    if state.play.is_none() {
        return sum;
    }
    for v in &state.effects {
        let rank = Rank::of(v.stack);
        match v.kind {
            Wave(Mend | Revive) => {
                let d = at - v.a;
                let e = v.radius() - d.length();
                let push = (-(e / 0.55).powi(2)).exp() * smooth((0.80 - v.age) * 3.);
                sum += d.normalize_or_zero() * (0.75 * push * wave_fade(*v));
            }
            Ray(Link) if stream_contact(*v) => {
                let d = at - v.b;
                let near = (-(d.length() / (0.85 * rank.mild())).powi(2)).exp();
                let gust = 0.6 + 0.4 * (v.age * 5. + d.length() * 4.).sin();
                // It bends toward the patient.
                let round = smooth(2.2 * d.length());
                sum -= d.normalize_or_zero() * (0.42 * near * round * gust);
            }
            _ => {}
        }
    }
    sum
}
impl Frame {
    /// A strip with per-point colour and along-strip coordinate.
    pub(crate) fn weave(
        &mut self,
        n: usize,
        k: f32,
        phase: f32,
        mut f: impl FnMut(f32) -> (Vec3, Vec3, Vec4, f32),
    ) {
        let mut prev = None;
        for j in 0..=n {
            let (p, w, c, x) = f(j as f32 / n as f32);
            let l = Vertex::new(p - w, c, k, x, -1., phase);
            let r = Vertex::new(p + w, c, k, x, 1., phase);
            if let Some((a, b)) = prev {
                self.fx.extend([a, b, l, b, r, l]);
            }
            prev = Some((l, r));
        }
    }

    fn thread(&self, v: Effect) -> Thread {
        let start = if self.posed(v.owner) {
            self.hands[v.owner][v.hand]
        } else {
            pos(v.a, 1.33)
        };
        let end = stream_end(v);
        let axis = end - start;
        let run = axis.length().max(0.001);
        let dir = axis / run;
        Thread {
            start,
            end,
            dir,
            run,
            contact: stream_contact(v),
            age: v.age,
            settled: (v.age - run / 25.).max(0.),
        }
    }

    pub(crate) fn heal_beam(&mut self, v: Effect, state: &Snapshot) {
        let t = self.thread(v);
        // After a lost lock the old strand falls apart first, then a loose one comes in.
        // Age stops counting on a long hold, so ask only whether this beam was up by then.
        let lost = state
            .stream_history
            .iter()
            .filter(|e| e.kind == v.kind && e.owner == v.owner && began(&v) <= e.born)
            .filter(|e| locked(e, state) && e.direct != v.direct)
            .map(|e| e.born)
            .max();
        let back = lost.map_or(1., |born| {
            smooth((self.ticks(state.tick.saturating_sub(born)) - 7.) / 12.)
        });
        let s = self.flowing(&v, t, state, back, Hold::Whole);
        self.cloth(&s);
        if let Some(id) = v.direct.filter(|_| t.contact) {
            // Glow that began before this beam arrived must not skip its opening.
            let since = self.ticks(state.tick.saturating_sub(state.actors[id].heal_start)) * DT;
            let open = smooth(t.settled.min(since) / 0.3);
            self.heal_contact(t, open, Rank::of(v.stack), s.lands());
        }
    }

    /// What a beam leaves behind: a strand after release, a touch after changing target.
    pub(crate) fn heal_drift(&mut self, v: Effect, state: &Snapshot) {
        let later = |e: &&Effect| e.kind == v.kind && e.owner == v.owner && e.born > v.born;
        let newer = || {
            let past = state.stream_history.iter();
            state.effects.iter().chain(past).filter(later)
        };
        let ticks = self.ticks(state.tick.saturating_sub(v.born));
        let (t, rank) = (self.thread(v), Rank::of(v.stack));
        let s = (ticks / RELEASE).min(1.);
        let same = |e: &&Effect| began(e).abs_diff(began(&v)) < 2;
        if s < 1. {
            if !newer().any(|e| same(&e)) {
                let cloth = self.flowing(&v, t, state, 1., Hold::Release(s));
                self.cloth(&cloth);
                if v.direct.is_some() && t.contact {
                    self.heal_contact(t, smooth(1. - 1.5 * s), rank, cloth.lands());
                }
            } else if locked(&v, state)
                && let Some(next) = newer().filter(same).min_by_key(|e| e.born)
                && next.direct != v.direct
            {
                let s = self.flowing(&v, t, state, 1., Hold::Break(s));
                self.cloth(&s);
            }
        }
        // The light on the patient waits for the end of the strands.
        let fade = smooth(1. - (ticks - 5.).max(0.) / 15.);
        if t.contact && fade > 0. && !newer().any(|e| stream_contact(*e) && e.direct == v.direct) {
            let open = smooth(t.settled / 0.3) * fade;
            self.heal_contact(t, open, rank, 0.4 * (1. - s));
        }
    }

    /// Where hand and patient were in the last ticks, as this picture shows them.
    fn trail(&self, v: &Effect, t: Thread, state: &Snapshot) -> Trail {
        let aim = |a: Vec2, b: Vec2| (b - a).normalize_or(Vec2::X);
        let (hand, now) = (t.start - pos(v.a, 1.33), aim(v.a, v.b));
        let mut old: Vec<_> = (state.stream_history.iter())
            .filter(|e| e.kind == v.kind && e.owner == v.owner && e.born < v.born)
            .filter(|e| e.direct == v.direct && e.arrived() == v.arrived())
            .map(|e| {
                // The hand turns with its owner.
                let turn = Vec2::from_angle(now.angle_to(aim(e.a, e.b)));
                let arm = pos(turn.rotate(flat(hand)), hand.y);
                let ago = v.born.saturating_sub(e.born) as f32;
                (ago, pos(e.a, 1.33) + arm, t.end + pos(e.b - v.b, 0.))
            })
            .collect();
        old.push((0., t.start, t.end));
        old.sort_by(|a, b| a.0.total_cmp(&b.0));
        Trail(old)
    }
    /// How many others heal the same person now. Each comes in and goes out over some ticks.
    fn helpers(&self, v: &Effect, state: &Snapshot) -> f32 {
        let Some(id) = v.direct else { return 0. };
        let mut all: Vec<(usize, f32)> = vec![];
        for e in state.effects.iter().chain(&state.stream_history) {
            if e.kind != v.kind || e.owner == v.owner || e.direct != Some(id) {
                continue;
            }
            let ago = self.ticks(state.tick.saturating_sub(e.born)) / RELEASE;
            all.push((e.owner, smooth(e.age / 0.4) * smooth(1. - ago)));
        }
        all.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        all.dedup_by_key(|a| a.0);
        all.iter().map(|a| a.1).sum()
    }
    fn flowing(&self, v: &Effect, t: Thread, state: &Snapshot, power: f32, hold: Hold) -> Stream {
        let rank = Rank::of(v.stack);
        let (mut power, mut bold) = (power, rank.broad() * (1. - 0.35 * crowd(t, rank)));
        if rank.n > 1 {
            // Several strong ones on one person leave them in sight.
            let more = rank.extra() as f32 * self.helpers(v, state);
            power /= 1. + 0.09 * more;
            bold /= 1. + 0.14 * more;
            if !t.contact || v.direct.is_none() {
                // Held up on its way it has less room.
                bold *= 0.48 + 0.52 * smooth(t.run / 4.5);
            }
        }
        let (gone, torn) = match hold {
            Hold::Whole => (0., 0.),
            Hold::Release(s) => (s.max(0.001), 0.),
            Hold::Break(s) => (0., smooth(1.15 * s)),
        };
        // The rules stop to count a long hold. Its last ticks tell how long that is ago.
        let capped = (state.stream_history.iter())
            .filter(|e| e.kind == v.kind && e.owner == v.owner && e.born < v.born)
            .filter(|e| e.age >= v.age - 0.001)
            .map(|e| v.born - e.born)
            .max();
        let more = if gone > 0. && v.age > 0.57 {
            RELEASE * DT
        } else if v.age > 0.57 {
            capped.unwrap_or(0) as f32 * DT
        } else {
            0.
        };
        Stream {
            trail: self.trail(v, t, state),
            chest: (v.direct.filter(|_| t.contact))
                .and_then(|id| Some(Body::of(state, id)?.chest())),
            age: t.age + more,
            gone,
            torn,
            power,
            bold,
            extra: rank.extra(),
            eye: self.cam.eye,
            now: self.time,
            seed: v.owner,
        }
    }

    /// Where the silk reaches the patient. It goes in at the chest, and each surge flares up there.
    fn heal_contact(&mut self, t: Thread, open: f32, rank: Rank, beat: f32) {
        // The light of a strong one reaches farther, and is no brighter at its heart.
        let bold = rank.broad() * (1. - 0.4 * crowd(t, rank));
        let at = t.end - t.dir * 0.08;
        self.blush(
            at,
            (0.32 + 0.12 * beat) * bold,
            INNER,
            (0.20 + 0.22 * beat) * open,
        );
        let gold = LIGHT.lerp(HONEY, 0.4) * (0.34 * beat * open * self.dim(flat(at)).sqrt());
        self.glow(flat(at), flat(at), gold, 1.15 * bold);
    }

    /// Contact on the character a Heal has reached. Their light comes from `heal_glow`, so this has no
    /// color of its own.
    pub(crate) fn heal_touch(&mut self, id: usize, state: &Snapshot, intensity: f32) {
        let since = self.ticks(state.tick.saturating_sub(state.actors[id].heal_start)) * DT;
        self.character_light[id] = Vec3::ZERO
            .extend(intensity * smooth(since / 0.2))
            .to_array();
    }

    /// The character being healed, by any source: a light at the chest, and a gleam that runs from there
    /// over the body, see `soothed` in `figure.wesl`.
    pub(crate) fn heal_glow(&mut self, id: usize, state: &Snapshot) {
        let a = &state.actors[id];
        let since = self.ticks(state.tick.saturating_sub(a.heal_start)) * DT;
        let mut amount = smooth(self.left(a.heal) / 0.6) * smooth(since / 0.4);
        for c in state.play.iter().flat_map(|p| &p.cues) {
            // A revived character keeps their gold until it thins out.
            if matches!(c.kind, CueKind::Rise(_)) && c.owner == id {
                amount *= smooth((self.ticks(c.age) * DT - 0.55) / 0.36);
            }
        }
        if self.soothed[id][1] < 0.5 {
            self.soothed[id] = [amount, 0.];
        }
        let Some(body) = Body::of(state, id).filter(|_| amount > 0.01) else {
            return;
        };
        let mild = Rank::of(a.heal_power).mild();
        let light = LIGHT * (0.26 * amount * mild * self.dim(a.at).sqrt());
        self.glow(a.at, a.at, light, 1.05 * mild);
        let beat = 0.80 + 0.20 * calm(self.time, 0.);
        let heart = body.chest() + self.cam.eye * 0.25;
        self.blush(heart, 0.30 * mild, INNER, 0.26 * amount * beat);
    }

    /// Whom a spell of life reaches, and how much of it they draw.
    pub(super) fn guests(&self, state: &Snapshot, w: &Spring, lift: f32) -> Vec<Guest> {
        let Some(play) = &state.play else {
            return vec![];
        };
        let mut all = vec![];
        for (id, a) in state.actors.iter().enumerate() {
            let level = (a.lift - lift).abs() < 1.;
            let near = a.at.distance(w.at) <= w.run.min(w.reach);
            if a.hp <= 0. || !a.heal_soft || !near || !level || !self.posed(id) {
                continue;
            }
            // The better somebody is, the less of it they draw. Whoever is whole draws none.
            let most = play.most_health(id);
            let need = smooth((most - a.hp) / (0.35 * most));
            let since = self.ticks(state.tick.saturating_sub(a.heal_start)) * DT;
            let need = need * smooth(self.left(a.heal) / 0.5) * smooth(since / 0.5);
            if let Some(body) = Body::of(state, id).filter(|_| need > 0.02) {
                all.push(Guest {
                    at: a.at,
                    chest: body.chest(),
                    need,
                });
            }
        }
        all
    }

    pub(crate) fn heal_wave(&mut self, v: Effect, state: &Snapshot) {
        let fade = wave_fade(v);
        if fade <= 0. {
            return;
        }
        let rank = Rank::of(v.stack);
        let revive = v.kind == Wave(Revive);
        let fallen = if revive && v.age <= REVIVE_TIME + DT {
            fallen(self, v, state)
        } else {
            vec![]
        };
        // Whoever has just risen has taken all of it in.
        let risen = state.play.iter().flat_map(|p| &p.cues).any(|c| {
            matches!(c.kind, CueKind::Rise(_)) && c.at.distance(v.a) <= REACH * rank.size + 1.
        });
        // With nobody to raise it stays modest.
        let force = if revive && fallen.is_empty() && !risen {
            0.62
        } else {
            1.
        };
        let light = if revive { HONEY } else { LIGHT };
        let light = light * (fade * force * self.dim(v.a).sqrt());
        self.wave_light(v.a, v.radius(), light * 0.24);
        self.glow(v.a, v.a, light * 0.20, 1.7 * rank.mild());
        let w = Spring {
            at: v.a,
            run: v.radius(),
            reach: REACH * rank.size,
            power: fade * force,
            gold: revive,
            extra: rank.extra(),
            shared: super::held::shared(state, v.owner, v.a, v.radius().max(0.1), state.lag),
            seed: v.born as usize + v.owner * 193,
        };
        let done = v.age / REVIVE_TIME;
        let near = smooth(done);
        let mut goals = vec![];
        for (id, at, since) in fallen {
            let Some(body) = Body::of(state, id) else {
                continue;
            };
            goals.push(Guest {
                at: flat(at),
                chest: body.chest(),
                need: 1.,
            });
            if since > 0. {
                self.heal_fallen(body, flat(at), id, since, near, rank);
            }
        }
        if !(revive && risen && v.age > REVIVE_TIME - 2.5 * DT) {
            let guests = if revive {
                vec![]
            } else {
                self.guests(state, &w, v.lift)
            };
            let drawn = (smooth((done - 0.28) / 0.44), smooth((done - 0.62) / 0.38));
            self.spread(&w, &guests, &goals, drawn);
        }
    }

    /// Somebody who lies dead under Revive. The gold gathers in the chest. `near` reaches 1 on the tick they
    /// stand up.
    fn heal_fallen(&mut self, body: Body, at: Vec2, id: usize, since: f32, near: f32, rank: Rank) {
        let (mild, eye) = (rank.mild(), self.cam.eye);
        let come = smooth(since / 0.55);
        let light = HONEY * ((0.18 + 0.50 * near) * come * self.dim(at).sqrt());
        self.glow(at, at, light, (1.2 + 0.7 * near) * rank.size);
        let heart = body.chest() + eye * 0.2;
        let half = (0.22 + 0.42 * near) * mild;
        self.blush(heart, half, HONEY, 0.60 * come * near);
        self.blush(heart, (0.10 + 0.14 * near) * mild, PALE, 0.9 * come * near);
        self.soothed[id] = [come * (0.35 + 0.65 * near), 1.];
    }

    /// A revived character stands up. A calm golden light lifts with them, and the silk they drew in slides
    /// off and runs out low over the ground.
    pub(crate) fn heal_rise(&mut self, cue: Cue, state: &Snapshot, power: u8) {
        let t = self.ticks(cue.age) * DT;
        let fade = smooth((0.92 - t) / 0.5);
        let Some(body) = Body::of(state, cue.owner).filter(|_| fade > 0.) else {
            return;
        };
        let rank = Rank::of(power);
        let (mild, bold, eye) = (rank.mild(), rank.bold(), self.cam.eye);
        let more = rank.extra() as f32;
        // The third rune opens it much farther, or it looks like the second.
        let vast = (more - 1.).max(0.);
        let chest = body.chest();
        let at = flat(chest).lerp(cue.at, 0.5);
        let swell = smooth(t / 0.22) * smooth((0.92 - t) / 0.60);
        // It takes over from the light that lay in the chest.
        let kept = (-t * 6.).exp();
        let light = HONEY * ((0.45 * fade + 0.60 * swell + 0.23 * kept) * self.dim(at).sqrt());
        self.glow(at, at, light, (1.9 + 0.9 * smooth(t * 2.)) * rank.size);
        let back = pos(flat(eye).normalize_or(Vec2::Y), 0.) * -0.35;
        // Broad and soft, as light through a window. It grows upward with whoever stands up in it.
        let up = smooth(t / 0.50);
        let shaft = pos(at, 0.) + back + UP * ((0.55 + 0.75 * up) * bold);
        let (x, y) = (
            self.cam.right * (1.10 * bold),
            self.cam.up * ((1.25 + 0.95 * up) * bold * (1. + 0.15 * vast)),
        );
        let mut shaft = Plume::new(Show::Shine, 0, shaft, x, y, 0.);
        (shaft.heat, shaft.tint, shaft.deep) = (0.30 * swell, DAWN, 0.6);
        self.gas(shaft);
        self.blush(chest + back, 1.15 * mild, DAWN, 0.17 * swell);
        // What lay in the chest until now goes out slowly.
        let heart = chest + eye * 0.25;
        self.blush(heart, 0.64 * mild, HONEY, 0.40 * kept);
        self.blush(heart, 0.24 * mild, PALE, 0.48 * kept);
        self.blush(heart, 0.42 * mild, DAWN, 0.18 * fade);
        let u = t / 0.92;
        let slow = 1. - (1. - u).powi(2);
        let n = 3 + rank.extra();
        for i in 0..n {
            let key = cue.owner * 83 + 11 + i;
            let hand = if i % 2 == 0 { 1. } else { -1. };
            // Only toward the eye and to the sides. Behind them it looks as if it climbed.
            let side = (i as f32 + 0.5 + 0.4 * (rand(key) - 0.5)) / n as f32 - 0.5;
            let wide = if more > 0. { 2.5 } else { 3.4 };
            let first = flat(eye).to_angle() + wide * side;
            let path = |y: f32| {
                if more > 0. {
                    // Broad waves on slants of their own. Thin arcs at one distance close to an oval.
                    let turn = first + hand * [1.5, 1.1, 1.7, 1.2, 1.4][i] * (y - 0.5);
                    let far = [0.28, 0.50, 0.40, 0.62, 0.34][i]
                        + [0.55, 0.85, 0.45, 0.70, 0.95][i] * slow
                        + [0.50, -0.60, 0.65, -0.45, 0.55][i] * (y - 0.5) * (0.4 + 0.6 * slow);
                    let high = 0.14 + 0.45 * (1. - smooth(1.6 * u)) * (1. - y);
                    let far = far.max(0.10) * mild * (1. + 0.38 * vast * slow);
                    return pos(at + circle(turn) * far, high * (1. + 0.5 * vast));
                }
                let turn = first + hand * [2.3, 1.5, 1.9][i] * (y - 0.5);
                let far = [0.34, 0.22, 0.46][i] + [0.95, 0.60, 0.75][i] * slow;
                let far = (far + 0.45 * (y - 0.5) * slow) * mild;
                let high = 0.12 + 0.45 * (1. - smooth(1.6 * u)) * (1. - y);
                pos(at + circle(turn) * far, high)
            };
            let power = |y: f32| {
                let ends = smooth(y / 0.35) * smooth((1. - y) / 0.45);
                0.62 * smooth(t / 0.16) * smooth(1.35 * (1. - u)) * ends
            };
            let l = Length {
                path: &path,
                wide: &|y| {
                    let broad = 1. + 1.05 * more.min(1.) + 0.55 * vast;
                    (0.24 + 0.14 * slow + 0.30 * (3.1416 * y.clamp(0., 1.)).sin()) * mild * broad
                },
                power: &power,
                tau: &|y| (key % 41) as f32 - 0.45 * y + 0.4 * t,
                lean: &|_| 0.,
                span: (0., 1.),
                rows: 20,
                cols: super::veil::COLS,
                fold: 1.1 + 0.2 * more,
                key,
            };
            self.length(&l, true, more > 0.);
        }
        self.soothed[cue.owner] = [fade, 1.];
    }
}
