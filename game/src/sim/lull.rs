//! What a caster gathers or holds on, and how it lets go. Only for drawing; no rule reads it.
use super::*;

/// Ticks a finished entry stays, so that what it carried can fall.
const STAY: u32 = 45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Push, Gust or a Bolt before it goes off.
    Gather,
    /// The wind of a Gust that is held on.
    Hold,
    /// A Vortex, from its first tick.
    Whirl,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lull {
    pub stage: Stage,
    pub spell: Spell,
    pub owner: usize,
    pub stack: u8,
    /// First tick.
    pub start: u32,
    /// Tick at which it ended without going off.
    pub ended: Option<u32>,
    /// Ticks until it is full.
    pub full: u32,
    pub at: Vec2,
    pub lift: f32,
    pub dir: Vec2,
    pub radius: f32,
    /// The casting hand. Only kept for a Bolt.
    pub palm: glam::Vec3,
}
impl Snapshot {
    /// Follow every gathering and held spell. What is gone since the last tick has ended.
    pub(super) fn follow(&mut self) {
        let tick = self.tick;
        let Some(play) = &self.play else { return };
        let mut now: Vec<Lull> = vec![];
        let mut fired: Vec<(usize, Spell)> = vec![];
        for (owner, (f, p)) in play.fighters.iter().zip(&self.actors).enumerate() {
            let h = f.gesture;
            let Some(Action::Cast(spell)) = h.action.filter(|_| h.release == 0) else {
                continue;
            };
            let entry = Lull {
                stage: Stage::Gather,
                spell,
                owner,
                stack: h.power,
                start: tick.saturating_sub(h.age),
                ended: None,
                full: h.due,
                at: p.at,
                lift: p.lift,
                dir: f.aim,
                radius: 0.,
                palm: if spell == Spark {
                    // The right palm, as in `Frame::equipment`.
                    let j = f.joints(p, tick);
                    j[10] + (j[10] - j[9]).normalize_or_zero() * 0.105
                } else {
                    glam::Vec3::ZERO
                },
            };
            if matches!(spell, Push | Gust | Spark) {
                if h.age < h.due {
                    let full = if spell == Push {
                        rules::PUSH_TICKS
                    } else {
                        h.due
                    };
                    now.push(Lull { full, ..entry });
                } else {
                    fired.push((owner, spell));
                }
            }
            if f.sustains() == Some(Gust) && h.age > h.due + 6 {
                now.push(Lull {
                    stage: Stage::Hold,
                    start: entry.start + h.due,
                    radius: 4.25 * size(h.power) * rules::ECHO_SIZE,
                    ..entry
                });
            }
        }
        for v in self.effects.iter().filter(|v| v.kind == Wave(Vortex)) {
            now.push(Lull {
                stage: Stage::Whirl,
                spell: Vortex,
                owner: v.owner,
                stack: v.stack,
                start: v.born,
                // The effect itself fades out over its last moments.
                ended: (v.age >= v.life - rules::FADE)
                    .then(|| tick - ((v.age - v.life + rules::FADE) / DT).round() as u32),
                full: 0,
                at: v.a,
                lift: v.lift,
                dir: v.b,
                radius: v.radius(),
                palm: glam::Vec3::ZERO,
            });
        }
        let same = |a: &Lull, b: &Lull| {
            (a.stage, a.owner, a.spell, a.start) == (b.stage, b.owner, b.spell, b.start)
        };
        for old in std::mem::take(&mut self.lulls) {
            if now.iter().any(|n| same(n, &old))
                || old.stage == Stage::Gather && fired.contains(&(old.owner, old.spell))
            {
                continue;
            }
            let ended = old.ended.unwrap_or(tick);
            if tick - ended < STAY {
                self.lulls.push(Lull {
                    ended: Some(ended),
                    ..old
                });
            }
        }
        self.lulls.extend(now);
    }
}
