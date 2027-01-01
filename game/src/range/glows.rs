//! Light that lit windows and the lava stream throw on what is near them. What the shaders need for it
//! goes behind the lamps in the buffer of `sky.rs`.
use super::*;
use bellward_effects::{
    build::{
        Cut, Part, Place, Recipe, STOREY, TOWN,
        plan::{Hole, Light},
    },
    terrain::LAVA,
};
use std::{fmt::Write, sync::LazyLock};

/// Windows that shine at the same time.
const PANES: usize = 24;
/// Metres that the light of a window goes, as in sky.wgsl.
const FAR: f32 = 6.;
/// Metres over which the last windows fade.
const FADE: f32 = 4.;
/// Rows behind the lamps, as in `Sky` in sky.wgsl.
pub const ROWS: usize = 1 + 3 * PANES;

/// The course of the lava for sky.wgsl.
pub fn text() -> String {
    let mut out = format!("const STREAM=array<vec2f,{}>(", LAVA.len());
    for p in LAVA {
        write!(out, "vec2f({:?},{:?}),", p.x, p.y).unwrap();
    }
    let low = LAVA.into_iter().reduce(Vec2::min).unwrap() - 8.5;
    let high = LAVA.into_iter().reduce(Vec2::max).unwrap() + 8.5;
    writeln!(
        out,
        ");\nconst STREAM_BOX=vec4f({:?},{:?},{:?},{:?});",
        low.x, low.y, high.x, high.y
    )
    .unwrap();
    out
}

/// A window with a light behind it, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pane {
    at: Vec3,
    out: Vec2,
    /// Half the width.
    half: f32,
    /// Square metres of glass.
    size: f32,
    level: u8,
    /// Metres straight ahead to the next room, on its own storey and on those below it.
    free: f32,
    under: f32,
}
static ALL: LazyLock<Vec<Pane>> = LazyLock::new(|| TOWN.iter().flat_map(panes).collect());

/// The bright windows in the outer walls of a house where somebody lives.
fn panes(place: &Place) -> Vec<Pane> {
    if place.house.wear.is_empty() {
        return vec![];
    }
    let of = |part: &Part| {
        let (Recipe::Run(run), Cut::Wall(rooms)) = (&part.recipe, &part.cut) else {
            return vec![];
        };
        // A wall between two rooms has a way into each.
        let [room] = rooms[..] else {
            return vec![];
        };
        let along = (Quat::from_rotation_y(part.turn) * Vec3::X).xz();
        let out = -room.normalize_or_zero();
        let lit = run.holes.iter().filter(|h| h.1.light() == Some(Light::Lit));
        lit.map(|&(x, hole)| pane(place, part, along, out, x as f32 * 0.01, hole))
            .collect()
    };
    place.house.parts.iter().flat_map(of).collect()
}
fn pane(place: &Place, part: &Part, along: Vec2, out: Vec2, x: f32, hole: Hole) -> Pane {
    let (half, low, high) = hole.size();
    // Before the wall, not in its middle.
    let flat = part.at.xz() + along * x + out * 0.2;
    let at = place.site.to_world(flat);
    let out = place.site.to_world(flat + out) - at;
    Pane {
        at: vec3(at.x, part.at.y + (low + high) / 2., at.y),
        out,
        half,
        size: 2. * half * (high - low),
        level: part.level,
        free: free(at, out, part.level..=part.level),
        under: free(at, out, 0..=part.level.saturating_sub(1)),
    }
}
/// How far the light goes before it would shine into a room.
fn free(at: Vec2, out: Vec2, levels: std::ops::RangeInclusive<u8>) -> f32 {
    let near = |p: &&Place| p.is_building() && p.middle().distance(at) < p.tall.max(60.);
    let near: Vec<_> = TOWN.iter().filter(near).collect();
    let room = |p: Vec2| (levels.clone()).any(|s| near.iter().any(|n| n.inside(p, s.into())));
    let mut steps = (1..=(FAR * 4.) as usize).map(|i| i as f32 * 0.25);
    steps.find(|far| room(at + out * *far)).unwrap_or(FAR)
}
/// Three rows for each of the nearest windows. All that count lie in a circle well beyond the picture, and
/// the last ones are dim, so no light jumps on or off when another window comes near.
fn nearest(all: &[Pane], centre: Vec2, view: f32) -> Vec<[Vec4; 3]> {
    let edge = view + FAR + FADE;
    let far = |p: &Pane| p.at.xz().distance(centre);
    let mut near: Vec<_> = all.iter().map(|p| (far(p), p)).collect();
    near.retain(|p| p.0 < edge);
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rim = near.get(PANES).map_or(edge, |p| p.0);
    near.truncate(PANES);
    near.into_iter()
        .map(|(far, p)| {
            let dim = ((rim - far) / FADE).min(1.);
            [
                p.at.extend(dim * p.size),
                vec4(p.out.x, p.half, p.out.y, 0.),
                vec4(p.free, p.under, f32::from(p.level) * STOREY, 0.),
            ]
        })
        .collect()
}
/// All rows behind the lamps. `view` is how far the picture reaches from its middle, `lava` whether this
/// is the land where it flows.
pub fn rows(centre: Vec2, view: f32, windows: bool, lava: bool) -> Vec<Vec4> {
    let shown = if windows { &ALL[..] } else { &[] };
    let near = nearest(shown, centre, view);
    let mut out = vec![Vec4::ZERO; ROWS];
    out[0] = vec4(near.len() as f32, f32::from(u8::from(lava)), 0., 0.);
    for (to, from) in out[1..].iter_mut().zip(near.iter().flatten()) {
        *to = *from;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_windows_of_people_shine_and_all_shine_outward() {
        for place in TOWN.iter() {
            let all = panes(place);
            assert!(all.is_empty() || !place.house.wear.is_empty());
            for p in &all {
                let inside = |far: f32| place.inside(p.at.xz() + p.out * far, p.level.into());
                assert!(inside(-0.8) && !inside(0.4), "{} {p:?}", place.name);
            }
        }
        assert!(ALL.len() > 20, "{} bright windows", ALL.len());
    }
    #[test]
    fn no_window_shines_into_a_house() {
        for p in ALL.iter() {
            for b in (1..24).map(|i| i as f32 * 0.25) {
                let at = p.at.xz() + p.out * b;
                let room = |s: u8| {
                    (TOWN.iter()).any(|place| place.is_building() && place.inside(at, s.into()))
                };
                assert!(b >= p.free || !room(p.level), "{p:?} at {b}");
                assert!(b >= p.under || !(0..p.level).any(room), "{p:?} at {b}");
            }
        }
    }
    #[test]
    fn a_walk_makes_no_window_jump() {
        let light = |at: Vec2, view: f32| -> std::collections::BTreeMap<_, _> {
            let rows = nearest(&ALL, at, view);
            let name = |r: &[Vec4; 3]| (r[0].xyz().to_array().map(f32::to_bits), r[0].w);
            rows.iter().map(name).collect()
        };
        for place in TOWN.iter().filter(|p| !panes(p).is_empty()) {
            // Past the house, 10 cm at a time, with a view that widens on the way.
            for i in -300..300 {
                let step = |i: i32| {
                    let at = place.middle() + vec2(i as f32 * 0.1, i as f32 * 0.03);
                    light(at, 14. + i as f32 * 0.01)
                };
                let (a, b) = (step(i), step(i + 1));
                for k in a.keys().chain(b.keys()) {
                    let of =
                        |all: &std::collections::BTreeMap<_, f32>| all.get(k).map_or(0., |w| *w);
                    // Twice the step over the length of the fade, for at most 4 square metres.
                    let most = 4. * 2. * 0.12 / FADE;
                    assert!((of(&a) - of(&b)).abs() < most, "{} step {i}", place.name);
                }
            }
        }
    }
}
