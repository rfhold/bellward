//! The line in which the player types, and the newest lines that the player has heard.
use super::*;
use crate::grounds::Session;
use bellward_effects::{
    bots::{Bots, NO_PARTY, NO_VOICE, NO_WORDS, TEXT_MOST, To, bonds},
    sim::DT,
};
use bevy::input::keyboard::{Key, KeyboardInput};

/// What is typed, while the line is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Typing {
    pub text: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    pub tick: u32,
    pub name: String,
    pub text: String,
    pub party: bool,
}
#[derive(Default)]
pub struct Chat {
    /// Nothing while the line is closed.
    pub typing: Option<Typing>,
    /// It goes to the party. The next line begins as the last one was.
    pub party: bool,
    /// The newest last.
    pub heard: Vec<Heard>,
    /// Everything said before this tick is in `heard`.
    told: u32,
}
const KEPT: usize = 8;
/// Seconds a line stays while nobody types.
pub const STAY: f32 = 12.;

impl Heard {
    /// How strong it shows.
    pub fn strong(&self, tick: u32) -> f32 {
        let age = tick.saturating_sub(self.tick) as f32 * DT;
        ((STAY - age) / 0.8).clamp(0., 1.)
    }
}
impl Chat {
    /// Look for new texts. `name` is what the window calls somebody.
    pub fn listen(&mut self, bots: &Bots, tick: u32, name: impl Fn(usize) -> String) {
        if self.told > tick {
            // The grounds were set back.
            (self.told, self.heard) = (0, vec![]);
        }
        // This tick is not over: somebody may still speak in it.
        let new = (bots.spoken.iter()).filter(|w| (self.told..tick).contains(&w.tick));
        let mine = new.filter(|w| !w.signal && w.includes(0));
        self.heard.extend(mine.map(|w| Heard {
            tick: w.tick,
            name: name(w.by),
            text: w.text.clone(),
            party: w.party,
        }));
        self.told = tick;
        let old = self.heard.len().saturating_sub(KEPT);
        self.heard.drain(..old);
    }
}
/// Give a key to the open line. Whatever is held with it is no letter.
fn press(p: &mut Session, g: &Range, key: &KeyboardInput, held: bool) {
    let Some(typing) = &mut p.chat.typing else {
        return;
    };
    match (&key.logical_key, key.repeat) {
        (Key::Enter, false) => send(p, g),
        (Key::Escape, false) => p.chat.typing = None,
        (Key::Tab, false) if !held => p.chat.party = !p.chat.party,
        (Key::Enter | Key::Escape | Key::Tab, _) => {}
        (Key::Backspace, _) => drop(typing.text.pop()),
        _ if held => {}
        _ => {
            let room = TEXT_MOST.saturating_sub(typing.text.len());
            // The font has no others.
            let new = key.text.iter().flat_map(|t| t.chars());
            typing
                .text
                .extend(new.filter(|c| (' '..='~').contains(c)).take(room));
        }
    }
}
/// What was refused stays in the line.
fn send(p: &mut Session, g: &Range) {
    let Some(typing) = p.chat.typing.take() else {
        return;
    };
    if typing.text.trim().is_empty() {
        return;
    }
    let to = if p.chat.party {
        To::Party(None)
    } else {
        To::Near
    };
    let bots = p.world.as_mut().map_or(&mut p.bots, |w| &mut w.bots);
    let s = g.server.snapshot();
    match bots.speak(s, s.leads(0), &typing.text, to) {
        Ok(heard) if heard.is_empty() => p.tell("Nobody hears you"),
        Ok(_) => {}
        Err(why) => {
            p.chat.typing = Some(typing);
            p.tell(match why {
                NO_PARTY => "You are in no party. Tab: near",
                NO_VOICE => "A light has no voice. Tab: party",
                NO_WORDS => "An animal has no words",
                _ => "You have said a lot. Wait a few seconds",
            });
        }
    }
}
/// True if the keys belong to the line in this frame. The game must see none of them then.
pub fn keys<'a>(
    p: &mut Session,
    g: &Range,
    new: impl Iterator<Item = &'a KeyboardInput>,
    held: &ButtonInput<KeyCode>,
) -> bool {
    use KeyCode::*;
    if p.chat.typing.is_none() {
        // What was pressed before the line opened is no text.
        new.for_each(drop);
        return false;
    }
    // The right Alt makes letters on many keyboards.
    let held = held.any_pressed([AltLeft, ControlLeft, ControlRight, SuperLeft, SuperRight]);
    for key in new.filter(|k| k.state.is_pressed()) {
        // The key that opened the line may still be down. It writes nothing.
        let empty = (p.chat.typing.as_ref()).is_some_and(|t| t.text.is_empty());
        if !(key.repeat && empty) {
            press(p, g, key, held);
        }
    }
    true
}
pub fn open(p: &mut Session) {
    // Its key may be a button of the mouse, which also works while somebody types.
    p.chat.typing.get_or_insert_default();
    p.hud = true;
}

/// Capture scenes: `chat-near` and `chat-party` with the open line, `chat-log`, and `chat-race`
/// with three teams on the Skills tab.
pub fn scene(p: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let Some(what) = name.strip_prefix("chat-") else {
        return false;
    };
    if t == 0 {
        p.chat = default();
        p.race = None;
    }
    crate::company::scene(p, g, "company-grass", t);
    if t == 0 && what == "race" {
        p.race = Some(three_teams(g));
    }
    if what == "race" {
        p.screen = Some(crate::ui::layout::Screen::Skills);
    }
    let near = [
        (10, 2, To::Near, "Good day. Is somebody going to the mine?"),
        (
            25,
            3,
            To::Party(None),
            "I have the iron, eleven pieces. Where do we meet?",
        ),
        (40, 0, To::Party(None), "At the smithy. Bring your hammer."),
        (
            55,
            4,
            To::Party(None),
            "I have fallen at the stone bridge. Two of the blue ones stand over my grave, so come together and not one by one.",
        ),
        (70, 1, To::Near, "The blue ones went south, player."),
    ];
    for (at, by, to, text) in near {
        if t == at {
            let _ = p.bots.speak(g.server.snapshot(), by, text, to);
        }
    }
    if let "near" | "party" = what
        && t == 75
    {
        p.chat.party = what == "party";
        let text = match what {
            "near" => "Then we go north. Who comes with",
            _ => {
                "Hold on, Tarn. Ash and I come over the bridge from the north and Cole takes the path"
            }
        };
        p.chat.typing = Some(Typing { text: text.into() });
    }
    let s = g.server.snapshot();
    p.chat.listen(&p.bots, s.tick, |i| bonds::name(s, i));
    true
}
fn three_teams(g: &mut Range) -> bellward_effects::link::race::Standing {
    use bellward_effects::{link::race::Race, sim::Skill};
    let mut race = Race::default();
    race.set("Oak", &["player", "Ash", "Tarn", "Cole"]).unwrap();
    race.set("Heron", &["Reed", "Wren"]).unwrap();
    race.set("Flint", &["Birk"]).unwrap();
    let play = g.server.stage().1;
    let n = play.balance.clone();
    for (i, f) in play.fighters.iter_mut().enumerate() {
        for (k, skill) in Skill::ALL.into_iter().enumerate() {
            f.skills
                .set(skill, n.levels.start(1 + ((i * 7 + k * 5) % 23) as u8));
        }
    }
    race.standing(&n, |who| {
        Some(play.fighters.iter().find(|f| f.name == who)?.skills)
    })
}

#[test]
fn every_text_is_noted_once() {
    let (mut p, mut g) = (Session::default(), Range::default());
    for t in 0..80 {
        assert!(scene(&mut p, &mut g, "chat-log", t));
    }
    let names: Vec<_> = p.chat.heard.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(names, ["Wren", "Ash", "player", "Tarn", "Reed"]);
    // Friends of somebody else are not overheard.
    let party = ["Reed", "Wren"].map(String::from).to_vec();
    p.bots.bonds.parties.gather(party);
    let s = g.server.snapshot();
    p.bots.speak(s, 1, "Between us", To::Party(None)).unwrap();
    p.chat.listen(&p.bots, s.tick + 1, |i| bonds::name(s, i));
    assert_eq!(p.chat.heard.len(), 5);
    let last = p.chat.heard.last().unwrap();
    assert_eq!(
        (
            last.strong(last.tick + 60),
            last.strong(last.tick + 60 * 13)
        ),
        (1., 0.)
    );
}
