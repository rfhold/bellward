//! One thing for somebody in a saved world, while that world is closed.
use super::moment::{Body, Strange, hung, unwear, wear};
use crate::sim::items::ItemIndex;
use crate::sim::items::{self, Gear, ITEMS, Thing};

/// An item by ID or by name.
pub fn item(words: &str) -> Option<ItemIndex> {
    let named =
        |i: &&items::Item| i.id.eq_ignore_ascii_case(words) || i.name.eq_ignore_ascii_case(words);
    ITEMS.iter().find(named).and_then(|i| items::index(i.id))
}
/// Nothing is put on that would push something else off. True if it is worn or hangs on the belt
/// now, false if it is in the pack, and `None` if the pack is full.
fn place(gear: &mut Gear, item: ItemIndex) -> Option<bool> {
    let thing = Thing::new(item);
    let mut on = gear.clone();
    if on.pick_up(thing.clone()).is_ok_and(|old| old.is_empty()) {
        let packed = on.pack != gear.pack;
        *gear = on;
        return Some(!packed);
    }
    gear.stow(thing).ok().map(|()| false)
}
impl Body {
    /// Everything it has goes through the same hands as when the world opens and closes.
    pub fn give(&mut self, who: &str, item: ItemIndex) -> Option<bool> {
        let mut strange = Strange::default();
        let mut gear = wear(who, self, &mut strange);
        let worn = place(&mut gear, item)?;
        (self.worn, self.pack) = unwear(who, &gear, &strange);
        self.belt = hung(&gear);
        Some(worn)
    }
}
