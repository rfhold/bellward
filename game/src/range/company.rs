//! Friends and party of the player: the keys P and B, who gets a circle, and the capture scenes
//! `company-grass`, `company-path`, `company-bank` and `company-spells`.
use super::*;
use crate::grounds::Session;
use bellward_effects::{
    bots::{Bond, Bonds, Bots, bonds},
    sim::{Body, Pad, Part, Server, Spell, play::Action},
};

/// Seconds that P is held to leave.
const LEAVE: f32 = 1.;
/// Metres around the cursor, as for the names in `ui/hud.rs`.
const NEAR: f32 = 0.75;

fn known(p: &Session) -> &Bonds {
    &p.world.as_ref().map_or(&p.bots, |w| &w.bots).bonds
}
fn bots(p: &mut Session) -> &mut Bots {
    p.world.as_mut().map_or(&mut p.bots, |w| &mut w.bots)
}
/// Whoever is under the mouse, a dead one where the body lies.
fn under(p: &Session, g: &Range) -> Option<usize> {
    let s = g.server.snapshot();
    let cursor = g.frame.cam.mouse(g.cursor, s.self_of(s.you()).lift + 0.9);
    let at = |i: usize| match s.actors[i].kind {
        Body::Gone => s.self_of(i).at,
        _ => s.actors[i].at,
    };
    let fighters = &s.play.as_ref()?.fighters;
    (0..fighters.len())
        .filter(|&i| i != s.you() && g.frame.figures.selected(i) && fighters[i].wisp.is_none())
        .filter(|i| s.actors[*i].kind.beast().is_none())
        .map(|i| (i, at(i).distance(cursor)))
        .filter(|(_, d)| *d < NEAR && p.hover.is_none())
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
pub struct Keys {
    /// P has just been pressed, and is held.
    pub ask: [bool; 2],
    pub friend: bool,
}
pub fn keys(p: &mut Session, g: &Range, keys: Keys, dt: f32) {
    let s = g.server.snapshot();
    let who = under(p, g);
    let me = bonds::name(s, s.you());
    let shown = |p: &Session, i: usize| {
        let f = &s.play.as_ref().unwrap().fighters[i];
        crate::ui::hud::called(p, f).to_string()
    };
    if let Some(i) = who.filter(|_| keys.friend) {
        let (name, says) = (bonds::name(s, i), shown(p, i));
        let old = known(p).friend(&me, &name);
        let (wish, text) = match old {
            true => (
                Bond::Unfriend(name),
                format!("{says} is no longer your friend"),
            ),
            false => (Bond::Befriend(name), format!("{says} is your friend now")),
        };
        if let Some(remote) = &mut p.remote {
            remote.bond(wish);
        } else if bots(p).bond(s, s.you(), wish).is_ok() {
            p.tell(&text);
        }
    }
    let [pressed, held] = keys.ask;
    if pressed {
        p.leaving = who.is_none().then_some(0.);
        if let Some(i) = who {
            let (name, says) = (bonds::name(s, i), shown(p, i));
            let asked = known(p).parties.invited_by(&me).any(|n| n == name);
            let wish = if asked {
                Bond::Join(name)
            } else {
                Bond::Invite(name)
            };
            if let Some(remote) = &mut p.remote {
                remote.bond(wish);
                return;
            }
            let text = match bots(p).bond(s, s.you(), wish) {
                Ok(()) if asked => format!("You are in a party with {says}"),
                Ok(()) => format!("You invite {says} into your party"),
                Err("already in your party") => format!("{says} is already in your party"),
                Err("already invited") => format!("You have already invited {says}"),
                Err(_) => format!("{says} cannot hear you"),
            };
            p.tell(&text);
        }
    }
    p.leaving = p.leaving.filter(|_| held && who.is_none()).map(|t| t + dt);
    if p.leaving.is_some_and(|t| t >= LEAVE) {
        p.leaving = None;
        if let Some(remote) = &mut p.remote {
            remote.bond(Bond::Leave);
            return;
        }
        let left = bots(p).bond(s, s.you(), Bond::Leave).is_ok();
        p.tell(if left {
            "You left the party"
        } else {
            "You are in no party"
        });
    }
}
/// Everybody with a circle, and whether it is the one of the party.
pub fn circles(p: &Session, g: &Range) -> Vec<(usize, bool)> {
    let s = g.server.snapshot();
    let (all, me) = (known(p), bonds::name(s, s.you()));
    if all.friends.get(&me).is_none_or(|f| f.all().is_empty())
        && all.parties.with(&me).next().is_none()
    {
        return vec![];
    }
    let Some(play) = &s.play else { return vec![] };
    (0..play.fighters.len())
        .filter(|&i| i != s.you() && g.frame.figures.selected(i) && play.fighters[i].wisp.is_none())
        .filter_map(|i| {
            let name = bonds::name(s, i);
            let party = all.parties.together(&me, &name);
            (party || all.friend(&me, &name)).then_some((i, party))
        })
        .collect()
}
/// Those in sight who wait for an answer of the player.
pub fn waiting(p: &Session, g: &Range) -> Vec<usize> {
    let s = g.server.snapshot();
    let me = bonds::name(s, s.you());
    let all: Vec<_> = known(p).parties.invited_by(&me).collect();
    let count = s.play.as_ref().map_or(0, |p| p.fighters.len());
    (0..count)
        .filter(|&i| i != s.you() && g.frame.figures.selected(i))
        // A ghost is not to be given away.
        .filter(|i| s.actors[*i].kind != Body::Gone)
        .filter(|i| !all.is_empty() && all.contains(&bonds::name(s, *i).as_str()))
        .collect()
}

/// Nobody, a friend, one of the party, both, and a fallen friend and party member.
const PEOPLE: [(&str, usize, Vec2); 7] = [
    ("player", 3, Vec2::new(0., 0.)),
    ("Reed", 0, Vec2::new(-3.2, -0.5)),
    ("Wren", 1, Vec2::new(-1.7, -0.9)),
    ("Ash", 4, Vec2::new(1.5, -1.)),
    ("Tarn", 2, Vec2::new(3., -0.3)),
    ("Birk", 5, Vec2::new(-1.6, 1.3)),
    ("Cole", 2, Vec2::new(1.8, 1.4)),
];
/// A full window in the village, with space between the characters.
fn hundred() -> Server {
    use bellward_effects::sim::{
        WORLD, foot,
        start::{GROWN, START},
    };
    let mut spots = vec![];
    for z in -10..=10 {
        for x in -14..=14 {
            let at = START + Vec2::new(x as f32, z as f32) * 1.15;
            if WORLD.room(at, 0.)
                && foot::walkable(at)
                && WORLD.stand(at, 0.).abs() < 0.05
                && GROWN.iter().all(|(tree, _)| tree.distance_squared(at) > 1.)
            {
                spots.push(at);
            }
        }
    }
    spots.sort_by(|a, b| {
        a.distance_squared(START)
            .total_cmp(&b.distance_squared(START))
    });
    let people: Vec<_> = spots
        .into_iter()
        .take(101)
        .enumerate()
        .map(|(i, at)| Part {
            name: format!("Visitor{i}"),
            at,
            dir: Vec2::from_angle(i as f32 * 2.4),
            human: i % 6,
            kit: vec![
                "A01", "H01", "D01", "J01", "K01", "L01", "M01", "N01", "O01", "P01", "P02", "Q01",
            ],
            runes: 40,
            skills: Default::default(),
        })
        .collect();
    assert_eq!(people.len(), 101);
    Server::river(&people)
}
pub fn scene(session: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    if name == "company/hundred" {
        if t == 0 {
            g.server = hundred();
            session.bots = default();
        }
        g.server.play_step(vec![Pad::default(); 101]);
        return true;
    }
    let Some(place) = name.strip_prefix("company-") else {
        return false;
    };
    let middle = match place {
        "path" => Vec2::new(-3., 0.),
        "bank" => Vec2::new(0.4, -1.9),
        _ => Vec2::new(10., 6.5),
    };
    if t == 0 {
        let kits: [&[&str]; 3] = [
            &["A03", "J07", "K07", "L07", "M01"],
            &["F02", "G02", "X03", "J06", "K06", "L06", "M03"],
            &["A04", "H04", "J04", "K04", "L04", "M04"],
        ];
        let parts = PEOPLE.map(|(name, human, at)| Part {
            name: name.into(),
            at: middle + at,
            dir: Vec2::Y,
            human,
            kit: kits[human % 3].to_vec(),
            runes: 40,
            skills: Default::default(),
        });
        g.server = Server::crowd(session.seed, &parts);
        session.bots = default();
        let all = &mut session.bots.bonds;
        let friends = all.friends.entry("player".into()).or_default();
        ["Wren", "Tarn", "Birk"].iter().for_each(|n| friends.add(n));
        let party = ["player", "Ash", "Tarn", "Cole"].map(String::from);
        all.parties.gather(party.to_vec());
        all.parties.invite("Reed", "player", 0).unwrap();
    }
    if t == 1 {
        for i in [5, 6] {
            g.server.stage().0[i].hp = 0.;
        }
    }
    let s = g.server.snapshot();
    let pads: Vec<_> = (0..PEOPLE.len())
        .map(|i| {
            let aim = s.actors[i].at + Vec2::Y;
            let spell = [
                None,
                None,
                Some(Spell::Mend),
                Some(Spell::Nova),
                Some(Spell::Dome),
            ];
            let spell = spell.get(i).copied().flatten();
            let casts = place == "spells" && t % 90 > 20;
            Pad {
                aim,
                ground: aim,
                action: spell.filter(|_| casts).map(Action::Cast),
                ..default()
            }
        })
        .collect();
    g.server.play_step(pads);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{hud, page::Page};

    fn staged() -> (Session, Range) {
        let (mut p, mut g) = (Session::default(), Range::default());
        for t in 0..60 {
            assert!(scene(&mut p, &mut g, "company-grass", t));
        }
        (p, g)
    }
    /// Triangles that the circles add to the picture.
    fn painted(g: &mut Range, company: Vec<(usize, bool)>) -> usize {
        let mut count = |company| {
            g.frame
                .cam
                .update(bellward_effects::LIVE, g.server.snapshot());
            g.frame.company = company;
            g.frame.paint(g.server.snapshot());
            g.frame.solid.len() / 3
        };
        count(vec![]);
        let without = count(vec![]);
        count(company) - without
    }
    #[test]
    fn circles_mark_only_the_friends_and_party_of_the_player() {
        let (mut p, mut g) = staged();
        // Whoever is both shows the party, and nobody has one around oneself.
        let all = [(2, false), (3, true), (4, true), (5, false), (6, true)];
        assert_eq!(circles(&p, &g), all);
        // Friends and a party of others are not told.
        p.bots
            .bonds
            .friends
            .entry("Reed".into())
            .or_default()
            .add("player");
        p.bots
            .bonds
            .parties
            .gather(vec!["Reed".into(), "Wren".into()]);
        assert_eq!(circles(&p, &g), all);
        let one = painted(&mut g, vec![(2, false)]);
        assert!(one > 0);
        assert_eq!(painted(&mut g, all.to_vec()), one * 5, "the fallen keep it");
        // A ghost that has given up its body has none.
        let s = g.server.snapshot();
        let mut pads = vec![Pad::default(); s.actors.len()];
        for _ in 0..150 {
            pads[6] = Pad {
                aim: g.server.snapshot().self_of(6).at + Vec2::X,
                hold: true,
                ..default()
            };
            g.server.play_step(pads.clone());
        }
        assert_eq!(g.server.snapshot().actors[6].kind, Body::Gone);
        assert_eq!(painted(&mut g, vec![(6, true)]), 0);
    }
    #[test]
    fn an_invitation_shows_a_line_until_it_is_answered() {
        let (mut p, mut g) = staged();
        g.playing = true;
        painted(&mut g, vec![]);
        assert_eq!(waiting(&p, &g), [1]);
        let page = |p: &Session, g: &Range| {
            let mut o = Page::sized(1232., 770.);
            hud::paint(&mut o, p, g, &default());
            o.dots.len()
        };
        let open = page(&p, &g);
        p.bots
            .bond(g.server.snapshot(), 0, Bond::Join("Reed".into()))
            .unwrap();
        assert!(waiting(&p, &g).is_empty());
        assert!(page(&p, &g) < open);
        // It left the old party for this one.
        assert_eq!(
            circles(&p, &g),
            [(1, true), (2, false), (4, false), (5, false)]
        );
    }
}
