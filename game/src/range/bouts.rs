//! Bots in the window. `--bots 1v2` puts two bots against the player, `2v2` adds one to the player's side.
//! The capture scenes `bots-1v1` and `bots-2v2/7` have a bot in the player's place too. 7 is a seed.
use super::*;
use crate::grounds::Session;
use bellward_effects::{
    bots::arena::{Entrant, kit, stage},
    sim::rules::START_RUNES,
};

/// How many stand on the player's side, the player included, and on the other.
pub type Sides = [usize; 2];
const MOST: usize = 6;
pub fn parse(text: &str) -> Option<Sides> {
    let (left, right) = text.split_once('v')?;
    let sides = [left.parse().ok()?, right.parse().ok()?];
    sides
        .iter()
        .all(|n| (1..=MOST).contains(n))
        .then_some(sides)
}
/// The sides after `--bots`. Ends the program if they make no sense.
pub fn wish() -> Option<Sides> {
    let mut args = std::env::args().skip_while(|a| a != "--bots");
    args.next()?;
    let sides = args.next().as_deref().and_then(parse);
    if sides.is_none() {
        eprintln!("--bots needs two numbers from 1 to {MOST}, such as 1v2");
        std::process::exit(2);
    }
    sides
}
/// Every second one of a side is a healer.
fn entrants(sides: Sides, player: bool) -> Vec<Entrant> {
    let side = |side: usize| {
        (0..sides[side]).map(move |i| {
            let name = ["fighter", "healer"][i % 2];
            Entrant::named(name, side as u8 + 1).unwrap()
        })
    };
    let mut all: Vec<_> = side(0).chain(side(1)).collect();
    if player {
        all[0].brain = None;
        all[0].name = "player".into();
        all[0].kit = kit("fighter");
        all[0].runes = START_RUNES;
    }
    all
}
pub fn begin(session: &mut Session, g: &mut Range, sides: Sides, player: bool) {
    (g.server, session.bots) = stage(session.seed, entrants(sides, player));
}
pub fn scene(session: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let Some(name) = name.strip_prefix("bots-") else {
        return false;
    };
    let (sides, seed) = name.split_once('/').unwrap_or((name, ""));
    let Some(sides) = parse(sides) else {
        return false;
    };
    if t == 0 {
        session.seed = seed.parse().unwrap_or(session.seed);
        begin(session, g, sides, false);
    }
    let pads = session.bots.pads(g.server.snapshot());
    g.server.play_step(pads);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_are_two_small_numbers() {
        assert_eq!(parse("1v2"), Some([1, 2]));
        for wrong in ["", "1", "0v1", "1v7", "2v", "avb"] {
            assert_eq!(parse(wrong), None, "{wrong}");
        }
    }
    #[test]
    fn bots_fight_and_leave_the_player_to_the_keyboard() {
        let mut game = Game::default();
        let g = &mut game.0;
        let mut session = Session::default();
        session.sides = Some([1, 2]);
        session.reset(g);
        g.playing = true;
        let start = g.server.snapshot().actors[0].at;
        let mut cast = [false; 3];
        for _ in 0..240 {
            session.draw(g, 1. / 60., 1.6);
            let play = g.server.snapshot().play.as_ref().unwrap();
            for (cast, f) in cast.iter_mut().zip(&play.fighters) {
                *cast |= f.gesture.action.is_some();
            }
        }
        let s = g.server.snapshot();
        assert_eq!(s.play.as_ref().unwrap().fighters.len(), 3);
        assert_eq!(cast, [false, true, true]);
        assert!(!session.bots.plays(0) && session.bots.plays(1));
        // Only blows can have moved the player.
        assert!(s.actors[0].at.distance(start) < 6.);
    }
}
