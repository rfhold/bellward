use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Calling {
    #[default]
    Veteran,
    Apothecary,
    Scholar,
}

impl Calling {
    pub const ALL: [Self; 3] = [Self::Veteran, Self::Apothecary, Self::Scholar];
    pub fn name(self) -> &'static str {
        match self {
            Self::Veteran => "Watch veteran",
            Self::Apothecary => "Apothecary",
            Self::Scholar => "Bell scholar",
        }
    }
    pub fn model(self) -> &'static str {
        match self {
            Self::Veteran => "keeper",
            Self::Apothecary => "apothecary",
            Self::Scholar => "scholar",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Veteran => "Sweep a crowd with your sword. Time a block to strike back.",
            Self::Apothecary => {
                "Shatter flasks at range. Trap enemies in pitch and call on your patron."
            }
            Self::Scholar => {
                "Blast a crowd with magic. Shock a ford or carve a rune into the road."
            }
        }
    }
    pub fn stats(self) -> [u8; 3] {
        match self {
            Self::Veteran => [8, 4, 3],
            Self::Apothecary => [5, 7, 4],
            Self::Scholar => [4, 4, 8],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Patron {
    #[default]
    Hearth,
    Ferry,
    Storm,
}
impl Patron {
    pub const ALL: [Self; 3] = [Self::Hearth, Self::Ferry, Self::Storm];
    pub fn name(self) -> &'static str {
        match self {
            Self::Hearth => "Hearth Mother",
            Self::Ferry => "The Ferryman",
            Self::Storm => "Storm Saint",
        }
    }
    pub fn boon(self) -> &'static str {
        match self {
            Self::Hearth => "Regain health near the gate. Pray for shelter.",
            Self::Ferry => "Kills restore mana. Pray to draw foes close.",
            Self::Storm => "Perfect blocks call lightning. Pray for thunder.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Skill {
    Melee,
    Alchemy,
    Arcane,
    Enchanting,
    Defence,
    Devotion,
}
use Skill::*;
impl Skill {
    pub const ALL: [Self; 6] = [Melee, Alchemy, Arcane, Enchanting, Defence, Devotion];
    pub fn name(self) -> &'static str {
        [
            "Melee",
            "Alchemy",
            "Arcane",
            "Enchanting",
            "Defence",
            "Devotion",
        ][self as usize]
    }
    pub fn action(self) -> &'static str {
        ["Cleave", "Pitch", "Bolt", "Seal", "Bash", "Prayer"][self as usize]
    }
    pub fn cost(self) -> (f32, f32) {
        [
            (10., 3.4),
            (14., 5.),
            (17., 3.1),
            (16., 6.),
            (8., 4.2),
            (22., 10.),
        ][self as usize]
    }
    pub fn benefit(self, rank: usize) -> &'static str {
        [
            [
                "Sweep a wide arc. Unlock the longsword.",
                "A perfect guard primes a double hit. Unlock Cinderheart.",
                "Whirl twice in a full circle. Unlock the greatsword.",
            ],
            [
                "Throw sticky pitch to bind foes. Unlock the retort.",
                "Pitch ignites on impact. Unlock Moonspool.",
                "Double the radius of pitch damage. Brew a free oil each wave.",
            ],
            [
                "Shock a group and chain to two more. Water conducts. Unlock the wand.",
                "Reach four extra targets. Unlock Tidefork.",
                "Chain up to seven times. Bolts stun on impact.",
            ],
            [
                "Mark the ground to wound and slow. Unlock the rune hammer.",
                "Weapons hit harder inside the seal. Unlock silk runes.",
                "The seal pulses twice as fast. Unlock ember runes.",
            ],
            [
                "Bash to interrupt and shove. Unlock the kite shield.",
                "Guard costs less stamina. Unlock Pilgrim’s Bell.",
                "Bash raises a shelter that absorbs enemy missiles.",
            ],
            [
                "Pray to your patron: shelter, pull or thunder. Unlock the censer.",
                "Prayer heals nearby keepers. Shorter cooldown.",
                "Double prayer range. Mend 12 keep health during a siege.",
            ],
        ][self as usize][rank - 1]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Action {
    pub skill: Skill,
    pub second: bool,
}

impl Action {
    pub fn first(skill: Skill) -> Self {
        Self {
            skill,
            second: false,
        }
    }
    pub fn second(skill: Skill) -> Self {
        Self {
            skill,
            second: true,
        }
    }
    pub fn index(self) -> usize {
        self.skill as usize + if self.second { 6 } else { 0 }
    }
    pub fn name(self) -> &'static str {
        if self.second {
            ["Lunge", "Spray", "Blink", "Nova", "Rally", "Grace"][self.skill as usize]
        } else {
            self.skill.action()
        }
    }
    pub fn detail(self) -> &'static str {
        match (self.skill, self.second) {
            (Melee, true) => "Pierce a line up to 8 m long and slam the ground at the end.",
            (Alchemy, true) => "Hold to spray a moving cone of flame. Costs 4 mana per burst.",
            (Arcane, true) => "Teleport through obstacles up to 12 m. Leave a slowing seal.",
            (Enchanting, true) => "Detonate a frost wave around you and every active seal.",
            (Defence, true) => "Draw foes to you for 4 s and brace both keepers against damage.",
            (Devotion, true) => {
                "Restore health at the cursor. Raise a fallen keeper from up to 15 m away."
            }
            _ => self.skill.benefit(1),
        }
    }
    pub fn cost(self) -> (f32, f32) {
        if self.second {
            [
                (12., 3.6),
                (4., 0.19),
                (12., 3.8),
                (17., 5.),
                (10., 8.),
                (26., 11.),
            ][self.skill as usize]
        } else {
            let (cost, cd) = self.skill.cost();
            (cost, cd * 0.85)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Item {
    Health,
    Oil,
    Storm,
    Ether,
    Powder,
    Repair,
    Salvage,
    Silk,
    Ember,
    Coat,
    Jack,
    Mail,
    Steel,
    Shield,
    Pilgrim,
    Sword,
    Greatsword,
    Wand,
    Retort,
    Hammer,
    Censer,
    Tidefork,
    Cinderheart,
    Moonspool,
}
use Item::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Weapon,
    Suit,
    Guard,
}

impl Item {
    pub const SUPPLIES: [Self; 5] = [Health, Oil, Storm, Ether, Powder];
    pub const GEAR: [Self; 15] = [
        Coat,
        Jack,
        Mail,
        Steel,
        Shield,
        Pilgrim,
        Sword,
        Greatsword,
        Wand,
        Retort,
        Hammer,
        Censer,
        Tidefork,
        Cinderheart,
        Moonspool,
    ];
    pub const SPECIALS: [Self; 4] = [Cinderheart, Pilgrim, Moonspool, Tidefork];
    pub fn name(self) -> &'static str {
        match self {
            Health => "Red draught",
            Oil => "Fire oil",
            Storm => "Storm flask",
            Ether => "Sky tonic",
            Powder => "Powder keg",
            Repair => "Mason’s labour",
            Salvage => "Salvage",
            Silk => "Silk rune",
            Ember => "Ember rune",
            Coat => "Worn coat",
            Jack => "Padded jack",
            Mail => "Watch mail",
            Steel => "Steel breastplate",
            Shield => "Kite shield",
            Pilgrim => "Pilgrim’s Bell",
            Sword => "Longsword",
            Greatsword => "Greatsword",
            Wand => "Glass wand",
            Retort => "Copper retort",
            Hammer => "Rune hammer",
            Censer => "Votive censer",
            Tidefork => "Tidefork",
            Cinderheart => "Cinderheart",
            Moonspool => "Moonspool",
        }
    }
    pub fn model(self) -> &'static str {
        match self {
            Coat => "coat",
            Jack => "jack",
            Mail => "mail",
            Steel => "steel",
            Shield => "shield",
            Pilgrim => "pilgrim",
            Sword => "sword",
            Greatsword => "greatsword",
            Wand => "wand",
            Censer => "censer",
            Retort => "flask",
            Hammer => "hammer",
            Tidefork => "tidefork",
            Cinderheart => "cinderheart",
            Moonspool => "moonspool",
            _ => "sack",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Health => "Drink to recover 45 health.",
            Oil => "Throw at the cursor. Flames spread between trees and burn both sides.",
            Storm => "Throw at the cursor. Lightning travels through water. Stay on dry land.",
            Ether => "Recover 55 mana and refill your stamina.",
            Powder => "Throw a blast that craters the ground. Damages houses and nearby keepers.",
            Repair => "Restore 35 keep health or 55 to the weakest wall if the keep is sound.",
            Salvage => "Sell all monster parts and scrap to the brass merchant.",
            Silk => "Spend 4 salvage. Your weapon slows on hit. Replaces the current rune.",
            Ember => "Spend 6 salvage. Add 10 fire damage per hit. Replaces the current rune.",
            Coat => "A patched wool coat for the night watch.",
            Jack => "Quilted layers absorb a glancing blow.",
            Mail => "A split tabard over a skirt of iron rings.",
            Steel => "A high collar protects the throat from a vampire’s bite.",
            Shield => "Guard towards the cursor. Block just before impact to stagger the attacker.",
            Pilgrim => "Perfect blocks send out a wave that interrupts nearby attackers.",
            Sword => "Quick cuts in a forward arc. Each third cut hits harder.",
            Greatsword => "A long, heavy sweep. Interrupt foes before they can strike.",
            Wand => "Shards burst on contact. Nearby enemies take splash damage.",
            Retort => "Throw a glass bomb. The shards cut a small crowd.",
            Hammer => "Heavy blows interrupt. A hit restores mana.",
            Censer => "Cast a bolt of incense. Each hit restores health.",
            Tidefork => "Hook the first enemy. Reel in wet targets and shock the water.",
            Cinderheart => "Slam twice in quick succession to ignite a line of ground.",
            Moonspool => {
                "Loose arrows at range. Every third arrow roots its target for two seconds."
            }
        }
    }
    pub fn price(self) -> u32 {
        match self {
            Health => 6,
            Oil => 8,
            Storm => 10,
            Ether => 7,
            Powder => 13,
            Repair => 15,
            Salvage => 3,
            Silk => 4,
            Ember => 6,
            Coat => 6,
            Jack => 18,
            Mail => 42,
            Steel => 80,
            Shield => 14,
            Sword => 18,
            Greatsword => 48,
            Wand => 22,
            Retort => 20,
            Hammer => 27,
            Censer => 28,
            Pilgrim => 54,
            Tidefork => 55,
            Cinderheart => 60,
            Moonspool => 58,
        }
    }
    pub fn slot(self) -> Option<Slot> {
        match self {
            Coat | Jack | Mail | Steel => Some(Slot::Suit),
            Shield | Pilgrim => Some(Slot::Guard),
            Health | Oil | Storm | Ether | Powder | Repair | Salvage | Silk | Ember => None,
            _ => Some(Slot::Weapon),
        }
    }
    pub fn skill(self) -> Option<(Skill, u8)> {
        Some(match self {
            Sword => (Melee, 1),
            Greatsword => (Melee, 3),
            Cinderheart => (Melee, 2),
            Shield => (Defence, 1),
            Pilgrim => (Defence, 2),
            Wand => (Arcane, 1),
            Tidefork => (Arcane, 2),
            Retort => (Alchemy, 1),
            Moonspool => (Alchemy, 2),
            Hammer => (Enchanting, 1),
            Censer => (Devotion, 1),
            Silk => (Enchanting, 2),
            Ember => (Enchanting, 3),
            _ => return None,
        })
    }
    pub fn armour(self) -> u8 {
        match self {
            Coat => 2,
            Jack => 6,
            Mail => 12,
            Steel => 20,
            _ => 0,
        }
    }
    pub fn reach(self, charge: f32) -> f32 {
        self.attack().2 * (1. + charge * 0.42)
    }
    pub fn attack(self) -> (f32, f32, f32) {
        // Damage, recovery, reach.
        match self {
            Greatsword => (68., 0.79, 3.85),
            Wand => (23., 0.40, 17.),
            Retort => (31., 0.58, 13.),
            Hammer => (50., 0.63, 3.),
            Censer => (26., 0.48, 16.),
            Tidefork => (38., 0.5, 16.),
            Cinderheart => (62., 0.76, 3.3),
            Moonspool => (34., 0.33, 22.),
            _ => (32., 0.41, 3.1),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Piece {
    pub item: Item,
    pub rune: Option<Item>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Kit {
    pub calling: Calling,
    pub patron: Patron,
    pub ranks: [u8; 6],
    pub slots: [Option<Action>; 5],
    pub points: u32,
    pub pieces: Vec<Piece>,
    pub weapon: Item,
    pub armour: Item,
    pub shield: Option<Item>,
    pub supplies: [u32; 5],
    pub gold: u32,
    pub salvage: u32,
    pub last_sale: Option<(Piece, u32)>,
}
impl Kit {
    pub fn new(calling: Calling, patron: Patron) -> Self {
        let (weapon, armour, shield, ranks, primary, support) = match calling {
            Calling::Veteran => (
                Sword,
                Jack,
                Some(Shield),
                [2, 0, 0, 0, 1, 0],
                Melee,
                Defence,
            ),
            Calling::Apothecary => (Retort, Coat, None, [0, 2, 0, 0, 0, 1], Alchemy, Devotion),
            Calling::Scholar => (Wand, Coat, None, [0, 0, 2, 1, 0, 0], Arcane, Enchanting),
        };
        let pieces = [Some(weapon), Some(armour), shield]
            .into_iter()
            .flatten()
            .map(|item| Piece { item, rune: None })
            .collect();
        Self {
            calling,
            patron,
            ranks,
            slots: [
                Some(Action::first(primary)),
                Some(Action::first(support)),
                Some(Action::second(primary)),
                None,
                None,
            ],
            points: 2,
            pieces,
            weapon,
            armour,
            shield,
            supplies: [3, 3, 3, 2, 3],
            gold: 24,
            salvage: 0,
            last_sale: None,
        }
    }
    pub fn rank(&self, skill: Skill) -> u8 {
        self.ranks[skill as usize]
    }
    pub fn learn(&mut self, skill: Skill) -> bool {
        if self.points == 0 || self.rank(skill) >= 3 {
            return false;
        }
        self.points -= 1;
        self.ranks[skill as usize] += 1;
        if self.rank(skill) <= 2
            && let Some(empty) = self.slots.iter_mut().find(|s| s.is_none())
        {
            *empty = Some(Action {
                skill,
                second: self.ranks[skill as usize] == 2,
            });
        }
        true
    }
    pub fn bind(&mut self, action: Action, slot: usize) {
        if slot >= self.slots.len() || self.rank(action.skill) <= action.second as u8 {
            return;
        }
        if let Some(old) = self.slots.iter().position(|&s| s == Some(action)) {
            self.slots.swap(old, slot);
        } else {
            self.slots[slot] = Some(action);
        }
    }
    pub fn max_hp(&self) -> f32 {
        65. + 11. * self.calling.stats()[0] as f32 + self.rank(Defence) as f32 * 6.
    }
    pub fn max_mana(&self) -> f32 {
        35. + 9. * self.calling.stats()[2] as f32 + self.rank(Arcane) as f32 * 6.
    }
    pub fn speed(&self) -> f32 {
        8.1 + self.calling.stats()[1] as f32 * 0.21
    }
    pub fn owns(&self, item: Item) -> bool {
        self.pieces.iter().any(|p| p.item == item)
    }
    pub fn equipped(&self, item: Item) -> bool {
        self.weapon == item || self.armour == item || self.shield == Some(item)
    }
    pub fn unmet(&self, item: Item) -> Option<(Skill, u8)> {
        item.skill().filter(|&(skill, r)| self.rank(skill) < r)
    }
    pub fn equip(&mut self, item: Item) -> bool {
        if !self.owns(item) || self.unmet(item).is_some() {
            return false;
        }
        match item.slot() {
            Some(Slot::Weapon) => self.weapon = item,
            Some(Slot::Suit) => self.armour = item,
            Some(Slot::Guard) => self.shield = Some(item),
            _ => return false,
        }
        true
    }
    pub fn grant(&mut self, item: Item) {
        match item {
            Health | Storm | Oil | Ether | Powder => self.supplies[item as usize] += 1,
            _ if item.slot().is_some() && !self.owns(item) => {
                self.pieces.push(Piece { item, rune: None })
            }
            _ => self.salvage += 1,
        }
    }
    pub fn rune(&self) -> Option<Item> {
        self.pieces
            .iter()
            .find(|p| p.item == self.weapon)
            .and_then(|p| p.rune)
    }
    pub fn stock(&self, wave: u32) -> Vec<Item> {
        let mut items = vec![Health, Oil, Storm, Ether, Powder, Repair];
        items.extend(
            [
                Jack, Mail, Steel, Sword, Shield, Wand, Retort, Hammer, Censer, Greatsword,
            ]
            .into_iter()
            .filter(|&i| !self.owns(i)),
        );
        for i in 0..2 {
            let item = Item::SPECIALS[(wave as usize - 1 + i) % 4];
            if !self.owns(item) {
                items.push(item);
            }
        }
        items
    }
    pub fn buy(&mut self, item: Item, gate: &mut f32, max_gate: f32) -> Result<(), &'static str> {
        if self.owns(item) {
            return Err("Already in your pack");
        }
        if item.skill().is_some() && self.unmet(item).is_some() {
            return Err("Learn the skill first");
        }
        if matches!(item, Silk | Ember) {
            if self.salvage < item.price() {
                return Err("Need more salvage");
            }
            if self.rune() == Some(item) {
                return Err("Already inscribed");
            }
            let piece = self
                .pieces
                .iter_mut()
                .find(|p| p.item == self.weapon)
                .unwrap();
            piece.rune = Some(item);
            self.salvage -= item.price();
            return Ok(());
        }
        if self.gold < item.price() {
            return Err("Need more gold");
        }
        if item == Repair {
            if *gate >= max_gate {
                return Err("Gate at full strength");
            }
            *gate = (*gate + 35.).min(max_gate);
        } else {
            self.grant(item);
            self.equip(item);
        }
        self.gold -= item.price();
        Ok(())
    }
    pub fn sell(&mut self, item: Item) -> bool {
        if item == Salvage && self.salvage > 0 {
            let value = self.salvage * Salvage.price();
            self.gold += value;
            self.last_sale = Some((Piece { item, rune: None }, value));
            self.salvage = 0;
            return true;
        }
        if self.equipped(item) {
            return false;
        }
        if let Some(i) = self.pieces.iter().position(|p| p.item == item) {
            let value = item.price() / 2;
            self.gold += value;
            self.last_sale = Some((self.pieces.remove(i), value));
            return true;
        }
        false
    }
    pub fn undo(&mut self) -> bool {
        if let Some((piece, price)) = self.last_sale
            && self.gold >= price
            && !self.owns(piece.item)
        {
            self.gold -= price;
            if piece.item == Salvage {
                self.salvage += price / Salvage.price();
            } else {
                self.pieces.push(piece);
            }
            self.last_sale = None;
            return true;
        }
        false
    }
}
