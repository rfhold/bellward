//! Prints a fight, to see what a mob does and why. `WATCH="swordsman@30 wolf,wolf 7 20 1"` names the
//! sides, the seed, the seconds and how often everybody is told of. A new move is told at once.
use super::super::mind::Wish;
use crate::{
    bots::arena::{Entrant, stage},
    sim::{Body, beasts::Place},
};

#[test]
#[ignore = "prints a fight for whoever looks at it"]
fn a_fight_tick_by_tick() {
    let wish = std::env::var("WATCH").unwrap_or("swordsman@30 wolf,wolf,wolf 1 20".into());
    let words: Vec<_> = wish.split(' ').collect();
    let [left, right, rest @ ..] = &words[..] else {
        panic!("two sides, please");
    };
    let number = |i: usize, usual: f32| rest.get(i).map_or(usual, |v| v.parse().unwrap());
    let side = |names: &str, side| -> Vec<_> {
        let names = names.split(',');
        names.map(|n| Entrant::named(n, side).unwrap()).collect()
    };
    let all: Vec<_> = side(left, 1).into_iter().chain(side(right, 2)).collect();
    let (count, every) = (all.len(), (number(2, 1.) * 60.) as u32);
    let (mut server, mut bots) = stage(number(0, 1.) as u32, all);
    let mut before = vec![String::new(); count];
    for tick in 0..(number(1, 20.) * 60.) as u32 {
        let pads = bots.pads(server.snapshot());
        server.play_step(pads);
        let s = server.snapshot();
        let play = s.play.as_ref().unwrap();
        let time = tick as f32 / 60.;
        for t in &play.touches {
            let with = format!("{:?}", t.with);
            println!("{time:6.2}   {} -> {} {with} {:.1}", t.by, t.id, t.amount);
        }
        for id in 0..count {
            let (p, f) = (&s.actors[id], &play.fighters[id]);
            let (does, wants) = match &f.beast {
                Some(b) => {
                    let arms = f.gesture.action.map(|a| format!("{a:?}"));
                    let act = b.current().map(|m| m.name.to_string()).or(arms);
                    let place = if b.place == Place::Ground {
                        None
                    } else {
                        Some(b.place)
                    };
                    let place = place.map_or(String::new(), |p| format!("{p:?} "));
                    let mind = b.mind.as_ref().map(|m| {
                        let wish = match m.wish {
                            Wish::Go(to) => format!("Go({:.0} {:.0})", to.x, to.y),
                            Wish::Fetch(to) => format!("Fetch({:.0} {:.0})", to.x, to.y),
                            Wish::Flee(..) => "Flee".into(),
                            wish => format!("{wish:?}"),
                        };
                        let fight = format!("{:?}", m.fight)
                            .replace("Fight { ", "")
                            .replace(" }", "");
                        format!("{wish} {} {fight}", m.left)
                    });
                    (place + &act.unwrap_or_default(), mind.unwrap_or_default())
                }
                None => {
                    let hands = f.gesture.action.map_or(String::new(), |a| format!("{a:?}"));
                    let roll = if f.roll > 0 { " rolls" } else { "" };
                    (hands + roll, String::new())
                }
            };
            let news = before[id] != does;
            before[id] = does.clone();
            if p.hp <= 0. && !news || !news && !tick.is_multiple_of(every) {
                continue;
            }
            let gone = if p.kind == Body::Gone { "gone " } else { "" };
            println!(
                "{time:6.2} {id} ({:5.1} {:5.1} {:3.1}) {:4.0} v{:4.1} hp{:4.0} st{:4.0} {gone}[{does}] {wants}",
                p.at.x,
                p.at.y,
                p.lift,
                p.dir.to_angle().to_degrees(),
                p.locomotion.length(),
                p.hp,
                f.stamina,
            );
        }
    }
}
