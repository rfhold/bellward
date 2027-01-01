//! Whether everything in the world has room: no building in the water, in a cliff or in another one.
use bellward_effects::{
    build::{Place, TOWN},
    terrain::TERRAIN,
};
use glam::{Vec2, vec2};

/// These reach over the water on purpose.
const WET: [&str; 7] = [
    "watermill",
    "boathouse",
    "netshed",
    "netshed-b",
    // The houses of Stilltown stand on posts in the pool.
    "herbhouse",
    "ferryhouse",
    "reedhouse",
];

/// Metres between two buildings, so that one sees and walks between them.
const ALLEY: f32 = 4.;

fn covered(p: &Place) -> Vec<Vec2> {
    let n = (p.reach * 2.) as i32;
    (-n..=n)
        .flat_map(|i| (-n..=n).map(move |j| vec2(i as f32, j as f32) * 0.5))
        .map(|d| p.middle() + d)
        .filter(|&at| p.inside(at, 0) || p.inside(at, 1))
        .collect()
}
#[test]
fn everything_has_room() {
    let mut wrong = vec![];
    let all: Vec<_> = TOWN
        .iter()
        .filter(|p| p.is_building())
        .map(|p| (p, covered(p)))
        .collect();
    let ground = TOWN.last().unwrap();
    for (i, (a, cells)) in all.iter().enumerate() {
        for (b, other) in &all[i + 1..] {
            let gap = cells
                .iter()
                .flat_map(|p| other.iter().map(move |q| p.distance(*q)))
                .fold(f32::MAX, f32::min);
            let wet = WET.contains(&a.label.as_str()) && WET.contains(&b.label.as_str());
            // The plans of the castle stand edge to edge.
            let one = [a, b].iter().all(|p| p.label.starts_with("castle"));
            if gap < ALLEY && !one && !(wet && gap > 2.) {
                wrong.push(format!("{} and {}: {gap:.1} m", a.label, b.label));
            }
        }
        if !WET.contains(&a.label.as_str()) {
            let bank = cells
                .iter()
                .map(|p| -TERRAIN.shore(*p))
                .fold(f32::MAX, f32::min);
            if bank < 1. {
                wrong.push(format!("{} stands {bank:.1} m from the water", a.label));
            }
        }
        if cells.iter().any(|p| TERRAIN.cliff(*p).is_some()) {
            wrong.push(format!("{} stands in a cliff", a.label));
        }
        if cells.iter().any(|p| TERRAIN.field(*p).is_some()) {
            wrong.push(format!("{} stands in a field", a.label));
        }
        // Paths may end at a door, but not lead along or through a wall.
        for patch in &ground.patches {
            if let bellward_effects::build::land::Shape::Line(line, wide) = &patch.shape {
                // Narrower ones are the worn strips along walls.
                if patch.foot {
                    continue;
                }
                let ends = [line[0], line[line.len() - 1]];
                let hit = line.windows(2).flat_map(|w| {
                    let n = (w[0].distance(w[1]) / 0.2).ceil().max(1.) as i32;
                    let side = (w[1] - w[0]).normalize_or_zero().perp() * *wide;
                    (0..=n).flat_map(move |k| {
                        let p = w[0].lerp(w[1], k as f32 / n as f32);
                        [(p, p), (p, p + side), (p, p - side)]
                    })
                });
                let hit: Vec<_> = hit
                    .filter(|(p, _)| ends.iter().all(|e| e.distance(*p) > 2.2))
                    .filter(|(_, q)| a.inside(*q, 0))
                    .collect();
                if let Some((p, _)) = hit.first() {
                    let much = hit.len();
                    wrong.push(format!(
                        "a path hits {} near {p:.1} ({much}) half {wide} {:?} from {:.0} to {:.0}",
                        a.label, patch.soil, ends[0], ends[1]
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
