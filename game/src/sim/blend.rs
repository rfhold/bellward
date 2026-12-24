//! Pictures between two ticks. The simulation keeps its 60 ticks a second; a faster or uneven
//! display shows the way from the tick before to the newest one.
use super::*;
use crate::stance;

/// A longer way in one tick is a jump, not a movement.
const JUMP: f32 = 0.9;

fn turn(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    if a == Vec2::ZERO || b == Vec2::ZERO {
        return b;
    }
    Vec2::from_angle(a.angle_to(b) * t).rotate(a)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// The same angle or a counter that started over keeps its new value.
fn count(a: f32, b: f32, t: f32) -> f32 {
    if b < a { b } else { mix(a, b, t) }
}
fn effect(old: &Effect, new: &mut Effect, t: f32) {
    if old.a.distance(new.a) < JUMP {
        new.a = old.a.lerp(new.a, t);
    }
    if old.b.distance(new.b) < JUMP {
        new.b = old.b.lerp(new.b, t);
    }
    new.age = count(old.age, new.age, t);
    new.flight = count(old.flight, new.flight, t);
    if (new.height - old.height).abs() < JUMP {
        new.height = mix(old.height, new.height, t);
    }
}

impl Snapshot {
    /// The state `t` of the way from `old` to this tick. None across a reset.
    /// Whatever blinked or was put somewhere else is shown at its new place at once.
    pub fn since(&self, old: &Snapshot, t: f32) -> Option<Snapshot> {
        let same = old.tick + 1 == self.tick && old.actors.len() == self.actors.len();
        let (Some(was), Some(play)) = (&old.play, &self.play) else {
            return None;
        };
        if !same || t >= 1. {
            return None;
        }
        let t = t.max(0.);
        let mut s = self.clone();
        s.lag = 1. - t;
        let shown = s.play.as_mut().unwrap();
        for (i, (a, b)) in old.actors.iter().zip(&mut s.actors).enumerate() {
            let pair = was.fighters.get(i).zip(play.fighters.get(i));
            let blinked = pair.is_some_and(|(_, f)| f.blink_cd == rules::BLINK_TICKS);
            if blinked || a.at.distance(b.at) > JUMP {
                continue;
            }
            if let Some((f, g)) = pair {
                // Limbs lie between two poses that fit together, whatever the body does.
                let (p, q) = (f.joints(a, old.tick), g.joints(&self.actors[i], self.tick));
                let nod = |f: &Fighter, a: &Actor, tick| stance::plan_nod(a, f, tick);
                let f = &mut shown.fighters[i];
                f.shown = Some((
                    std::array::from_fn(|k| p[k].lerp(q[k], t)),
                    mix(
                        nod(&was.fighters[i], a, old.tick),
                        nod(g, &self.actors[i], self.tick),
                        t,
                    ),
                ));
                for (yaw, from) in f.feet.iter_mut().zip(was.fighters[i].feet) {
                    *yaw = mix(from, *yaw, t);
                }
            }
            b.at = a.at.lerp(b.at, t);
            b.dir = turn(a.dir, b.dir, t);
            b.stride = count(a.stride, b.stride, t);
            b.speed = mix(a.speed, b.speed, t);
        }
        for new in &mut s.effects {
            let key = |e: &Effect| (e.kind, e.owner, e.hand, e.hop, e.stack);
            let old = old
                .effects
                .iter()
                .filter(|e| key(e) == key(new) && new.born.abs_diff(e.born) < 2)
                .min_by(|p, q| {
                    let far = |e: &Effect| e.a.distance_squared(new.a);
                    far(p).total_cmp(&far(q))
                });
            if let Some(old) = old {
                effect(old, new, t);
            }
        }
        for new in &mut s.fire_history {
            let key = |p: &Parcel| (p.ray.owner, p.ray.born);
            if let Some(old) = old.fire_history.iter().find(|p| key(p) == key(new)) {
                effect(&old.ray, &mut new.ray, t);
                new.dir = turn(old.dir, new.dir, t);
            }
        }
        for new in &mut shown.arrows {
            let from = |a: &&arrow::Arrow| {
                (a.owner, a.item, a.age + 1) == (new.owner, new.item, new.age)
                    && a.at.distance(new.at) < 2. * a.velocity.length() * DT + 0.05
            };
            if let Some(old) = was.arrows.iter().find(from) {
                new.at = old.at.lerp(new.at, t);
                new.dir = old.dir.lerp(new.dir, t).normalize_or(new.dir);
            }
        }
        // Damage numbers follow whoever was hit.
        for new in shown
            .cues
            .iter_mut()
            .filter(|c| matches!(c.kind, CueKind::Hit))
        {
            let from = |c: &&Cue| {
                matches!(c.kind, CueKind::Hit)
                    && (c.owner, c.elapsed + 1) == (new.owner, new.elapsed)
                    && c.at.distance(new.at) < JUMP
            };
            if let Some(old) = was.cues.iter().find(from) {
                new.at = old.at.lerp(new.at, t);
                new.height = mix(old.height, new.height, t);
            }
        }
        // Logs and stones have no name. One that was taken shifts the rest of the list.
        for (i, new) in shown.land.drops.iter_mut().enumerate() {
            let near = |d: &&land::Drop| d.wood == new.wood && d.at.distance(new.at) < JUMP;
            let far = |d: &&land::Drop| d.at.distance_squared(new.at);
            let all = &was.land.drops;
            let old = all.get(i).filter(near).or_else(|| {
                let near = all.iter().filter(near);
                near.min_by(|a, b| far(a).total_cmp(&far(b)))
            });
            if let Some(old) = old {
                new.at = old.at.lerp(new.at, t);
                new.angle = mix(old.angle, new.angle, t);
            }
        }
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn step(s: &mut Server, pad: Pad) -> Snapshot {
        let old = s.snapshot().clone();
        s.play_step([pad, Pad::default()]);
        old
    }

    #[test]
    fn between_two_ticks_everything_is_on_its_way() {
        let mut s = Server::grounds(35);
        let pad = Pad {
            movement: Vec2::NEG_Y,
            aim: vec2(4., -9.),
            ..Pad::default()
        };
        for _ in 0..20 {
            step(&mut s, pad);
        }
        let old = step(&mut s, pad);
        let new = s.snapshot();
        let half = new.since(&old, 0.5).unwrap();
        let mid = (old.actors[0].at + new.actors[0].at) * 0.5;
        assert!(half.actors[0].at.distance(mid) < 0.0001);
        let joints =
            |s: &Snapshot| s.play.as_ref().unwrap().fighters[0].joints(&s.actors[0], s.tick);
        let (a, b, m) = (joints(&old), joints(new), joints(&half));
        for i in 0..17 {
            assert!(m[i].distance((a[i] + b[i]) * 0.5) < 0.0001);
        }
        // At a full tick the newest state is drawn itself.
        assert!(new.since(&old, 1.).is_none());
    }

    #[test]
    fn a_blink_and_a_reset_are_never_blended() {
        let mut s = Server::grounds(35);
        s.equip(0, items::BLINK_RING);
        for _ in 0..5 {
            step(&mut s, Pad::default());
        }
        for reach in [0.7, 4.] {
            for _ in 0..310 {
                step(&mut s, Pad::default());
            }
            let ground = s.snapshot().actors[0].at + vec2(0., -reach);
            let old = step(
                &mut s,
                Pad {
                    ring: Some(0),
                    ground,
                    aim: ground,
                    ..Pad::default()
                },
            );
            let new = s.snapshot();
            assert!(old.actors[0].at.distance(new.actors[0].at) > 0.4);
            let shown = new.since(&old, 0.3).unwrap();
            assert_eq!(shown.actors[0].at, new.actors[0].at);
            assert!(shown.play.unwrap().fighters[0].shown.is_none());
        }
        let old = s.snapshot().clone();
        assert!(Server::grounds(35).snapshot().since(&old, 0.5).is_none());
    }

    #[test]
    fn a_dropped_log_falls_between_ticks_and_others_lie_still() {
        let mut s = Server::grounds(35);
        let land = &mut s.state.play.as_mut().unwrap().land;
        for x in [5., 7., 9.] {
            land.lay(true, vec2(x, 9.));
        }
        for _ in 0..200 {
            step(&mut s, Pad::default());
        }
        s.state.play.as_mut().unwrap().land.lay(false, vec2(6., 9.));
        step(&mut s, Pad::default());
        let old = step(&mut s, Pad::default());
        let drops = |s: &Snapshot| -> Vec<Vec3> {
            let play = s.play.as_ref().unwrap();
            play.land.drops.iter().map(|d| d.at).collect()
        };
        let new = s.snapshot();
        let (a, b, m) = (
            drops(&old),
            drops(new),
            drops(&new.since(&old, 0.5).unwrap()),
        );
        assert!(b[3].y < a[3].y);
        assert!(m[3].distance((a[3] + b[3]) * 0.5) < 0.0001);
        assert_eq!((a[0], a[0]), (b[0], m[0]));
        // Taking the first one does not send the others sliding.
        let old = s.snapshot().clone();
        s.state.play.as_mut().unwrap().land.pick(0);
        s.play_step([Pad::default(); 2]);
        let m = drops(&s.snapshot().since(&old, 0.5).unwrap());
        assert_eq!((m[0], m[1]), (b[1], b[2]));
    }
}
