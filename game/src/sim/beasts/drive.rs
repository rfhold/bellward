//! What the usual keys do with an animal, whether its brain or a player presses them.
use super::{Beast, model::Clip};
use crate::sim::{
    Actor, Command, DT, Spell,
    play::{Action, Fighter, Pad},
};
use glam::Vec2;

/// Depth against the shoulder height from which an animal swims and does nothing else.
const SWIMS: f32 = 0.7;

impl Beast {
    /// Tick of a blow at which it lands.
    pub(crate) fn strike_ticks(self) -> u32 {
        (self.model().contact / DT).round().max(2.) as u32
    }
    /// Ticks from one blow to the next.
    pub(crate) fn strike_pause(self) -> u32 {
        (self.model().length(Clip::Striking) / DT) as u32 + 14
    }
}
/// Reads a pad for an animal and keeps only what its body can do. It has no hands, so everything
/// about items, spells and rings is left out without a word.
pub(crate) fn drive(p: &mut Actor, f: &mut Fighter, pad: &mut Pad) -> Command {
    let depth = f.depth;
    let b = f.beast.as_mut().unwrap();
    let row = b.kind.row();
    let deep = depth > b.model().shoulder * SWIMS;
    f.cooldown = f.cooldown.saturating_sub(1);
    let (leap, eat, wish) = (pad.roll, pad.pickup, pad.action);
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
        f.cancel();
        return Command::idle(Spell::Beam, pad.aim);
    }
    let ready = b.free() && b.rest == 0 && !deep;
    if leap && ready {
        b.begin(Clip::Leaping);
        f.roll_dir = p.dir;
        f.enter = p.locomotion.dot(p.dir).max(row.paces[1]);
    } else if matches!(wish, Some(a) if !matches!(a, Action::Cast(_) | Action::Block)) && ready {
        pad.action = Some(Action::Butt);
        b.eating = false;
    }
    if eat && b.free() {
        b.eating = !b.eating;
    }
    b.eating &= pad.movement == Vec2::ZERO && !deep;
    // The body goes where it faces, so it slows down to turn.
    let facing = pad.movement.normalize_or_zero().dot(p.dir);
    let mut share = pad.movement.length() * (facing * 1.5 - 0.5).clamp(0., 1.);
    share *= 1. - 0.54 * (depth / b.model().shoulder).min(1.);
    if b.striking().is_some() || pad.action.is_some() || !b.free() && !b.leaping() {
        share = 0.;
    }
    f.sprinting = pad.sprint && !deep && share > 0.;
    Command {
        movement: p.dir * share,
        aim: pad.aim,
        spell: Spell::Beam,
        pressed: false,
        sprint: f.sprinting,
    }
}
