use bellward_effects::{sim::{Actor, Body, Spell, play::{Action, Fighter, Hand}}, stance::pose};
use glam::Vec2;
use std::f32::consts::TAU;
fn actor(speed: f32, stride: f32) -> Actor {
    Actor { at: Vec2::ZERO, dir: Vec2::Y, kind: Body::Person, hp: 100., down: 0., pose: 0., stride, speed,
        locomotion: if speed > 0. { Vec2::Y } else { Vec2::ZERO }, charge: 0., casting: Spell::Beam, shock: 0., flinch: 0., chill: 0., heat: 0., heal: 0.,
        heat_power: 0, heal_power: 0, heal_start: 0, velocity: Vec2::ZERO }
}
fn out(first: &mut bool, name: &str, speed: f32, stride: f32, f: &Fighter, tick: u32) {
    let j = pose(&actor(speed, stride), f, tick);
    let v: Vec<String> = j.iter().map(|p| format!("[{},{},{}]", p.x, p.y, p.z)).collect();
    print!("{}\"{}\":[{}]", if *first { "{\n" } else { ",\n" }, name, v.join(","));
    *first = false;
}
fn main() {
    let mut n = true;
    let mut base = Fighter::default(); base.chop_reach = 1.32;
    for t in [0, 40, 80] { out(&mut n, &format!("idle {t}"), 0., 0., &base, t); }
    for i in 0..8 { let s = TAU * i as f32 / 8.; out(&mut n, &format!("walk {i}"), 1., s, &base, 0); }
    for i in 0..8 { let s = TAU * i as f32 / 8.; out(&mut n, &format!("run {i}"), 1.66, s, &base, 0); }
    out(&mut n, "pickup", 0., 0., &{ let mut f = base.clone(); f.reaching = 11; f }, 0);
    use Action::*;
    let acts: &[(&str, Action, u32, u32, bool, u8)] = &[
        ("cast forward", Cast(Spell::Spark), 5, 0, false, 0), ("cast beam", Cast(Spell::Beam), 12, 0, false, 0), ("cast raised", Cast(Spell::Revive), 5, 0, false, 0),
        ("cast vortex", Cast(Spell::Vortex), 5, 0, false, 0), ("cast shield", Cast(Spell::Shield), 30, 0, false, 0), ("cast inferno", Cast(Spell::Inferno), 51, 0, false, 0),
        ("sword windup", Sword, 3, 0, false, 0), ("sword reach", Sword, 6, 0, false, 0), ("sword follow", Sword, 9, 0, false, 0),
        ("knife stab", Knife, 3, 0, false, 0), ("knife slash", Knife, 2, 0, false, 1), ("knife slash end", Knife, 5, 0, false, 1),
        ("left stab", Knife, 3, 0, true, 0), ("left slash", Knife, 2, 0, true, 1), ("left slash end", Knife, 5, 0, true, 1),
        ("bow nock", Bow, 9, 0, false, 0), ("bow half", Bow, 25, 0, false, 0), ("bow draw", Bow, 50, 0, false, 0),
        ("staff load", Staff, 5, 0, false, 0), ("staff cut", Staff, 10, 0, false, 0), ("staff follow", Staff, 15, 0, false, 0),
        ("wand load", Wand, 2, 0, false, 0), ("wand reach", Wand, 5, 0, false, 0), ("block", Block, 12, 0, false, 0),
        ("axe load", Axe, 9, 0, false, 0), ("axe hit", Axe, 17, 0, false, 0), ("axe follow", Axe, 23, 0, false, 0),
        ("pick load", Pick, 9, 0, false, 0), ("pick hit", Pick, 17, 0, false, 0), ("pick follow", Pick, 23, 0, false, 0)];
    for &(name, a, age, release, off, step) in acts {
        let mut f = base.clone(); f.gesture = Hand { action: Some(a), age, release, off, step, power: 1 };
        out(&mut n, name, 0., 0., &f, 0);
    }
    println!("\n}}");
}
