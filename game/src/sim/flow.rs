//! Matter thrown by a held Beam or Ice in the training grounds.
//!
//! Each tick the hand throws one grain where it aims. The grain keeps that path for good. Grains
//! thrown one after another form a flow, and its bent line is used both to hit and to draw.
use super::*;

/// Ticks the plasma takes from hand to full reach. Fewer bends it less, more makes it heavier.
pub const PLASMA_LIGHT: f32 = 10.;
pub const PLASMA_HEAVY: f32 = 17.;
pub const PLASMA_FLIGHT: f32 = 13.;
/// Ticks freezing breath takes to slow down at full reach.
pub const BREATH_FLIGHT: f32 = 26.;
const BREATH_REACH: f32 = 8.85;
/// Ticks a spent grain stays for drawing.
pub(crate) const PLASMA_LINGER: u32 = 16;
pub(crate) const BREATH_LINGER: u32 = 46;
/// Ticks frost stays on the ground, and the closest two patches may lie.
pub(crate) const FROST_TICKS: u32 = 270;
const FROST_GAP: f32 = 0.55;
/// Neighbouring grains further apart in angle than this no longer hang together.
const TEAR: f32 = 0.6;
/// How strongly neighbouring plasma pulls itself straight each tick. It never swings past the aim.
const COHESION: f32 = 0.3;
/// Speed that loose plasma keeps once no more pushes behind it.
const COAST: f32 = 0.32;
/// Share of its speed that loose plasma loses each tick until it coasts.
const SLACK: f32 = 0.13;
/// Points between two grains.
const FINE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum End {
    /// Flew its full reach.
    Spent,
    /// Stopped by a body or ward.
    Struck,
    /// Met another stream.
    Clash,
}
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Grain {
    pub owner: usize,
    pub spell: Spell,
    pub hand: usize,
    pub stack: u8,
    pub from: Vec2,
    /// Height of the floor it was thrown on.
    pub lift: f32,
    pub dir: Vec2,
    pub born: u32,
    /// Ticks of flight. Loose plasma flies slower.
    pub age: f32,
    /// Ticks to full reach.
    pub flight: f32,
    /// Tick, flight distance and reason of the end.
    pub end: Option<(u32, f32, End)>,
    /// Tick it lost touch with the hand.
    pub loose: Option<u32>,
    /// What stopped it.
    hit: Option<(Contact, Option<(Effect, Vec2)>)>,
}
impl Grain {
    /// Flight distance after some ticks.
    pub fn reach(&self, age: f32) -> f32 {
        let x = (age / self.flight).clamp(0., 1.);
        if self.spell == Beam {
            BEAM_REACH * x * (1.35 - 0.35 * x)
        } else {
            BREATH_REACH * x * (2. - x)
        }
    }
    /// Breath with nothing behind it hangs where it is.
    fn sags(&self, tick: u32) -> bool {
        self.spell == Ice && self.loose.is_some_and(|t| tick - t > 18)
    }
    /// Share of its first speed.
    fn pace(&self, tick: u32) -> f32 {
        match self.loose {
            Some(t) if self.spell == Beam => (1. - SLACK * (tick - t) as f32).max(COAST),
            Some(t) => (1. - 0.07 * (tick - t) as f32).max(0.12),
            None => 1.,
        }
    }
}
/// One place on a flow.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Point {
    pub at: Vec2,
    /// Distance flown since the hand.
    pub run: f32,
    /// Tick it was thrown, with a fraction between grains.
    pub born: f32,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Flow {
    pub spell: Spell,
    pub hand: usize,
    pub stack: u8,
    /// The caster. `ray.owner` differs once a guard has turned the beam.
    pub source: usize,
    pub held: bool,
    /// Ticks since it left the hand.
    pub loose: f32,
    /// The front still flies on.
    pub open: bool,
    /// Turned by a guard. Always straight.
    pub turned: bool,
    /// From the hand outward, at least two.
    pub points: Vec<Point>,
    pub ray: Effect,
    contact: Option<Contact>,
    ward: Option<Effect>,
}
impl Flow {
    pub fn length(&self) -> f32 {
        self.points
            .windows(2)
            .map(|w| w[0].at.distance(w[1].at))
            .sum()
    }
    /// How far the line leaves the straight one from end to end.
    pub fn bend(&self) -> f32 {
        let (a, b) = (self.points[0].at, self.points[self.points.len() - 1].at);
        let dir = (b - a).normalize_or(Vec2::X);
        self.points
            .iter()
            .map(|p| (p.at - a - dir * (p.at - a).dot(dir).clamp(0., a.distance(b))).length())
            .fold(0., f32::max)
    }
    /// The place at a share of the length.
    pub fn at(&self, u: f32) -> Vec2 {
        let mut left = self.length() * u;
        for w in self.points.windows(2) {
            let span = w[0].at.distance(w[1].at);
            if left <= span {
                return w[0].at.lerp(w[1].at, left / span.max(0.0001));
            }
            left -= span;
        }
        self.points[self.points.len() - 1].at
    }
    /// The corners of a box round it, wide enough that two which can meet overlap.
    pub(super) fn frame(&self) -> (Vec2, Vec2) {
        let all = self.points.iter().map(|p| p.at);
        let low = all.clone().fold(Vec2::MAX, Vec2::min);
        (low - 0.5, all.fold(low, Vec2::max) + 0.5)
    }
    fn heading(&self) -> Vec2 {
        let p = &self.points;
        let end = p[p.len() - 1].at;
        p.iter()
            .rev()
            .find(|q| q.at.distance(end) > 0.05)
            .map_or(Vec2::X, |q| (end - q.at).normalize_or(Vec2::X))
    }
    /// Where this line meets a straight one.
    pub(super) fn meet(&self, a: Vec2, b: Vec2, width: f32) -> Option<Vec2> {
        if self.bend() < 0.12 {
            let end = self.points[self.points.len() - 1].at;
            return meeting(self.points[0].at, end, a, b, width);
        }
        self.points
            .windows(2)
            .find_map(|w| crossing(w[0].at, w[1].at, a, b))
    }
    fn clash(&self, other: &Flow) -> Option<Vec2> {
        let q = &other.points;
        if other.bend() < 0.12 {
            return self.meet(q[0].at, q[q.len() - 1].at, 0.14);
        }
        self.points.windows(2).find_map(|w| {
            q.windows(2)
                .find_map(|v| crossing(w[0].at, w[1].at, v[0].at, v[1].at))
        })
    }
    /// End the line at a place on it. Returns the distance flown there.
    fn cut(&mut self, at: Vec2, height: f32) -> f32 {
        let near = |w: &[Point]| {
            let v = w[1].at - w[0].at;
            let t = ((at - w[0].at).dot(v) / v.length_squared().max(0.00001)).clamp(0., 1.);
            (t, (w[0].at + v * t).distance(at))
        };
        let (i, (t, _)) = self
            .points
            .windows(2)
            .map(near)
            .enumerate()
            .min_by(|a, b| a.1.1.total_cmp(&b.1.1))
            .unwrap();
        let (a, b) = (self.points[i], self.points[i + 1]);
        let mix = |x: f32, y: f32| x + (y - x) * t;
        let end = Point {
            at,
            run: mix(a.run, b.run),
            born: mix(a.born, b.born),
        };
        self.points.truncate(i + 1);
        self.points.push(end);
        self.contact = None;
        self.ward = None;
        self.open = false;
        self.ray.stop_at(at, height);
        end.run
    }
}
/// Ice left on the ground.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Frost {
    pub at: Vec2,
    pub lift: f32,
    pub born: u32,
    /// Last tick breath reached it.
    pub last: u32,
    pub amount: f32,
    pub stack: u8,
}

/// Extra half width of freezing breath, which spreads as it flies.
pub(super) fn breath_pad(flight: f32) -> f32 {
    0.02 + flame_pad(flight)
}
/// Extra half width of fire.
pub(super) fn flame_pad(flight: f32) -> f32 {
    (0.045 + 0.004 * flight) * flight
}

/// The first body, ward or wall on a short straight stretch.
fn obstacle(
    s: &Snapshot,
    wards: &Wards,
    spell: Spell,
    owner: usize,
    stack: u8,
    from: Vec2,
    lift: f32,
    dir: Vec2,
    len: f32,
    flight: f32,
) -> Option<(f32, Contact, Option<(Effect, Vec2)>)> {
    let play = s.play.as_ref()?;
    let mut near = len;
    let mut found = None;
    let wide = 2.2 + girth(stack, breath_pad(flight));
    for j in land::around(
        Some(&play.land),
        s.actors.len(),
        from,
        from + dir * len,
        wide,
    ) {
        let q = &s.actors[j];
        if j == owner
            || q.hp <= 0.
            || !super::solid::even(s.solid(), q.at, q.lift, from, lift)
            || spell == Beam && play.fighters.get(j).is_some_and(Fighter::evading)
        {
            continue;
        }
        let pad = if spell == Ice && q.kind != Body::Rock {
            breath_pad(flight)
        } else {
            0.
        };
        // Spreading widens the breath but does not make it longer.
        let ahead = (q.at - from).dot(dir) - q.radius();
        if spell == Ice && ahead > BREATH_REACH + 0.1 - flight {
            continue;
        }
        let radius = q.radius() + pad;
        let extra = girth(stack, pad);
        // A wide body can sit in the corner between two stretches.
        let beside = extra > 0.
            && (q.at - from).dot(dir) <= 0.
            && from.distance(q.at) < radius + extra.min(flight * 0.5);
        let hit = if beside {
            Some(0.)
        } else {
            land::wide_ray(Some(&play.land), j, q, from, dir, radius, extra, flight)
        };
        if let Some(t) = hit
            && t <= near
        {
            near = t;
            found = Some((t, Contact::Actor(j), None));
        }
    }
    for &w in wards.along(from, from + dir * len, 0.) {
        if let Ward(kind) = w.kind
            && w.owner != owner
            && let Some((t, n)) = ward_hit(from, dir, lift, w)
            && t <= near
        {
            near = t;
            found = Some((t, Contact::Ward(w.owner, kind), Some((w, n))));
        }
    }
    if let Some((t, _)) = s.wall(from, dir, near, lift) {
        found = Some((t, Contact::Wall, None));
    }
    found
}

/// Matter thrown between two grains, `u` of the way from the newer to the older.
fn between(new: &Grain, old: &Grain, u: f32) -> Point {
    let age = new.age + (old.age - new.age) * u;
    let run = new.reach(age);
    let dir = Vec2::from_angle(new.dir.angle_to(old.dir) * u).rotate(new.dir);
    Point {
        at: new.from.lerp(old.from, u) + dir * run,
        run,
        born: new.born as f32 - u,
    }
}

/// Plasma hangs together, so a sudden turn of the hand rounds off as it flies.
fn cohere(grains: &mut [Grain], ids: &[usize]) {
    let turn = |a: &Grain, b: Option<&usize>| {
        b.map(|&b| &grains[b])
            .filter(|b| {
                b.owner == a.owner
                    && b.spell == Beam
                    && b.stack == a.stack
                    && b.born.abs_diff(a.born) == 1
            })
            .map(|b| a.dir.angle_to(b.dir))
            .filter(|t| t.abs() < TEAR)
            .unwrap_or(0.)
    };
    let mut pulls = vec![];
    for (k, &i) in ids.iter().enumerate() {
        let g = &grains[i];
        if g.spell == Beam {
            let newer = k.checked_sub(1).and_then(|k| ids.get(k));
            pulls.push((i, turn(g, newer) + turn(g, ids.get(k + 1))));
        }
    }
    for (i, pull) in pulls {
        let g = &mut grains[i];
        g.dir = Vec2::from_angle(0.5 * COHESION * pull).rotate(g.dir);
    }
}
/// The grains of one caster and spell side by side, the newest first.
fn streams(grains: &[Grain]) -> Vec<usize> {
    let mut ids: Vec<usize> = (0..grains.len()).collect();
    ids.sort_by_key(|&i| {
        let g = &grains[i];
        (g.owner, g.spell != Beam, std::cmp::Reverse(g.born))
    });
    ids
}

impl Server {
    /// Set how heavy the plasma is, for comparing captures.
    pub fn weigh_plasma(&mut self, ticks: f32) {
        self.plasma = ticks;
    }
    pub(super) fn throw(&mut self, owner: usize, spell: Spell, hand: usize, stack: u8, from: Vec2) {
        self.state.grains.push(Grain {
            owner,
            spell,
            hand,
            stack,
            from,
            lift: self.state.actors[owner].lift,
            dir: self.state.actors[owner].dir,
            born: self.state.tick,
            age: 0.,
            flight: if spell == Beam {
                self.plasma
            } else {
                BREATH_FLIGHT
            },
            end: None,
            loose: None,
            hit: None,
        });
    }
    pub(super) fn advance_flows(&mut self) {
        let tick = self.state.tick;
        self.state.frost.retain(|f| tick - f.last < FROST_TICKS);
        self.state.grains.retain(|g| {
            let stay = if g.spell == Beam {
                PLASMA_LINGER + g.flight as u32
            } else {
                BREATH_LINGER
            };
            g.end.is_none_or(|(t, ..)| tick - t < stay)
        });
        let mut grains = std::mem::take(&mut self.state.grains);
        let wards = Wards::of(&self.state.effects);
        let ids = streams(&grains);
        cohere(&mut grains, &ids);
        for g in &mut grains {
            let was = g.reach(g.age);
            g.age += g.pace(tick);
            if g.end.is_some() {
                continue;
            }
            let now = g.reach(g.age);
            let from = g.from + g.dir * was;
            let hit = obstacle(
                &self.state,
                &wards,
                g.spell,
                g.owner,
                g.stack,
                from,
                crate::terrain::TERRAIN.follow(g.from, g.lift, from),
                g.dir,
                now - was,
                was,
            );
            if let Some((t, c, w)) = hit {
                g.hit = Some((c, w));
                g.end = Some((tick, was + t, End::Struck));
            } else if g.age >= g.flight || g.sags(tick) {
                g.end = Some((tick, now, End::Spent));
            }
            if g.spell == Ice
                && let Some((_, run, _)) = g.end
                && g.born.is_multiple_of(2)
            {
                let at = g.from + g.dir * run;
                let lift = match self.state.solid() {
                    Some(solid) => {
                        solid.stand(at, crate::terrain::TERRAIN.follow(g.from, g.lift, at))
                    }
                    None => 0.,
                };
                frost(&mut self.state.frost, at, lift, g.stack, tick);
            }
        }
        let past = std::mem::take(&mut self.state.flows);
        let mut flows = Vec::new();
        let same = |a: &usize, b: &usize| {
            let (a, b) = (&grains[*a], &grains[*b]);
            a.owner == b.owner && a.spell == b.spell
        };
        for ids in ids.chunk_by(same).collect::<Vec<_>>() {
            self.connect(ids, &wards, &mut grains, &mut flows);
        }
        for f in &mut flows {
            self.land_flow(f, &past);
        }
        self.clash_flows(&mut flows, &mut grains);
        // A guard sends the beam back in a straight line from the contact.
        for i in 0..flows.len() {
            if let Some(f) = self.turn_flow(&flows[i], &past, &wards) {
                flows.push(f);
            }
        }
        self.clash_flows(&mut flows, &mut grains);
        for f in past.iter().filter(|f| f.turned) {
            if !flows.iter().any(|n| n.turned && n.source == f.source) {
                let mut tail = f.ray;
                tail.kind = BeamTail;
                tail.life = 0.68 / BEAM_COOLING;
                self.state.effects.push(tail);
            }
        }
        // Two pieces of one stream never burn the same body twice in a tick.
        let mut struck: Vec<(usize, Spell, usize)> = vec![];
        for f in &mut flows {
            if let Some(j) = f.ray.direct {
                if struck.contains(&(f.source, f.spell, j)) {
                    f.ray.direct = None;
                    f.ray.power = 0.8;
                } else {
                    struck.push((f.source, f.spell, j));
                }
            }
            let seed = tick as usize * 19 + f.source * 5 + f.ray.owner * 11;
            f.ray.shed = f.at(crate::draw::rand(seed + 35));
            self.state.effects.push(f.ray);
        }
        self.state.grains = grains;
        self.state.flows = flows;
    }
    /// Join neighbouring grains into flows, newest first, each up to its first obstacle.
    fn connect(&self, ids: &[usize], wards: &Wards, grains: &mut [Grain], flows: &mut Vec<Flow>) {
        let tick = self.state.tick;
        let Grain { owner, spell, .. } = grains[ids[0]];
        let mut line: Vec<Point> = vec![];
        let mut held = false;
        let mut newest = 0;
        let mut open = false;
        let mut hit = None;
        let mut last: Option<Grain> = None;
        let mut finish = |line: &mut Vec<Point>,
                          held: bool,
                          open: bool,
                          g: &Grain,
                          hit: Option<(Contact, Option<(Effect, Vec2)>)>| {
            if line.len() > 1 {
                let kind = if held { Ray(spell) } else { Tail(spell) };
                let (a, b) = (line[0].at, line[line.len() - 1].at);
                let mut ray = Effect::new(kind, owner, a, b, DT)
                    .stacked(g.stack)
                    .on(crate::terrain::TERRAIN.follow(g.from, g.lift, a));
                ray.hand = g.hand;
                ray.born = tick;
                ray.ward_normal = hit.and_then(|h| h.1).map(|(_, n)| n);
                flows.push(Flow {
                    spell,
                    hand: g.hand,
                    stack: g.stack,
                    source: owner,
                    held,
                    loose: g.loose.map_or(0., |t| (tick - t) as f32),
                    open,
                    turned: false,
                    points: std::mem::take(line),
                    ray,
                    contact: hit.map(|h| h.0),
                    ward: hit.and_then(|h| h.1).map(|(w, _)| w),
                });
            }
            line.clear();
        };
        for &i in ids {
            let mut g = grains[i];
            let live = g.end.is_none();
            let linked = last.is_some_and(|p| {
                p.born == g.born + 1
                    && p.stack == g.stack
                    && p.hand == g.hand
                    && p.dir.angle_to(g.dir).abs() < TEAR
                    // A blink leaves its stream behind.
                    && p.from.distance(g.from) < 0.9
                    && level(p.lift, g.lift)
            });
            if !linked && !line.is_empty() {
                finish(&mut line, held, open, &grains[newest], hit.take());
            }
            if line.is_empty() {
                let fed = g.born == tick;
                // A grain that ends in its first tick still leaves the hand.
                if !live && !fed {
                    last = Some(g);
                    continue;
                }
                newest = i;
                held = fed;
                open = true;
                if fed {
                    line.push(Point {
                        at: g.from,
                        run: 0.,
                        born: tick as f32 + 1.,
                    });
                    let run = g.reach(1.);
                    let s = &self.state;
                    let (from, lift) = (g.from, g.lift);
                    let block =
                        obstacle(s, wards, spell, owner, g.stack, from, lift, g.dir, run, 0.);
                    let stop = block.map_or(run, |b| b.0);
                    line.push(Point {
                        at: g.from + g.dir * stop,
                        run: stop,
                        born: tick as f32,
                    });
                    if let Some((_, c, w)) = block {
                        finish(&mut line, true, false, &g, Some((c, w)));
                    }
                } else {
                    if g.loose.is_none() {
                        grains[i].loose = Some(tick);
                        g.loose = Some(tick);
                    }
                    line.push(between(&g, &g, 0.));
                }
                last = Some(g);
                continue;
            }
            let prev = last.unwrap();
            let mut stopped = false;
            for k in 1..=FINE {
                let p = between(&prev, &g, k as f32 / FINE as f32);
                let q = line[line.len() - 1];
                let span = p.at.distance(q.at);
                let dir = (p.at - q.at).normalize_or(g.dir);
                let s = &self.state;
                let lift = crate::terrain::TERRAIN.follow(g.from, g.lift, q.at);
                if let Some((t, c, w)) = obstacle(
                    s, wards, spell, owner, g.stack, q.at, lift, dir, span, q.run,
                ) {
                    let u = t / span.max(0.0001);
                    line.push(Point {
                        at: q.at + dir * t,
                        run: q.run + (p.run - q.run) * u,
                        born: q.born + (p.born - q.born) * u,
                    });
                    hit = Some((c, w));
                    stopped = true;
                    break;
                }
                line.push(p);
            }
            let blocked = matches!(g.end, Some((_, _, End::Struck)));
            if blocked && !stopped {
                // What it hit has moved away, so only the matter behind it is left.
                line.truncate(line.len() - FINE);
                // Unless wide breath struck just now, off to the side of the joined line.
                if spell == Ice
                    && let Some((at, run, _)) = g.end
                    && at == tick
                    && !line.is_empty()
                {
                    line.push(Point {
                        at: g.from + g.dir * run,
                        run,
                        born: g.born as f32,
                    });
                    hit = g.hit;
                    stopped = true;
                }
            }
            if stopped || !live {
                open = !stopped && blocked;
                finish(&mut line, held, open, &grains[newest], hit.take());
                if live {
                    grains[i].loose.get_or_insert(tick);
                    g = grains[i];
                    newest = i;
                    held = false;
                    open = true;
                    line.push(between(&g, &g, 0.));
                }
            } else if !held {
                grains[i].loose.get_or_insert(tick);
                g = grains[i];
            }
            last = Some(g);
        }
        if !line.is_empty() {
            finish(&mut line, held, open, &grains[newest], hit.take());
        }
    }
    /// Fill in what the end of a flow touches.
    fn land_flow(&self, f: &mut Flow, past: &[Flow]) {
        let s = &self.state;
        let play = s.play.as_ref().unwrap();
        let earlier = past
            .iter()
            .filter(|p| p.source == f.source && p.spell == f.spell && p.turned == f.turned);
        let ray = &mut f.ray;
        ray.source = f.source;
        ray.beam_ticks = if f.held && self.triggers[f.source].active == Some(f.spell) {
            self.triggers[f.source].ticks
        } else {
            earlier
                .clone()
                .map(|p| p.ray.beam_ticks + 1)
                .max()
                .unwrap_or(1)
        };
        ray.share = if f.held {
            1.
        } else {
            (1. - SLACK * f.loose).max(COAST)
        };
        ray.power = if f.contact.is_some() { 1. } else { 0.8 };
        ray.struck = f.ward.map(|w| (w.owner, w.born));
        if let Some(c) = f.contact {
            ray.contact_ticks = earlier
                .filter(|p| p.contact == Some(c))
                .map(|p| p.ray.contact_ticks + 1)
                .max()
                .unwrap_or(1);
        }
        if f.contact == Some(Contact::Wall) {
            ray.height = WALL_CONTACT;
        }
        if let Some(Contact::Actor(j)) = f.contact {
            ray.direct = Some(j);
            let q = &s.actors[j];
            if q.kind == Body::Rock {
                ray.height = land::ROCK_CONTACT;
            } else if let Some(fighter) = play.fighters.get(j) {
                let chest = fighter.joints(q, s.tick)[2].y + q.lift
                    - crate::terrain::TERRAIN.follow(ray.a, ray.lift, q.at);
                ray.height = (chest + if f.spell == Ice { -0.12 } else { 0.09 }).max(0.12);
            }
        }
        f.ray.way = f.heading();
    }
    fn turn_flow(&self, f: &Flow, past: &[Flow], wards: &Wards) -> Option<Flow> {
        let w = f.ward?;
        if f.turned || f.spell != Beam || !matches!(w.kind, Ward(Shield)) {
            return None;
        }
        let start = f.points[f.points.len() - 1];
        let dir = f.heading().reflect(f.ray.ward_normal?);
        let x = (f.ray.contact_ticks as f32 / (self.plasma * 0.5)).min(1.);
        let mut len = BEAM_REACH * 0.5 * x * (2. - x);
        let stack = f.stack.max(w.stack);
        let lift = crate::terrain::TERRAIN.follow(f.ray.a, f.ray.lift, start.at);
        let hit = obstacle(
            &self.state,
            wards,
            Beam,
            w.owner,
            stack,
            start.at,
            lift,
            dir,
            len,
            0.,
        );
        if let Some((t, ..)) = hit {
            len = t;
        }
        if len < 0.001 {
            return None;
        }
        let end = Point {
            at: start.at + dir * len,
            run: start.run + len,
            born: start.born,
        };
        let mut ray = Effect::new(f.ray.kind, w.owner, start.at, end.at, DT)
            .stacked(stack)
            .on(lift);
        ray.hand = f.hand;
        ray.born = self.state.tick;
        ray.ward_normal = hit.and_then(|h| h.2).map(|(_, n)| n);
        let mut turned = Flow {
            stack,
            open: false,
            turned: true,
            points: vec![start, end],
            ray,
            contact: hit.map(|h| h.1),
            ward: hit.and_then(|h| h.2).map(|(w, _)| w),
            ..f.clone()
        };
        self.land_flow(&mut turned, past);
        Some(turned)
    }
    /// Beams that cross stop each other. A healing beam stops one too.
    fn clash_flows(&mut self, flows: &mut [Flow], grains: &mut [Grain]) {
        let tick = self.state.tick;
        // Most of them are nowhere near each other.
        let frames: Vec<_> = flows.iter().map(Flow::frame).collect();
        let effects = self.state.effects.iter().enumerate();
        let links = effects.filter(|(_, v)| v.kind == Ray(Link));
        let links: Vec<usize> = links.map(|(j, _)| j).collect();
        for i in 0..flows.len() {
            if flows[i].spell != Beam || flows[i].ray.quenched {
                continue;
            }
            let (low, high) = frames[i];
            let other = (0..flows.len()).find_map(|j| {
                if frames[j].0.cmpgt(high).any() || frames[j].1.cmplt(low).any() {
                    return None;
                }
                let o = &flows[j];
                let apart = o.spell == Beam
                    && o.source != flows[i].source
                    && !o.ray.quenched
                    && super::solid::even(
                        self.state.solid(),
                        o.ray.a,
                        o.ray.lift,
                        flows[i].ray.a,
                        flows[i].ray.lift,
                    );
                apart.then(|| flows[i].clash(o)).flatten().map(|at| (j, at))
            });
            let heal = links.iter().find_map(|&j| {
                let v = &self.state.effects[j];
                let apart = v.source != flows[i].source
                    && !v.quenched
                    && super::solid::even(
                        self.state.solid(),
                        v.a,
                        v.lift,
                        flows[i].ray.a,
                        flows[i].ray.lift,
                    );
                apart
                    .then(|| flows[i].meet(v.a, v.b, 0.14))
                    .flatten()
                    .map(|at| (j, at))
            });
            let (at, spell, from) = if let Some((j, at)) = other {
                let run = flows[j].cut(at, 1.25);
                stop_grains(grains, &flows[j], run, tick);
                (at, Beam, flows[j].points[0].at)
            } else if let Some((j, at)) = heal {
                self.state.effects[j].stop_at(at, 1.25);
                (at, Link, self.state.effects[j].a)
            } else {
                continue;
            };
            let run = flows[i].cut(at, 1.25);
            stop_grains(grains, &flows[i], run, tick);
            let way = (from - at).normalize_or(Vec2::X);
            let mut contact = Effect::new(Clash(spell), flows[i].ray.owner, at, way, DT)
                .on(crate::terrain::TERRAIN.follow(flows[i].ray.a, flows[i].ray.lift, at));
            contact.born = tick;
            self.state.effects.push(contact);
        }
    }
}
/// End an ice flow where fire meets it.
pub(super) fn quench(s: &mut Snapshot, owner: usize, a: Vec2, at: Vec2) {
    let tick = s.tick;
    let Some(f) = s
        .flows
        .iter_mut()
        .find(|f| f.spell == Ice && f.source == owner && f.points[0].at == a)
    else {
        return;
    };
    let run = f.cut(at, 1.12);
    stop_grains(&mut s.grains, f, run, tick);
}
/// Matter past the cut is gone; the next grains stop at the same place.
fn stop_grains(grains: &mut [Grain], f: &Flow, run: f32, tick: u32) {
    if f.turned {
        return;
    }
    let cut = f.points[f.points.len() - 1].born;
    for g in grains {
        let past = g.end.is_none() && g.born as f32 <= cut;
        if g.owner == f.source && g.spell == f.spell && past {
            g.end = Some((tick, run, End::Clash));
        }
    }
}
fn frost(list: &mut Vec<Frost>, at: Vec2, lift: f32, stack: u8, tick: u32) {
    if land::depth_at(at, lift) > 0. {
        return;
    }
    let gap = FROST_GAP * size(stack).sqrt();
    if let Some(f) = list
        .iter_mut()
        .find(|f| f.at.distance(at) < gap && (f.lift - lift).abs() < 0.3)
    {
        f.amount = (f.amount + 0.2).min(1.);
        f.last = tick;
        f.stack = f.stack.max(stack);
    } else {
        list.push(Frost {
            at,
            lift,
            born: tick,
            last: tick,
            amount: 0.35,
            stack,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAND: Vec2 = Vec2::new(-0.6, 0.6);

    fn swept(spell: Spell, until: u32, body: Option<Vec2>) -> Server {
        let mut s = Server::grounds(35);
        let (actors, play) = s.stage();
        actors.truncate(6);
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = Vec2::new(16., 10. + i as f32);
        }
        actors[0].at = HAND;
        for t in 0..until {
            // Hold, then half a turn in 21 ticks.
            let turn = std::f32::consts::PI * (t.clamp(50, 71) - 50) as f32 / 21.;
            let aim = HAND + Vec2::from_angle(turn) * 8.;
            let p = Pad {
                aim,
                ground: aim,
                action: Some(Action::Cast(spell)),
                ..Default::default()
            };
            if t + 1 == until
                && let Some(at) = body
            {
                s.state.actors[1].at = at;
            }
            s.play_step([p, Pad::default()]);
        }
        s
    }
    /// Stretches of the thrown matter, each with its flight distance.
    fn matter(s: &Server, spell: Spell) -> Vec<(Vec2, Vec2, f32)> {
        if spell == Fire {
            let fire = s.state.fire_history.iter().filter(|f| f.stopped.is_none());
            return fire
                .map(|f| {
                    (
                        f.ray.b - f.dir * f.ray.flight.min(0.58),
                        f.ray.b,
                        f.ray.flight,
                    )
                })
                .collect();
        }
        let flows = s.state.flows.iter().filter(|f| f.spell == spell);
        flows
            .flat_map(|f| f.points.windows(2).map(|w| (w[0].at, w[1].at, w[1].run)))
            .collect()
    }

    #[test]
    fn matter_keeps_its_path_after_a_sweep() {
        for spell in [Beam, Ice] {
            let (a, b) = (swept(spell, 54, None), swept(spell, 60, None));
            for g in a.state.grains.iter().filter(|g| g.end.is_none()) {
                let Some(late) = b.state.grains.iter().find(|h| h.born == g.born) else {
                    continue;
                };
                assert_eq!(late.from, g.from);
                // Plasma pulls neighbours together a little. Breath never turns.
                let turn = late.dir.angle_to(g.dir).abs();
                assert!(
                    turn < if spell == Beam { 0.35 } else { 0.0001 },
                    "{spell:?} {turn}"
                );
            }
        }
        let (a, b) = (swept(Fire, 54, None), swept(Fire, 58, None));
        for f in &a.state.fire_history {
            let late = b
                .state
                .fire_history
                .iter()
                .find(|g| g.ray.born == f.ray.born);
            assert!(late.is_none_or(|g| g.dir == f.dir));
        }
        // In the middle of the sweep the far end lags behind the hand, and at rest it is straight.
        for spell in [Beam, Ice] {
            let bend = |t| swept(spell, t, None).state.flows[0].bend();
            assert!(bend(64) > 0.8, "{spell:?} {}", bend(64));
            assert!(bend(110) < 0.02, "{spell:?} {}", bend(110));
        }
    }

    #[test]
    fn hits_match_the_drawn_shape_in_a_sweep() {
        let mut all = vec![];
        for spell in [Beam, Ice, Fire] {
            let until = 64;
            let open = matter(&swept(spell, until, None), spell);
            let (mut hits, mut worst) = (0, 0f32);
            for i in 0..900 {
                let at = HAND + Vec2::new((i % 30) as f32 * 0.6 - 9., (i / 30) as f32 * 0.6 - 9.);
                if at.distance(HAND) < 1.2 {
                    continue;
                }
                let s = swept(spell, until, Some(at));
                let hit = s.state.effects.iter().any(|v| {
                    matches!(v.kind, Ray(k) | Tail(k) if k == spell) && v.direct == Some(1)
                });
                // Gap between the body and the matter, less the width the matter is drawn with.
                let gap = open
                    .iter()
                    .map(|&(a, b, run)| {
                        let t = (at - a).dot(b - a) / (b - a).length_squared().max(0.00001);
                        let p = a.lerp(b, t.clamp(0., 1.));
                        let wide = match spell {
                            Beam => 0.1,
                            Ice => 0.03 + 0.105 * run,
                            _ => 0.02 + 0.1 * run,
                        };
                        p.distance(at) - s.state.actors[1].radius() - wide
                    })
                    .fold(f32::MAX, f32::min);
                hits += u32::from(hit);
                let off = if hit { gap } else { -gap };
                if off > 0.2 {
                    println!("{spell:?} {at} hit {hit} by {off:.2}");
                }
                worst = worst.max(off);
            }
            println!("{spell:?}: {hits} places hit, worst mismatch {worst:.2} m");
            all.push(hits > 10 && worst < 0.25);
        }
        assert_eq!(all, [true; 3]);
    }
}
