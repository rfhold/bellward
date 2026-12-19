use super::*;

impl Game {
    pub(super) fn move_keeper(&mut self, dt: f32, input: Control) -> bool {
        if self.hero.hp <= 0. {
            return false;
        }
        let h = &mut self.hero;
        for t in [
            &mut h.swing,
            &mut h.casting,
            &mut h.perfect,
            &mut h.parry_cd,
            &mut h.riposte,
            &mut h.weapon_cd,
            &mut h.dash,
            &mut h.dash_cd,
            &mut h.hurt,
            &mut h.foot,
            &mut h.invulnerable,
            &mut h.combo_left,
            &mut h.taunt,
            &mut h.brace,
            &mut h.vault_cd,
            &mut h.touchdown,
            &mut h.brake,
            &mut h.slam,
            &mut h.fire_cd,
            &mut h.beam,
            &mut h.beam_cd,
        ]
        .into_iter()
        .chain(&mut h.spells)
        .chain(&mut h.belt)
        {
            decrease(t, dt);
        }
        if h.combo_left == 0. && self.kit.weapon != Item::Moonspool {
            h.combo = 0;
        }
        if let Some(aim) = (input.aim - h.p).try_normalize() {
            h.face = aim;
        }
        if !input.beam || h.beam == 0. {
            h.beam_heat = 0.;
        }
        if h.vault > 0. {
            self.airborne(dt, input);
            return true;
        }
        if h.dash == 0. && self.assist(dt, input.assist) {
            return false;
        }
        if input.vault && self.jump(input) {
            return true;
        }
        let h = &mut self.hero;
        h.mana = (h.mana + dt * (5. + self.kit.calling.stats()[2] as f32 * 0.58))
            .min(self.kit.max_mana());
        if self.kit.patron == Patron::Hearth && h.p.distance(GATE) < 9. && h.hurt == 0. {
            h.hp = (h.hp + dt * 1.6).min(self.kit.max_hp());
        }
        let guarding = input.guard && h.dash == 0. && h.stamina > 3.;
        if guarding && !h.guard && h.parry_cd == 0. {
            h.perfect = 0.28;
            h.parry_cd = 0.67;
        }
        h.guard = guarding;
        let walk = input.movement.normalize_or_zero();
        if input.dodge && h.dash_cd == 0. && h.stamina >= 20. {
            h.dash = 0.205;
            h.dash_cd = 0.88;
            h.dash_dir = if walk == Vec2::ZERO { h.face } else { walk };
            h.stamina -= 20.;
            h.invulnerable = h.invulnerable.max(0.33);
            h.guard = false;
            h.charge = 0.;
            h.brake = 0.;
            h.velocity = Vec2::ZERO;
            if self.player != 0 {
                self.remote_sounds[self.player - 1].push(("dodge", 1.));
            } else {
                self.sounds.push(("dodge", 1.));
            }
            self.fx.push(
                Fx::new(Effect::Dash, h.p, Tint::White, 0.5, 0.27)
                    .to(self.valley.advance(h.p, h.dash_dir * 4.35)),
            );
        }
        let sprint = !guarding
            && input.sprint
            && walk != Vec2::ZERO
            && h.stamina > 1.
            && !input.attack
            && !input.beam
            && !input.power;
        let prep = self.phase == Phase::Prepare;
        let speed = self.kit.speed()
            * if h.slowed {
                0.56
            } else if self.valley.water(h.p) {
                0.79
            } else {
                1.
            }
            * if input.power || h.guard || input.beam {
                0.58
            } else if sprint {
                1.59
            } else {
                1.
            };
        let braking = walk == Vec2::ZERO || h.velocity.dot(walk) < 0.;
        if h.dash == 0. && braking && h.brake == 0. && h.velocity.length() > self.kit.speed() * 0.78
        {
            h.brake_dir = h.velocity.normalize();
            h.brake = 0.28;
            let water = self.valley.water(h.p);
            let local = if self.player != 0 {
                &mut self.remote_sounds[self.player - 1]
            } else {
                &mut self.sounds
            };
            local.push((if water { "splash" } else { "skid" }, 0.69));
            self.fx.push(
                Fx::new(
                    Effect::Skid,
                    h.p,
                    if water { Tint::Frost } else { Tint::Gold },
                    0.65,
                    0.35,
                )
                .to(h.p + h.brake_dir),
            );
        }
        let d = if h.dash > 0. {
            h.dash_dir * 21.2
        } else {
            let accel = if walk == Vec2::ZERO {
                98.
            } else if braking {
                124.
            } else {
                82.
            };
            h.velocity = h.velocity.move_towards(walk * speed, accel * dt);
            h.velocity
        };
        if sprint && !prep {
            h.stamina = (h.stamina - dt * 15.).max(0.);
        } else if !h.guard && h.dash == 0. && h.hurt == 0. {
            h.stamina = (h.stamina + dt * (19. + self.kit.calling.stats()[0] as f32)).min(100.);
        }
        let next = self.valley.advance(h.p, d * dt);
        if h.dash == 0. && dt > 0. {
            if next.x == h.p.x {
                h.velocity.x = 0.;
            }
            if next.y == h.p.y {
                h.velocity.y = 0.;
            }
        }
        h.walk = (next - h.p).normalize_or_zero();
        h.stride += h.p.distance(next) * 1.91;
        h.p = next;
        if h.walk != Vec2::ZERO && h.foot == 0. && h.dash == 0. {
            let wet = self.valley.water(h.p);
            h.foot = if sprint { 0.18 } else { 0.23 };
            let local = if self.player != 0 {
                &mut self.remote_sounds[self.player - 1]
            } else {
                &mut self.sounds
            };
            local.push((
                if wet { "splash" } else { "foot" },
                if wet { 0.45 } else { 0.34 },
            ));
            self.fx.push(Fx::new(
                if wet { Effect::Spray } else { Effect::Smoke },
                h.p,
                if wet { Tint::White } else { Tint::Gold },
                if wet { 0.63 } else { 0.28 },
                0.34,
            ));
        }
        h.dash == 0.
    }

    pub(super) fn actions(&mut self, dt: f32, input: Control) {
        if self.hero.hp <= 0. {
            return;
        }
        if self.hero.diving && self.hero.vault == 0. {
            self.plunge();
            return;
        }
        if !self.hero.guard && !self.hero.diving {
            self.sorcery(dt, input);
        }
        if self.hero.vault > 0. || self.hero.beam > 0. {
            return;
        }
        let h = &mut self.hero;
        if h.guard {
            h.charge = 0.;
        } else if input.power && h.weapon_cd == 0. {
            if h.charge == 0. {
                let local = if self.player != 0 {
                    &mut self.remote_sounds[self.player - 1]
                } else {
                    &mut self.sounds
                };
                local.push(("charge", 0.8));
            }
            h.charge = (h.charge + dt / 0.84).min(1.);
            let reach = self.kit.weapon.reach(h.charge);
            self.hero.charge_end = if self.kit.weapon == Item::Retort {
                self.retort_impact(input.aim, reach)
            } else {
                self.trace(self.hero.face, reach)
            };
        } else if h.weapon_cd == 0. && (input.attack || h.charge > 0.) {
            let power = std::mem::take(&mut h.charge);
            self.attack(input.aim, power);
        }
        for (i, pressed) in input.spells.into_iter().enumerate() {
            if self.hero.hp <= 0. {
                return;
            }
            if pressed
                || (input.sustain[i] && self.kit.slots[i] == Some(Action::second(Skill::Alchemy)))
            {
                if let Some(s) = self.kit.slots[i] {
                    self.cast(s, input.aim);
                } else {
                    self.say("Equip an action in Skills");
                }
            }
        }
        for (i, pressed) in input.use_item.into_iter().enumerate() {
            if pressed && self.hero.hp > 0. {
                self.use_belt(i, input.aim);
            }
        }
    }

    pub fn target(&self, aim: Vec2, reach: f32) -> Vec2 {
        let origin = self.hero.p;
        (origin + (aim - origin).clamp_length_max(reach))
            .clamp(Vec2::splat(-EDGE), Vec2::splat(EDGE))
    }
    pub fn trace(&self, dir: Vec2, length: f32) -> Vec2 {
        let start = self.hero.p;
        let n = (length / 0.2).ceil() as usize;
        for i in 1..=n {
            let p = start + dir * (i as f32 * 0.2);
            if !self.valley.walkable(p) {
                return start + dir * (i as f32 * 0.2 - 0.2);
            }
        }
        start + dir * length
    }
    pub fn cooldown(&self, action: Action) -> f32 {
        let cd = action.cost().1;
        if action == Action::first(Skill::Devotion) && self.kit.rank(action.skill) > 1 {
            cd * 0.7
        } else {
            cd
        }
    }
    pub fn damage(&self, item: Item) -> f32 {
        let skill = item.skill().map(|(s, _)| self.kit.rank(s)).unwrap_or(0);
        item.attack().0 * (1. + 0.12 * skill as f32)
    }
    fn attack(&mut self, aim: Vec2, power: f32) {
        use Item::*;
        let w = self.kit.weapon;
        let (_, cd, _) = w.attack();
        let mut damage = self.damage(w) * (1. + power * 2.6);
        let charged = power >= 0.95;
        let range = w.reach(power);
        if self.hero.riposte > 0. {
            damage *= 2.;
            self.hero.riposte = 0.;
        }
        if self.kit.rank(Skill::Enchanting) >= 2 && self.in_zone(Zone::Rune, self.hero.p) {
            damage *= 1.55;
        }
        let h = &mut self.hero;
        h.weapon_cd = cd * (0.89 - 0.02 * self.kit.calling.stats()[1] as f32);
        h.swing = SWING_TIME;
        h.stroke = Stroke::Shoot;
        h.combo = h.combo.wrapping_add(1);
        h.combo_left = 1.36;
        let p = h.p;
        let d = h.face;
        let combo = h.combo;
        let melee = matches!(w, Sword | Hammer | Cinderheart | Greatsword);
        if charged && !melee {
            self.shake = 0.12;
            self.fx
                .push(Fx::new(Effect::Nova, p, Tint::Gold, 1.9, 0.32));
            self.sound("heavy");
        }
        match w {
            Sword | Hammer | Cinderheart | Greatsword => {
                let heavy = w != Sword;
                self.hero.stroke = if charged || combo.is_multiple_of(3) {
                    Stroke::Slam
                } else if combo % 3 == 2 {
                    Stroke::Backhand
                } else {
                    Stroke::Slash
                };
                if w == Sword && combo.is_multiple_of(3) {
                    damage *= 1.65;
                }
                self.sweep(
                    range,
                    damage,
                    if charged {
                        0.94
                    } else if heavy {
                        0.48
                    } else {
                        0.
                    },
                );
                if charged {
                    self.cut_wave(range);
                    let strike = self.trace(d, range * 0.78);
                    self.wind_up(strike, 2.45, 105., true);
                    self.fx.push(
                        Fx::new(Effect::Crater, strike, Tint::Gold, 3.1, 0.61)
                            .to(p)
                            .after(Stroke::Slam.contact()),
                    );
                } else {
                    let strike = self.trace(d, range * 0.82);
                    let finish = combo.is_multiple_of(3);
                    if finish || heavy {
                        self.wind_up(strike, 1.36, if finish { 44. } else { 27. }, false);
                    }
                }
                if w == Cinderheart && combo.is_multiple_of(2) {
                    for i in 1..=5 {
                        self.ignite(self.trace(d, i as f32 * 1.85), 1.52, 4.);
                    }
                    self.sound("fire");
                }
                self.sound(if heavy || charged {
                    "heavy"
                } else if combo.is_multiple_of(2) {
                    "sword"
                } else {
                    "cut"
                });
            }
            Retort => {
                self.missiles.push(self.retort(aim, range, damage));
                self.sound("bow");
            }
            Moonspool => {
                self.missiles.push(self.aimed(
                    aim,
                    range,
                    Shot::Arrow(damage, charged || combo.is_multiple_of(3)),
                    38.,
                ));
                self.sound("bow");
            }
            _ => {
                self.missiles.push(self.aimed(
                    aim,
                    range,
                    Shot::Bolt(w, damage),
                    if w == Tidefork { 36. } else { 47. },
                ));
                self.sound("bolt");
            }
        }
    }
    fn sweep(&mut self, radius: f32, damage: f32, stun: f32) {
        let p = self.hero.p;
        let d = self.hero.face;
        let stroke = self.hero.stroke;
        let all = stroke == Stroke::Whirl;
        let within = |q: Vec2, r| {
            let v = q - p;
            v.length() <= radius + r
                && (all || v.length() < 0.75 || v.normalize_or_zero().dot(d) > 0.12)
        };
        let mut connected = false;
        self.friendly_where(damage, p, self.kit.rune(), stroke.contact(), |h, v| {
            within(h.p, 0.46) && v.clear(p, h.p)
        });
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if e.hp > 0. && within(e.p, e.radius()) && self.valley.clear(p, e.p) {
                self.wound(i, damage, stun, self.kit.rune(), Some(stroke));
                connected = true;
            }
        }
        for i in 0..self.valley.pots.len() {
            let pot = self.valley.pots[i];
            if pot.full && within(pot.p, 0.34) {
                self.on_contact(stroke.contact(), destruction::Impact::Pot(i));
            }
        }
        if connected
            && self.kit.weapon == Item::Hammer
            && matches!(stroke, Stroke::Slash | Stroke::Backhand | Stroke::Slam)
        {
            self.hero.mana = (self.hero.mana + 7.).min(self.kit.max_mana());
        }
    }

    fn cut_wave(&mut self, radius: f32) {
        let p = self.hero.p;
        self.fx.push(
            Fx::new(
                Effect::Cut(self.hero.stroke),
                p,
                if self.kit.rune() == Some(Item::Ember) || self.kit.weapon == Item::Cinderheart {
                    Tint::Flame
                } else if self.kit.rune() == Some(Item::Silk) {
                    Tint::Frost
                } else {
                    Tint::Gold
                },
                radius,
                0.28,
            )
            .to(p + self.hero.face),
        );
    }
    fn use_belt(&mut self, index: usize, aim: Vec2) {
        if self.hero.belt[index] > 0. {
            return;
        }
        if self.kit.supplies[index] == 0 {
            self.say("Out of supplies");
            return;
        }
        let target = self.target(aim, 15.);
        match index {
            0 => {
                if self.hero.hp >= self.kit.max_hp() {
                    self.say("Already at full health");
                    return;
                }
                self.heal(45.);
                self.sound("heal");
                self.hero.belt[index] = 5.;
            }
            3 => {
                if self.hero.mana >= self.kit.max_mana() && self.hero.stamina >= 100. {
                    self.say("Already rested");
                    return;
                }
                self.hero.mana = (self.hero.mana + 55.).min(self.kit.max_mana());
                self.hero.stamina = 100.;
                self.hero.belt[index] = 4.;
                self.fx
                    .push(Fx::new(Effect::Heal, self.hero.p, Tint::Frost, 1., 0.6));
                self.sound("heal");
            }
            _ => {
                self.launch(
                    self.hero.p,
                    target,
                    match index {
                        1 => Shot::Oil,
                        2 => Shot::Storm,
                        _ => Shot::Bomb(112.),
                    },
                    25.,
                );
                self.hero.belt[index] = 1.6;
                self.sound("bow");
                self.hero.casting = 0.35;
            }
        }
        self.kit.supplies[index] -= 1;
    }
    pub(super) fn heal(&mut self, amount: f32) {
        if self.hero.hp <= 0. {
            return;
        }
        self.hero.hp = (self.hero.hp + amount).min(self.kit.max_hp());
        self.fx
            .push(Fx::new(Effect::Heal, self.hero.p, Tint::Life, 1., 0.65));
    }
    fn cast(&mut self, action: Action, aim: Vec2) {
        let skill = action.skill;
        let rank = self.kit.rank(skill);
        if rank <= action.second as u8 || self.hero.spells[action.index()] > 0. {
            return;
        }
        if self.hero.silenced {
            self.say("Leave the silence");
            return;
        }
        if self.hero.mana < action.cost().0 {
            self.say("Low mana");
            return;
        }
        if action.second && !self.technique(skill, aim) {
            return;
        }
        self.hero.mana -= action.cost().0;
        self.hero.spells[action.index()] = self.cooldown(action);
        self.hero.casting = 0.33;
        if action.second {
            return;
        }
        let p = self.hero.p;
        let q = self.target(aim, 15.);
        match skill {
            Skill::Melee => {
                self.hero.swing = SWING_TIME;
                self.hero.stroke = if rank == 3 {
                    Stroke::Whirl
                } else {
                    Stroke::Cleave
                };
                self.sweep(4.7, 56. + 12. * rank as f32, 0.68);
                self.cut_wave(4.7);
                self.wind_up(self.trace(self.hero.face, 3.1), 2.7, 83., false);
                if rank == 3 {
                    self.launch(p, p, Shot::Echo(68.), 1.);
                }
                self.sound("heavy");
            }
            Skill::Alchemy => {
                self.launch(p, q, Shot::Pitch(rank), 21.);
                self.sound("bow");
            }
            Skill::Arcane => {
                self.lightning(q, rank);
            }
            Skill::Enchanting => {
                self.field(Zone::Rune, self.target(aim, 10.), 4.5, 5.4);
                self.sound("rune");
            }
            Skill::Defence => {
                self.hero.swing = SWING_TIME;
                self.hero.stroke = Stroke::Bash;
                self.sweep(3.7, 35., 1.25);
                self.cut_wave(3.7);
                self.wind_up(self.trace(self.hero.face, 2.6), 1.84, 45., false);
                for i in 0..self.enemies.len() {
                    let v = self.enemies[i].p - p;
                    if v.length() < 4.5
                        && v.dot(self.hero.face) >= 0.
                        && self.valley.clear(p, self.enemies[i].p)
                    {
                        self.knock_back(i, v.normalize_or(self.hero.face) * 3.);
                    }
                }
                if rank == 3 {
                    self.field(Zone::Shelter, p, 4.2, 4.);
                }
                self.sound("block");
            }
            Skill::Devotion => {
                let r = if rank == 3 { 13. } else { 6.5 };
                self.sound("prayer");
                self.fx.push(Fx::new(Effect::Pulse, p, Tint::Gold, r, 0.65));
                match self.kit.patron {
                    Patron::Hearth => self.field(Zone::Shelter, p, r, 6.),
                    Patron::Ferry | Patron::Storm => {
                        let storm = self.kit.patron == Patron::Storm;
                        self.friendly_circle(p, r, if storm { 82. } else { 42. }, p, None);
                        for i in 0..self.enemies.len() {
                            let e = &self.enemies[i];
                            let v = e.p - p;
                            if v.length() > r {
                                continue;
                            }
                            if storm {
                                self.fx
                                    .push(Fx::new(Effect::Arc, e.p, Tint::Frost, 1., 0.48));
                            }
                            self.push(
                                i,
                                if storm {
                                    v.normalize_or_zero() * 3.5
                                } else {
                                    -v * 0.8
                                },
                            );
                            self.hit(
                                i,
                                if storm { 82. } else { 42. },
                                if storm { 1. } else { 2. },
                                None,
                            );
                        }
                    }
                }
                if rank >= 2 {
                    self.heal(28.);
                    self.other(|g| {
                        if g.hero.p.distance(p) <= r {
                            g.heal(28.)
                        }
                    });
                }
                if rank >= 3 && self.phase == Phase::Siege {
                    self.gate = (self.gate + 12.).min(MAX_GATE);
                }
            }
        }
    }
    pub(super) fn lightning(&mut self, q: Vec2, rank: u8) {
        self.sound("shock");
        self.fx
            .push(Fx::new(Effect::Arc, q, Tint::Frost, 2.9, 0.43));
        self.fx
            .push(Fx::new(Effect::Crater, q, Tint::Frost, 2.9, 0.42));
        self.break_cover(q, 2.9, 87.);
        self.impact(q, 2.35);
        self.conduct(q);
        let mut struck = Vec::new();
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if e.p.distance(q) <= 2.9 + e.radius() {
                struck.push(i);
                self.hit(i, 68., if rank == 3 { 0.8 } else { 0. }, None);
            }
        }
        let mut allies: Vec<_> = self
            .partners
            .iter()
            .filter(|a| a.hero.hp > 0.)
            .map(|a| (a.id, a.hero.p))
            .collect();
        let mut last = struck.first().map(|&i| self.enemies[i].p);
        allies.retain(|&(id, p)| {
            if p.distance(q) > 3.36 {
                return true;
            }
            self.friendly(id, 68., q, None);
            last.get_or_insert(p);
            false
        });
        let Some(mut from) = last else {
            return;
        };
        for jump in 0..[1, 2, 4, 7][rank as usize] {
            let enemy = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(i, e)| !struck.contains(i) && e.hp > 0.)
                .map(|(i, e)| (e.p.distance(from), i))
                .filter(|&(d, _)| d <= 6.5)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let ally = allies
                .iter()
                .enumerate()
                .map(|(i, (_, p))| (p.distance(from), i))
                .filter(|&(d, _)| d <= 6.5)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let next = if let Some((distance, i)) = ally
                && enemy.is_none_or(|(d, _)| distance < d)
            {
                let (id, p) = allies.remove(i);
                self.friendly(id, 53., from, None);
                p
            } else if let Some((_, i)) = enemy {
                struck.push(i);
                self.hit(i, 53., if rank == 3 { 0.8 } else { 0. }, None);
                self.enemies[i].p
            } else {
                break;
            };
            if jump == 0 {
                self.nearby(from, "chain");
            }
            self.fx.push(
                Fx::new(
                    Effect::Chain,
                    from,
                    Tint::Frost,
                    0.16,
                    0.46 + jump as f32 * 0.045,
                )
                .to(next),
            );
            self.conduct(next);
            from = next;
        }
    }
    pub(super) fn hit(&mut self, i: usize, damage: f32, stun: f32, rune: Option<Item>) {
        self.wound(i, damage, stun, rune, None);
    }
    fn wound(
        &mut self,
        i: usize,
        damage: f32,
        stun: f32,
        rune: Option<Item>,
        stroke: Option<Stroke>,
    ) {
        let e = &mut self.enemies[i];
        if e.hp <= 0. {
            return;
        }
        let damage = damage + if rune == Some(Item::Ember) { 10. } else { 0. };
        if rune == Some(Item::Silk) {
            e.slow = 2.;
        }
        e.hp -= damage;
        let direction = (e.p - self.hero.p).normalize_or(-e.face);
        e.impulse = direction * (1.45 + damage * 0.052).min(9.);
        if stun > 0. {
            e.interrupt(stun);
        }
        let p = e.p;
        let big = damage >= 52.;
        if damage >= 8. || e.flash == 0. {
            let delay = stroke.map_or(0., Stroke::contact);
            e.flash = Enemy::REACTION + delay;
            let lift = e.elevation(&self.valley);
            if damage >= 16. && e.hp > 0. && !matches!(e.family, Family::Ghost | Family::Skeleton) {
                self.fx.push(
                    Fx::new(
                        Effect::Gore,
                        p,
                        Tint::Blood,
                        if big { 1.1 } else { 0.62 },
                        3.6,
                    )
                    .to(p + direction)
                    .raised(lift)
                    .after(delay),
                );
            }
            if let Some(stroke) = stroke {
                let contact =
                    p - direction * (e.radius() * 0.8).min(p.distance(self.hero.p) * 0.36);
                let tint = match rune {
                    Some(Item::Ember) => Tint::Flame,
                    Some(Item::Silk) => Tint::Frost,
                    _ if self.kit.weapon == Item::Cinderheart => Tint::Flame,
                    _ => Tint::Gold,
                };
                self.fx.push(
                    Fx::new(
                        Effect::Contact(stroke),
                        contact,
                        tint,
                        if big { 1.42 } else { 0.97 },
                        0.26,
                    )
                    .to(self.hero.p)
                    .raised(lift + (e.radius() * 1.49).clamp(0.73, 1.35))
                    .after(delay),
                );
            } else {
                self.fx.push(
                    Fx::new(
                        Effect::Burst,
                        p,
                        if big { Tint::Gold } else { Tint::White },
                        if big { 1.4 } else { 0.7 },
                        0.27,
                    )
                    .raised(lift),
                );
                self.nearby(p, "hit");
            }
            self.fx.push(
                Fx::new(
                    Effect::Damage(damage.round() as u32),
                    p,
                    Tint::White,
                    if big { 1.25 } else { 1. },
                    0.69,
                )
                .after(delay),
            );
        }
    }
    pub(super) fn knock_back(&mut self, i: usize, delta: Vec2) {
        let e = &mut self.enemies[i];
        e.impulse = (e.impulse + delta * 2.2).clamp_length_max(12.);
        if e.hp <= 0. {
            return;
        }
        e.throw = Enemy::THROW_TIME;
        e.knockback = delta * if e.boss { 0.45 } else { 1. };
    }
    pub(super) fn push(&mut self, i: usize, delta: Vec2) {
        let e = &mut self.enemies[i];
        e.p = self
            .valley
            .advance(e.p, delta * if e.boss { 0.45 } else { 1. });
    }
}
