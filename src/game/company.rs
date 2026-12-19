use super::*;
use std::mem::swap;

pub const REVIVE_TIME: f32 = 1.35;

#[derive(Serialize, Deserialize)]
pub struct Partner {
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
        let mut hero = Hero::new(&kit);
        hero.p += Vec2::X * 1.9;
        self.ally = Some(Partner {
            hero,
            kit,
            notice: String::new(),
            notice_left: 0.,
            rewind: 0.,
        });
        self.next_wave();
    }

    // Every keeper uses the same combat and inventory rules in their own perspective.
    pub fn swap_view(&mut self) {
        if let Some(a) = &mut self.ally {
            swap(&mut self.hero, &mut a.hero);
            swap(&mut self.kit, &mut a.kit);
            swap(&mut self.notice, &mut a.notice);
            swap(&mut self.notice_left, &mut a.notice_left);
            swap(&mut self.rewind, &mut a.rewind);
            self.guest = !self.guest;
        }
    }
    pub fn other(&mut self, f: impl FnOnce(&mut Self)) {
        if self.ally.is_some() {
            self.swap_view();
            f(self);
            self.swap_view();
        }
    }
    pub fn advance_pair(&mut self, dt: f32, mut first: Control, mut second: Control) {
        let steps = (dt * 60.).ceil().max(1.) as usize;
        self.hastening = false;
        let speed = if first.waiting() && (self.ally.is_none() || second.waiting()) {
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
            self.tick(dt / steps as f32, first, second);
            first.clear_edges();
            second.clear_edges();
        }
    }
    pub fn everyone_down(&self) -> bool {
        self.hero.hp <= 0. && self.ally.as_ref().is_none_or(|p| p.hero.hp <= 0.)
    }
    pub fn can_revive(&self) -> bool {
        self.ally.as_ref().is_some_and(|a| {
            a.hero.hp <= 0.
                && a.hero.p.distance(self.hero.p) <= 3.2
                && self.valley.clear(self.hero.p, a.hero.p)
        })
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
        self.hero.taunt = 0.;
        self.hero.dash = 0.;
        if self.hero.collapsed() {
            self.show_down();
        }
    }
    pub(super) fn show_down(&mut self) {
        self.fx
            .push(Fx::new(Effect::Gore, self.hero.p, Tint::Blood, 1.85, 11.));
        if self.ally.is_some() {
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
        if target != Some(Assistance::Revive) {
            self.hero.revive = 0.;
        }
        if !matches!(target, Some(Assistance::Repair(_))) {
            self.hero.helping = None;
            self.hero.work = 0.;
        }
        match target {
            Some(Assistance::Revive) => {
                self.hero.revive += dt;
                if self.hero.revive >= REVIVE_TIME {
                    self.other(Self::raise);
                    self.hero.revive = 0.;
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
    pub(super) fn friendly(&mut self, damage: f32, origin: Vec2, rune: Option<Item>) {
        self.friendly_after(damage, origin, rune, 0.);
    }
    pub(super) fn friendly_after(
        &mut self,
        damage: f32,
        origin: Vec2,
        rune: Option<Item>,
        delay: f32,
    ) {
        self.other(|g| {
            let amount = damage + if rune == Some(Item::Ember) { 10. } else { 0. };
            if g.hurt_after(amount, Some(origin), delay) && delay == 0. {
                g.say("Friendly fire");
            }
        });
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
                    && (self.ally.is_none() || i != Interaction::Bell)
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
