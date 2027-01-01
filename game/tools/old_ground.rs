//! For tools/new_ground.sh, which runs it inside c907b67: writes down what carries feet there at every
//! place that somebody could have used.
use bellward_effects::sim::{WORLD, foot, land::depth_at};
use glam::vec2;
use std::io::Write;
#[test]
fn old_ground() {
    let (low, high) = (
        (WORLD.low * 4.).ceil().as_ivec2(),
        (WORLD.high * 4.).floor().as_ivec2(),
    );
    let rows: Vec<i32> = (low.y..high.y).collect();
    let parts: Vec<Vec<u8>> = std::thread::scope(|s| {
        let half = rows.len() / 2;
        let work = move |rows: Vec<i32>| {
            let mut out = vec![];
            for z in rows {
                for x in low.x..high.x {
                    let p = vec2(x as f32 + 0.5, z as f32 + 0.5) / 4.;
                    let levels = if (WORLD.stand(p, 20.) - WORLD.stand(p, 0.)).abs() < 0.01 {
                        1
                    } else {
                        21
                    };
                    let mut last = f32::NAN;
                    for l in 0..levels {
                        let y = WORLD.stand(p, l as f32);
                        if y == last || l > 0 && (y - l as f32).abs() > 0.8 {
                            continue;
                        }
                        last = y;
                        if depth_at(p, y) > 0.3 {
                            continue;
                        }
                        let open = |q| {
                            let v = WORLD.stand(q, y);
                            (v - y).abs() < 1.2 && foot::reached(q, foot::storey_at(q, v))
                        };
                        let me = open(p);
                        let held = me
                            || (0..8).any(|i| {
                                let d = glam::Vec2::from_angle(i as f32 * 0.785);
                                open(p + d * 0.5) || open(p + d)
                            });
                        if !held {
                            continue;
                        }
                        for v in [p.x, p.y, y] {
                            out.extend(v.to_le_bytes());
                        }
                        out.push(u8::from(WORLD.room(p, y)) | u8::from(me) << 1);
                    }
                }
            }
            out
        };
        let first = rows[..half].to_vec();
        let a = s.spawn(move || work(first));
        let rest: Vec<i32> = (low.y..high.y).skip(half).collect();
        let b = s.spawn(move || work(rest));
        vec![a.join().unwrap(), b.join().unwrap()]
    });
    let mut f = std::fs::File::create(std::env::var("OLD_GROUND").unwrap()).unwrap();
    for p in &parts {
        f.write_all(p).unwrap();
    }
    println!(
        "{} places",
        parts.iter().map(|p| p.len() / 13).sum::<usize>()
    );
}
