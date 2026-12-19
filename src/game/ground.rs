use super::*;

impl Game {
    pub(super) fn field(&mut self, zone: Zone, p: Vec2, radius: f32, life: f32) {
        if let Some(f) = self
            .fields
            .iter_mut()
            .find(|f| f.zone == zone && f.owner == self.player && f.p.distance(p) < 0.65)
        {
            f.left = f.left.max(life);
            f.radius = f.radius.max(radius);
            return;
        }
        let delay = if zone == Zone::Shock { 0.5 } else { 0. };
        self.fields.push(Field {
            zone,
            p,
            radius,
            left: life + delay,
            delay,
            tick: 0.,
            owner: self.player,
            quick: zone == Zone::Rune && self.kit.rank(Skill::Enchanting) == 3,
        });
    }
    pub(super) fn in_zone(&self, zone: Zone, p: Vec2) -> bool {
        self.fields
            .iter()
            .any(|f| f.zone == zone && f.delay <= 0. && f.contains(&self.valley, p))
    }
    pub(super) fn conduct(&mut self, p: Vec2) {
        if self.valley.water(p) {
            self.field(Zone::Shock, p, CONDUCT, 2.);
            self.fx
                .push(Fx::new(Effect::Ring, p, Tint::White, CONDUCT, 0.55));
        }
    }
    pub(super) fn ignite(&mut self, p: Vec2, r: f32, life: f32) {
        if self.valley.water(p) {
            return;
        }
        self.field(Zone::Fire, p, r, life);
        for t in &mut self.valley.trees {
            if t.fire == 0. && t.p.distance(p) <= r + 0.5 {
                t.fire = 6.;
            }
        }
    }
    fn spread(&mut self) {
        let mut burning = vec![];
        let mut felled = false;
        for t in &mut self.valley.trees {
            if t.fire > 0. {
                t.fire -= 0.25;
                if t.fire <= 0. {
                    t.fire = -1.;
                    self.fx.push(
                        Fx::new(Effect::Timber, t.p, Tint::Flame, t.size, 1.9)
                            .to(t.p + Vec2::from_angle(t.p.x + t.p.y)),
                    );
                    felled = true;
                } else if t.fire == 4. || t.fire == 2. || t.fire == 5.75 {
                    burning.push((t.p, t.fire));
                }
            }
        }
        if felled {
            self.sync_damage();
        }
        for (p, time) in burning {
            if time > 5. {
                self.field(Zone::Fire, p, 1.85, 5.75);
                self.nearby(p, "fire");
            } else if let Some(t) = self
                .valley
                .trees
                .iter_mut()
                .filter(|t| t.fire == 0. && t.p.distance_squared(p) <= 10.25)
                .min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)))
            {
                t.fire = 6.;
            }
        }
    }
    pub(super) fn environment(&mut self, dt: f32) {
        self.grove_tick -= dt;
        if self.grove_tick <= 0. {
            self.grove_tick += 0.25;
            self.spread();
        }
        let mut hurt = [0_f32; MAX_PLAYERS];
        let mut keepers = std::iter::once((self.player, &mut self.hero))
            .chain(self.partners.iter_mut().map(|a| (a.id, &mut a.hero)))
            .collect::<Vec<_>>();
        for (_, h) in &mut keepers {
            h.silenced = false;
            h.slowed = false;
        }
        let mut hits = vec![(0_f32, 0_f32); self.enemies.len()];
        for f in &mut self.fields {
            decrease(&mut f.left, dt);
            decrease(&mut f.delay, dt);
            if f.delay > 0. {
                continue;
            }
            f.tick -= dt;
            let tick = f.tick <= 0.;
            if tick {
                f.tick += if f.quick { 0.24 } else { 0.48 };
            }
            for &mut (j, ref mut h) in &mut keepers {
                if h.vault > 0. || !f.contains(&self.valley, h.p) {
                    continue;
                }
                let hostile = f.hostile_to(j);
                match f.zone {
                    Zone::Silk | Zone::Ice => h.slowed = true,
                    Zone::Silence => h.silenced = true,
                    Zone::Poison if tick => hurt[j] = hurt[j].max(7.5),
                    Zone::Fire if tick => hurt[j] = hurt[j].max(16.),
                    Zone::Shock if tick => hurt[j] = hurt[j].max(26.),
                    Zone::Rune | Zone::Pitch if hostile => {
                        h.slowed = true;
                        if tick {
                            hurt[j] = hurt[j].max(if f.zone == Zone::Rune { 14. } else { 7. });
                        }
                    }
                    _ => (),
                }
            }
            for (i, e) in self.enemies.iter_mut().enumerate() {
                if !f.contains(&self.valley, e.p) {
                    continue;
                }
                if matches!(f.zone, Zone::Rune | Zone::Pitch) {
                    e.slow = 0.56;
                }
                if !tick {
                    continue;
                }
                let (d, stun): (f32, f32) = match f.zone {
                    Zone::Shock => (26., 0.34),
                    Zone::Fire => (16., 0.),
                    Zone::Rune => (14., 0.),
                    Zone::Pitch => (7., 0.),
                    _ => continue,
                };
                hits[i].0 = hits[i].0.max(d);
                hits[i].1 = hits[i].1.max(stun);
            }
        }
        for (i, (damage, stun)) in hits.into_iter().enumerate() {
            if damage > 0. {
                self.hit(i, damage, stun, None);
            }
        }
        for (id, damage) in hurt.into_iter().enumerate() {
            if damage > 0. {
                self.as_keeper(id, |g| {
                    g.hurt(damage, None);
                });
            }
        }
        self.fields.retain(|f| f.left > 0.);
    }
    pub(super) fn land(&mut self, s: Missile) {
        let p = s.p();
        if let Shot::Enemy(kind, damage, gate) = s.shot {
            if let Some(site) = gate
                && s.t >= 1.
            {
                self.strike_site(site, p, damage, kind);
            }
            if s.lob() && p.distance(self.hero.p) < kind.radius() {
                self.hurt(damage, Some(s.from));
            }
            self.other(|g| {
                if s.lob() && p.distance(g.hero.p) < kind.radius() {
                    g.hurt(damage, Some(s.from));
                }
            });
            match kind {
                Strike::Web => self.field(Zone::Silk, p, 2.9, 4.5),
                Strike::Venom => self.field(Zone::Poison, p, 2.6, 4.5),
                Strike::Hex => self.field(Zone::Silence, p, 3.3, 4.8),
                _ => (),
            }
            self.fx
                .push(Fx::new(Effect::Burst, p, Tint::Blood, 0.9, 0.35));
        } else {
            let color = match s.shot {
                Shot::Fireball(damage) => {
                    let r = 3.86;
                    let height = s.at(s.t).y - self.valley.floor(p);
                    self.blast(p, r, damage, s.rune, 0.57);
                    self.break_cover(p, r, 97.);
                    self.impact(p, 2.93);
                    self.ignite(p, 2.14, 2.8);
                    self.fx.push(
                        Fx::new(Effect::Explosion, p, Tint::Flame, r, 0.83)
                            .to(s.from)
                            .raised(height),
                    );
                    self.shake = self.shake.max(0.22);
                    self.nearby(p, "detonate");
                    Tint::Flame
                }
                Shot::Bomb(damage) => {
                    let r = 4.6;
                    self.impact(p, r);
                    self.break_cover(p, r, 132.);
                    self.fx
                        .push(Fx::new(Effect::Explosion, p, Tint::Flame, r, 1.04).to(s.from));
                    self.nearby(p, "blast");
                    self.blast(p, r, damage, None, 0.9);
                    if self.hero.p.distance(p) < r + 0.46 {
                        self.hurt(damage, Some(p));
                    }
                    if self.hero.p.distance(p) < 15. {
                        self.shake = 0.32;
                    }
                    Tint::Flame
                }
                Shot::Storm => {
                    self.lightning(p, 0);
                    Tint::Frost
                }
                Shot::Oil => {
                    self.break_cover(p, 1.32, 39.);
                    self.ignite(p, 3.5, 5.5);
                    self.sound("fire");
                    Tint::Flame
                }
                Shot::Pitch(rank) => {
                    let r = if rank == 3 { 6.4 } else { 3.2 };
                    self.field(Zone::Pitch, p, r, 5.);
                    if rank >= 2 {
                        self.break_cover(p, r * 0.66, 42.);
                        self.ignite(p, r, 4.);
                        self.sound("fire");
                    }
                    for e in &mut self.enemies {
                        if e.p.distance(p) < r {
                            e.root = 1.2;
                        }
                    }
                    Tint::Toxic
                }
                Shot::Glass(damage) | Shot::Echo(damage) => {
                    let echo = matches!(s.shot, Shot::Echo(_));
                    let r = if echo { 4.7 } else { 2.35 };
                    self.friendly_circle(p, r, damage, s.from, s.rune);
                    for j in 0..self.enemies.len() {
                        let e = &self.enemies[j];
                        if e.p.distance(p) < r + e.radius() {
                            self.hit(j, damage, 0., s.rune);
                        }
                    }
                    let tint = if echo { Tint::Gold } else { Tint::Toxic };
                    self.break_cover(p, r * 0.89, damage * 0.72);
                    self.splatter(&s, tint, r);
                    self.nearby(p, if echo { "sword" } else { "pot" });
                    tint
                }
                _ => unreachable!(),
            };
            self.fx.push(Fx::new(Effect::Burst, p, color, 2.5, 0.55));
            for j in 0..self.valley.pots.len() {
                if self.valley.pots[j].p.distance(p) < 2.45 {
                    self.smash_pot(j);
                }
            }
        }
    }
}
