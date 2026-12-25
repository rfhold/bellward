//! The same long brawl gives the same numbers to the last bit as before they moved into the
//! balance file. `RECORD_FIGHT=1` writes the record anew.
mod fixed;
use bellward_effects::sim::{Action::*, Spell::*, items::*, *};
use glam::{Vec2, vec2};

const RECORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/fight.txt");
const SPELLS: [Spell; 21] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Burst, Strike, Shield, Wall, Dome, Link, Mend,
    Revive, Push, Gust, Vortex, Ice, Flash, Lance,
];
const ARMS: [&[&str]; 6] = [
    &["F02", "G02"],
    &["A03", "H02", "J03", "K03"],
    &["C02", "D03", "K07"],
    &["I01", "L04"],
    &["I02", "K05", "M01"],
    &["E03", "J04"],
];

/// Dice that do not change with a library.
struct Dice(u32);
impl Dice {
    fn roll(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % n
    }
    fn way(&mut self) -> Vec2 {
        Vec2::from_angle(self.roll(628) as f32 / 100.)
    }
}

fn brawl(mut s: Server, seed: u32) -> Vec<String> {
    let mut dice = Dice(seed);
    {
        let (actors, play) = s.stage();
        for (i, f) in play.fighters.iter_mut().enumerate() {
            for id in ARMS[i] {
                f.gear.equip(index(id).expect("no such item"));
            }
            f.gear.book = PAGES.map(Page::new).to_vec();
            if i > 0 {
                let mut bag = Thing::new(index(RUNE_BAG).unwrap());
                bag.runes = [400; 7];
                let _ = f.gear.stow(bag);
            }
            for id in ["T01", "T02"] {
                let _ = f.gear.stow(Thing {
                    count: 4,
                    ..Thing::new(index(id).unwrap())
                });
            }
            actors[i].at = Vec2::from_angle(i as f32) * 2.;
        }
    }
    let mut pads = [Pad::default(); 6];
    let mut left = [0; 6];
    let mut sum = 0xcbf2_9ce4_8422_2325_u64;
    let mut out = vec![];
    for tick in 0..60 * 90_u32 {
        for i in 0..6 {
            let snap = s.snapshot();
            let play = snap.play.as_ref().unwrap();
            let at = snap.actors[i].at;
            let pad = &mut pads[i];
            (pad.roll, pad.ring, pad.quaff, pad.own) = (false, None, false, None);
            if left[i] > 0 {
                left[i] -= 1;
            } else {
                left[i] = 6 + dice.roll(90);
                let who = dice.roll(9) as usize;
                let target = if who < 6 && who != i {
                    snap.actors[who].at
                } else {
                    // Now and then a tree or a boulder.
                    let rooted = snap.actors.iter().skip(6).filter(|a| a.kind != Body::Gone);
                    let near =
                        rooted.min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)));
                    near.map_or(Vec2::ZERO, |a| a.at)
                };
                pad.aim = target;
                pad.ground = target;
                pad.movement = match dice.roll(4) {
                    0 => Vec2::ZERO,
                    1 => (vec2(0., 0.) - at).normalize_or_zero(),
                    2 => dice.way(),
                    _ => (target - at).normalize_or_zero(),
                };
                pad.sprint = dice.roll(4) == 0;
                pad.off = dice.roll(3) == 0;
                pad.power = 1 + dice.roll(3) as u8;
                pad.action = match dice.roll(12) {
                    0 => None,
                    1 => Some(Block),
                    2..=5 => {
                        let mine = play.fighters[i].gear.action(MAIN);
                        mine.or(Some(Punch))
                    }
                    _ => Some(Cast(SPELLS[dice.roll(21) as usize])),
                };
                pad.roll = dice.roll(6) == 0;
                pad.quaff = dice.roll(8) == 0;
                pad.own = (dice.roll(8) == 0).then(|| [1, 4, 5][dice.roll(3) as usize]);
            }
        }
        s.play_step(pads);
        let mut add = |x: u32| {
            sum = (sum ^ u64::from(x)).wrapping_mul(0x100_0000_01b3);
        };
        let snap = s.snapshot();
        let play = snap.play.as_ref().unwrap();
        for a in &snap.actors {
            for x in [a.hp, a.at.x, a.at.y, a.heat, a.chill] {
                add(x.to_bits());
            }
        }
        for f in &play.fighters {
            for x in [f.stamina, f.wet, f.frozen, f.draw] {
                add(x.to_bits());
            }
            f.gear.runes().iter().for_each(|&n| add(n.into()));
            f.gear.book.iter().for_each(|p| add(p.uses.into()));
            add(f.haste);
            // What work brings is told since there are skills. It is no part of a fight.
            let old = |e: &&Event| !matches!(e, Event::Found { .. } | Event::Level(..));
            add(f.events.iter().filter(old).count() as u32);
        }
        for t in &play.touches {
            add(t.amount.to_bits());
        }
        add(snap.effects.len() as u32);
        if tick % 600 == 599 {
            let hp: Vec<_> = snap.actors[..6]
                .iter()
                .map(|a| format!("{:.3}", a.hp))
                .collect();
            let worn = snap.actors[6..].iter().filter(|a| a.hp < 100.).count();
            out.push(format!("{sum:016x} {} worn {worn}", hp.join(" ")));
        }
        // Nobody stays down, so that the brawl goes on.
        if tick % 240 == 239 {
            for (a, f) in {
                let (actors, play) = s.stage();
                actors.iter_mut().zip(&mut play.fighters)
            } {
                if a.hp <= 0. {
                    a.hp = 100.;
                }
                f.gear.book = PAGES.map(Page::new).to_vec();
            }
        }
    }
    out
}

#[test]
fn numbers_from_the_file_fight_as_before() {
    let mut now = vec![];
    for seed in [3, 77, 2026] {
        now.push(format!("sandbox {seed}"));
        now.extend(brawl(fixed::sandbox(seed), seed));
        now.push(format!("grounds {seed}"));
        now.extend(brawl(fixed::grounds(seed), seed + 1));
    }
    let now = now.join("\n") + "\n";
    if std::env::var_os("RECORD_FIGHT").is_some() {
        std::fs::write(RECORD, &now).unwrap();
    }
    let then = std::fs::read_to_string(RECORD).unwrap();
    for (now, then) in now.lines().zip(then.lines()) {
        assert_eq!(now, then);
    }
    assert_eq!(now.len(), then.len());
}
