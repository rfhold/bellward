//! What fights show, at any tick between two pictures from another process.
use super::*;
use play::Hand;
use std::collections::HashMap;

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Sights {
    pub cues: Vec<Cue>,
    pub arrows: Vec<Arrow>,
    pub missiles: Vec<beasts::Missile>,
    pub cries: Vec<beasts::Shout>,
    pub effects: Vec<Effect>,
    pub beams: Vec<(u32, Effect)>,
    pub streams: Vec<Effect>,
    pub discharges: Vec<Discharge>,
    pub fire: Vec<Parcel>,
    pub grains: Vec<Grain>,
    pub flows: Vec<Flow>,
    pub frost: Vec<Frost>,
    pub lulls: Vec<Lull>,
    pub cover: Vec<NovaCut>,
}

/// A tick between two pictures.
#[derive(Clone, Copy)]
pub(crate) struct Moment {
    /// Ticks since the earlier picture, and until the later one. After the later one it is negative.
    since: i32,
    back: i32,
    tick: i32,
    part: f32,
}
impl Moment {
    pub fn new(earlier: u32, later: u32, tick: u32) -> Self {
        let (a, b, tick) = (earlier as i32, later as i32, tick as i32);
        Self {
            since: tick - a,
            back: b - tick,
            tick,
            part: if b > a {
                ((tick - a) as f32 / (b - a) as f32).clamp(0., 1.)
            } else {
                1.
            },
        }
    }
    fn span(self) -> i32 {
        self.since + self.back
    }
    fn later(self, tick: u32) -> bool {
        tick as i32 > self.tick
    }
    /// A counter that may have started over between the two pictures. None before its first tick.
    fn count(self, a: Option<u32>, b: u32) -> Option<u32> {
        let own = b as i32 - self.back;
        if own < 0
            && let Some(a) = a.filter(|&a| a as i32 <= self.span())
        {
            // It starts over again and again.
            return Some(self.mix(a as f32, b as f32) as u32);
        }
        let old = a.map(|a| a as i32 + self.since);
        (own >= 0).then_some(own).or(old).map(|n| n.max(0) as u32)
    }
    pub fn mix(self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.part
    }
    /// Longest way that is still a movement.
    fn jump(self) -> f32 {
        blend::JUMP * self.span().max(1) as f32
    }

    /// The last tick of what goes on. After the later picture it still does.
    fn last(self, tick: u32) -> u32 {
        if tick as i32 >= self.tick + self.back {
            self.tick.max(0) as u32
        } else {
            tick.min(self.tick.max(0) as u32)
        }
    }

    /// The pose of an arm keeps its own time.
    pub fn hand(self, a: Hand, b: Hand) -> Hand {
        let counts = |n: u32| n as i32 - self.back;
        if b.action.is_some() && b.release == 0 && counts(b.age) > 0 {
            return Hand {
                age: counts(b.age) as u32,
                ..b
            };
        }
        if b.release > 0 && counts(b.release) > 0 {
            return Hand {
                release: counts(b.release) as u32,
                ..b
            };
        }
        let on = self.since.max(0) as u32;
        match a.action {
            Some(_) if a.release == 0 => Hand {
                age: a.age + on,
                ..a
            },
            Some(_) if a.release + on <= 16 => Hand {
                release: a.release + on,
                ..a
            },
            _ => Hand::default(),
        }
    }
}

/// The two pictures around a tick that lies `delay` ticks back, but never before the first one.
pub(crate) fn around(ticks: &[u32], tick: u32, delay: u32) -> (usize, usize, Moment) {
    let at = tick.saturating_sub(delay).max(ticks[0]);
    let later = ticks.partition_point(|&t| t < at).min(ticks.len() - 1);
    let earlier = later.saturating_sub(1);
    (
        earlier,
        later,
        Moment::new(ticks[earlier], ticks[later], at),
    )
}

/// All that a window shows at a tick. Everybody's things keep to the time of their body.
pub(crate) fn sights(
    history: &[(u32, &Sights)],
    tick: u32,
    own: impl Fn(usize) -> bool,
    (mine, others): (u32, u32),
) -> Sights {
    let ticks: Vec<u32> = history.iter().map(|h| h.0).collect();
    let around = |delay| around(&ticks, tick, delay);
    let behind = |delay| tick.saturating_sub(around(delay).2.tick as u32);
    let (near, far) = (behind(mine), behind(others));
    let of = |id: usize| if own(id) { near } else { far };
    let shown = |delay: u32, keep: &dyn Fn(Option<usize>) -> bool| {
        let (a, b, m) = around(delay);
        let mut all = Sights::between(&history[a].1.only(keep), &history[b].1.only(keep), m);
        all.delay(behind(delay), of);
        all
    };
    let mut all = shown(others, &|id| !id.is_some_and(&own));
    all.join(shown(mine, &|id| id.is_some_and(&own)));
    all
}

/// It comes out of another effect and keeps the tick at which that one began.
fn heir(e: &Effect) -> bool {
    matches!(e.kind, WardFade | Hit(Lance))
}

/// Drawn anew every tick, so its age says nothing.
fn renewed(e: &Effect) -> bool {
    matches!(
        e.kind,
        Ray(Beam | Ice | Link | Chain | Fire | Breath) | Tail(_)
    )
}
fn streams(e: &Effect) -> bool {
    matches!(e.kind, Ray(Beam | Ice) | Tail(Beam | Ice))
}

fn effects(old: &[Effect], new: &[Effect], m: Moment) -> Vec<Effect> {
    let key = |e: &Effect| (e.kind, e.owner, e.hand, e.hop, e.stack);
    let mut used = vec![false; old.len()];
    let mut all = Vec::with_capacity(new.len());
    for &e in new {
        let same = |o: &Effect| {
            key(o) == key(&e)
                && if renewed(&e) {
                    true
                } else if e.born != 0 {
                    o.born == e.born
                } else {
                    (e.age - o.age - m.span() as f32 * DT).abs() < DT
                }
        };
        let from = (0..old.len())
            .filter(|&i| !used[i] && same(&old[i]))
            .min_by(|&i, &j| {
                let far = |i: usize| old[i].a.distance_squared(e.a);
                far(i).total_cmp(&far(j))
            });
        let mut e = e;
        if renewed(&e) && e.born != 0 {
            e.born = m.tick.max(0) as u32;
        }
        if let Some(i) = from {
            used[i] = true;
            blend::effect(&old[i], &mut e, m.part, m.span().max(1) as f32);
        } else if renewed(&e) {
            if m.part < 0.5 {
                continue;
            }
        } else if m.back > 0 {
            let age = e.age - m.back as f32 * DT;
            if m.later(e.born) || (e.born == 0 || heir(&e)) && age < -0.5 * DT {
                continue;
            }
            if matches!(e.kind, Shot(_)) {
                let steps = (e.age / DT).round() + 1.;
                let run = e.flight * (m.back as f32 / steps).min(1.);
                e.a -= e.b * run;
                e.flight -= run;
            }
            e.age = age.max(0.);
        }
        if m.back < 0 && !renewed(&e) {
            e.age += -m.back as f32 * DT;
            if e.age >= e.life {
                continue;
            }
        }
        all.push(e);
    }
    for (&e, _) in old.iter().zip(&used).filter(|(_, used)| !**used) {
        let (age, end) = (
            e.age + m.since as f32 * DT,
            e.age + m.span() as f32 * DT + 0.5 * DT,
        );
        let heir = new.iter().find(|n| {
            heir(n) && (n.owner, n.hand, n.stack, n.born) == (e.owner, e.hand, e.stack, e.born)
        });
        let gone = match heir {
            Some(n) => n.age - m.back as f32 * DT >= -0.5 * DT,
            None => end < e.life && m.part >= 0.5,
        };
        if renewed(&e) || age >= e.life || m.back <= 0 || gone {
            continue;
        }
        let mut e = e;
        if matches!(e.kind, Shot(_)) {
            let run = e.flight / ((e.age / DT).round() + 1.) * m.since as f32;
            let from = e.a;
            e.a += e.b * run;
            e.lift = crate::terrain::TERRAIN.follow(from, e.lift, e.a);
            e.flight += run;
        }
        e.age = age;
        all.push(e);
    }
    all
}

fn cues(old: &[Cue], new: &[Cue], m: Moment) -> Vec<Cue> {
    let mut all = vec![];
    for c in new {
        let kind = std::mem::discriminant(&c.kind);
        let from = old.iter().find(|o| {
            (o.owner, o.hand, o.elapsed as i32 + m.span()) == (c.owner, c.hand, c.elapsed as i32)
                && std::mem::discriminant(&o.kind) == kind
        });
        let elapsed = c.elapsed as i32 - m.back;
        if elapsed < 0 {
            continue;
        }
        let mut c = *c;
        c.age = m.count(from.map(|o| o.age), c.age).unwrap_or(0);
        if matches!(c.kind, CueKind::Hit) {
            let old = from.map(|o| o.impact_age);
            c.impact_age = m.count(old, c.impact_age).unwrap_or(0);
        }
        if c.age >= 55 {
            continue;
        }
        if let Some(o) = from {
            c.shown = m.mix(o.shown, c.shown);
            if o.at.distance(c.at) < m.jump() {
                c.at = o.at.lerp(c.at, m.part);
                c.height = m.mix(o.height, c.height);
                c.lift = m.mix(o.lift, c.lift);
            }
        } else if m.back > 0 {
            c.shown *= (elapsed + 1) as f32 / (c.elapsed + 1) as f32;
        }
        c.elapsed = elapsed as u32;
        all.push(c);
    }
    all
}

fn arrows(old: &[Arrow], new: &[Arrow], m: Moment) -> Vec<Arrow> {
    let mut used = vec![false; old.len()];
    let mut all = vec![];
    for &a in new {
        let landed = a.rest.is_some() && (a.age as i32) < m.back;
        let from = (0..old.len())
            .filter(|&i| {
                let o = &old[i];
                let fresh = a.rest.is_some() && (a.age as i32) < m.span();
                !used[i]
                    && (o.owner, o.item) == (a.owner, a.item)
                    && if fresh {
                        o.rest.is_none()
                    } else {
                        o.rest == a.rest && o.age as i32 + m.span() == a.age as i32
                    }
                    && o.at.distance(a.at) < 2. * o.velocity.length() * DT * m.span() as f32 + 0.05
            })
            .min_by(|&i, &j| {
                let far = |i: usize| old[i].at.distance_squared(a.at);
                far(i).total_cmp(&far(j))
            });
        if let Some(i) = from {
            used[i] = true;
        }
        let mut a = a;
        if landed {
            let Some(o) = from.map(|i| old[i]) else {
                continue;
            };
            let step = o.velocity * DT * m.since as f32;
            a = Arrow {
                at: o.at + step.clamp_length_max(o.at.distance(a.at)),
                age: o.age + m.since.max(0) as u32,
                ..o
            };
        } else {
            if a.rest.is_none() {
                if a.age as i32 <= m.back {
                    continue;
                }
                match from.map(|i| old[i]) {
                    Some(o) => {
                        a.at = o.at.lerp(a.at, m.part);
                        a.dir = o.dir.lerp(a.dir, m.part).normalize_or(a.dir);
                    }
                    None => a.at -= a.velocity * DT * m.back.max(0) as f32,
                }
            }
            a.age = (a.age as i32 - m.back) as u32;
        }
        all.push(a);
    }
    for (o, _) in old.iter().zip(&used).filter(|(_, used)| !**used) {
        if o.rest.is_none() && m.part < 0.5 {
            all.push(Arrow {
                at: o.at + o.velocity * DT * m.since as f32,
                age: o.age + m.since.max(0) as u32,
                ..*o
            });
        }
    }
    all
}

fn missiles(old: &[beasts::Missile], new: &[beasts::Missile], m: Moment) -> Vec<beasts::Missile> {
    let far = beasts::MISSILE * DT * m.back.max(0) as f32;
    let started = |s: &beasts::Missile| s.range - s.left >= far;
    let there = new.iter().filter(|s| started(s)).map(|s| {
        let mut s = *s;
        s.at -= s.way * far;
        s.left += far;
        s
    });
    let run = beasts::MISSILE * DT * m.since as f32;
    let gone = old.iter().filter(|o| {
        m.part < 0.5
            && !new
                .iter()
                .any(|s| s.owner == o.owner && s.way == o.way && s.range == o.range)
    });
    there
        .chain(gone.map(|o| {
            let mut o = *o;
            o.at += o.way * run;
            o.left -= run;
            o
        }))
        .collect()
}

/// A flame flies straight on from the hand at one pace.
fn flame(p: &Parcel, m: Moment) -> Option<Parcel> {
    if m.later(p.ray.born) {
        return None;
    }
    let mut p = *p;
    let run = (m.tick + 1 - p.ray.born as i32) as f32 * flame::STEP;
    if run < p.ray.flight || p.stopped.is_none() && m.back < 0 {
        p.ray.b = p.ray.a + (p.ray.b - p.ray.a) * (run / p.ray.flight.max(0.001));
        p.ray.original_end = p.ray.b;
        p.ray.flight = run;
    }
    if p.stopped.is_some_and(|t| m.later(t)) {
        (p.stopped, p.target, p.surface, p.quenched) = (None, None, None, false);
    }
    Some(p)
}

fn grains(old: &[Grain], new: &[Grain], m: Moment) -> Vec<Grain> {
    let key = |g: &Grain| (g.owner, g.hand, g.born, g.spell == Beam);
    let old: HashMap<_, _> = old.iter().map(|g| (key(g), g.age)).collect();
    new.iter()
        .filter(|g| !m.later(g.born))
        .map(|g| {
            let mut g = *g;
            let whole = (m.tick + m.back + 1 - g.born as i32).max(1);
            g.age = match old.get(&key(&g)) {
                Some(&age) => m.mix(age, g.age),
                None => g.age * (m.tick + 1 - g.born as i32) as f32 / whole as f32,
            };
            g.end = g.end.filter(|e| !m.later(e.0));
            g.loose = g.loose.filter(|&t| !m.later(t));
            g
        })
        .collect()
}

/// The place on a stream of what the hand threw at this time.
fn thrown(f: &Flow, born: f32) -> Option<flow::Point> {
    f.points
        .windows(2)
        .find(|w| w[0].born >= born && born >= w[1].born)
        .map(|w| {
            let t = (w[0].born - born) / (w[0].born - w[1].born).max(0.0001);
            flow::Point {
                at: w[0].at.lerp(w[1].at, t),
                run: w[0].run + (w[1].run - w[0].run) * t,
                born,
            }
        })
}

fn flow(old: &[Flow], new: &Flow, m: Moment) -> Option<Flow> {
    if m.back <= 0 {
        return Some(new.clone());
    }
    let ends = |f: &Flow| (f.points[0].born, f.points[f.points.len() - 1].born);
    let shared = |f: &Flow| {
        let ((a, b), (c, d)) = (ends(f), ends(new));
        a.min(c) - b.max(d)
    };
    let from = old
        .iter()
        .filter(|f| {
            (f.source, f.spell, f.hand, f.stack, f.turned)
                == (new.source, new.spell, new.hand, new.stack, new.turned)
        })
        .max_by(|f, g| shared(f).total_cmp(&shared(g)));
    let mut f = new.clone();
    let last = new.points[new.points.len() - 1];
    let near = |a: Vec2, b: Vec2| a.distance(b) < blend::SWEEP * 2.;
    let short = last.born > m.tick as f32;
    if new.turned || short {
        // Whatever flew then has struck since. The line itself stays much the same.
        let Some(old) = from.filter(|f| new.turned || f.held && new.held) else {
            f.points.iter_mut().for_each(|p| p.born -= m.back as f32);
            f.ray.born = m.tick.max(0) as u32;
            return (m.part >= 0.5).then_some(f);
        };
        let (far, end) = (old.points.len() - 1, new.points.len() - 1);
        for (i, p) in f.points.iter_mut().enumerate() {
            let q = old.points[if i == end { far } else { i.min(far) }];
            p.born -= m.back as f32;
            if near(q.at, p.at) {
                p.at = q.at.lerp(p.at, m.part);
            }
        }
    } else {
        let end = from.filter(|f| f.held && new.held || shared(f) >= 0.);
        let from = from.filter(|f| shared(f) >= 0.);
        let tick = m.tick as f32;
        let now = (m.tick + m.back) as f32;
        let hand = match from.filter(|f| f.held) {
            Some(old) if near(old.points[0].at, new.points[0].at) => {
                old.points[0].at.lerp(new.points[0].at, m.part)
            }
            _ => new.points[0].at,
        };
        f.held = new.held || new.points[0].born >= tick;
        f.loose = if f.held {
            0.
        } else {
            (new.loose - m.back as f32).max(0.)
        };
        f.points.retain(|p| p.born <= tick + 0.001);
        for p in &mut f.points {
            let ends = p.born == last.born;
            // The end stays at what stops it while the matter in it changes.
            let q = if ends {
                end.map(|old| old.points[old.points.len() - 1])
            } else {
                from.and_then(|old| thrown(old, p.born))
            };
            match q {
                Some(q) if near(q.at, p.at) => {
                    p.at = q.at.lerp(p.at, m.part);
                    p.run = m.mix(q.run, p.run);
                }
                Some(_) => {}
                None => {
                    let part = (tick + 1. - p.born) / (now + 1. - p.born);
                    p.at = hand.lerp(p.at, part);
                    p.run *= part;
                }
            }
        }
        if f.held && !f.points.is_empty() {
            f.points.insert(
                0,
                flow::Point {
                    at: hand,
                    run: 0.,
                    born: tick + 1.,
                },
            );
        }
        if f.points.len() < 2 {
            return None;
        }
        f.ray.kind = if f.held { Ray(f.spell) } else { Tail(f.spell) };
    }
    f.ray.a = f.points[0].at;
    f.ray.b = f.points[f.points.len() - 1].at;
    f.ray.born = m.tick.max(0) as u32;
    Some(f)
}

fn lulls(old: &[Lull], new: &[Lull], m: Moment) -> Vec<Lull> {
    let key = |l: &Lull| (l.stage, l.owner, l.spell, l.start);
    let find = |all: &[Lull], l: &Lull| all.iter().find(|o| key(o) == key(l)).copied();
    let there = new.iter().filter(|l| !m.later(l.start)).map(|l| {
        let mut l = *l;
        l.ended = l.ended.filter(|&t| !m.later(t));
        if let Some(o) = find(old, &l)
            && o.at.distance(l.at) < m.jump()
        {
            l.at = o.at.lerp(l.at, m.part);
            l.palm = o.palm.lerp(l.palm, m.part);
            l.radius = m.mix(o.radius, l.radius);
        }
        l
    });
    // A bolt stays in the hand until it flies.
    let fired = old.iter().filter(|l| {
        l.stage == Stage::Gather
            && l.ended.is_none()
            && m.later(l.start.saturating_add(l.full))
            && find(new, l).is_none()
    });
    there.chain(fired.copied()).collect()
}

impl Sights {
    /// Those of some owners. Frost on the ground belongs to nobody.
    pub fn only(&self, mine: impl Fn(Option<usize>) -> bool) -> Self {
        fn pick<T: Clone>(all: &[T], keep: impl Fn(&T) -> bool) -> Vec<T> {
            all.iter().filter(|x| keep(x)).cloned().collect()
        }
        let of = |id: usize| mine(Some(id));
        Self {
            cues: pick(&self.cues, |x| of(x.owner)),
            arrows: pick(&self.arrows, |x| of(x.owner)),
            missiles: pick(&self.missiles, |x| of(x.owner)),
            cries: pick(&self.cries, |x| of(x.by)),
            effects: pick(&self.effects, |x| of(x.owner)),
            beams: pick(&self.beams, |x| of(x.1.owner)),
            streams: pick(&self.streams, |x| of(x.owner)),
            discharges: pick(&self.discharges, |x| of(x.ray.owner)),
            fire: pick(&self.fire, |x| of(x.ray.owner)),
            grains: pick(&self.grains, |x| of(x.owner)),
            flows: pick(&self.flows, |x| of(x.ray.owner)),
            frost: pick(&self.frost, |_| mine(None)),
            lulls: pick(&self.lulls, |x| of(x.owner)),
            cover: pick(&self.cover, |x| of(x.wave.owner)),
        }
    }

    pub fn between(old: &Self, new: &Self, m: Moment) -> Self {
        let free = |all: &[Effect]| -> Vec<Effect> {
            all.iter().filter(|e| !streams(e)).copied().collect()
        };
        let mut all = effects(&free(&old.effects), &free(&new.effects), m);
        let mut flows = vec![];
        for f in &new.flows {
            let Some(shown) = flow(&old.flows, f, m) else {
                continue;
            };
            // The same ray stands among the effects, with what it met.
            let ray = new.effects.iter().find(|e| {
                (e.kind, e.owner, e.hand, e.a) == (f.ray.kind, f.ray.owner, f.ray.hand, f.ray.a)
            });
            if let Some(&e) = ray {
                let r = shown.ray;
                all.push(Effect {
                    kind: r.kind,
                    a: r.a,
                    b: r.b,
                    original_end: r.b,
                    born: r.born,
                    ..e
                });
            }
            flows.push(shown);
        }
        Self {
            cues: cues(&old.cues, &new.cues, m),
            arrows: arrows(&old.arrows, &new.arrows, m),
            missiles: missiles(&old.missiles, &new.missiles, m),
            cries: new
                .cries
                .iter()
                .filter_map(|c| {
                    let age = m.count(None, c.age)?;
                    Some(beasts::Shout { age, ..*c })
                })
                .collect(),
            effects: all,
            beams: (new.beams.iter().filter(|b| !m.later(b.0 + 1)))
                .copied()
                .collect(),
            streams: (new.streams.iter().filter(|e| !m.later(e.born + 1)))
                .copied()
                .collect(),
            discharges: new
                .discharges
                .iter()
                .filter(|d| !m.later(d.start))
                .map(|d| Discharge {
                    last: m.last(d.last),
                    ..*d
                })
                .collect(),
            fire: new.fire.iter().filter_map(|p| flame(p, m)).collect(),
            grains: grains(&old.grains, &new.grains, m),
            flows,
            frost: new
                .frost
                .iter()
                .filter(|f| !m.later(f.born))
                .map(|f| Frost {
                    last: m.last(f.last),
                    ..*f
                })
                .collect(),
            lulls: lulls(&old.lulls, &new.lulls, m),
            cover: (new.cover.iter().filter(|c| !m.later(c.wave.born)))
                .copied()
                .collect(),
        }
    }

    /// Move it to a clock that runs ahead, so that every age stays right. A ward keeps to the time
    /// of its owner, also where somebody else's spell names it.
    fn delay(&mut self, ticks: u32, of: impl Fn(usize) -> u32) {
        let shift = |e: &mut Effect| {
            if e.born != 0 {
                e.born += of(e.owner);
            }
            if let Some((owner, born)) = &mut e.struck
                && *born != 0
            {
                *born += of(*owner);
            }
        };
        self.effects.iter_mut().for_each(shift);
        self.streams.iter_mut().for_each(shift);
        for (tick, e) in &mut self.beams {
            *tick += ticks;
            shift(e);
        }
        for d in &mut self.discharges {
            shift(&mut d.ray);
            d.start += ticks;
            d.last += ticks;
        }
        for p in &mut self.fire {
            shift(&mut p.ray);
            p.surface.iter_mut().for_each(shift);
            p.stopped.iter_mut().for_each(|t| *t += ticks);
        }
        for g in &mut self.grains {
            g.born += ticks;
            g.end.iter_mut().for_each(|e| e.0 += ticks);
            g.loose.iter_mut().for_each(|t| *t += ticks);
        }
        for f in &mut self.flows {
            shift(&mut f.ray);
            f.points.iter_mut().for_each(|p| p.born += ticks as f32);
        }
        for f in &mut self.frost {
            f.born += ticks;
            f.last += ticks;
        }
        for l in &mut self.lulls {
            l.start += ticks;
            l.ended.iter_mut().for_each(|t| *t += ticks);
        }
        for c in &mut self.cover {
            shift(&mut c.wave);
            shift(&mut c.ward);
        }
    }

    pub fn join(&mut self, other: Self) {
        self.cues.extend(other.cues);
        self.arrows.extend(other.arrows);
        self.missiles.extend(other.missiles);
        self.cries.extend(other.cries);
        self.effects.extend(other.effects);
        self.beams.extend(other.beams);
        self.streams.extend(other.streams);
        self.discharges.extend(other.discharges);
        self.fire.extend(other.fire);
        self.grains.extend(other.grains);
        self.flows.extend(other.flows);
        self.frost.extend(other.frost);
        self.lulls.extend(other.lulls);
        self.cover.extend(other.cover);
    }

    pub fn put(self, s: &mut Snapshot) {
        let p = s.play.as_mut().unwrap();
        p.cues = self.cues;
        p.arrows = self.arrows;
        p.missiles = self.missiles;
        p.cries = self.cries;
        s.effects = self.effects;
        s.beam_history = self.beams;
        s.stream_history = self.streams;
        s.discharges = self.discharges;
        s.fire_history = self.fire;
        s.grains = self.grains;
        s.flows = self.flows;
        s.frost = self.frost;
        s.lulls = self.lulls;
        s.cover = self.cover;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(s: &Snapshot) -> Sights {
        let p = s.play.as_ref().unwrap();
        Sights {
            cues: p.cues.clone(),
            arrows: p.arrows.clone(),
            missiles: p.missiles.clone(),
            cries: p.cries.clone(),
            effects: s.effects.clone(),
            beams: s.beam_history.clone(),
            streams: s.stream_history.clone(),
            discharges: s.discharges.clone(),
            fire: s.fire_history.clone(),
            grains: s.grains.clone(),
            flows: s.flows.clone(),
            frost: s.frost.clone(),
            lulls: s.lulls.clone(),
            cover: s.cover.clone(),
        }
    }

    /// One picture of three is enough to show every tick as the world had it.
    #[test]
    fn every_tick_between_two_pictures_looks_like_the_world_did() {
        use Action::*;
        let all = [
            Fire, Beam, Ice, Orb, Spark, Inferno, Lance, Nova, Chain, Shield,
        ]
        .map(Cast);
        for action in all.into_iter().chain([Sword, Bow]) {
            let mut s = Server::grounds(35);
            let (actors, play) = s.stage();
            play.items.clear();
            play.fighters[0].endless = true;
            let (from, foe) = (vec2(-0.6, 0.6), vec2(3.4, 0.6));
            for (i, a) in actors.iter_mut().enumerate().take(6).skip(1) {
                a.at = vec2(-26., 10. + i as f32);
            }
            actors[0].at = from;
            actors[1].at = if action == Sword {
                from + Vec2::X * 1.3
            } else {
                foe
            };
            if action == Sword {
                s.equip(0, "A01");
            } else if action == Bow {
                s.equip(0, "B01");
                s.equip(0, "K01");
            }
            let mut world = vec![s.snapshot().clone()];
            for t in 0..150u32 {
                let turn = if t < 60 { 0. } else { (t - 60) as f32 * 0.03 };
                let aim = from + Vec2::from_angle(turn) * 4.;
                let held = match action {
                    Cast(Fire | Beam | Ice | Shield) => t < 100,
                    Bow => t % 60 < 40,
                    _ => t % 50 < 40,
                };
                s.play_step([
                    Pad {
                        aim,
                        ground: aim,
                        action: held.then_some(action),
                        power: 3,
                        ..Pad::default()
                    },
                    Pad::default(),
                ]);
                world.push(s.snapshot().clone());
            }
            let (mut far, mut missing, mut extra, mut n) = (0f32, 0, 0, 0);
            for k in 0..150 {
                let (a, b) = (k / 3 * 3, k / 3 * 3 + 3);
                let truth = seen(&world[k]);
                let m = Moment::new(world[a].tick, world[b].tick, world[k].tick);
                let shown = Sights::between(&seen(&world[a]), &seen(&world[b]), m);
                let mut pair = |x: Vec<(String, Vec2)>, y: Vec<(String, Vec2)>| {
                    n += x.len();
                    extra += y.iter().filter(|q| !x.iter().any(|p| p.0 == q.0)).count();
                    for (key, at) in x {
                        let same = y.iter().filter(|q| q.0 == key);
                        match same.map(|q| q.1.distance(at)).min_by(f32::total_cmp) {
                            Some(d) => far = far.max(d),
                            None => missing += 1,
                        }
                    }
                };
                let cues = |s: &Sights| {
                    s.cues
                        .iter()
                        .filter(|c| c.age < 48)
                        .map(|c| {
                            (
                                format!(
                                    "{:?} {} {} {} {}",
                                    c.kind, c.owner, c.age, c.elapsed, c.impact_age
                                ),
                                c.at,
                            )
                        })
                        .collect()
                };
                pair(cues(&truth), cues(&shown));
                let fire = |s: &Sights| {
                    s.fire
                        .iter()
                        .map(|f| {
                            (
                                format!("fire {} {:?} {:?}", f.ray.born, f.stopped, f.target),
                                f.ray.b,
                            )
                        })
                        .collect()
                };
                pair(fire(&truth), fire(&shown));
                let shots = |s: &Sights| {
                    s.effects
                        .iter()
                        .filter(|e| !renewed(e))
                        .map(|e| (format!("{:?} {} {:.2}", e.kind, e.owner, e.age), e.a))
                        .collect()
                };
                pair(shots(&truth), shots(&shown));
                let rays = |s: &Sights| {
                    s.effects
                        .iter()
                        .filter(|e| renewed(e))
                        .map(|e| (format!("{:?}", e.kind), e.b))
                        .collect()
                };
                pair(rays(&truth), rays(&shown));
                let flows = |s: &Sights| {
                    s.flows
                        .iter()
                        .map(|f| (format!("flow {:?} {}", f.spell, f.held), f.at(0.5)))
                        .collect()
                };
                pair(flows(&truth), flows(&shown));
                let ends = |s: &Sights| {
                    s.grains
                        .iter()
                        .filter(|g| g.end.is_none())
                        .map(|g| {
                            (
                                format!("grain {} {:?} {:?}", g.born, g.end.map(|e| e.0), g.loose),
                                Vec2::X * g.age,
                            )
                        })
                        .collect()
                };
                pair(ends(&truth), ends(&shown));
                let arrows = |s: &Sights| {
                    s.arrows
                        .iter()
                        .map(|a| {
                            (
                                format!("arrow {} {}", a.age, a.rest.is_some()),
                                glam::Vec3Swizzles::xz(a.at),
                            )
                        })
                        .collect()
                };
                pair(arrows(&truth), arrows(&shown));
                let arm = |i: usize| world[i].play.as_ref().unwrap().fighters[0].gesture;
                let (x, y) = (arm(k), m.hand(arm(a), arm(b)));
                if x.release < 14 && y.release < 14 {
                    let key = |h: Hand| format!("arm {:?} {} {}", h.action, h.age, h.release);
                    pair(vec![(key(x), Vec2::ZERO)], vec![(key(y), Vec2::ZERO)]);
                }
            }
            println!("{action:?}: {n} far {far:.3} missing {missing} extra {extra}");
            assert!(n > 100 && missing * 20 < n && extra * 20 < n, "{action:?}");
            // Lightning strikes anew every tick.
            assert!(far < 0.7 || action == Cast(Chain), "{action:?} {far}");
        }
    }

    /// Two bodies, each in its own time, from the first picture on.
    #[test]
    fn a_ward_and_what_strikes_it_belong_together() {
        use Action::*;
        let mut cuts = 0;
        // At 6 every second picture is lost.
        for (spell, step) in [Fire, Beam, Ice, Orb, Spark, Lance, Nova, Chain]
            .into_iter()
            .flat_map(|s| [(s, 3), (s, 6)])
        {
            let mut s = Server::grounds(35);
            let (actors, play) = s.stage();
            play.items.clear();
            play.fighters[0].endless = true;
            play.fighters[1].endless = true;
            for (i, a) in actors.iter_mut().enumerate().take(6).skip(2) {
                a.at = vec2(-26., 10. + i as f32);
            }
            let (from, foe) = (vec2(-0.6, 0.6), vec2(1.8, 0.6));
            (actors[0].at, actors[1].at) = (from, foe);
            let pad = |aim, action| Pad {
                aim,
                ground: aim,
                action,
                power: 3,
                ..Pad::default()
            };
            let mut world = vec![s.snapshot().clone()];
            for t in 0..150u32 {
                let (cast, ward) = (t % 50 < 40, t % 47 < 37);
                s.play_step([
                    pad(foe, cast.then_some(Cast(spell))),
                    pad(from, ward.then_some(Cast(Shield))),
                ]);
                world.push(s.snapshot().clone());
            }
            let first = world[0].tick;
            let all: Vec<_> = world
                .iter()
                .step_by(step)
                .map(|s| (s.tick, seen(s)))
                .collect();
            let names = |s: &Sights, by: usize, w: &Effect| {
                let hits = |e: &Effect| e.owner == by && e.struck == Some((w.owner, w.born));
                s.effects.iter().any(hits) || s.fire.iter().any(|f| hits(&f.ray))
            };
            let is_ward = |e: &&Effect| matches!(e.kind, Ward(_));
            let mut met = 0;
            for (end, len, me) in (0..all.len())
                .flat_map(|e| [1, 2, 8].map(|n| (e, n)))
                .flat_map(|(e, n)| [0, 1].map(|me| (e, n, me)))
            {
                let history: Vec<_> = all[(end + 1usize).saturating_sub(len)..=end]
                    .iter()
                    .map(|(t, s)| (*t, s))
                    .collect();
                let latest = history[history.len() - 1].0;
                for tick in latest..=latest + 6 {
                    let shown = sights(&history, tick, |id| id == me, (3, 6));
                    let place = format!("{spell:?} {step} {len} {me} {latest} {tick}");
                    let born = (shown.effects.iter().map(|e| e.born))
                        .chain(shown.cover.iter().map(|c| c.wave.born))
                        .chain(shown.fire.iter().map(|f| f.ray.born))
                        .chain(shown.fire.iter().filter_map(|f| f.stopped))
                        .chain(shown.discharges.iter().map(|d| d.last))
                        .chain(shown.grains.iter().map(|g| g.born))
                        .chain(shown.beams.iter().map(|b| b.0))
                        .max();
                    assert!(born.is_none_or(|t| t <= tick), "{place}: {born:?}");
                    for e in shown.effects.iter().filter(|e| heir(e)) {
                        let twice = |o: &&Effect| {
                            matches!(o.kind, Ward(_) | Shot(Lance))
                                && (o.owner, o.born) == (e.owner, e.born)
                        };
                        assert!(!shown.effects.iter().any(|o| twice(&o)), "{place}");
                    }
                    let then = |id: usize| {
                        let back = if id == me { 3 } else { 6 };
                        (tick - back.min(tick)).max(history[0].0).min(latest)
                    };
                    let at = |tick: u32| seen(&world[(tick - first) as usize]);
                    let (wards, spells) = (at(then(1)), at(then(0)));
                    let truth = wards.effects.iter().find(is_ward);
                    let mine = shown.effects.iter().find(is_ward);
                    if let (Some(truth), Some(mine)) = (truth, mine) {
                        // When it starts or ends between two pictures, the tick is a guess.
                        for by in [0, 1] {
                            let before = history.iter().rfind(|h| h.0 <= then(by));
                            let after = history.iter().find(|h| h.0 >= then(by));
                            if [before, after]
                                .iter()
                                .all(|h| names(h.unwrap().1, by, truth))
                            {
                                met += 1;
                                assert!(names(&shown, by, mine), "{place}");
                            }
                        }
                        for _ in (spells.cover.iter()).filter(|c| c.ward.born == truth.born) {
                            cuts += 1;
                            assert!(
                                shown.cover.iter().any(|c| c.ward.born == mine.born),
                                "{place}"
                            );
                        }
                    }
                    let live = |s: &Sights, t: u32| s.discharges.iter().any(|d| d.last == t);
                    if spell == Chain && live(&spells, then(0)) && then(0) == latest {
                        assert!(live(&shown, tick), "{place}");
                    }
                }
            }
            assert!(met > 50 || spell == Nova, "{spell:?} {step} {met}");
        }
        assert!(cuts > 100);
    }
}
