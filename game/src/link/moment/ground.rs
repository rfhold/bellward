//! The map of the ground that is new since c907b67, `assets/land/rebuilt.txt`. `tools/new_ground.sh`
//! writes it. A sum for each square of the land says for which ground that was.
use super::*;
use std::fmt::Write;

const WRITE: &str = "tools/new_ground.sh";
const SQUARE: f32 = 32.;
const HEAD: &str = "\
# Ground that is not what it was in c907b67, before the caves, the island, the mansion and the new castle:
# another floor, something solid that is new or gone, or a place that nobody reaches any more.
# Files of worlds from before then are looked after there once, see src/link/moment.rs, and nowhere else.
# tools/new_ground.sh writes this file. Whoever changes ground or walls has to run it.
# Tiles of a quarter of a metre: z, then x or x+more, with a bit for every metre of height in hex, 1 if there is none.
# After = the sums of the ground of today in squares of 32 m, one line from west to east for each row.
";

/// The caves have rules of their own, and nobody was in the sky.
fn counts(p: Vec2) -> bool {
    !TERRAIN.sky(p) && !TERRAIN.pit.as_ref().is_some_and(|q| q.covers(p))
}
/// Every floor over a place.
fn floors(p: Vec2) -> impl Iterator<Item = f32> {
    let one = (WORLD.stand(p, 20.) - WORLD.stand(p, 0.)).abs() < 0.01;
    let mut last = f32::NAN;
    (0..if one { 1 } else { 21 }).filter_map(move |l| {
        let y = WORLD.stand(p, l as f32);
        let new = y != last;
        last = y;
        new.then_some(y)
    })
}
fn sums() -> Vec<Vec<u32>> {
    let size = ((WORLD.high - WORLD.low) / SQUARE).ceil().as_ivec2();
    let side = (SQUARE * 4.) as i32;
    let sum = |x: i32, z: i32| {
        let mut sum = 0x811c_9dc5_u32;
        for i in 0..side * side {
            let at = vec2((i % side) as f32 + 0.5, (i / side) as f32 + 0.5) / 4.;
            let p = WORLD.low + vec2(x as f32, z as f32) * SQUARE + at;
            if p.cmpgt(WORLD.high).any() || !counts(p) {
                continue;
            }
            for y in floors(p) {
                let open = foot::reached(p, foot::storey_at(p, y));
                let word = (y * 100.).round() as i32 as u32;
                let word = word << 2 | u32::from(WORLD.room(p, y)) << 1 | u32::from(open);
                sum = (sum ^ word).wrapping_mul(0x0100_0193).rotate_left(5);
            }
        }
        sum
    };
    let row = |z| (0..size.x).map(|x| sum(x, z)).collect();
    (0..size.y).map(row).collect()
}
#[test]
fn the_map_of_new_ground_fits_the_ground() {
    let text = include_str!("../../../assets/land/rebuilt.txt");
    let row = |l: &str| -> Vec<u32> {
        let words = l.trim_start_matches('=').split_whitespace();
        words.map(|w| u32::from_str_radix(w, 16).unwrap()).collect()
    };
    let old: Vec<_> = text
        .lines()
        .filter(|l| l.starts_with('='))
        .map(row)
        .collect();
    let new = sums();
    let mut wrong = vec![];
    for (z, row) in new.iter().enumerate() {
        for (x, sum) in row.iter().enumerate() {
            if old.get(z).and_then(|r| r.get(x)) != Some(sum) {
                wrong.push(WORLD.low + vec2(x as f32, z as f32) * SQUARE);
            }
        }
    }
    assert!(
        wrong.is_empty() && old.len() == new.len(),
        "\n\nThe ground or a building has changed, and assets/land/rebuilt.txt does not know it: old worlds \
         would wake in new walls.\nWrite the map again with\n\n    {WRITE}\n\nChanged in {} squares of \
         {SQUARE} m, from these corners on: {:?}\n",
        wrong.len(),
        &wrong[..wrong.len().min(12)]
    );
}
/// `OLD_GROUND` is what `tools/old_ground.rs` wrote down.
#[test]
#[ignore = "writes the map, for tools/new_ground.sh"]
fn write_the_map_of_new_ground() {
    let raw = std::fs::read(std::env::var("OLD_GROUND").unwrap()).unwrap();
    let mut tiles: BTreeMap<(i32, i32), u32> = BTreeMap::new();
    for r in raw.chunks(13) {
        let v = |i: usize| f32::from_le_bytes(r[i * 4..i * 4 + 4].try_into().unwrap());
        let (p, y) = (vec2(v(0), v(1)), v(2));
        if !counts(p) {
            continue;
        }
        let now = WORLD.stand(p, y);
        let (room, reached) = (r[12] & 1 != 0, r[12] & 2 != 0);
        // What lay in something low could not be walked to before either.
        let gone = room && reached && !foot::reached(p, foot::storey_at(p, now));
        if (now - y).abs() > 0.05 || WORLD.room(p, now) != room || gone {
            let t = (p * 4.).floor().as_ivec2();
            *tiles.entry((t.y, t.x)).or_default() |= 1 << (y.round().clamp(0., 31.) as u32);
        }
    }
    let mut runs: Vec<(i32, i32, i32, u32)> = vec![];
    for ((z, x), bits) in tiles {
        match runs.last_mut() {
            Some(r) if r.0 == z && r.2 + 1 == x && r.3 == bits => r.2 = x,
            _ => runs.push((z, x, x, bits)),
        }
    }
    let mut text = HEAD.to_string();
    for row in runs.chunk_by(|a, b| a.0 == b.0) {
        write!(text, "{}", row[0].0).unwrap();
        for (_, from, to, bits) in row {
            write!(text, " {from}").unwrap();
            if to > from {
                write!(text, "+{}", to - from).unwrap();
            }
            if *bits != 1 {
                write!(text, ":{bits:x}").unwrap();
            }
        }
        text.push('\n');
    }
    for row in sums() {
        let words: Vec<_> = row.iter().map(|s| format!("{s:x}")).collect();
        writeln!(text, "= {}", words.join(" ")).unwrap();
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/land/rebuilt.txt");
    std::fs::write(path, text).unwrap();
    println!("{} runs of tiles in {path}", runs.len());
}
