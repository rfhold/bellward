//! What pictures remember of casts that are held on or broken off. No rule reads any of it.
use super::{play::Action, rules::Blow, *};
use glam::{Vec3, vec3};

/// A held area spell, from its first burst until its last light is gone.
#[derive(Clone, Debug)]
pub(crate) struct Field {
    pub owner: usize,
    pub spell: Spell,
    pub stack: u8,
    /// Ticks since the first burst, and since the end. `end` is 0 while it is held.
    pub since: u32,
    pub end: u32,
    /// Tick and place of the first burst.
    pub born: u32,
    pub at: Vec2,
    pub lift: f32,
    /// Hits that cost a rune: the side they came from and their age in ticks.
    pub hits: Vec<(Vec2, u32)>,
}
/// Where a shield was hit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wear {
    /// From the middle of the shield on the ground.
    pub at: Vec3,
    pub age: u32,
    pub force: f32,
}
#[derive(Clone, Debug)]
pub(crate) struct Kept {
    pub owner: usize,
    pub born: u32,
    /// Ticks it was held past a tap.
    pub held: u32,
    pub wear: Vec<Wear>,
}
/// An Orb or Lance growing in the hand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Growth {
    pub owner: usize,
    pub spell: Spell,
    pub stack: u8,
    pub age: u32,
    pub due: u32,
    pub at: Vec3,
    pub lift: f32,
    pub dir: Vec2,
}
#[derive(Clone, Debug, Default)]
pub struct Memory {
    pub(crate) fields: Vec<Field>,
    pub(crate) wards: Vec<Kept>,
    growing: Vec<Growth>,
    /// Who was hurt in this tick, and from where.
    pub(crate) sources: Vec<(usize, Vec2)>,
    /// Casts that broke off, with their age in ticks since then.
    pub(crate) broken: Vec<(Growth, u32)>,
}
/// Ticks a field takes to go, at most.
const FIELD_END: u32 = 40;
const WEAR_TICKS: u32 = 75;
const BROKEN_TICKS: u32 = 20;
/// Weaker contacts belong to a stream and share one mark.
const STREAM_BLOW: f32 = 3.;

impl Memory {
    /// Somebody left the world.
    pub(super) fn forget(&mut self, id: usize) {
        self.fields.retain(|f| f.owner != id);
        self.wards.retain(|w| w.owner != id);
        self.growing.retain(|g| g.owner != id);
        self.sources.retain(|s| s.0 != id);
        self.broken.retain(|b| b.0.owner != id);
    }
}
impl Kept {
    fn hit(&mut self, at: Vec3, damage: f32) {
        let stream = damage < STREAM_BLOW;
        let near = |w: &&mut Wear| w.at.distance(at) < 0.5 && w.age < 12;
        if stream && let Some(w) = self.wear.iter_mut().find(near) {
            (w.at, w.age) = (w.at.lerp(at, 0.2), 1);
            w.force = (w.force + 0.025).min(1.);
            return;
        }
        let force = if stream {
            0.25
        } else {
            (damage / 22.).clamp(0.55, 1.)
        };
        if self.wear.len() == 6 {
            self.wear.remove(0);
        }
        self.wear.push(Wear { at, age: 0, force });
    }
}

impl Snapshot {
    /// `tolled` are the casters whose held spell took a hit in this tick.
    pub(super) fn remember(&mut self, blows: &[Blow], tolled: &[usize]) {
        let Some(play) = &mut self.play else { return };
        let toll = play.balance.holding.toll;
        let memory = &mut play.memory;
        let sources = std::mem::take(&mut memory.sources);
        for f in &mut memory.fields {
            f.hits.iter_mut().for_each(|h| h.1 += 1);
            f.hits.retain(|h| h.1 < 20);
        }
        memory.broken.iter_mut().for_each(|b| b.1 += 1);
        memory.broken.retain(|b| b.1 < BROKEN_TICKS);
        let mut going = vec![false; memory.fields.len()];
        for (id, f) in play.fighters.iter().enumerate() {
            let h = f.gesture;
            let field = f
                .sustains()
                .filter(|s| matches!(s, Nova | Burst | Flash | Mend | Revive));
            if let Some(spell) = field {
                let since = h.age - h.due;
                let same = |v: &Field| {
                    v.owner == id && v.spell == spell && v.end == 0 && v.since + 1 == since
                };
                if let Some(i) = memory.fields.iter().position(same) {
                    memory.fields[i].since = since;
                    going[i] = true;
                    let hits = &mut memory.fields[i].hits;
                    let rested = hits.iter().all(|h| h.1 >= toll);
                    let source = sources.iter().rev().find(|h| h.0 == id);
                    if tolled.contains(&id)
                        && rested
                        && let Some((_, from)) = source
                    {
                        let side = (*from - self.actors[id].at).normalize_or(Vec2::X);
                        hits.push((side, 0));
                    }
                } else if since < 3 {
                    going.push(true);
                    let first = self.effects.iter().rev();
                    let first = first
                        .filter(|e| e.kind == Wave(spell) && e.owner == id)
                        .max_by_key(|e| e.born);
                    memory.fields.push(Field {
                        owner: id,
                        spell,
                        stack: h.power,
                        since,
                        end: 0,
                        born: first.map_or(self.tick, |e| e.born),
                        at: first.map_or(self.actors[id].at, |e| e.a),
                        lift: first.map_or(self.actors[id].lift, |e| e.lift),
                        hits: vec![],
                    });
                }
            }
            let grown = match h.action {
                Some(Action::Cast(spell @ (Orb | Lance))) if f.progress().is_some() => {
                    let joints = f.joints(&self.actors[id], self.tick);
                    let hand = h.lead();
                    let arm = if hand == 0 { 9 } else { 15 };
                    Some(Growth {
                        owner: id,
                        spell,
                        stack: h.power,
                        age: h.age,
                        due: h.due,
                        at: joints[arm + 1],
                        lift: self.actors[id].lift,
                        dir: self.actors[id].dir,
                    })
                }
                _ => None,
            };
            let was = memory.growing.iter().position(|g| g.owner == id);
            if let Some(old) = was.map(|i| memory.growing.remove(i)) {
                let goes_on = grown.is_some_and(|g| g.spell == old.spell && g.age > old.age);
                let left = |e: &Effect| {
                    e.kind == Shot(old.spell) && e.owner == id && self.tick - e.born < 3
                };
                if !goes_on && !self.effects.iter().any(left) {
                    memory.broken.push((old, 0));
                }
            }
            memory.growing.extend(grown);
        }
        for (f, on) in memory.fields.iter_mut().zip(going) {
            if !on {
                f.end += 1;
                f.since += 1;
            }
        }
        memory.fields.retain(|f| f.end <= FIELD_END);

        let shield = |v: &Effect| matches!(v.kind, Ward(_) | WardFade);
        for v in self.effects.iter().filter(|v| shield(v)) {
            let same = |k: &Kept| (k.owner, k.born) == (v.owner, v.born);
            let i = memory.wards.iter().position(same).unwrap_or_else(|| {
                memory.wards.push(Kept {
                    owner: v.owner,
                    born: v.born,
                    held: 0,
                    wear: vec![],
                });
                memory.wards.len() - 1
            });
            let kept = &mut memory.wards[i];
            let past = self.tick - v.born > rules::TAP_TICKS;
            if past && matches!(v.kind, Ward(s) if v.held || s == Shield) {
                kept.held += 1;
            }
            kept.wear.iter_mut().for_each(|w| w.age += 1);
            kept.wear.retain(|w| w.age < WEAR_TICKS);
            for b in blows
                .iter()
                .filter(|b| (b.owner, b.born) == (v.owner, v.born))
            {
                let flat = b.at - v.a;
                kept.hit(vec3(flat.x, b.height, flat.y), b.damage);
            }
        }
        memory.wards.retain(|k| {
            let same = |v: &Effect| shield(v) && (v.owner, v.born) == (k.owner, k.born);
            self.effects.iter().any(same)
        });
    }
}
