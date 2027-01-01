use super::{
    beasts::{Animal, glide},
    *,
};

pub(super) const WALK: f32 = 4.3;
pub(super) const SPRINT: f32 = 7.15;
/// Metres per second gained and lost each second.
const GAIN: f32 = 52.;
const BRAKE: f32 = 74.;
/// Share of the pace kept along an obstacle, for each part of the way that points past it.
const SKIRT: f32 = 1.7;
/// Share of a person's gain and brake that an animal has.
const HEAVY: f32 = 0.32;

/// Metres that others can push somebody in one tick, more or less.
const SHOVE: f32 = 0.4;

/// Ticks of a roll and a dash, and their length in metres.
pub(crate) const ROLL_TICKS: u32 = 25;
pub(crate) const DASH_TICKS: u32 = 10;
const ROLL_REACH: f32 = 3.12;
/// Share a roll out of a full sprint goes further, so that it still has an arc.
const ROLL_RUN: f32 = 0.08;
const DASH_REACH: f32 = 1.5;
/// Slowest start of a roll, from standing.
pub(super) const ROLL_PUSH: f32 = 3.;

/// Speed of a roll. It joins the speed before it to the speed after it and never drops below both.
pub(super) fn roll_speed(tick: u32, enter: f32, leave: f32) -> f32 {
    let u = tick as f32 / ROLL_TICKS as f32;
    let base = enter + (leave - enter) * u * u * (3. - 2. * u);
    let fast = ((enter + leave) * 0.5 - WALK).max(0.) / (SPRINT - WALK);
    let reach = ROLL_REACH * (1. + ROLL_RUN * fast);
    let mean = reach / (ROLL_TICKS as f32 * DT);
    // The mean of the arc over the ticks is 2 / pi.
    let arc = (mean - (enter + leave) * 0.5).max(0.) * std::f32::consts::FRAC_PI_2;
    base + arc * (std::f32::consts::PI * u).sin()
}
/// Speed of a dash: full at once, then down to the speed after it.
pub(super) fn dash_speed(tick: u32, leave: f32) -> f32 {
    let u = (tick as f32 - 0.5) / DASH_TICKS as f32;
    let mean = DASH_REACH / (DASH_TICKS as f32 * DT);
    leave + (mean - leave).max(0.) / 0.752 * (1. - u * u * u)
}
/// Move a velocity towards the wanted one. What points elsewhere is braked, the rest speeds up.
pub(super) fn steer(now: Vec2, want: Vec2, scale: f32) -> Vec2 {
    let way = want.normalize_or(now.normalize_or_zero());
    let along = now.dot(way);
    let side = now - way * along;
    let goal = want.length();
    // Speed taken from the side goes into the new direction, so a corner costs little.
    let corner = side.length() > 0.3 * goal && goal > 0.;
    let slower = along < 0. || along > goal || corner;
    let mut left = if slower { BRAKE } else { GAIN } * DT * scale;
    let mut next = along + (goal - along).clamp(-left, left);
    // Past standing still the turn goes on at the lower rate.
    if along < 0. && next > 0. {
        left = (left + along) * GAIN / BRAKE;
        next = left.min(goal);
    }
    way * next + side - side.clamp_length_max(BRAKE * DT * scale)
}

/// Stride angle per second. Quick short steps keep the feet from sliding.
pub(crate) fn cadence(speed: f32) -> f32 {
    (speed * 25.).min(6.5 + 5.8 * speed)
}

impl Snapshot {
    pub(crate) fn airflow(&self, at: Vec2) -> Vec2 {
        let mut flow = Vec2::ZERO;
        for e in &self.effects {
            let to = at - e.a;
            match e.kind {
                Wave(Vortex) => flow += e.circulation(at),
                Ray(Push) => {
                    let axis = e.b - e.a;
                    let dir = axis.normalize_or_zero();
                    let d = to.dot(dir);
                    if d > 0. && d < axis.length() + 0.4 {
                        let fraction = to.perp_dot(dir).abs() / ((0.46 + 0.17 * d) * e.size());
                        flow += dir * (1. - fraction * fraction).max(0.) * (1. - e.progress());
                    }
                }
                Wave(Gust) => {
                    let diff = (e.radius() - to.length()).abs();
                    flow +=
                        to.normalize_or_zero() * (1. - diff * 0.59).max(0.) * (1. - e.progress());
                }
                _ => {}
            }
        }
        flow.clamp_length_max(1.)
    }
}

pub(super) fn pace(c: Command) -> f32 {
    if c.pressed {
        match c.spell {
            Shield | Inferno => return 0.,
            Beam => return 1.86,
            Fire | Breath => return 2.24,
            Chain | Ice | Link => return 2.54,
            Orb => return 3.02,
            _ => {}
        }
    }
    if c.sprint { SPRINT } else { WALK }
}

/// More pace along something that stops the way, so that one goes round it instead of rubbing along.
/// `n` is the way out of it.
pub(super) fn skirt(way: Vec2, n: Vec2) -> Vec2 {
    let along = n.perp() * way.dot(n.perp()).signum();
    let (pace, past) = (way.length(), way.dot(along));
    if past > 0.02 * pace && way.dot(n) < 0. {
        along * ((past * SKIRT).min(pace) - past)
    } else {
        Vec2::ZERO
    }
}

/// How far from the middle a character may walk in the small field for rule tests.
pub(super) const EDGE: f32 = 21.;
fn mob(play: Option<&Play>, id: usize) -> Option<&Animal> {
    play?.fighters.get(id)?.beast.as_deref()
}
/// Advance the feet of one body. The world then separates everybody who bumped into another.
pub(super) fn stride(
    p: &mut Actor,
    f: Option<&Fighter>,
    cmd: Option<Command>,
    solid: Option<&Solid>,
    limit: Vec2,
) -> (bool, bool) {
    let beast = f.and_then(|f| f.beast.as_deref());
    let mut pinned = false;
    if let Some(cmd) = cmd {
        let (cap, grip) = match beast {
            Some(b) => {
                let grip = if b.kind.upright() { 1. } else { HEAVY };
                let f = f.unwrap();
                let pace = match &f.mount {
                    Some(m) if f.ridden.is_none() => m.pace(b.kind, p.at, cmd.sprint),
                    _ => b.pace(cmd.sprint, p.depth(), Beast::wild(f)),
                };
                (pace, grip)
            }
            None => (pace(cmd), 1.),
        };
        pinned = cap == 0.;
        if pinned || p.hp <= 0. {
            p.locomotion = Vec2::ZERO;
            if cmd.spell == Shield {
                p.velocity = Vec2::ZERO;
            }
        } else {
            let cold = p.chill.min(1.);
            let target = cmd.movement.clamp_length_max(1.) * cap * (1. - cold * 0.46);
            p.locomotion = steer(p.locomotion, target, grip * (1. - cold * 0.5));
        }
    }
    if let Some(f) = f
        && f.frozen == 0.
        && let Some(burst) = f.burst()
    {
        p.locomotion = burst;
    }
    p.speed = p.locomotion.length() / WALK;
    let mut stuck = false;
    match solid {
        Some(_) if f.is_some_and(|f| f.doll.is_some()) => {}
        Some(_) if beast.is_some_and(Animal::soars) => {
            p.at = glide(p.at, p.at + (p.velocity + p.locomotion) * DT, p.lift);
        }
        Some(solid) => {
            // Swim or hang on a thread at the height of the same obstacle.
            let off = beast.map_or(0., |b| b.off(p.lift));
            p.lift -= off;
            stuck = solid.walk(p).is_some();
            p.lift += off;
        }
        None => p.at = (p.at + (p.velocity + p.locomotion) * DT).clamp(-limit, limit),
    }
    p.velocity *= 0.9;
    (pinned, stuck)
}
pub(super) fn integrate(actors: &mut [Actor], orders: &[Command], all: Option<&mut Play>) {
    let play = all.as_deref();
    let limit = Vec2::splat(if play.is_some() { EDGE } else { 7. });
    let solid = play.and_then(|p| p.land.solid);
    // A step that nobody can use to get through a wall.
    let go = |p: &Actor, to: Vec2| match solid {
        Some(solid) => solid.slide(p.at, to, p.lift).0,
        None => to.clamp(-limit, limit),
    };
    let lies = |play: Option<&Play>, id: usize| {
        let f = play.and_then(|v| v.fighters.get(id));
        f.is_some_and(|f| f.doll.is_some())
    };
    let asleep = |play: Option<&Play>, id: usize| {
        let f = play.and_then(|v| v.fighters.get(id));
        f.is_some_and(Beast::asleep)
    };
    let mut pinned = vec![false; orders.len()];
    let mut from = vec![Vec2::ZERO; actors.len()];
    let mut stuck = vec![false; actors.len()];
    for (id, p) in actors.iter_mut().enumerate() {
        if !p.kind.living() {
            continue;
        }
        if asleep(play, id) {
            (p.locomotion, p.speed) = (Vec2::ZERO, 0.);
            continue;
        }
        from[id] = p.at;
        let f = play.and_then(|v| v.fighters.get(id));
        let (stop, blocked) = stride(p, f, orders.get(id).copied(), solid, limit);
        if let Some(pin) = pinned.get_mut(id) {
            *pin = stop;
        }
        stuck[id] = blocked;
    }
    let play = all.map(|play| {
        play.land.note(actors);
        &*play
    });
    let land = play.map(|p| &p.land);
    let mut climbing = vec![false; actors.len()];
    // Separate moving bodies without letting a sprint displace a planted guard.
    for i in 0..actors.len() {
        if play.is_some() && actors[i].kind.rooted() {
            // Characters come first. What follows stands still.
            break;
        }
        if actors[i].kind == Body::Gone || asleep(play, i) {
            continue;
        }
        let near = close(land, actors, i);
        for j in (near.into_iter()).filter(|j| *j > i || asleep(play, *j)) {
            let (a, b) = (actors[i], actors[j]);
            if !level(a.lift, b.lift) {
                continue;
            }
            if (a.hp <= 0. && !play.is_some_and(|v| v.land.falling(i)))
                || (b.hp <= 0. && !play.is_some_and(|v| v.land.falling(j)))
            {
                continue;
            }
            let delta = a.at - b.at;
            let overlap = a.radius() + b.radius() - delta.length();
            if overlap <= 0. {
                continue;
            }
            if let Some(play) = play {
                if play.fighters[i].saddle.is_some()
                    || play.fighters.get(j).is_some_and(|f| f.saddle.is_some())
                {
                    continue;
                }
                if a.kind.living()
                    && b.kind.living()
                    && (play.fighters[i].passes() || play.fighters[j].passes())
                {
                    continue;
                }
                if b.kind == Body::Rock
                    && (a.kind == Body::Person || a.kind == Body::Beast(Beast::Ibex))
                    && a.hp > 0.
                    && b.hp > 0.
                    && play.fighters[i].climbs(&a, &b, solid)
                {
                    if !climbing[i] {
                        actors[i].lift = (a.lift + DT * WALK).min(b.lift + rare::LEDGE);
                        actors[i].fall = 0.;
                        climbing[i] = true;
                    }
                    continue;
                }
            }
            let movable = |id: usize, p: Actor| {
                p.kind.living()
                    && !pinned.get(id).copied().unwrap_or(false)
                    && (p.locomotion.length_squared() + p.velocity.length_squared() > 0.)
            };
            let (left, right) = match (movable(i, a), movable(j, b)) {
                (true, true) => (0.5, 0.5),
                (true, false) => (1., 0.),
                (false, true) => (0., 1.),
                _ => continue,
            };
            let normal = delta.normalize_or(Vec2::X);
            for (id, weight, n) in [(i, left, normal), (j, right, -normal)] {
                if weight == 0. {
                    continue;
                }
                let p = &mut actors[id];
                p.at = go(p, p.at + n * overlap * weight);
                p.velocity -= n * p.velocity.dot(n).min(0.);
                let other = if id == i { b } else { a };
                if !other.kind.living() {
                    // Go round it instead of rubbing along.
                    let more = skirt(p.locomotion, n);
                    p.at = go(p, p.at + more * DT);
                    stuck[id] = true;
                }
            }
        }
    }
    for (id, p) in actors.iter_mut().enumerate() {
        if !p.kind.living() || asleep(play, id) {
            continue;
        }
        if stuck[id] {
            // Legs keep to the way really made.
            p.speed = p.speed.min(p.at.distance(from[id]) / (DT * WALK));
        }
        if let Some(solid) = solid
            && !lies(play, id)
            && !climbing[id]
            && !mob(play, id).is_some_and(Animal::lifted)
        {
            solid.settle(p);
        } else if solid.is_none()
            && p.kind == Body::Person
            && p.lift > 0.
            && !climbing[id]
            && play.is_some_and(|play| play.fighters[id].wears(items::FEET, "M07"))
        {
            p.lift = (p.lift - WALK * DT).max(0.);
        }
        p.stride += DT * cadence(p.speed);
    }
}

/// Whom one can touch in this tick.
fn close(land: Option<&land::Land>, actors: &[Actor], i: usize) -> Vec<usize> {
    let (at, wide) = (actors[i].at, actors[i].radius().max(1.) + SHOVE);
    land::around(land, actors.len(), at, at, wide)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_body_finds_each_tree_that_it_touches() {
        let part = Part {
            name: "One".into(),
            at: start::START,
            dir: Vec2::X,
            human: 0,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        };
        let mut s = Server::open_to(&[part], 1);
        let (actors, play) = s.stage();
        actors[0].kind = Body::Beast(Beast::Dragon);
        let trees: Vec<_> = (1..actors.len())
            .filter(|&j| actors[j].kind.rooted())
            .collect();
        assert!(trees.len() > 100);
        for (k, j) in trees.into_iter().enumerate() {
            let far = actors[0].radius() + actors[j].radius() - 0.01;
            actors[0].at = actors[j].at + Vec2::from_angle(k as f32 * 2.4) * far;
            assert!(close(Some(&play.land), actors, 0).contains(&j), "{j}");
        }
    }

    #[test]
    fn rolls_and_dashes_keep_their_length_and_never_dip() {
        for enter in [ROLL_PUSH, WALK, SPRINT] {
            for leave in [0., WALK, SPRINT] {
                let all: Vec<_> = (1..=ROLL_TICKS)
                    .map(|t| roll_speed(t, enter, leave))
                    .collect();
                let gone = all.iter().sum::<f32>() * DT;
                assert!((gone / 3.12 - 1.).abs() < 0.1, "{enter} {leave}: {gone}");
                assert!(all.iter().all(|&v| v > enter.min(leave) - 0.001));
            }
        }
        for leave in [0., WALK, SPRINT] {
            let gone = (1..=DASH_TICKS).map(|t| dash_speed(t, leave)).sum::<f32>() * DT;
            assert!((gone - DASH_REACH).abs() < 0.03, "{leave}: {gone}");
        }
    }
}
