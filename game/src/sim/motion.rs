use super::*;

pub(super) const WALK: f32 = 4.3;
pub(super) const SPRINT: f32 = 7.15;
/// Metres per second gained and lost each second.
const GAIN: f32 = 52.;
const BRAKE: f32 = 74.;
/// Share of the pace kept along an obstacle, for each part of the way that points past it.
const SKIRT: f32 = 1.7;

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
            Fire => return 2.24,
            Chain | Ice | Link => return 2.54,
            Orb => return 3.02,
            _ => {}
        }
    }
    if c.sprint { SPRINT } else { WALK }
}

pub(super) fn integrate(actors: &mut [Actor], orders: &[Command], play: Option<&Play>) {
    let limit = Vec2::splat(if play.is_some() { 21. } else { 7. });
    let mut pinned = vec![false; orders.len()];
    let mut from = vec![Vec2::ZERO; actors.len()];
    let mut stuck = vec![false; actors.len()];
    for (id, p) in actors.iter_mut().enumerate() {
        if p.kind != Body::Person {
            continue;
        }
        if let Some(&cmd) = orders.get(id) {
            let cap = pace(cmd);
            pinned[id] = cap == 0.;
            if pinned[id] || p.hp <= 0. {
                p.locomotion = Vec2::ZERO;
                if cmd.spell == Shield {
                    p.velocity = Vec2::ZERO;
                }
            } else {
                let cold = p.chill.min(1.);
                let target = cmd.movement.clamp_length_max(1.) * cap * (1. - cold * 0.46);
                p.locomotion = steer(p.locomotion, target, 1. - cold * 0.5);
            }
        }
        if let Some(f) = play.and_then(|v| v.fighters.get(id))
            && f.frozen == 0.
            && let Some(burst) = f.burst()
        {
            p.locomotion = burst;
        }
        p.speed = p.locomotion.length() / WALK;
        from[id] = p.at;
        p.at = (p.at + (p.velocity + p.locomotion) * DT).clamp(-limit, limit);
        p.velocity *= 0.9;
    }
    // Separate moving bodies without letting a sprint displace a planted guard.
    for i in 0..actors.len() {
        for j in i + 1..actors.len() {
            let (a, b) = (actors[i], actors[j]);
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
            let movable = |id: usize, p: Actor| {
                p.kind == Body::Person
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
                p.at = (p.at + n * overlap * weight).clamp(-limit, limit);
                p.velocity -= n * p.velocity.dot(n).min(0.);
                let other = if id == i { b } else { a };
                if other.kind != Body::Person {
                    // Go round it instead of rubbing along.
                    let along = n.perp() * p.locomotion.dot(n.perp()).signum();
                    let (pace, past) = (p.locomotion.length(), p.locomotion.dot(along));
                    if past > 0.02 * pace && p.locomotion.dot(n) < 0. {
                        let more = (past * SKIRT).min(pace) - past;
                        p.at = (p.at + along * more * DT).clamp(-limit, limit);
                    }
                    stuck[id] = true;
                }
            }
        }
    }
    for (id, p) in actors.iter_mut().enumerate() {
        if p.kind != Body::Person {
            continue;
        }
        if stuck[id] {
            // Legs keep to the way really made.
            p.speed = p.speed.min(p.at.distance(from[id]) / (DT * WALK));
        }
        p.stride += DT * cadence(p.speed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
