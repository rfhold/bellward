//! Pictures between two ticks. The simulation keeps its 60 ticks a second; a faster or uneven
//! display shows the way from the tick before to the newest one.
use super::*;
use crate::stance;

/// A longer way in one tick is a jump, not a movement.
pub(super) const JUMP: f32 = 0.9;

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
/// A swept stream moves its far end a long way in one tick.
pub(super) const SWEEP: f32 = 5.;

pub(super) fn between(a: &Actor, b: &Actor, t: f32) -> Actor {
    Actor {
        at: a.at.lerp(b.at, t),
        lift: mix(a.lift, b.lift, t),
        dir: turn(a.dir, b.dir, t),
        stride: count(a.stride, b.stride, t),
        speed: mix(a.speed, b.speed, t),
        ..*b
    }
}

/// `ticks` lie between the two.
pub(super) fn effect(old: &Effect, new: &mut Effect, t: f32, ticks: f32) {
    let there = new.arrived();
    let jump = match new.kind {
        Ray(Beam | Ice) | Tail(Beam | Ice) => SWEEP * ticks.min(2.),
        _ => JUMP * ticks,
    };
    if old.a.distance(new.a) < jump {
        let to = new.a;
        new.a = old.a.lerp(to, t);
        new.lift = crate::terrain::TERRAIN.follow(to, new.lift, new.a);
        new.way = turn(old.way, new.way, t);
    }
    if old.b.distance(new.b) < jump {
        new.b = old.b.lerp(new.b, t);
        // A ray that touches its target keeps touching it while the target moves.
        if there {
            new.original_end = new.b;
        }
    }
    new.age = count(old.age, new.age, t);
    new.flight = count(old.flight, new.flight, t);
    if (new.height - old.height).abs() < JUMP {
        new.height = mix(old.height, new.height, t);
    }
    new.lift = mix(old.lift, new.lift, t);
}

/// The line of a stream on its way. Places keep their order from the hand outward, so each one
/// comes from the place the same flight away a tick before.
fn flow(old: Option<&Flow>, new: &mut Flow, t: f32) {
    new.loose = (new.loose - 1. + t).max(0.);
    let Some(old) = old else {
        // Just thrown: it comes out of the hand.
        let hand = new.points[0];
        for p in &mut new.points {
            p.at = hand.at.lerp(p.at, t);
            p.run *= t;
        }
        new.ray.b = new.points[new.points.len() - 1].at;
        return;
    };
    // The part next to the hand is gone once the hand has let go.
    let skip = usize::from(old.held && !new.held);
    let far = old.points.len() - 1;
    let last = new.points.len() - 1;
    for (i, p) in new.points.iter_mut().enumerate() {
        let k = if i == last { far } else { (i + skip).min(far) };
        let q = old.points[k];
        if q.at.distance(p.at) < SWEEP {
            p.at = q.at.lerp(p.at, t);
            p.run = mix(q.run, p.run, t);
            p.born = mix(q.born, p.born, t);
        }
    }
    new.ray.a = new.points[0].at;
    new.ray.b = new.points[last].at;
    new.ray.way = turn(old.ray.way, new.ray.way, t);
    new.ray.lift = mix(old.ray.lift, new.ray.lift, t);
}

/// So far outside the picture bodies still move between ticks. It leaves room for tall ones that
/// reach in, for their shadows, and for a view that rises or sinks behind the player.
const BEYOND: f32 = 14.;

impl Snapshot {
    /// The state `t` of the way from `old` to this tick. None across a reset.
    /// Whatever blinked or was put somewhere else is shown at its new place at once.
    pub fn since(&self, old: &Snapshot, t: f32) -> Option<Snapshot> {
        self.since_near(old, t, f32::INFINITY)
    }
    /// The same for a picture that shows the ground as far as `reach` from the player. Bodies that
    /// it cannot show keep the state of this tick, for the way of their limbs costs most of the work.
    pub fn since_near(&self, old: &Snapshot, t: f32, reach: f32) -> Option<Snapshot> {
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
        let seen = self.seen(old, reach);
        for (i, (a, b)) in old.actors.iter().zip(&mut s.actors).enumerate() {
            if seen.get(i) == Some(&false) {
                continue;
            }
            let pair = was.fighters.get(i).zip(play.fighters.get(i));
            let blinked = pair.is_some_and(|(_, f)| {
                let arrived = |e: &Event| matches!(e, Event::Teleported { .. });
                f.blink_cd == rules::BLINK_TICKS || f.events.iter().any(arrived)
            });
            // Nobody is there, or not the one who was.
            let other = pair.is_some_and(|(f, g)| f.life != g.life || stay::empty(b, g));
            if other || blinked || a.at.distance(b.at) > JUMP {
                continue;
            }
            // Even the way between two equal places rounds a little, and the look of a tree hangs on
            // its exact place.
            let rests = pair.is_none() && a.at == b.at;
            if rests && a.lift == b.lift && a.dir == b.dir {
                continue;
            }
            if let Some((f, g)) = pair {
                // Limbs lie between two poses that fit together, whatever the body does.
                let (p, q) = (f.joints(a, old.tick), g.joints(&self.actors[i], self.tick));
                let nod = |f: &Fighter, a: &Actor, tick| {
                    let person = f.clips().is_none();
                    person.then(|| stance::plan_nod(a, f, tick)).unwrap_or(0.)
                };
                let f = &mut shown.fighters[i];
                if let Some(beast) = f.clips_mut()
                    && was.fighters[i]
                        .beast
                        .as_ref()
                        .is_some_and(|b| b.kind == beast.kind)
                {
                    let from = was.fighters[i].limbs(a);
                    beast.shown = Some(beasts::middle(&from, &g.limbs(&self.actors[i]), t));
                }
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
            let at = b.at;
            *b = between(a, b, t);
            if rests {
                b.at = at;
            }
        }
        ghost::blend(was, shown, self.tick, JUMP, t);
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
                effect(old, new, t, 1.);
            }
        }
        for new in &mut s.fire_history {
            let key = |p: &Parcel| (p.ray.owner, p.ray.born);
            if let Some(old) = old.fire_history.iter().find(|p| key(p) == key(new)) {
                effect(&old.ray, &mut new.ray, t, 1.);
                new.dir = turn(old.dir, new.dir, t);
            } else if new.ray.a.distance(new.ray.b) < JUMP {
                new.ray.b = new.ray.a.lerp(new.ray.b, t);
                new.ray.flight *= t;
            }
        }
        for new in &mut s.flows {
            let key = |f: &Flow| (f.source, f.spell, f.hand, f.stack, f.turned);
            // Of several loose pieces the one that starts nearest is the same one.
            let old = old
                .flows
                .iter()
                .filter(|f| key(f) == key(new) && (f.held || !new.held))
                .min_by(|p, q| {
                    let far = |f: &Flow| f.points[0].at.distance_squared(new.points[0].at);
                    far(p).total_cmp(&far(q))
                });
            if old.is_some() || new.held {
                flow(old, new, t);
            }
        }
        for new in &mut s.grains {
            let key = |g: &Grain| (g.owner, g.spell, g.born);
            let from = old.grains.iter().find(|g| key(g) == key(new));
            new.age = mix(from.map_or(0., |g| g.age), new.age, t);
        }
        for new in shown.arrows.iter_mut().filter(|a| a.rest.is_none()) {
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
                new.lift = mix(old.lift, new.lift, t);
            }
        }
        // Logs and stones have no name. One that was taken shifts the rest of the list.
        // So the search goes on behind the last one that was found.
        let mut next = 0;
        for new in &mut shown.land.drops {
            let near = |d: &&land::Drop| d.wood == new.wood && d.at.distance(new.at) < JUMP;
            let far = |d: &land::Drop| d.at.distance_squared(new.at);
            let mut best: Option<(usize, &land::Drop)> = None;
            for (i, d) in was.land.drops.iter().enumerate().skip(next) {
                // Beside the one that was taken lies its neighbour, so look a little further.
                if best.is_some_and(|b| i > b.0 + 8 || far(b.1) < 1e-6) {
                    break;
                }
                if near(&d) && best.is_none_or(|b| far(d) < far(b.1)) {
                    best = Some((i, d));
                }
            }
            if let Some((i, old)) = best {
                next = i + 1;
                new.at = old.at.lerp(new.at, t);
                new.angle = mix(old.angle, new.angle, t);
            }
        }
        Some(s)
    }
    /// Which bodies a picture this wide may show, or something that hangs on them.
    fn seen(&self, old: &Snapshot, reach: f32) -> Vec<bool> {
        let play = self.play.as_ref().unwrap();
        let me = self.self_of(self.you());
        let mut seen: Vec<bool> = (play.fighters.iter().zip(&self.actors).enumerate())
            .map(|(i, (f, a))| {
                // Something high up stands farther up in the picture.
                let far = reach + BEYOND + (a.lift - me.lift).abs();
                let far = far + f.beast.as_ref().map_or(0., |b| b.model().span);
                let was = old.actors.get(i).unwrap_or(a);
                a.at.distance(me.at).min(was.at.distance(me.at)) < far
            })
            .collect();
        for i in [self.local, self.you()] {
            seen[i] = true;
        }
        // A spell begins in the hands of its owner and reaches into the picture from there.
        let rays = (self.effects.iter())
            .chain(self.stream_history.iter())
            .chain(self.fire_history.iter().map(|p| &p.ray))
            .chain(self.discharges.iter().map(|d| &d.ray))
            .flat_map(|e| [Some(e.owner), e.direct]);
        let others = (self.flows.iter().map(|f| f.source))
            .chain(self.grains.iter().map(|g| g.owner))
            .chain(self.lulls.iter().map(|l| l.owner));
        for i in rays.flatten().chain(others) {
            if let Some(seen) = seen.get_mut(i) {
                *seen = true;
            }
        }
        for (i, f) in play.fighters.iter().enumerate() {
            // Both or none: a rider with the mount, a healer with the healed.
            for j in [f.saddle, f.tether.map(|t| t.target)].into_iter().flatten() {
                if j < seen.len() && (seen[i] || seen[j]) {
                    (seen[i], seen[j]) = (true, true);
                }
            }
        }
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Frame, LIVE};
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
            land.lay(true, vec2(x, 9.), 0.);
        }
        for _ in 0..200 {
            step(&mut s, Pad::default());
        }
        s.state
            .play
            .as_mut()
            .unwrap()
            .land
            .lay(false, vec2(6., 9.), 0.);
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

    /// Drawn steps of a stream swung at an even pace, for displays that do not show 60 pictures.
    /// Beam and breath: the way of their middle and end. Fire: the way of each portion.
    #[test]
    fn swung_streams_move_evenly_between_ticks() {
        for hz in [50., 75., 144., 165.] {
            for spell in [Beam, Ice, Fire] {
                let mut s = Server::grounds(35);
                let (actors, play) = s.stage();
                actors.truncate(6);
                play.items.clear();
                for (i, a) in actors.iter_mut().enumerate() {
                    a.at = vec2(-26., 10. + i as f32);
                }
                actors[0].at = vec2(-0.6, 0.6);
                let mut turn = 0f32;
                let mut old = s.snapshot().clone();
                let (mut lag, mut time, mut last) = (0., 0., vec![]);
                let (mut worst, mut raw, mut n) = (0f32, 0f32, 0);
                let mut plain = vec![];
                while time < 1.6 {
                    lag += 1. / hz;
                    time += 1. / hz;
                    while lag >= DT {
                        lag -= DT;
                        turn += 1.9 * DT;
                        let aim = vec2(-0.6, 0.6) + Vec2::from_angle(turn) * 8.;
                        old = step(
                            &mut s,
                            Pad {
                                aim,
                                ground: aim,
                                action: Some(Action::Cast(spell)),
                                power: 3,
                                ..Pad::default()
                            },
                        );
                    }
                    let shown = s.snapshot().since(&old, lag / DT);
                    let places = |s: &Snapshot| -> Vec<(u32, Vec2)> {
                        if spell == Fire {
                            let fire = s.fire_history.iter().filter(|f| f.stopped.is_none());
                            return fire.map(|f| (f.ray.born, f.ray.b)).collect();
                        }
                        let f = s.flows.iter().find(|f| f.spell == spell && f.held);
                        f.map_or(vec![], |f| vec![(0, f.at(0.5)), (1, f.at(1.))])
                    };
                    let now = places(shown.as_ref().unwrap_or(s.snapshot()));
                    let still = places(s.snapshot());
                    if time > 1.1 {
                        let mut error =
                            |now: &[(u32, Vec2)], last: &[(u32, Vec2)], out: &mut f32| {
                                for (key, at) in now {
                                    let Some((_, from)) = last.iter().find(|p| p.0 == *key) else {
                                        continue;
                                    };
                                    let pace = match (spell, key) {
                                        (Fire, _) => 0.58 * 60.,
                                        _ => 1.9 * at.distance(vec2(-0.6, 0.6)),
                                    };
                                    *out = out.max((at.distance(*from) * hz / pace - 1.).abs());
                                    n += 1;
                                }
                            };
                        error(&now, &last, &mut worst);
                        error(&still, &plain, &mut raw);
                    }
                    last = now;
                    plain = still;
                }
                println!(
                    "{hz} Hz {spell:?}: {:.1}% (whole ticks {:.0}%)",
                    worst * 100.,
                    raw * 100.
                );
                assert!(n > 40 && worst < 0.08, "{hz} {spell:?} {worst}");
            }
        }
    }

    /// Bodies in the picture, with room for wings, tails and shadows.
    fn in_picture(f: &Frame, s: &Snapshot) -> Vec<usize> {
        let play = s.play.as_ref().unwrap();
        (0..play.fighters.len())
            .filter(|&i| {
                let a = &s.actors[i];
                let up = (a.lift - f.cam.lift).abs();
                !stay::empty(a, &play.fighters[i]) && f.shows(a.at, 5. + up, 3.)
            })
            .collect()
    }
    /// All triangles that reach into the picture, and the limbs of all bodies in it.
    fn painted(
        f: &mut Frame,
        s: &Snapshot,
    ) -> (Vec<[f32; 11]>, Vec<(usize, Vec<[glam::Mat4; 2]>)>) {
        f.figures.select(s, s.local, s.you());
        f.paint(s);
        let inside = |v: &crate::Vertex| {
            let p = Vec3::from(v.position).extend(1.);
            let on = |row: usize| p.dot(glam::Vec4::from(f.uniforms[row])).abs() < 1.;
            on(0) && on(1)
        };
        let all = (f.solid.chunks(3).chain(f.fx.chunks(3))).filter(|t| t.iter().any(inside));
        let flat = |v: &crate::Vertex| {
            let mut row = [0.; 11];
            row[..3].copy_from_slice(&v.position);
            row[3..7].copy_from_slice(&v.color);
            row[7..].copy_from_slice(&v.ink);
            row
        };
        let near = in_picture(f, s);
        let draws = &f.figures.draws;
        let ends = (draws.iter().skip(1).map(|d| d.first as usize)).chain([f.figures.mats.len()]);
        let limbs = (draws.iter().zip(ends))
            .filter_map(|(d, end)| {
                let who = *f.figures.owners.get(usize::from(d.owner))?;
                let first = d.first as usize;
                near.contains(&who)
                    .then(|| (who, f.figures.mats[first..end.max(first)].to_vec()))
            })
            .collect();
        (all.flatten().map(flat).collect(), limbs)
    }

    #[test]
    fn pictures_do_not_show_that_far_bodies_are_not_blended() {
        let mut s = Server::world();
        for _ in 0..90 {
            step(&mut s, Pad::default());
        }
        let (mut spared, mut limbs) = (0, 0);
        // Market, crocodiles, a herd, a cave, and each time from somewhere else at once.
        for (x, z, lift) in [
            (47., 3., 0.),
            (-478., -42., 0.),
            (95.4, -3.4, 0.),
            (-215., -107., -4.),
        ] {
            let me = &mut s.stage().0[0];
            (me.at, me.lift, me.hp) = (vec2(x, z), lift, 100.);
            for k in 0..24 {
                let pad = Pad {
                    movement: Vec2::from_angle(k as f32),
                    sprint: true,
                    ..Pad::default()
                };
                let old = step(&mut s, pad);
                let new = s.snapshot();
                let t = (k % 7) as f32 / 7.;
                let mut frames = [Frame::default(), Frame::default()];
                // Zoom jumps from near to far and back.
                let zoom = [1.8, 0.79, 0.395][k % 3];
                for f in &mut frames {
                    (f.cam.zoom, f.cam.lift) = (zoom, lift);
                    f.cam.update(LIVE, new);
                }
                let all = new.since(&old, t).unwrap();
                let some = new.since_near(&old, t, frames[0].cam.reach()).unwrap();
                for f in &mut frames {
                    f.cam.follow(&all);
                    f.cam.update(LIVE, &all);
                }
                assert_eq!(in_picture(&frames[0], &all), in_picture(&frames[1], &some));
                let [a, b] = &mut frames;
                let (a, b) = (painted(a, &all), painted(b, &some));
                assert!(a.0 == b.0, "triangles at {x},{z}, step {k}");
                assert!(a.1 == b.1, "limbs at {x},{z}, step {k}");
                limbs += a.1.len();
                let shown = &some.play.as_ref().unwrap().fighters;
                for (i, f) in shown.iter().enumerate() {
                    if f.shown.is_none() {
                        assert_eq!(some.actors[i].at, new.actors[i].at);
                        spared += 1;
                    }
                }
            }
        }
        assert!(limbs > 500 && spared > 20_000, "{limbs} {spared}");
    }

    #[test]
    fn whoever_reaches_into_the_picture_is_blended_from_afar() {
        let mut s = Server::world();
        for _ in 0..90 {
            step(&mut s, Pad::default());
        }
        let old = step(&mut s, Pad::default());
        let mut new = s.snapshot().clone();
        let me = new.actors[0].at;
        let far: Vec<usize> = (1..new.play.as_ref().unwrap().fighters.len())
            .filter(|&i| new.actors[i].at.distance(me) > 90.)
            .filter(|&i| !stay::empty(&new.actors[i], &new.play.as_ref().unwrap().fighters[i]))
            .collect();
        let seen = |s: &Snapshot, i: usize| s.seen(&old, 8.)[i];
        let [caster, rider, healer, healed, other] = far[..5] else {
            panic!("a world without bodies")
        };
        assert!(far.iter().all(|&i| !seen(&new, i)));
        let mut near = |i: usize, at: Vec2| new.actors[i].at = at;
        // A mount whose rider the picture shows, and somebody at its edge who is healed from afar.
        near(rider, me + vec2(3., 0.));
        near(healed, me + vec2(0., 9.));
        let ray = Effect::new(Ray(Beam), caster, me, me, 1.);
        new.effects.push(ray);
        let play = new.play.as_mut().unwrap();
        play.fighters[rider].saddle = Some(other);
        play.fighters[healer].tether = Some(play::Tether {
            target: healed,
            lost: 0,
        });
        for i in [caster, rider, healer, healed, other] {
            assert!(seen(&new, i), "{i}");
        }
        assert!(far[5..].iter().all(|&i| !seen(&new, i)));
    }
}
