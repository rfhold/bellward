//! Observations in order within one tick. These never teach a skill or wake a brain.
use super::{Action, Deed, Server, Spell, items::ItemIndex};

#[derive(Clone, Copy, Debug)]
pub(crate) enum Via {
    Blow(Action, Option<&'static str>),
    Arrow(&'static str, u8),
    Magic(Spell),
    Water(Spell),
    Falls(glam::Vec2),
    SelfCast,
    Roll,
    Equipment(&'static str),
    Poison(Action),
    Potion(ItemIndex),
    Food(ItemIndex),
    MealFade,
    Care,
    Feed,
    ReviveMount,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Change {
    Health {
        id: usize,
        before: f32,
        after: f32,
        by: usize,
        via: Via,
    },
    Item {
        id: usize,
        deed: Deed,
        item: ItemIndex,
        count: u16,
    },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Trace(Option<Vec<Change>>);

impl Trace {
    pub(super) fn clear(&mut self) {
        if let Some(changes) = &mut self.0 {
            changes.clear();
        }
    }
    pub(super) fn health(&mut self, id: usize, before: f32, after: f32, by: usize, via: Via) {
        if before != after
            && let Some(changes) = &mut self.0
        {
            changes.push(Change::Health {
                id,
                before,
                after,
                by,
                via,
            });
        }
    }
    pub(super) fn item(&mut self, id: usize, deed: Deed, item: ItemIndex, count: u16) {
        if let Some(changes) = &mut self.0 {
            changes.push(Change::Item {
                id,
                deed,
                item,
                count,
            });
        }
    }
    #[cfg(feature = "minds")]
    pub(crate) fn changes(&self) -> &[Change] {
        self.0.as_deref().unwrap_or_default()
    }
}

#[cfg(feature = "minds")]
impl Server {
    pub(crate) fn trace(&mut self, on: bool) {
        self.state.play.as_mut().unwrap().trace.0 = on.then(Vec::new);
    }
}
