//! What the keys do with a mob, whether its brain, a script or a player presses them.
use super::{
    Beast,
    model::Clip,
    moves::{Button, What},
};
use crate::sim::{
    Actor, Balance, Command, DT, Spell,
    play::{Action, Fighter, Pad},
    rules::{Event, Refusal},
};
use glam::Vec2;

/// Depth against the shoulder height from which an animal swims and does nothing else.
const SWIMS: f32 = 0.7;

impl Beast {
    /// Ticks from one blow to the next.
    pub(crate) fn strike_pause(self) -> u32 {
        (self.model().length(Clip::Striking) / DT) as u32 + 14
    }
}
impl Pad {
    /// The key for a mob that is down. Whoever knows only the keys of people has the left one for
    /// every weapon, the right one for a shield and Space for a roll.
    fn button(&self) -> Option<Button> {
        self.press.or(match self.action {
            _ if self.roll => Some(Button::Space),
            None | Some(Action::Cast(_)) => None,
            Some(Action::Block) => Some(Button::Right),
            Some(_) => Some(Button::Left),
        })
    }
}
/// Reads a pad for a mob and keeps only what its body can do. It has no hands, so everything about
/// items, spells and rings is left out without a word.
pub(crate) fn drive(p: &mut Actor, f: &mut Fighter, pad: &mut Pad, n: &Balance) -> Command {
    let mut b = f.beast.take().unwrap();
    let (row, m) = (b.kind.row(), b.model());
    let deep = f.depth > m.shoulder * SWIMS;
    let (press, eat) = (pad.button(), pad.pickup);
    let fresh = press != b.down;
    b.down = press;
    b.rests.iter_mut().for_each(|r| *r = r.saturating_sub(1));
    *pad = Pad {
        aim: pad.aim,
        ground: pad.ground,
        movement: pad.movement.clamp_length_max(1.),
        sprint: pad.sprint,
        ..Default::default()
    };
    let enabled = p.hp > 0. && f.doll.is_none() && f.frozen == 0.;
    if !enabled {
        pad.movement = Vec2::ZERO;
        b.eating = false;
        p.locomotion = Vec2::ZERO;
        if f.doll.is_some() {
            p.velocity = Vec2::ZERO;
        }
        f.beast = Some(b);
        return Command::idle(Spell::Beam, pad.aim);
    }
    let behind = (pad.aim - p.at).dot(p.dir) < 0.;
    let ready = b.free() && b.rest == 0 && !deep;
    if let Some(number) = press
        .and_then(|key| b.kind.on(key, behind))
        .filter(|_| ready)
        && b.rests[number] == 0
    {
        let what = row.moves[number].what;
        // A key that stays down strikes again and again, and does everything else once.
        if fresh || matches!(what, What::Blow(_)) {
            let might = n.animal(b.kind).moves[number];
            if might.stamina == 0. || f.exert(might.stamina, n) {
                b.start(number);
                b.rests[number] = might.rest;
                f.roll_dir = p.dir;
                f.enter = match what {
                    What::Leap => p.locomotion.dot(p.dir).max(row.paces[1]),
                    What::Blow(_) => 0.,
                };
            } else if fresh {
                f.events.push(Event::Refused(Refusal::Tired));
            }
        }
    }
    if let Some(act) = &mut b.act {
        act.held &= press.is_some() && act.number.map(|i| row.moves[i].button) == press;
    }
    if let (Some(act), Some(What::Blow(blow))) = (b.act, b.current().map(|m| m.what))
        && blow.far > 0.
    {
        let [up, down] = m.air(act.clip);
        if act.time < up {
            // It jumps at what it aims at.
            let gap = p.at.distance(pad.aim) - m.reach[1] - blow.reach * 0.5;
            f.roll_dir = p.dir;
            f.enter = gap.clamp(blow.far * 0.3, blow.far) / (down - up);
        }
    }
    if eat && b.free() {
        b.eating = !b.eating;
    }
    b.eating &= pad.movement == Vec2::ZERO && !deep;
    // The body goes where it faces, so it slows down to turn.
    let facing = pad.movement.normalize_or_zero().dot(p.dir);
    let mut share = pad.movement.length() * (facing * 1.5 - 0.5).clamp(0., 1.);
    share *= 1. - 0.54 * (f.depth / m.shoulder).min(1.);
    if !b.free() && !b.leaping() {
        share = 0.;
    }
    f.sprinting = pad.sprint && !deep && share > 0.;
    f.beast = Some(b);
    Command {
        movement: p.dir * share,
        aim: pad.aim,
        spell: Spell::Beam,
        pressed: false,
        sprint: f.sprinting,
    }
}
