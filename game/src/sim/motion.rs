use super::*;

const WALK: f32 = 4.3;
const SPRINT: f32 = 7.15;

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

fn pace(c: Command) -> f32 {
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

pub(super) fn integrate(actors: &mut [Actor], orders: &[Command; 2], play: Option<&Play>) {
    let limit = Vec2::splat(if play.is_some() { 21. } else { 7. });
    let mut pinned = [false; 2];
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
                let braking = target.length_squared() < p.locomotion.length_squared();
                let accel = if braking { 56. } else { 37. };
                p.locomotion +=
                    (target - p.locomotion).clamp_length_max(accel * DT * (1. - cold * 0.5));
            }
        }
        if let Some(f) = play.and_then(|v| v.fighters.get(id))
            && f.roll > 0
            && f.frozen == 0.
        {
            let t = f.roll as f32 / 26.;
            p.locomotion = f.roll_dir * (2. + 8.3 * (std::f32::consts::PI * t).sin());
        }
        p.speed = p.locomotion.length() / WALK;
        p.stride += DT * cadence(p.speed);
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
            }
        }
    }
    if let Some(play) = play {
        for (a, f) in actors.iter_mut().zip(&play.fighters) {
            if f.roll > 0 {
                a.locomotion = Vec2::ZERO;
                a.speed = 0.;
            }
        }
    }
}
