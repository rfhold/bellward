//! What is left of a stream after its caster let go, against a held shield.
mod fixed;
use bellward_effects::{
    Frame,
    sim::{
        Action::Cast,
        Kind::*,
        LIVE, Pad, Spell,
        Spell::*,
        items::{Page, index},
    },
};
use glam::Vec2;

const CASTER: f32 = 6.;
/// Every shield stands closer to the holder than this.
const NEAR: f32 = 2.7;
const BEHIND: usize = 2;

struct Run {
    /// Ticks in which the held stream, and what was left of it, came as far as the shields.
    rays: u32,
    tails: u32,
    /// Runes that hits cost the holder. Upkeep is taken off by a run without the stream.
    toll: u16,
    stamina: f32,
    lost: f32,
    behind: f32,
    touched: bool,
    /// How far the stream got towards the holder and beyond.
    nearest: f32,
    /// The deepest wound in the drawn guard, and what is left of it at the end. 1 is whole.
    wound: f32,
    healed: f32,
}
/// The first character holds a shield, the second casts from the front for `press` ticks.
fn play(ward: Option<Spell>, spell: Spell, level: u8, press: u32) -> Run {
    let mut s = fixed::grounds(35);
    let (actors, play) = s.stage();
    play.items.clear();
    for (i, a) in actors.iter_mut().enumerate().skip(1) {
        a.at = Vec2::new(-20., 20. - i as f32 * 0.6);
    }
    actors[1].at = Vec2::X * CASTER;
    actors[BEHIND].at = -Vec2::X * 1.3;
    for a in &mut actors[..3] {
        a.hp = 100.;
    }
    let gear = &mut play.fighters[0].gear;
    gear.equip(index("G02").unwrap());
    gear.book = vec![Page::new("X03")];
    let mut r = Run {
        rays: 0,
        tails: 0,
        toll: 0,
        stamina: 0.,
        lost: 0.,
        behind: 0.,
        touched: false,
        nearest: CASTER,
        wound: 1.,
        healed: 1.,
    };
    let mut frame = Frame::default();
    for t in 0..260 {
        let hold = Pad {
            aim: Vec2::X * CASTER,
            ground: Vec2::X * 2.2,
            action: ward.map(Cast),
            ..Default::default()
        };
        let stream = Pad {
            power: level,
            action: (60..60 + press).contains(&t).then_some(Cast(spell)),
            ..Default::default()
        };
        s.play_step([hold, stream]);
        let v = s.snapshot();
        for e in v.effects.iter().filter(|e| e.owner == 1) {
            match e.kind {
                Ray(k) if k == spell => r.rays += u32::from(e.b.x < NEAR),
                Tail(k) if k == spell => r.tails += u32::from(e.b.x < NEAR),
                _ => continue,
            }
            r.nearest = r.nearest.min(e.b.x);
        }
        r.touched |= [0, BEHIND]
            .iter()
            .any(|&i| v.actors[i].chill > 0. || v.actors[i].heat > 0.);
        let f = &v.play.as_ref().unwrap().fighters[0];
        r.stamina = r.stamina.max(100. - f.stamina);
        r.lost = 100. - v.actors[0].hp;
        r.behind = 100. - v.actors[BEHIND].hp;
        r.toll = 100 - f.gear.runes()[3];
        if ward.is_some() && t % 3 == 0 {
            frame.cam.update(LIVE, v);
            frame.paint(v);
            let holes = frame.fx.iter().filter(|v| v.ink[2] == 174.);
            r.healed = holes.map(|v| v.color[1]).fold(1., f32::min);
            r.wound = r.wound.min(r.healed);
        }
    }
    r
}

/// `press` is long enough for the stream to arrive, or so short that only its rest does.
fn against_shields(press: u32, only_tail: bool) {
    for spell in [Ice, Fire] {
        for level in [1, 2, 3] {
            let open = play(None, spell, level, press);
            let what = format!("{spell:?} {level}");
            assert!(open.tails > 0 && (open.rays == 0) == only_tail, "{what}");
            assert!(
                open.touched && (open.lost > 0.) == (spell == Fire),
                "{what}"
            );
            for ward in [Shield, Wall, Dome] {
                let what = format!("{what} on {ward:?}");
                let calm = play(Some(ward), spell, level, 0);
                let r = play(Some(ward), spell, level, press);
                assert!(r.tails > 0 && (r.rays == 0) == only_tail, "{what}");
                // Stopped in front of the holder; nobody is hurt, chilled or warmed.
                assert!(r.nearest > 0.9, "{what}: {}", r.nearest);
                assert!(!r.touched && r.lost == 0. && r.behind == 0., "{what}");
                // One rune for a hit, at most one each quarter of a second.
                let ticks = r.rays + r.tails;
                let toll = u32::from(r.toll - calm.toll);
                assert!((1..=ticks / 15 + 1).contains(&toll), "{what}: {toll}");
                // The Guard gives the damage it stopped, Wall and Dome none.
                let due = if ward == Shield { open.lost } else { 0. };
                assert!((r.stamina - due).abs() < 1., "{what}: {} {due}", r.stamina);
                assert!(r.wound < 0.3 && r.healed == 1., "{what}: {}", r.healed);
            }
        }
    }
}
#[test]
fn shields_stop_the_rest_of_a_stream_that_had_arrived() {
    against_shields(60, false);
}
#[test]
fn shields_stop_a_stream_let_go_before_it_arrived() {
    against_shields(8, true);
}
