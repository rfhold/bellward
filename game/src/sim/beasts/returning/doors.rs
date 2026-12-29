use super::{Beast::*, Herd};
use crate::{
    build::{TOWN, land::doors},
    sim::{Body, WORLD, start::GROWN},
    terrain::{Area, Site, TERRAIN, cave},
};
use glam::{Vec2, vec2};
use std::sync::LazyLock;

static GATES: LazyLock<Vec<(Vec2, Vec2)>> = LazyLock::new(|| {
    TOWN.iter()
        .filter(|b| b.name.ends_with("barn"))
        .flat_map(|b| {
            doors(&b.site.plan.storeys[0]).into_iter().map(|(p, n, _)| {
                let at = b.site.to_world(p - n * 0.8);
                (at, (b.site.to_world(p + n) - at).normalize())
            })
        })
        .collect()
});

/// Keep the first few steps out of the barn clear for visitors and returning cattle.
pub(in crate::sim::beasts) fn by_gate(at: Vec2) -> bool {
    GATES.iter().any(|&(inside, way)| {
        let offset = at - inside;
        (-0.5..4.).contains(&offset.dot(way)) && offset.perp_dot(way).abs() < 2.
    })
}

/// A fixed way out for the herds of the island. A herd released elsewhere stays there.
pub(super) fn exit(herd: &Herd, from: Vec2) -> Option<(Vec2, f32, Vec2)> {
    let at = herd.at;
    let t = &*TERRAIN;
    if herd.lift < 0.
        || !t
            .herds
            .iter()
            .any(|&(kind, _, p, _, lift)| kind == herd.kind && p == at && lift == herd.lift)
    {
        return None;
    }
    let door = |names: &[&str]| {
        t.landmarks
            .iter()
            .copied()
            .filter(|m| matches!(m.site, Site::Local(i, _) if names.contains(&t.models[i].name.as_str())))
            .min_by(|a, b| {
                a.at.distance_squared(at)
                    .total_cmp(&b.at.distance_squared(at))
            })
    };
    let (p, way, height) = match herd.kind {
        Donkey | Cow | Bull => {
            let &(p, way) = GATES.iter().min_by(|a, b| {
                a.0.distance_squared(at)
                    .total_cmp(&b.0.distance_squared(at))
            })?;
            (p, way, 0.)
        }
        Wolf | Ogre | Bear | Goblin => {
            let m = door(match herd.kind {
                Goblin => &["hills-burrow", "den-dugout", "den-bole"][..],
                Wolf => &["tundra-den", "den-cleft", "den-snag"],
                Bear if t.area(at) == Area::Tundra => &["tundra-den", "den-cleft", "den-snag"],
                _ => &["hills-den", "den-root"],
            })?;
            let p = if cave::ramp(m.at).is_some() {
                cave::top(m.at)
            } else {
                m.place(vec2(0., -0.85))
            };
            (p, m.place(Vec2::Y) - m.at, 0.)
        }
        Goat | Ibex => {
            let (name, edge, high) = if herd.kind == Goat {
                ("hills-ledge", vec2(2., 1.2), 1.36)
            } else {
                ("tundra-crag", vec2(-0.5, 0.4), 2.05)
            };
            let m = door(&[name])?;
            (m.place(edge), m.place(Vec2::Y) - m.at, high * m.size)
        }
        Owl => {
            let m = door(&["haunted-hollow"])?;
            (m.place(vec2(0., 1.35)), m.place(Vec2::Y) - m.at, 0.)
        }
        Imp => {
            let m = door(&["waste-vent"])?;
            (m.at, from - m.at, 0.74 * m.size)
        }
        Unicorn => {
            let m = door(&["meadows-ring"])?;
            (m.at, m.place(Vec2::Y) - m.at, 0.)
        }
        Horse => {
            let trees = GROWN
                .iter()
                .filter(|(p, kind)| *kind == Body::Post && at.distance(*p) < herd.radius + 5.);
            let (p, _) = trees
                .flat_map(|(q, _)| herd.spots.iter().map(move |&p| (p, p.distance_squared(*q))))
                .min_by(|a, b| a.1.total_cmp(&b.1))?;
            (p, at - p, 0.)
        }
        Crab => {
            let slope = |d| t.shore(from + d) - t.shore(from - d);
            let landward = -vec2(slope(Vec2::X), slope(Vec2::Y)).try_normalize()?;
            let p = from + landward * (t.shore(from) - 0.11);
            (p, landward, 0.)
        }
        _ => return None,
    };
    let lift = WORLD.stand(p, height);
    WORLD
        .room(p, lift)
        .then(|| (p, lift, way.normalize_or(Vec2::Y)))
}
