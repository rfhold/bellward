//! Capture scenes about dying: `ghosts`, `giving-up`, `rising`, `grave`, `name`, `shore`, `among` spells
//! and other ghosts, `far` from the grave, a `crowd` of twelve with six ghosts, and `life`: revived
//! by a friend once, and once back from the grave. In the River road world: `inn-grave` of somebody
//! who died inside, and `inn-ghost` on its upper floor.
use super::*;
use crate::grounds::Session;
use bellward_effects::{
    build::{STOREY, TOWN},
    sim::{Pad, Part, Server, Spell, WORLD, foot, play::Action},
};

/// Where everybody walks once they are dead or have watched long enough.
struct Role {
    part: Part,
    dies: bool,
    gives_up: bool,
    goes: Vec2,
    casts: Option<(Spell, [f32; 2])>,
}
fn role(name: &str, human: usize, at: [f32; 2], kit: &[&'static str], goes: [f32; 2]) -> Role {
    Role {
        part: Part {
            name: name.into(),
            at: at.into(),
            dir: Vec2::Y,
            human,
            kit: kit.to_vec(),
            runes: 40,
            skills: Default::default(),
        },
        dies: false,
        gives_up: false,
        goes: goes.into(),
        casts: None,
    }
}
const PLATE: &[&str] = &["A03", "J07", "K07", "L07", "M01"];
const CLOTH: &[&str] = &["F02", "G02", "J06", "K06", "L06", "M03"];
const GUARD: &[&str] = &["A04", "H04", "J04", "K04", "L04", "M04"];

fn cast(name: &str) -> Option<Vec<Role>> {
    let dead = |r: Role| Role { dies: true, ..r };
    let free = |r: Role| Role {
        dies: true,
        gives_up: true,
        ..r
    };
    Some(match name {
        "ghosts" => vec![
            dead(role("player", 3, [-1.4, -0.9], CLOTH, [-0.4, 0.9])),
            dead(role("Wren", 1, [3.4, -1.3], PLATE, [2.4, 0.5])),
            free(role("Ash", 4, [-4.2, -1.6], GUARD, [-2.6, 0.9])),
            role("Reed", 0, [-1.7, 1.9], CLOTH, [-1.7, 1.9]),
            role("Tarn", 2, [1.2, 1.4], PLATE, [1.2, 1.4]),
        ],
        "giving-up" => vec![
            free(role("player", 3, [0., -0.6], CLOTH, [0.9, 0.8])),
            role("Reed", 0, [-1.7, 1.2], CLOTH, [-1.7, 1.2]),
        ],
        "rising" | "grave" => vec![
            free(role("player", 5, [-0.4, -0.9], PLATE, [-0.4, 0.6])),
            role("Reed", 0, [2., -0.9], CLOTH, [1.2, -0.2]),
        ],
        // Somebody else's grave, with its owner beside it.
        "name" => vec![
            role("player", 0, [1.8, 0.2], CLOTH, [0.9, -0.1]),
            free(role("Wren", 1, [-0.3, -0.5], PLATE, [-1.3, 0.4])),
        ],
        // The pond begins one metre from the body.
        "shore" => vec![
            free(role("player", 5, [0.6, -2.9], PLATE, [1.6, -0.6])),
            role("Reed", 0, [-1.6, -1.2], CLOTH, [-1.6, -1.2]),
        ],
        "far" => vec![free(role("player", 3, [16., 9.], CLOTH, [-3., 3.]))],
        "among" => {
            let casts = |r: Role, spell, at| Role {
                casts: Some((spell, at)),
                ..r
            };
            vec![
                dead(role("player", 3, [-1., 0.9], CLOTH, [-2.4, 0.])),
                // Into a tree, a rock, over water, and one behind the other.
                dead(role("Wren", 1, [-2.2, 2.6], PLATE, [-3., 1.05])),
                dead(role("Ash", 4, [5.2, 2.9], GUARD, [3., 2.5])),
                dead(role("Birk", 5, [-0.8, -2.4], PLATE, [-0.8, -4.2])),
                dead(role("Cole", 2, [-1.2, -0.9], GUARD, [-2.1, -0.4])),
                dead(role("Dorn", 0, [1.4, -0.4], CLOTH, [0.6, 0.6])),
                casts(
                    role("Reed", 0, [0.8, 0.1], CLOTH, [0.8, 0.1]),
                    Spell::Shield,
                    [-3., 0.1],
                ),
                casts(
                    role("Tarn", 2, [-5.6, 0.3], PLATE, [-5.6, 0.3]),
                    Spell::Beam,
                    [0.8, 0.1],
                ),
                casts(
                    role("Esk", 4, [-5.2, -3.4], PLATE, [-5.2, -3.4]),
                    Spell::Fire,
                    [0., -3.4],
                ),
            ]
        }
        "crowd" => (0..16)
            .map(|i| {
                let at = Vec2::new((i % 4) as f32 * 2.2 - 3.3, (i / 4) as f32 * 1.7 + 4.);
                let kit = [PLATE, CLOTH, GUARD][i % 3];
                let names = [
                    "player", "Wren", "Ash", "Reed", "Tarn", "Birk", "Cole", "Dorn", "Esk", "Finn",
                    "Gale", "Holt", "Ives", "Jory", "Kell", "Lark",
                ];
                let to = at + Vec2::new(0.9, 0.7);
                let r = role(names[i], i % 6, at.into(), kit, to.into());
                if i % 2 == 0 { dead(r) } else { r }
            })
            .collect(),
        _ => return None,
    })
}
fn life(session: &Session, g: &mut Range, t: u32) {
    const HERE: Vec2 = Vec2::new(10., 6.5);
    /// The second death.
    const AGAIN: u32 = 900;
    if t == 0 {
        let at = |x: f32, y: f32| (HERE + Vec2::new(x, y)).into();
        let healer = &["F02", "G02", "X04", "J06", "K06", "L06", "M03"];
        let parts = [
            role("player", 3, at(0., 0.), CLOTH, [0.; 2]).part,
            role("Reed", 0, at(-2.6, 0.9), healer, [0.; 2]).part,
            role("Tarn", 2, at(6., -0.6), PLATE, [0.; 2]).part,
        ];
        g.server = Server::crowd(session.seed, &parts);
    }
    if t == 1 || t == AGAIN {
        g.server.stage().0[0].hp = 20.;
    }
    let s = g.server.snapshot();
    let ghost = s.play.as_ref().unwrap().fighters[0].ghost.as_ref();
    let (me, body) = (s.self_of(0).at, s.actors[0].at);
    let look = |id: usize| Pad {
        aim: s.actors[id].at + Vec2::new(0.35, 1.),
        ground: body,
        power: 1,
        ..Pad::default()
    };
    let mut pads = [look(0), look(1), look(2)];
    let cast = |spell| Some(Action::Cast(spell));
    match ghost {
        None if [120, AGAIN + 120]
            .iter()
            .any(|w| (*w..w + 160).contains(&t)) =>
        {
            (pads[2].aim, pads[2].action) = (body, cast(Spell::Beam));
        }
        None => {}
        Some(g) => {
            let away = Vec2::from_angle(g.age as f32 * 0.016 + 0.6) * 1.9;
            let to = if g.bound { body + away - me } else { body - me };
            if to.length() > if g.bound { 0.1 } else { 1.4 } && g.age > 50 {
                pads[0].movement = to.clamp_length_max(0.7);
                pads[0].aim = me + to;
            }
            pads[0].hold = if g.bound {
                t > AGAIN && g.age > 330
            } else {
                g.age > 120
            };
            if t < AGAIN && g.age > 260 {
                (pads[1].aim, pads[1].action) = (body, cast(Spell::Revive));
            }
        }
    }
    g.server.play_step(pads);
}
/// The inn of the River road. The player dies upstairs, or looks at the grave of somebody who died
/// on the ground floor.
fn inn(g: &mut Range, upstairs: bool, t: u32) {
    let inn = TOWN.iter().find(|p| p.label == "inn").unwrap().middle();
    if t == 0 {
        let one = |name, human, kit| role(name, human, inn.into(), kit, [0.; 2]).part;
        let parts = [one("player", 3, CLOTH), one("Wren", 1, PLATE)];
        g.server = Server::river(&parts[..if upstairs { 1 } else { 2 }]);
        let (actors, _) = g.server.stage();
        actors[0].lift = if upstairs {
            WORLD.stand(inn, STOREY)
        } else {
            0.
        };
    }
    if t == 20 {
        g.server.stage().0[usize::from(!upstairs)].hp = 0.;
    }
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let grave = play.graves.first().map(|g| g.at);
    if let Some(at) = grave.filter(|at| s.actors[0].at.distance(*at) > 4.) {
        let beside = foot::nearest(at + Vec2::new(1.6, 0.8), |_| true).unwrap();
        let me = &mut g.server.stage().0[0];
        (me.at, me.lift) = beside;
    }
    let s = g.server.snapshot();
    let me = s.self_of(0);
    let ghost = s.play.as_ref().unwrap().fighters[0].ghost.is_some();
    let way = Vec2::from_angle(t as f32 * 0.016);
    let mut pads = vec![Pad {
        aim: grave.unwrap_or(me.at + way),
        ground: me.at,
        movement: if ghost { way * 0.6 } else { Vec2::ZERO },
        ..Pad::default()
    }];
    if !upstairs {
        pads.push(Pad {
            hold: t > 60 && grave.is_none(),
            ..Pad::default()
        });
    }
    g.server.play_step(pads);
}
pub fn scene(session: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    if let "inn-grave" | "inn-ghost" = name {
        // Or no roof would open.
        session.field = false;
        inn(g, name == "inn-ghost", t);
        return true;
    }
    if name == "life" {
        life(session, g, t);
        return true;
    }
    let Some(roles) = cast(name) else {
        return false;
    };
    if t == 0 {
        let parts: Vec<_> = roles.iter().map(|r| r.part.clone()).collect();
        g.server = Server::crowd(session.seed, &parts);
    }
    if t == 20 {
        let (actors, _) = g.server.stage();
        for (a, _) in actors.iter_mut().zip(&roles).filter(|(_, r)| r.dies) {
            a.hp = 0.;
        }
    }
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let pads: Vec<_> = (roles.iter().enumerate())
        .map(|(i, r)| {
            let me = s.self_of(i);
            let ghost = play.fighters[i].ghost.as_ref();
            let bound = ghost.is_some_and(|g| g.bound);
            let to = r.goes - me.at;
            let stays = r.dies && t < 40 || r.gives_up && bound;
            Pad {
                aim: r
                    .casts
                    .map_or(me.at + Vec2::new(0.35, 1.), |(_, at)| at.into()),
                ground: me.at,
                action: (r.casts.filter(|_| t > 90)).map(|(spell, _)| Action::Cast(spell)),
                power: 1,
                movement: if stays || to.length() < 0.12 {
                    Vec2::ZERO
                } else {
                    to.clamp_length_max(0.8)
                },
                // The key has to come up between giving up and rising.
                hold: r.gives_up
                    && t > 60
                    && (bound || name == "rising" && ghost.is_some_and(|g| g.age > 90)),
                ..Pad::default()
            }
        })
        .collect();
    g.server.play_step(pads);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// Twelve characters with six dead: as ghosts, and lying there without one as before.
    #[test]
    #[ignore = "a measurement"]
    fn what_ghosts_cost() {
        let mut game = Game::default();
        let g = &mut game.0;
        let mut session = Session::default();
        session.reset(g);
        for round in 0..3 {
            for ghosts in [false, true] {
                scene(&mut session, g, "crowd", 0);
                for f in &mut g.server.stage().1.fighters {
                    f.led = ghosts;
                }
                (1..300).for_each(|t| {
                    scene(&mut session, g, "crowd", t);
                });
                g.playing = false;
                let start = Instant::now();
                for _ in 0..400 {
                    session.draw(g, 1. / 60., 1.6);
                }
                let frame = start.elapsed().as_secs_f64() / 400. * 1e6;
                let draws = g.frame.figures.draws.len();
                let start = Instant::now();
                (300..3300).for_each(|t| {
                    scene(&mut session, g, "crowd", t);
                });
                let tick = start.elapsed().as_secs_f64() / 3000. * 1e6;
                println!(
                    "{round} ghosts {ghosts}: tick {tick:.1} us, picture {frame:.0} us, {draws} draws"
                );
            }
        }
    }
}
