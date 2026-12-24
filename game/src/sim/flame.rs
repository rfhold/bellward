use super::*;

const REACH: f32 = 8.85;
const STEP: f32 = 0.58;

pub(super) fn capture(
    state: &Snapshot,
    owner: usize,
    cmd: Command,
    lock: Option<usize>,
) -> Option<usize> {
    let origin = state.actors[owner].at;
    let dir = (cmd.aim - origin).normalize_or_zero();
    let reach = match cmd.spell {
        Fire => REACH + 0.85,
        Spark => 29.,
        _ => 15.,
    };
    let mut limit = reach;
    for &w in &state.effects {
        if matches!(w.kind, Ward(_))
            && w.owner != owner
            && let Some((d, _)) = ward_hit(origin, dir, w)
        {
            limit = limit.min(d);
        }
    }
    let mut candidate = None;
    for (j, p) in state.actors.iter().enumerate() {
        let delta = p.at - origin;
        let along = delta.dot(dir);
        if j == owner || p.hp <= 0. || along <= 0. || along - p.radius() >= limit {
            continue;
        }
        let held = lock == Some(j);
        let pad = if cmd.spell != Fire {
            0.18
        } else if held {
            0.98
        } else {
            0.59
        };
        let width = (p.radius() + pad).min(along * if held { 0.29 } else { 0.19 } + 0.12);
        if delta.perp_dot(dir).abs() > width {
            continue;
        }
        // Keep the cursor free to sweep over a barrier instead of tracking its occupant.
        if state.effects.iter().any(|&w| {
            matches!(w.kind, Ward(_))
                && w.owner != owner
                && ward_hit(origin, delta.normalize_or_zero(), w)
                    .is_some_and(|(t, _)| t < delta.length())
        }) {
            continue;
        }
        limit = along - p.radius();
        candidate = Some(j);
    }
    candidate
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Parcel {
    pub ray: Effect,
    pub dir: Vec2,
    pub surface: Option<Effect>,
    pub target: Option<usize>,
    pub stopped: Option<u32>,
    pub quenched: bool,
    pub fanned: Option<Vec2>,
    drift: Vec2,
    active: bool,
}
impl Parcel {
    pub(super) fn launch(owner: usize, at: Vec2, dir: Vec2, tick: u32) -> Self {
        let mut ray = Effect::new(Ray(Fire), owner, at, at, DT);
        ray.born = tick;
        Self {
            ray,
            dir,
            surface: None,
            target: None,
            stopped: None,
            quenched: false,
            fanned: None,
            drift: Vec2::ZERO,
            active: true,
        }
    }
    fn advance(
        &mut self,
        actors: &[Actor],
        effects: &mut [Effect],
        tick: u32,
        land: Option<&land::Land>,
    ) {
        let v = &mut self.ray;
        if self.fanned.is_some() {
            self.dir = (self.dir + self.drift).normalize_or(self.dir);
            self.drift *= 0.82;
        }
        let from = v.b;
        let mut run = STEP.min(REACH - v.flight);
        let mut normal = None;
        for (j, q) in actors.iter().enumerate() {
            if j != v.owner
                && q.hp > 0.
                && let Some(t) = land::wide_ray(
                    land,
                    j,
                    q,
                    from,
                    self.dir,
                    q.radius(),
                    girth(v.stack, 0.).min(v.flight),
                    v.flight,
                )
                && t <= run
            {
                self.target = Some(j);
                run = t;
            }
        }
        for &w in effects.iter() {
            if matches!(w.kind, Ward(_))
                && w.owner != v.owner
                && let Some((t, n)) = ward_hit(from, self.dir, w)
                && t <= run
            {
                self.target = None;
                self.surface = Some(w);
                run = t;
                normal = Some(if n.dot(self.dir) > 0. { -n } else { n });
            }
        }
        let end = from + self.dir * run;
        for g in effects {
            if !matches!(g.kind, Ray(Ice | Push)) || land.is_some() && g.owner == v.owner {
                continue;
            }
            let counter = land.is_some() && matches!(g.kind, Ray(Ice));
            let at = if counter {
                meeting(v.a, end, g.a, g.b, 0.56).filter(|p| (*p - from).dot(self.dir) >= -0.001)
            } else {
                crossing(from, end, g.a, g.b)
            };
            if run > 0.0001
                && let Some(at) = at
            {
                if matches!(g.kind, Ray(Ice)) {
                    self.quenched = true;
                    self.target = None;
                    self.surface = None;
                    normal = None;
                    run = (at - from).dot(self.dir).clamp(0., run);
                    if self.active {
                        if counter {
                            g.stop_at(at, 1.12);
                            v.stop_at(at, 1.12);
                        } else {
                            g.b = from + self.dir * run;
                            g.quenched = true;
                        }
                    }
                    break;
                }
                if self.fanned.is_none() {
                    self.fanned = Some(at);
                    self.drift = (g.b - g.a).normalize_or_zero() * 0.062;
                }
            }
        }
        if !v.quenched {
            v.b = from + self.dir * run;
        }
        if land.is_some() && self.target.is_some_and(|j| actors[j].kind == Body::Rock) {
            v.height = land::ROCK_CONTACT;
        }
        v.flight += run;
        v.original_end = v.b;
        v.ward_normal = normal;
        v.struck = self.surface.map(|w| (w.owner, w.born));
        if self.target.is_some()
            || self.surface.is_some()
            || self.quenched
            || v.flight >= REACH - 0.001
        {
            self.stopped = Some(tick);
        }
        v.power = if self.quenched {
            0.85
        } else if self.fanned.is_some() {
            1.55
        } else if self.target.is_some() || self.surface.is_some() {
            1.
        } else {
            0.8
        };
    }
}
impl Server {
    pub(super) fn advance_fire(&mut self) {
        let s = &mut self.state;
        let tick = s.tick;
        s.fire_history
            .retain(|f| f.stopped.is_none_or(|t| tick - t < 37));
        for (i, tr) in self.triggers.iter_mut().enumerate() {
            let held = tr.active == Some(Fire);
            let mut first = None;
            let mut steam = None;
            let mut wind = None;
            let mut landed = None;
            let mut barrier = None;
            for f in s
                .fire_history
                .iter_mut()
                .filter(|f| f.ray.owner == i && f.stopped.is_none())
            {
                f.active &= held;
                f.advance(
                    &s.actors,
                    &mut s.effects,
                    tick,
                    s.play.as_ref().map(|p| &p.land),
                );
                if !f.active {
                    continue;
                }
                first.get_or_insert(f.ray);
                if f.quenched {
                    steam = Some(f.ray)
                }
                if let Some(at) = f.fanned {
                    wind = Some(at)
                }
                if let Some(c) = f.target.map(Contact::Actor).or_else(|| {
                    f.surface.and_then(|w| match w.kind {
                        Ward(spell) => Some(Contact::Ward(w.owner, spell)),
                        _ => None,
                    })
                }) {
                    let slot = usize::from(f.surface.is_some());
                    f.ray.contact_ticks = match tr.contacts[slot] {
                        Some((prev, count)) if prev == c => count + 1,
                        _ => 1,
                    };
                    if slot == 1 {
                        barrier = Some((c, f.ray));
                    } else if landed.is_none()
                        || f.target.is_some_and(|j| s.actors[j].kind == Body::Person)
                    {
                        f.ray.direct = f.target;
                        landed = Some((c, f.ray));
                    }
                }
            }
            if !held {
                continue;
            }
            // Multiple portions may arrive together. Apply at most one damage tick per caster.
            tr.contacts[0] = landed.map(|(c, v)| (c, v.contact_ticks));
            tr.contacts[1] = barrier.map(|(c, v)| (c, v.contact_ticks));
            if let Some((_, ray)) = barrier {
                s.effects.push(ray);
            }
            if let Some(v) = steam {
                if s.play.is_some() {
                    if !s.effects.iter().any(|w| {
                        matches!(w.kind, Steam) && w.age < 0.048 && w.a.distance(v.b) < 0.35
                    }) {
                        let mut mist =
                            Effect::new(Steam, i, v.b, (v.b - v.a).normalize_or(Vec2::X), 0.52)
                                .stacked(v.stack);
                        mist.born = tick;
                        s.effects.push(mist);
                    }
                } else {
                    s.effects.push(Effect::new(Steam, i, v.b, Vec2::X, DT));
                }
            } else if let Some(at) = wind {
                s.effects.push(Effect::new(Flare, i, at, Vec2::X, DT));
            }
            if let Some(ray) = landed
                .map(|(_, v)| v)
                .or(steam)
                .or(first.filter(|_| barrier.is_none()))
            {
                s.effects.push(ray);
            }
        }
    }
}
