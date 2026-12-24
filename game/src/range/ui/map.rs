//! The round map: what is near the player, turned like the camera.
use super::{
    Motion, atlas,
    layout::{self, Spot},
    page::*,
};
use crate::grounds::Session;
use bellward_effects::{
    Camera, Range,
    sim::{Body, Snapshot, items, land},
    wear,
};
use bevy::math::{Vec2, Vec3};

/// Half the width of the ground picture, in metres.
pub const EDGE: f32 = 24.;
/// Where the simulation stops loose things and the trees end.
const WORLD: f32 = 21.;
/// Metres from the middle of the map to its rim, per zoom step.
pub const REACH: [f32; 3] = [8., 13., 21.];

/// Linear color of the ground on the map, from the painted ground itself.
pub fn color(at: Vec2) -> Vec3 {
    let dab = |k: f32, s: f32| (at.x * k + s).sin() * (at.y * k * 1.13 - s).cos();
    let mottle = 1. + 0.09 * dab(0.7, 0.4) + 0.05 * dab(1.3, 2.);
    let dirt = ((0.9 - wear(at)) / 0.2).clamp(0., 1.);
    let mut c = Vec3::new(0.022, 0.040, 0.048) * mottle;
    c = c.lerp(Vec3::new(0.125, 0.098, 0.100) * mottle, dirt);
    let deep = land::depth(at);
    if deep > 0. {
        let t = (deep / 1.5).min(1.);
        c = Vec3::new(0.075, 0.20, 0.25).lerp(Vec3::new(0.016, 0.052, 0.105), t);
        if deep < 0.16 {
            c = Vec3::new(0.30, 0.31, 0.25);
        }
    }
    let past = (at.abs().max_element() - WORLD) / 1.2;
    c.lerp(Vec3::splat(0.006), past.clamp(0., 1.))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Tree,
    Rock,
    Lantern,
    Item,
    BlinkRing,
    /// Another Keeper. On the rim when out of reach.
    Keeper(usize),
}
/// A step on the ground as a step on the screen: x to the right, y down.
pub fn turn(cam: &Camera, step: Vec2) -> Vec2 {
    Vec2::new(step.dot(cam.walk(Vec2::X)), step.dot(cam.walk(Vec2::Y)))
}
/// Every mark within reach, as a share of the map radius from the middle.
pub fn marks(s: &Snapshot, cam: &Camera, reach: f32) -> Vec<(Mark, Vec2)> {
    let play = s.play.as_ref().unwrap();
    let me = s.actors[0].at;
    let near = |at: Vec2| turn(cam, at - me) / reach;
    let mut all: Vec<_> = play
        .items
        .iter()
        .map(|l| {
            let blink = items::ITEMS[usize::from(l.item)].id == items::BLINK_RING;
            let mark = if blink { Mark::BlinkRing } else { Mark::Item };
            (mark, near(l.at))
        })
        .collect();
    let people = play.fighters.len();
    for a in s.actors.iter().skip(people).filter(|a| a.hp > 0.) {
        match a.kind {
            Body::Post => all.push((Mark::Tree, near(a.at))),
            Body::Rock => all.push((Mark::Rock, near(a.at))),
            Body::Person => {}
        }
    }
    all.extend(bellward_effects::LANTERNS.map(|at| (Mark::Lantern, near(at))));
    all.retain(|(_, at)| at.length() < 0.95);
    // The ring draws over its neighbors, and Keepers over everything.
    all.sort_by_key(|(mark, _)| *mark == Mark::BlinkRing);
    all.extend((1..people).map(|j| {
        let at = near(s.actors[j].at);
        (Mark::Keeper(j), at.clamp_length_max(1.))
    }));
    all
}

pub fn paint(o: &mut Page, p: &Session, g: &Range, m: &Motion) {
    let size = Vec2::new(o.w, o.h);
    let (c, r) = layout::map(size);
    let s = g.server.snapshot();
    let cam = &g.frame.cam;
    let me = &s.actors[0];
    // The zoom glides between steps.
    let reach = m.reach;
    o.ground(c, r, |local| atlas::ground(me.at + cam.walk(local) * reach));
    let k = (r / reach).clamp(4., 9.);
    let edge = r - 1.;
    for (mark, at) in marks(s, cam, reach) {
        let q = c + at * edge;
        match mark {
            Mark::Tree => {
                o.tree(q, 0.95 * k, 0x5f9160);
            }
            Mark::Rock => {
                let b = Rect::new(q.x, q.y, 0., 0.).grow(0.50 * k);
                o.fill(b.grow(1.), k * 0.4, INK, 1.);
                o.fill(b, k * 0.38, 0xa39a96, 1.);
            }
            Mark::Lantern => {
                o.stone(q, 0.42 * k + 2.4, 0x8a4a16, 0.8);
                o.stone(q, 0.28 * k + 1.2, 0xffd27a, 1.);
            }
            Mark::Item => {
                let b = Rect::new(q.x, q.y, 0., 0.).grow(0.8 + k * 0.06);
                o.fill(b.grow(0.6), 0., INK, 0.6);
                o.fill(b, 0., 0xe7dcc0, 0.95);
            }
            Mark::BlinkRing => {
                let b = Rect::new(q.x, q.y, 0., 0.).grow(5.);
                o.fill(b.grow(1.5), 6.5, INK, 1.);
                o.fill(b, 5., 0xc88ae0, 1.);
                o.fill(b.grow(-2.8), 2.2, INK, 1.);
            }
            Mark::Keeper(j) => {
                let tone = KEEPER_TONES[s.play.as_ref().unwrap().fighters[j].keeper];
                let out = at.length() > 0.999;
                if out {
                    let dir = at.normalize();
                    o.arrow(c + dir * (r - 5.), dir, 7.5, tone);
                } else if s.actors[j].hp > 0. {
                    let dir = turn(cam, s.actors[j].dir).normalize_or(Vec2::NEG_Y);
                    o.arrow(q, dir, 7., tone);
                } else {
                    for flip in [-1., 1.] {
                        o.arrow(q, Vec2::new(flip, 0.), 3.5, 0x8c8078);
                    }
                }
            }
        }
    }
    let dir = turn(cam, me.dir).normalize_or(Vec2::NEG_Y);
    o.arrow(c, dir, 8.5, CREAM);
    o.rim(c, r + layout::RIM, layout::RIM + 0.5);
    // North turns with the ground.
    let north = c + turn(cam, Vec2::NEG_Y) * (r - 8.);
    o.rimmed(north.x, north.y + 4.8, "N", SMALL, CREAM);
    for (spot, last) in [(Spot::ZoomIn, 0), (Spot::ZoomOut, REACH.len() - 1)] {
        let b = layout::zoom_button(size, spot == Spot::ZoomIn);
        let end = p.zoom == last;
        o.slot(b, None, p.hover == Some(spot) && !end);
        let tone = if end { GHOST } else { CREAM };
        let q = b.middle();
        o.fill(Rect::new(q.x - 4., q.y - 1., 8., 2.), 0., tone, 1.);
        if spot == Spot::ZoomIn {
            o.fill(Rect::new(q.x - 1., q.y - 4., 2., 8.), 0., tone, 1.);
        }
    }
}
/// Coat colors, in the order of `grounds::KEEPERS`.
const KEEPER_TONES: [u32; 6] = [0x3fb3a4, 0xe8762f, 0xa9bb3e, 0x6c86d8, 0xb08bd6, 0xcf4a4a];

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{LIVE, Pad, Server};

    fn cam(yaw: f32, s: &Snapshot) -> Camera {
        let mut cam = Camera {
            yaw,
            ..Default::default()
        };
        cam.update(LIVE, s);
        cam
    }
    #[test]
    fn a_felled_tree_and_a_taken_item_leave_the_map() {
        let mut server = Server::grounds(35);
        let count = |server: &Server, mark: Mark| {
            let s = server.snapshot();
            let all = marks(s, &cam(0.3, s), 21.);
            all.iter().filter(|(m, _)| *m == mark).count()
        };
        let trees = count(&server, Mark::Tree);
        let items = count(&server, Mark::Item);
        assert!(trees > 3 && items > 100);
        assert_eq!(count(&server, Mark::BlinkRing), 1);
        // The real beam fells the pine beside the start.
        let aim = server.snapshot().actors[6].at;
        for _ in 0..400 {
            if server.snapshot().actors[6].hp <= 0. {
                break;
            }
            let pad = Pad {
                aim,
                ground: aim,
                action: Some(bellward_effects::sim::Action::Cast(
                    bellward_effects::sim::Spell::Beam,
                )),
                power: 3,
                ..Default::default()
            };
            server.play_step([pad, Pad::default()]);
        }
        assert!(server.snapshot().actors[6].hp <= 0.);
        assert_eq!(count(&server, Mark::Tree), trees - 1);
        for (id, mark, left) in [("P08", Mark::BlinkRing, 0), ("A01", Mark::Item, items - 1)] {
            server.stand_on(items::index(id).unwrap());
            let pad = Pad {
                pickup: true,
                ..Default::default()
            };
            server.play_step([pad, Pad::default()]);
            assert_eq!(count(&server, mark), left, "{id}");
        }
    }
    #[test]
    fn map_directions_match_the_screen_at_every_turn() {
        let server = Server::grounds(35);
        let s = server.snapshot();
        for yaw in [0., 0.7, 1.9, -2.4, 4.] {
            let cam = cam(yaw, s);
            // A place on the screen and the ground under it.
            for uv in [
                Vec2::new(0.4, 0.),
                Vec2::new(0., -0.5),
                Vec2::new(-0.3, 0.3),
            ] {
                let step = cam.mouse(uv, 0.) - cam.mouse(Vec2::ZERO, 0.);
                let at = turn(&cam, step);
                assert!(at.x.signum() == uv.x.signum() || uv.x == 0. && at.x.abs() < 0.001);
                assert!(at.y.signum() == uv.y.signum() || uv.y == 0. && at.y.abs() < 0.001);
                assert!((at.length() - step.length()).abs() < 0.001);
                // The ground picture uses the opposite turn.
                assert!(cam.walk(at).distance(step) < 0.001);
            }
            for (mark, at) in marks(s, &cam, 8.) {
                if let Mark::Keeper(j) = mark {
                    let away = s.actors[j].at - s.actors[0].at;
                    let far = away.length() > 8.;
                    assert_eq!(at.length() > 0.999, far);
                    assert!(turn(&cam, away).normalize().dot(at.normalize()) > 0.999);
                } else {
                    assert!(at.length() < 0.95);
                }
            }
        }
    }
}
