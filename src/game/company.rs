use super::*;
use std::mem::swap;

pub const REVIVE_TIME: f32 = 1.35;
pub const MAX_PLAYERS: usize = Calling::ALL.len();
pub type KeeperId = usize;

#[derive(Serialize, Deserialize)]
pub struct Partner {
    pub id: KeeperId,
    pub hero: Hero,
    pub kit: Kit,
    pub notice: String,
    pub notice_left: f32,
    pub rewind: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Order {
    Interact,
    Recall,
    Learn(Skill),
    Bind(Action, usize),
    Equip(Item),
    Buy(Item),
    Sell(Item),
    Undo,
}

impl Control {
    fn waiting(&self) -> bool {
        self.hasten
            && self.movement == Vec2::ZERO
            && !self.dodge
            && !self.vault
            && !self.fireball
            && !self.beam
            && !self.power
            && !self.assist
            && !self.attack
            && !self.guard
            && !self.sustain.contains(&true)
            && !self.spells.contains(&true)
            && !self.use_item.contains(&true)
    }
    pub fn clear_edges(&mut self) {
        self.attack_pressed = false;
        self.dodge = false;
        self.vault = false;
        self.spells.fill(false);
        self.use_item.fill(false);
    }
}

impl Game {
    pub fn add_partner(&mut self, calling: Calling, patron: Patron) {
        let kit = Kit::new(calling, patron);
        let id = self.partners.len() + 1;
        let mut hero = Hero::new(&kit);
        hero.p = Self::spawn_point(id);
        self.partners.push(Partner {
            id,
            hero,
            kit,
            notice: String::new(),
            notice_left: 0.,
            rewind: 0.,
        });
        self.next_wave();
    }

    // Every keeper uses the same combat and inventory rules in their own perspective.
    pub fn swap_view_to(&mut self, id: KeeperId) {
        if let Some(a) = self.partners.iter_mut().find(|a| a.id == id) {
            swap(&mut self.hero, &mut a.hero);
            swap(&mut self.kit, &mut a.kit);
            swap(&mut self.notice, &mut a.notice);
            swap(&mut self.notice_left, &mut a.notice_left);
            swap(&mut self.rewind, &mut a.rewind);
            swap(&mut self.player, &mut a.id);
        }
    }
    #[cfg(test)]
    pub fn swap_view(&mut self) {
        if let Some(a) = self.partners.first() {
            self.swap_view_to(a.id);
        }
    }
    pub fn as_keeper(&mut self, id: KeeperId, f: impl FnOnce(&mut Self)) {
        let before = self.player;
        if id == before || self.partners.iter().any(|a| a.id == id) {
            self.swap_view_to(id);
            f(self);
            self.swap_view_to(before);
        }
    }
    pub fn other(&mut self, mut f: impl FnMut(&mut Self)) {
        for i in 0..self.partners.len() {
            self.as_keeper(self.partners[i].id, &mut f);
        }
    }
    pub fn keepers(&self) -> impl Iterator<Item = (KeeperId, &Hero, &Kit)> {
        std::iter::once((self.player, &self.hero, &self.kit))
            .chain(self.partners.iter().map(|a| (a.id, &a.hero, &a.kit)))
    }
    pub fn keeper(&self, id: KeeperId) -> Option<&Hero> {
        self.keepers().find(|(i, _, _)| *i == id).map(|(_, h, _)| h)
    }
    pub(super) fn spawn_point(id: KeeperId) -> Vec2 {
        let offset = id.div_ceil(2) as f32 * 1.9;
        START
            + Vec2::X
                * if id.is_multiple_of(2) {
                    -offset
                } else {
                    offset
                }
    }
    #[cfg(test)]
    pub fn advance_pair(&mut self, dt: f32, first: Control, second: Control) {
        let mut controls = [Control::default(); MAX_PLAYERS];
        controls[self.player] = first;
        if let Some(a) = self.partners.first() {
            controls[a.id] = second;
        }
        self.advance(dt, controls);
    }
    pub fn advance(&mut self, dt: f32, mut controls: [Control; MAX_PLAYERS]) {
        let steps = (dt * 60.).ceil().max(1.) as usize;
        self.hastening = false;
        let speed = if self.keepers().all(|(id, _, _)| controls[id].waiting()) {
            5
        } else {
            1
        };
        for i in 0..steps * speed {
            if i >= steps {
                if !self.quiet_approach() {
                    break;
                }
                self.hastening = true;
            }
            self.tick(dt / steps as f32, &controls);
            controls.iter_mut().for_each(Control::clear_edges);
        }
    }
    pub fn everyone_down(&self) -> bool {
        self.keepers().all(|(_, h, _)| h.hp <= 0.)
    }
    pub fn can_revive(&self) -> bool {
        self.revive_target().is_some()
    }
    pub(super) fn revive_target(&self) -> Option<KeeperId> {
        self.partners
            .iter()
            .filter(|a| {
                a.hero.hp <= 0.
                    && a.hero.p.distance(self.hero.p) <= 3.2
                    && self.valley.clear(self.hero.p, a.hero.p)
            })
            .min_by(|a, b| {
                a.hero
                    .p
                    .distance_squared(self.hero.p)
                    .total_cmp(&b.hero.p.distance_squared(self.hero.p))
                    .then(a.id.cmp(&b.id))
            })
            .map(|a| a.id)
    }
    pub(super) fn check_down(&mut self) {
        if self.hero.hp > 0. || self.hero.down {
            return;
        }
        if self.hero.vault > 0. {
            self.hero.p = self.hero.landing;
        }
        self.hero.stop_motion();
        self.hero.down = true;
        self.hero.guard = false;
        self.hero.charge = 0.;
        self.hero.walk = Vec2::ZERO;
        self.hero.work = 0.;
        self.hero.revive = 0.;
        self.hero.reviving = None;
        self.hero.taunt = 0.;
        self.hero.dash = 0.;
        if self.hero.collapsed() {
            self.show_down();
        }
    }
    pub(super) fn show_down(&mut self) {
        self.fx
            .push(Fx::new(Effect::Gore, self.hero.p, Tint::Blood, 1.85, 11.));
        if !self.partners.is_empty() {
            self.sound("down");
        }
    }
    pub(super) fn raise(&mut self) {
        self.hero.down = false;
        self.hero.hp_before_contact = None;
        self.hero.hp = self.kit.max_hp() * 0.55;
        self.hero.hurt = 0.;
        self.hero.stamina = 100.;
        self.hero.invulnerable = 2.4;
        self.fx
            .push(Fx::new(Effect::Revive, self.hero.p, Tint::Life, 3.5, 1.25));
        self.sound("revive");
        self.say("Back on your feet");
    }
    pub(super) fn assist(&mut self, dt: f32, held: bool) -> bool {
        let target = if held && self.hero.hurt == 0. {
            self.assistance()
        } else {
            None
        };
        let revive = match target {
            Some(Assistance::Revive(id)) => Some(id),
            _ => None,
        };
        if self.hero.reviving != revive {
            self.hero.revive = 0.;
            self.hero.reviving = revive;
        }
        if !matches!(target, Some(Assistance::Repair(_))) {
            self.hero.helping = None;
            self.hero.work = 0.;
        }
        match target {
            Some(Assistance::Revive(id)) => {
                self.hero.revive += dt;
                if self.hero.revive >= REVIVE_TIME {
                    self.as_keeper(id, Self::raise);
                    self.hero.revive = 0.;
                    self.hero.reviving = None;
                    self.fort.saved += 1;
                }
            }
            Some(Assistance::Repair(site)) => self.work(dt, site),
            None => return false,
        }
        self.hero.charge = 0.;
        self.hero.guard = false;
        self.hero.velocity = Vec2::ZERO;
        self.hero.walk = Vec2::ZERO;
        self.hero.casting = 0.2;
        true
    }
    pub(super) fn friendly(&mut self, id: KeeperId, damage: f32, origin: Vec2, rune: Option<Item>) {
        self.friendly_after(id, damage, origin, rune, 0.);
    }
    pub(super) fn friendly_after(
        &mut self,
        id: KeeperId,
        damage: f32,
        origin: Vec2,
        rune: Option<Item>,
        delay: f32,
    ) {
        self.as_keeper(id, |g| {
            let amount = damage + if rune == Some(Item::Ember) { 10. } else { 0. };
            if g.hurt_after(amount, Some(origin), delay) && delay == 0. {
                g.say("Friendly fire");
            }
        });
    }
    pub(super) fn friendly_where(
        &mut self,
        damage: f32,
        origin: Vec2,
        rune: Option<Item>,
        delay: f32,
        hit: impl Fn(&Hero, &Valley) -> bool,
    ) {
        for i in 0..self.partners.len() {
            let a = &self.partners[i];
            if hit(&a.hero, &self.valley) {
                self.friendly_after(a.id, damage, origin, rune, delay);
            }
        }
    }
    pub fn order(&mut self, cmd: Order) -> Result<(), &'static str> {
        use Order::*;
        if self.phase == Phase::Fallen || self.hero.hp <= 0. {
            return Err("Keeper down");
        }
        let weapon = self.kit.weapon;
        if matches!(cmd, Buy(_) | Sell(_) | Undo)
            && (self.phase != Phase::Prepare || self.hero.p.distance(SHOP) > 3.75)
        {
            return Err("Visit the stall between waves");
        }
        match cmd {
            Recall => {
                self.recall();
                return Ok(());
            }
            Interact => {
                if let Some(i) = self.closest()
                    && (self.partners.is_empty() || i != Interaction::Bell)
                {
                    self.interact(i);
                }
                return Ok(());
            }
            Learn(skill) => {
                let hp = self.kit.max_hp();
                let mp = self.kit.max_mana();
                if !self.kit.learn(skill) {
                    return Err("No training available");
                }
                self.hero.hp += self.kit.max_hp() - hp;
                self.hero.mana += self.kit.max_mana() - mp;
                self.sound("skill");
                return Ok(());
            }
            Bind(action, slot) => self.kit.bind(action, slot),
            Equip(i) => {
                if !self.kit.equip(i) {
                    return Err("You need more training");
                }
            }
            Sell(i) => {
                if !self.kit.sell(i) {
                    return Err("Cannot sell equipped gear");
                }
            }
            Undo => {
                if !self.kit.undo() {
                    return Err("Cannot reverse that sale");
                }
            }
            Buy(i) => {
                if !self.kit.stock(self.wave).contains(&i) && !matches!(i, Item::Silk | Item::Ember)
                {
                    return Err("Out of stock");
                }
                if i == Item::Repair
                    && self.gate >= MAX_GATE
                    && self.fort.walls.iter().any(|&n| n < WALL_HP)
                {
                    if self.kit.gold < i.price() {
                        return Err("Need more gold");
                    }
                    let site = Site::Wall(self.fort.weakest());
                    if !self.can_rebuild(site) {
                        return Err("Clear the breach to rebuild");
                    }
                    self.kit.gold -= i.price();
                    self.mend(site, 55.);
                } else {
                    self.kit.buy(i, &mut self.gate, MAX_GATE)?;
                }
            }
        }
        if self.kit.weapon != weapon {
            self.hero.combo = 0;
            self.hero.combo_left = 0.;
            self.hero.charge = 0.;
        }
        self.sound(if matches!(cmd, Buy(_) | Sell(_)) {
            "buy"
        } else {
            "coin"
        });
        Ok(())
    }
}
