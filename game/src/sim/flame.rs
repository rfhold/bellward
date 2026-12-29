use super::*;

const REACH: f32 = 8.85;
pub(super) const STEP: f32 = 0.58;

pub(super) fn capture(
    state: &Snapshot,
    owner: usize,
    cmd: Command,
    lock: Option<usize>,
) -> Option<usize> {
    let (origin, lift) = (state.actors[owner].at, state.actors[owner].lift);
    let dir = (cmd.aim - origin).normalize_or_zero();
    let reach = match cmd.spell {
        Fire | Breath => REACH + 0.85,
        Spark => 29.,
        _ => 15.,
    };
    let mut limit = reach;
    for &w in &state.effects {
        if matches!(w.kind, Ward(_))
            && w.owner != owner
            && let Some((d, _)) = ward_hit(origin, dir, lift, w)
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
        let pad = if !matches!(cmd.spell, Fire | Breath) {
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
                && ward_hit(origin, delta.normalize_or_zero(), lift, w)
                    .is_some_and(|(t, _)| t < delta.length())
        }) {
            continue;
        }
        limit = along - p.radius();
        candidate = Some(j);
    }
    candidate
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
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
        wards: &Wards,
        others: &Others,
        tick: u32,
        land: Option<&land::Land>,
    ) -> Option<(usize, Vec2, Vec2)> {
        let mut doused = None;
        let v = &mut self.ray;
        if self.fanned.is_some() {
            self.dir = (self.dir + self.drift).normalize_or(self.dir);
            self.drift *= 0.82;
        }
        let from = v.b;
        let ground = &crate::terrain::TERRAIN;
        let lift = ground.follow(v.a, v.lift, from);
        let mut run = STEP.min(REACH - v.flight);
        let mut normal = None;
        // The flame widens as it flies, and what it touches grows with it.
        let wide = 2.2 + girth(v.stack, flow::flame_pad(v.flight));
        for j in land::around(land, actors.len(), from, from + self.dir * run, wide) {
            let q = &actors[j];
            // It burns right on the face of a rock.
            let pad = if land.is_some() && q.kind != Body::Rock {
                flow::flame_pad(v.flight)
            } else {
                0.
            };
            if j != v.owner
                && q.hp > 0.
                && solid::even(land.and_then(|l| l.solid), q.at, q.lift, from, lift)
                && (land.is_none() || (q.at - from).dot(self.dir) - q.radius() <= REACH - v.flight)
                && let Some(t) = land::wide_ray(
                    land,
                    j,
                    q,
                    from,
                    self.dir,
                    q.radius() + pad,
                    girth(v.stack, pad).min(v.flight),
                    v.flight,
                )
                && t <= run
            {
                self.target = Some(j);
                run = t;
            }
        }
        for &w in wards.along(from, from + self.dir * run, 0.) {
            if w.owner != v.owner
                && let Some((t, n)) = ward_hit(from, self.dir, lift, w)
                && t <= run
            {
                self.target = None;
                self.surface = Some(w);
                run = t;
                normal = Some(if n.dot(self.dir) > 0. { -n } else { n });
            }
        }
        let mut walled = false;
        if let Some(solid) = land.and_then(|l| l.solid)
            && let Some((t, _)) = solid.reach(from, self.dir, run, lift)
        {
            (run, walled) = (t, true);
            (self.target, self.surface, normal) = (None, None, None);
        }
        let end = from + self.dir * run;
        let mut close = vec![];
        others.near.find(from, end, 1.5, &mut close);
        for (k, line) in close.into_iter().map(|k| others.all[k]) {
            let g = &mut effects[k];
            if land.is_some() && g.owner == v.owner
                || !level(ground.over(g.a, g.lift), ground.over(v.a, v.lift))
            {
                continue;
            }
            let counter = land.is_some() && matches!(g.kind, Ray(Ice) | Tail(Ice));
            let at = if counter {
                match line {
                    Some(f) if f.bend() >= 0.12 => f.meet(from, end, 0.56),
                    _ => meeting(v.a, end, g.a, g.b, 0.56),
                }
                .filter(|p| (*p - from).dot(self.dir) >= -0.001)
            } else {
                crossing(from, end, g.a, g.b)
            };
            if run > 0.0001
                && let Some(at) = at
            {
                if matches!(g.kind, Ray(Ice) | Tail(Ice)) {
                    self.quenched = true;
                    self.target = None;
                    self.surface = None;
                    normal = None;
                    run = (at - from).dot(self.dir).clamp(0., run);
                    if self.active {
                        if counter {
                            doused = Some((g.owner, g.a, at));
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
        } else if walled {
            v.height = WALL_CONTACT;
        }
        v.flight += run;
        v.original_end = v.b;
        v.ward_normal = normal;
        v.struck = self.surface.map(|w| (w.owner, w.born));
        if self.target.is_some()
            || self.surface.is_some()
            || self.quenched
            || walled
            || v.flight >= REACH - 0.001
        {
            self.stopped = Some(tick);
        }
        v.power = if self.quenched {
            0.85
        } else if self.fanned.is_some() {
            1.55
        } else if self.target.is_some() || self.surface.is_some() || walled {
            1.
        } else {
            0.8
        };
        doused
    }
}
/// Ice and gathered wind that a flame can meet: its place in the effects, and the bent line of ice.
struct Others<'a> {
    all: Vec<(usize, Option<&'a Flow>)>,
    near: Near,
}
impl<'a> Others<'a> {
    fn of(effects: &[Effect], flows: &'a [Flow]) -> Self {
        let streams = effects.iter().enumerate();
        let all: Vec<_> = streams
            .filter(|(_, g)| matches!(g.kind, Ray(Ice | Push) | Tail(Ice)))
            .map(|(k, g)| {
                let line = flows.iter().filter(|_| g.kind != Ray(Push));
                let mut line =
                    line.filter(|f| f.spell == Ice && f.source == g.owner && f.points[0].at == g.a);
                (k, line.next())
            })
            .collect();
        let frame = |(i, (k, line)): (usize, &(usize, Option<&Flow>))| {
            let g = &effects[*k];
            let (low, high) = line.map_or((g.a, g.b), Flow::frame);
            (i, low.min(g.a).min(g.b), high.max(g.a).max(g.b))
        };
        let mut near = Near::default();
        if !all.is_empty() {
            near.fill(all.iter().enumerate().map(frame));
        }
        Self { all, near }
    }
}
impl Server {
    pub(super) fn advance_fire(&mut self) {
        let s = &mut self.state;
        let tick = s.tick;
        let playing = s.play.is_some();
        let mut doused = vec![];
        s.fire_history
            .retain(|f| f.stopped.is_none_or(|t| tick - t < 42));
        let wards = Wards::of(&s.effects);
        let others = Others::of(&s.effects, &s.flows);
        // The flames of each caster side by side.
        let flying = s.fire_history.iter().enumerate();
        let flying = flying.filter(|(_, f)| f.stopped.is_none());
        let mut flying: Vec<_> = flying.map(|(k, f)| (f.ray.owner, k)).collect();
        flying.sort_unstable();
        let mut rest = &flying[..];
        for (i, tr) in self.triggers.iter_mut().enumerate() {
            let (mine, more) = rest.split_at(rest.iter().take_while(|f| f.0 == i).count());
            rest = more;
            let held = matches!(tr.active, Some(Fire | Breath));
            let mut first = None;
            let mut steam = None;
            let mut wind: Option<(Vec2, f32)> = None;
            let mut landed = None;
            let mut barrier = None;
            // In the training grounds every flame burns what it touches, one per body and tick.
            let mut burned: Vec<(Contact, Effect)> = vec![];
            for &(_, k) in mine {
                let f = &mut s.fire_history[k];
                f.active &= held;
                let met = f.advance(
                    &s.actors,
                    &mut s.effects,
                    &wards,
                    &others,
                    tick,
                    s.play.as_ref().map(|p| &p.land),
                );
                doused.extend(met);
                if !f.active && !playing {
                    continue;
                }
                first.get_or_insert(f.ray);
                if f.quenched {
                    steam = Some(f.ray)
                }
                if let Some(at) = f.fanned {
                    wind = Some((at, crate::terrain::TERRAIN.follow(f.ray.a, f.ray.lift, at)))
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
                    f.ray.direct = if slot == 1 { None } else { f.target };
                    if playing && !burned.iter().any(|b| b.0 == c) {
                        burned.push((c, f.ray));
                    }
                    if slot == 1 {
                        barrier = Some((c, f.ray));
                    } else if landed.is_none()
                        || f.target.is_some_and(|j| s.actors[j].kind.living())
                    {
                        f.ray.direct = f.target;
                        landed = Some((c, f.ray));
                    }
                }
            }
            if playing {
                for (_, ray) in &mut burned {
                    if !held && let Ray(spell) = ray.kind {
                        ray.kind = Tail(spell);
                    }
                    s.effects.push(*ray);
                }
            }
            if !held && !playing {
                continue;
            }
            // Multiple portions may arrive together. Apply at most one damage tick per caster.
            tr.contacts[0] = landed.map(|(c, v)| (c, v.contact_ticks));
            tr.contacts[1] = barrier.map(|(c, v)| (c, v.contact_ticks));
            if let Some((_, ray)) = barrier.filter(|_| !playing) {
                s.effects.push(ray);
            }
            if let Some(v) = steam {
                if s.play.is_some() {
                    if !s.effects.iter().any(|w| {
                        matches!(w.kind, Steam) && w.age < 0.048 && w.a.distance(v.b) < 0.35
                    }) {
                        let mut mist =
                            Effect::new(Steam, i, v.b, (v.b - v.a).normalize_or(Vec2::X), 0.52)
                                .stacked(v.stack)
                                .on(crate::terrain::TERRAIN.follow(v.a, v.lift, v.b));
                        mist.born = tick;
                        s.effects.push(mist);
                    }
                } else {
                    s.effects.push(Effect::new(Steam, i, v.b, Vec2::X, DT));
                }
            } else if let Some((at, lift)) = wind {
                s.effects
                    .push(Effect::new(Flare, i, at, Vec2::X, DT).on(lift));
            }
            let landed = landed.filter(|_| !playing);
            if playing && (!burned.is_empty() || !held && steam.is_none()) {
                continue;
            }
            if let Some(mut ray) = landed
                .map(|(_, v)| v)
                .or(steam)
                .or(first.filter(|_| barrier.is_none()))
            {
                if !held && let Ray(spell) = ray.kind {
                    ray.kind = Tail(spell);
                }
                s.effects.push(ray);
            }
        }
        for (owner, a, at) in doused {
            flow::quench(s, owner, a, at);
        }
    }
}
