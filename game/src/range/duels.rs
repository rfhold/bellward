//! Capture scenes of fights against one or more mobs, at the level at which people meet the kind.
//! `duel/goblin/roll/162/-49/3` rolls away from three goblins there, `circle` walks round them and
//! `back` only backs away. `maul` walks up to them and swings the ogre's maul. The next number
//! changes the start. `boss/troll/right/6/18/8` plays one move of a boss, and one more number puts
//! the same boss at rest beside it.
//! It prints when each move begins, and with how much health.
use super::*;
use bellward_effects::bots::arena::Entrant;
use bellward_effects::sim::beasts::Clip;
use bellward_effects::sim::{Action, Beast, Body, Button, DT, Pad, Part, Server, Spell};
use glam::Vec3Swizzles;

pub fn scene(g: &mut Range, name: &str, t: u32) -> bool {
    if let Some(spec) = name.strip_prefix("boss/") {
        boss(g, spec, t);
        return true;
    }
    let Some(spec) = name.strip_prefix("duel/") else {
        return false;
    };
    let mut parts = spec.split('/');
    let kind = Beast::named(parts.next().unwrap()).expect("no such animal");
    let does = parts.next().unwrap_or("");
    let mut next = |usual: f32| parts.next().and_then(|v| v.parse().ok()).unwrap_or(usual);
    let (at, count, seed) = (Vec2::new(next(0.), next(0.)), next(1.) as usize, next(0.));
    let (level, power) = match kind {
        Beast::Goblin | Beast::Skeleton => (5, 1),
        Beast::Imp | Beast::Zombie | Beast::Wolf => (10, 2),
        Beast::Spider | Beast::Scorpion | Beast::Bull => (15, 2),
        Beast::Bear | Beast::Werewolf | Beast::Unicorn => (30, 3),
        Beast::Vampire => (35, 3),
        Beast::Crab => (8, 1),
        _ => (20, 2),
    };
    if t == 0 {
        let me = Entrant::named(&format!("fighter@{level}"), 1).unwrap();
        let way = Vec2::from_angle(seed * 0.7);
        let part = |at, dir, kit, skills| Part {
            name: "One".into(),
            at,
            dir,
            human: 0,
            kit,
            runes: 5000,
            skills,
        };
        let kit = if does == "maul" { vec!["A07"] } else { me.kit };
        let mut people = vec![part(at + way * 8., -way, kit, me.skills)];
        people.extend((0..count).map(|k| {
            let beside = k.div_ceil(2) as f32 * if k % 2 == 0 { 2.4 } else { -2.4 };
            part(at + way.perp() * beside, way, vec![], Default::default())
        }));
        g.server = Server::open_to(&people, count + 1);
        g.server.loose(kind, &(1..=count).collect::<Vec<_>>());
        for a in g.server.stage().0.iter_mut().filter(|a| a.kind.rooted()) {
            if a.at.distance(at) < 14. {
                (a.kind, a.hp) = (Body::Gone, 0.);
            }
        }
        let others = g.server.stage().0.iter_mut().skip(count + 1);
        for a in others.filter(|a| matches!(a.kind, Body::Beast(_)) && a.at.distance(at) < 50.) {
            (a.kind, a.hp) = (Body::Gone, 0.);
        }
        if kind == Beast::Troll {
            // Fresh, it has only half of its moves.
            g.server.stage().0[1].hp *= 0.5;
        }
    }
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let p = &s.actors[0];
    let gap = |i: usize| s.actors[i].at.distance(p.at);
    let near = (1..=count).min_by(|a, b| {
        let dead = |i: usize| s.actors[i].hp <= 0.;
        dead(*a).cmp(&dead(*b)).then(gap(*a).total_cmp(&gap(*b)))
    });
    let one = near.unwrap();
    let q = &s.actors[one];
    let to = q.at - p.at;
    let (far, ahead) = (to.length(), to.normalize_or(Vec2::X));
    // Between the two, so that a close view has both in it.
    let middle = to.clamp_length_max(9.) * 0.5;
    let aside = g.frame.cam.aside;
    g.frame.cam.aside = if t == 0 {
        middle
    } else {
        aside + (middle - aside) * 0.08
    };
    let mut pad = Pad {
        aim: q.at,
        ground: q.at,
        power,
        ..Pad::default()
    };
    let (mut busy, mut lands) = (false, f32::MAX);
    for i in 1..=count {
        let Some(b) = play.fighters[i].beast.as_ref() else {
            continue;
        };
        let Some(act) = b.act else { continue };
        busy = true;
        if act.time < DT * 1.5
            && let Some(m) = b.current()
        {
            let far = gap(i);
            println!(
                "MOVE {t} {} of {i} far {far:.1} health {:.0} its {:.0}",
                m.name, p.hp, s.actors[i].hp
            );
        }
        if let Some(now) = b.striking().filter(|_| gap(i) < 9.) {
            let hits = b.model().hits(act.clip).iter().map(|h| h - now);
            lands = hits.filter(|t| *t > 0.).fold(lands, f32::min);
        }
        // A charge has no moment of its own. It hits whoever stands in its way.
        let off = p.at - s.actors[i].at;
        let along = off.dot(s.actors[i].dir);
        let hits = act.clip == Clip::Charge && off.perp_dot(s.actors[i].dir).abs() < 1.4;
        if hits && along > 0. {
            lands = lands.min((along - 1.8).max(0.05) / 9.);
        }
    }
    // In bursts, so that the light does not hide what the mobs do.
    if q.hp > 0. && (!busy || count > 1) && t % 150 < 50 {
        pad.action = Some(Action::Cast(Spell::Beam));
    }
    if q.hp <= 0. {
        pad.movement = Vec2::ZERO;
    } else if does == "roll" {
        let flies = |at: Vec2, v: Vec2| {
            let (off, way) = (p.at - at, v.normalize_or(Vec2::X));
            let along = off.dot(way);
            (along > 0. && off.perp_dot(way).abs() < 1.).then(|| along / v.length().max(1.))
        };
        let arrows = play.arrows.iter().filter(|a| a.owner != 0 && !a.spent);
        let arrows = arrows.filter_map(|a| flies(a.at.xz(), a.velocity.xz()));
        let stones = play
            .missiles
            .iter()
            .filter_map(|m| flies(m.at, m.way * 14.));
        let webs = play.webs.iter().filter(|w| w.left > 0.);
        let webs = webs.filter_map(|w| flies(w.at, w.way * 14.));
        let next = arrows.chain(stones).chain(webs).fold(lands, f32::min);
        if next < 0.16 && play.fighters[0].roll == 0 {
            let side = ahead.perp();
            let side = if side.dot(at - p.at) < 0. {
                -side
            } else {
                side
            };
            (pad.roll, pad.action, pad.movement) = (true, None, side);
        } else if far < 6. {
            // Never far from where it began, so that nothing hides the two.
            let home = (at - p.at) / 7.;
            pad.movement = (home * home.length() - ahead).normalize_or_zero();
        }
    } else if does == "maul" {
        pad.movement = if far > 1.9 { ahead } else { Vec2::ZERO };
        pad.action = (far < 2.2).then_some(Action::Axe);
        if play.cues.iter().any(|c| c.owner == 0 && c.age == 1) {
            println!("MAUL {t}");
        }
    } else if does == "close" {
        pad.movement = if far > 1.8 { ahead } else { Vec2::ZERO };
    } else if does == "back" {
        pad.movement = if far < 8. { -ahead } else { Vec2::ZERO };
    } else {
        pad.movement = (ahead.perp() + ahead * (far - 4.).clamp(-1., 1.)).normalize();
    }
    g.server.play_step([pad]);
    true
}
/// One move of a boss against a person who stands `GAP` metres before it:
/// `boss/troll/right/6/18/8`. Prints when the move begins, strikes and ends.
fn boss(g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let kind = Beast::named(parts.next().unwrap()).expect("no such animal");
    let key = match parts.next().unwrap_or("left") {
        "right" => Button::Right,
        "space" => Button::Space,
        "1" => Button::One,
        "2" => Button::Two,
        "3" => Button::Three,
        _ => Button::Left,
    };
    let mut next = |usual: f32| parts.next().and_then(|v| v.parse().ok()).unwrap_or(usual);
    let (at, gap) = (Vec2::new(next(0.), next(0.)), next(6.));
    let twin = next(0.) > 0.;
    let way = Vec2::X;
    if t == 0 {
        let person = Entrant::named("fighter@30", 1).unwrap();
        let people = [(at, way), (at + way * gap, -way)].map(|(at, dir)| Part {
            name: "One".into(),
            at,
            dir,
            human: 0,
            kit: person.kit.clone(),
            runes: 0,
            skills: person.skills.clone(),
        });
        g.server = Server::open_to(&people, 2);
        g.server.become_beast(kind);
        let (actors, play) = g.server.stage();
        if twin {
            // The same animal once more in place of the person, at rest.
            actors[1] = actors[0].clone();
            actors[1].at = at + way * gap;
            play.fighters[1] = play.fighters[0].clone();
        }
        for a in actors.iter_mut().skip(2) {
            let near = a.at.distance(at) < 50.;
            if a.kind.rooted() && a.at.distance(at) < 18.
                || matches!(a.kind, Body::Beast(_)) && near
            {
                (a.kind, a.hp) = (Body::Gone, 0.);
            }
        }
    }
    g.frame.cam.aside = way * (gap * 0.5).min(4.5);
    let s = g.server.snapshot();
    let f = &s.play.as_ref().unwrap().fighters;
    let b = f[0].beast.as_ref().unwrap();
    if let Some(act) = b.act.filter(|a| a.time < DT * 1.5) {
        let m = b.model();
        println!(
            "ACT {t} {:?} length {:.2} hits {:?} hold {:?} mark {:?}",
            act.clip,
            m.length(act.clip),
            m.hits(act.clip),
            m.hold(act.clip),
            m.by(act.clip)
        );
    }
    let aim = s.actors[0].at + way * gap;
    let press = (2..100).contains(&t).then_some(key);
    let before = s.actors[1].hp;
    let boss = Pad {
        aim,
        ground: aim,
        press,
        ..Pad::default()
    };
    let look = if twin { aim + way } else { at };
    let other = Pad {
        aim: look,
        ground: look,
        ..Pad::default()
    };
    g.server.play_step([boss, other]);
    let now = g.server.snapshot().actors[1].hp;
    if now < before {
        println!("HIT {t} {:.0}", before - now);
    }
}
