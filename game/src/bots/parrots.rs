use super::{Bots, DT, Pad, Snapshot, To, Voice, hears, sees, ticks};
use crate::sim::beasts::{Beast, Button, Clip};

pub(super) struct Line {
    pub by: usize,
    life: u32,
    tick: u32,
    text: String,
}

impl Bots {
    pub(super) fn listen(&mut self, s: &Snapshot, by: usize, text: &str) {
        let Some(play) = &s.play else { return };
        let at = s.self_of(by).at;
        for (id, (p, f)) in s.actors.iter().zip(&play.fighters).enumerate() {
            if p.kind.beast() == Some(Beast::Parrot)
                && p.hp > 0.
                && f.ghost.is_none()
                && f.wisp.is_none()
                && p.at.distance(at) <= Beast::Parrot.row().hearing
                && (hears(s, id, by) || sees(s, by, id))
            {
                self.parrots.insert(
                    id,
                    Line {
                        by,
                        life: f.life,
                        tick: s.tick,
                        text: text.to_owned(),
                    },
                );
            }
        }
    }

    pub fn parrots(&mut self, s: &Snapshot, pads: &mut Vec<Pad>) {
        let mut said = Vec::new();
        self.parrots.retain(|&id, line| {
            let Some(f) = s.play.as_ref().and_then(|p| p.fighters.get(id)) else {
                return false;
            };
            let Some(b) = f.beast.as_ref() else {
                return false;
            };
            let age = s.tick.wrapping_sub(line.tick);
            if age > ticks(12.)
                || b.kind != Beast::Parrot
                || line.life != f.life
                || s.actors[id].hp <= 0.
                || f.ghost.is_some()
                || f.wisp.is_some()
            {
                return false;
            }
            if age > 0 && b.act.is_some_and(|a| a.clip == Clip::Talk && a.time == DT) {
                said.push((id, std::mem::take(&mut line.text)));
                return false;
            }
            if f.ridden.is_none() && b.mind.is_some() {
                for p in s.actors.iter().take(id + 1).skip(pads.len()) {
                    pads.push(Pad::still(p));
                }
                pads[id].press = Some(Button::Right);
            }
            true
        });
        for (id, text) in said {
            let _ = self.say(s, id, &text, To::Near, Voice::Repeat);
        }
    }
}
