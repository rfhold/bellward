use super::*;

impl Enemy {
    pub fn elevation(&self, v: &Valley) -> f32 {
        let mut height = self.climb + self.lift();
        if self.family.flies() {
            height += 0.77;
        }
        if self.leap > 0. {
            let start = v.floor(self.jump_from) + roof(v, self.jump_from);
            let end = v.floor(self.windup.map_or(self.p, |w| w.target));
            let arc = end.lerp(start, self.leap) + (std::f32::consts::PI * self.leap).sin() * 1.9;
            height = height.max(arc - v.floor(self.p));
        }
        height
    }

    pub fn aim_point(&self, v: &Valley) -> Vec3 {
        v.at(self.p) + Vec3::Y * (self.elevation(v) + (self.radius() * 1.55).max(0.8))
    }
}

fn assault_point(e: &mut Enemy, v: &Valley) -> (Site, Vec2) {
    let wall = wall_target(e.road, e.id);
    let marauder = matches!(e.family, Family::Troll | Family::Demon)
        || (e.family == Family::Goblin && e.alt)
        || (e.family == Family::Zombie && e.id.is_multiple_of(3));
    if marauder && !e.plundered {
        if let Some(i) = e.raid {
            if v.wrecked[i] {
                e.raid = None;
                e.plundered = true;
            }
        } else {
            let dir = (wall - e.p).normalize_or_zero();
            e.raid = v
                .plots
                .iter()
                .enumerate()
                .filter(|(i, a)| {
                    a.house()
                        && !v.wrecked[*i]
                        && a.distance(e.p) < 8.
                        && (a.p - e.p).dot(dir) > -1.
                })
                .min_by(|a, b| a.1.distance(e.p).total_cmp(&b.1.distance(e.p)))
                .map(|(i, _)| i);
        }
        if let Some(i) = e.raid {
            let plot = v.plots[i];
            let dv = e.p - plot.p;
            let mut edge = dv.clamp(-plot.half, plot.half);
            if dv.x.abs() - plot.half.x > dv.y.abs() - plot.half.y {
                edge.x = dv.x.signum() * (plot.half.x.floor() + 1.);
            } else {
                edge.y = dv.y.signum() * (plot.half.y.floor() + 1.);
            }
            let point = plot.p + edge.round();
            if v.walkable(point) {
                return (Site::House(i), point);
            }
            e.plundered = true;
        }
    }
    (Site::Wall(e.road), wall)
}

fn guide(e: &mut Enemy, v: &Valley, goal: Vec2) -> Vec2 {
    if e.family.flies() || e.family == Family::Spider {
        return goal;
    }
    if e.path_epoch != v.topology
        || e.path.first() != Some(&goal)
        || e.path.last().is_some_and(|&q| !v.clear(e.p, q))
    {
        e.path = v.path(e.p, goal);
        e.path.reverse();
        e.path_epoch = v.topology;
    }
    while e.path.len() > 1 {
        let next = e.path[e.path.len() - 2];
        if !v.clear(e.p, next) {
            break;
        }
        e.path.pop();
    }
    e.path.last().copied().unwrap_or_else(|| v.toward_gate(e.p))
}

pub fn roof(v: &Valley, p: Vec2) -> f32 {
    let mut elevation: f32 = 0.;
    for (i, a) in v.plots.iter().enumerate() {
        let d = (p - a.p).abs();
        let edge = (a.half - d).min_element();
        if edge < -0.7 || v.wrecked[i] {
            continue;
        }
        if a.model == "castle" && castle_side(p).is_some_and(|s| v.openings[s]) {
            continue;
        }
        let height = match a.model {
            "castle" => 4.6,
            "ruin" => 1.65,
            "shrine" | "stall" => 3.2,
            "mill" => 6.7,
            _ => 4.25 + edge.max(0.) * 0.65,
        };
        elevation = elevation.max(height * ((edge + 0.7) / 1.15).clamp(0., 1.));
    }
    elevation
}

pub(super) enum Reaction {
    Guard {
        p: Vec2,
        shield: Vec2,
        parry: bool,
        bell: bool,
    },
    Wound,
}

impl Game {
    fn react_after(&mut self, delay: f32, reaction: Reaction) {
        if delay == 0. {
            self.react(reaction);
        } else {
            self.on_contact(delay, destruction::Impact::Keeper(reaction));
        }
    }

    pub(super) fn react(&mut self, reaction: Reaction) {
        let pending = self.hero.hp_before_contact.take().is_some();
        if let Reaction::Guard {
            p,
            shield,
            parry,
            bell,
        } = reaction
        {
            let strength = if parry { 1.34 } else { 0.74 };
            self.sound("block");
            self.fx.push(
                Fx::new(
                    Effect::Contact(Stroke::Bash),
                    shield,
                    Tint::Gold,
                    strength,
                    0.34,
                )
                .raised(1.17)
                .to(p),
            );
            if parry {
                self.shake = self.shake.max(0.086);
                self.fx
                    .push(Fx::new(Effect::Parry, p, Tint::Gold, 1., 0.77));
                if bell {
                    self.sound("bell");
                    self.fx.push(Fx::new(Effect::Ring, p, Tint::Gold, 5.5, 0.6));
                }
            }
        } else {
            self.sound("hurt");
            self.shake = self.shake.max(0.14);
            if pending {
                self.say("Friendly fire");
            }
        }
        if self.hero.down {
            self.show_down();
        }
    }

    pub(super) fn hurt(&mut self, amount: f32, source: Option<Vec2>) -> bool {
        self.hurt_after(amount, source, 0.)
    }

    pub(super) fn hurt_after(&mut self, amount: f32, source: Option<Vec2>, delay: f32) -> bool {
        let h = &mut self.hero;
        if h.invulnerable > 0. || h.hp <= 0. {
            return false;
        }
        if delay > 0. {
            h.hp_before_contact = Some(h.hp);
        }
        let guarded =
            h.guard && source.is_some_and(|p| (p - h.p).normalize_or_zero().dot(h.face) >= -0.1);
        let p = h.p;
        if guarded {
            let shield = p + h.face * 0.82;
            let parry = h.perfect > 0.;
            let bell = self.kit.shield == Some(Item::Pilgrim);
            self.react_after(
                delay,
                Reaction::Guard {
                    p,
                    shield,
                    parry,
                    bell,
                },
            );
            if parry {
                if self.kit.rank(Skill::Melee) >= 2 {
                    self.hero.riposte = 1.6;
                }
                self.hero.invulnerable = 0.24;
                let radius = if bell { 5.5 } else { 3. };
                let damage = if bell { 32. } else { 13. };
                if self
                    .ally
                    .as_ref()
                    .is_some_and(|a| a.hero.p.distance(p) <= radius + 0.46)
                {
                    self.friendly_after(damage, p, None, delay);
                }
                for i in 0..self.enemies.len() {
                    if self.enemies[i].p.distance(p) <= radius {
                        self.hit(i, damage, 1.25, None);
                    }
                }
                if self.kit.patron == Patron::Storm
                    && let Some(pos) = source
                {
                    self.lightning(pos, 1);
                }
                return false;
            }
            self.hero.stamina = (self.hero.stamina
                - amount
                    * if self.kit.rank(Skill::Defence) >= 2 {
                        0.47
                    } else {
                        0.89
                    })
            .max(0.);
        }
        let shield = if guarded {
            if self.kit.shield.is_some() { 0.18 } else { 0.5 }
        } else {
            1.
        };
        let ward = if self.in_zone(Zone::Shelter, p) {
            0.2
        } else {
            1.
        };
        let armour = 60. / (60. + self.kit.armour.armour() as f32 * 2.6);
        let damage =
            (amount * armour * shield * ward * if self.hero.brace > 0. { 0.44 } else { 1. })
                .max(1.);
        self.hero.hp = (self.hero.hp - damage).max(0.);
        self.hero.hurt = if guarded { 0.1 } else { 0.24 };
        self.hero.invulnerable = 0.21;
        if !guarded {
            self.fx.push(
                Fx::new(Effect::Gore, p, Tint::Blood, 0.72, 3.2)
                    .to(p + (p - source.unwrap_or(p)).normalize_or_zero())
                    .after(delay),
            );
            self.hero.charge = 0.;
            self.hero.revive = 0.;
            self.hero.work = 0.;
            self.react_after(delay, Reaction::Wound);
        }
        self.fx.push(
            Fx::new(
                Effect::Damage(damage.round() as u32),
                p,
                Tint::Blood,
                1.28,
                0.75,
            )
            .after(delay),
        );
        !guarded
    }
    pub(super) fn hit_gate(&mut self, damage: f32, kind: Strike) {
        self.gate = (self.gate - damage).max(0.);
        self.gate_flash = 1.35;
        self.last_raider = format!(
            "Keep {}",
            match kind {
                Strike::Slash => "under attack",
                Strike::Smash => "hit by a heavy blow",
                Strike::Rush => "charged",
                Strike::Burn => "ablaze",
                Strike::Frost => "hit by frost",
                _ => "under fire",
            }
        );
        self.fx
            .push(Fx::new(Effect::Break, GATE, Tint::Flame, 1.4, 0.46));
        self.fx.push(Fx::new(
            Effect::Damage(damage.round() as u32),
            GATE,
            Tint::Blood,
            1.5,
            0.85,
        ));
        self.sound("gate");
        if self.hero.p.distance(GATE) < 12. {
            self.shake = 0.16;
        }
    }
    pub(super) fn invaders(&mut self, dt: f32) {
        let v = &self.valley;
        let mut strikes = Vec::new();
        let mut heavy = self
            .enemies
            .iter()
            .filter(|e| e.windup.is_some_and(|w| w.strike.windup() >= 1.))
            .count();
        for i in 0..self.enemies.len() {
            let (others, this) = self.enemies.split_at_mut(i);
            let e = &mut this[0];
            if e.hp <= 0. {
                continue;
            }
            e.moving = false;
            for t in [
                &mut e.stun,
                &mut e.slow,
                &mut e.root,
                &mut e.cooldown,
                &mut e.swing,
            ] {
                decrease(t, dt);
            }
            if e.windup.is_none() {
                e.leap = 0.;
            }
            if e.throw > 0. && e.reaction_delay() == 0. {
                let before = e.throw / Enemy::THROW_TIME;
                decrease(&mut e.throw, dt);
                let after = e.throw / Enemy::THROW_TIME;
                e.p = v.advance(e.p, e.knockback * (before * before - after * after));
                if e.family == Family::Spider {
                    e.climb = roof(v, e.p);
                }
            }
            if e.stun > 0. {
                continue;
            }
            if let Some(mut w) = e.windup {
                w.left -= dt;
                if w.strike == Strike::Pounce && w.left < 0.32 {
                    e.leap = (w.left / 0.32).max(0.);
                    e.p = w.target.lerp(e.jump_from, e.leap);
                    e.climb = roof(v, e.p);
                }
                if w.strike == Strike::Rush && w.left < 0.24 {
                    let progress = |left: f32| {
                        let t = 1. - (left / 0.24).clamp(0., 1.);
                        t * t * (2. - t)
                    };
                    let distance = (e.jump_from.distance(w.target) - e.rush_reach()).max(0.);
                    let step = e.face * distance * (progress(w.left) - progress(w.left + dt));
                    let next = if e.family.flies() {
                        e.p + step
                    } else {
                        v.advance(e.p, step)
                    };
                    e.moving = next != e.p;
                    e.stride += e.p.distance(next) * 1.63 / e.scale();
                    e.p = next;
                }
                if w.left <= 0. {
                    strikes.push((i, w));
                    e.hits += 1;
                    e.cooldown = if w.strike.windup() > 1. { 2.1 } else { 1.16 };
                    e.swing = 0.36;
                    e.windup = None;
                } else {
                    e.windup = Some(w);
                }
                continue;
            }
            let kind = e.attack();
            let (site, objective) = assault_point(e, v);
            let gate_dist = e.p.distance(objective);
            let score = |h: &Hero| e.p.distance(h.p) - if h.taunt > 0. { 16. } else { 0. };
            let hero = std::iter::once(&self.hero)
                .chain(self.ally.iter().map(|a| &a.hero))
                .filter(|h| h.hp > 0.)
                .min_by(|a, b| score(a).total_cmp(&score(b)));
            let h = hero.map_or(objective, |h| h.p);
            let hd = if hero.is_some() {
                e.p.distance(h)
            } else {
                f32::MAX
            };
            let rushes = matches!(e.family, Family::Goblin | Family::Troll | Family::Dragon);
            let pursuit = if rushes {
                if e.alt { 1.55 } else { 3.4 }
            } else {
                12.2
            };
            let drawn = hero.is_some_and(|h| h.taunt > 0.) && hd < 14.;
            let climbing = e.family == Family::Spider;
            let hunting = (drawn || (hd < pursuit && (gate_dist > 2.75 || hd < 2. && !rushes)))
                && (e.family.flies() || climbing || v.clear(e.p, h));
            let target = if hunting { h } else { objective };
            let d = e.p.distance(target);
            // Fliers cross roofs, but must emerge into open ground to strike.
            let direct = d < 15. && v.walkable(e.p) && v.clear(e.p, target);
            let reach = kind.reach() + (e.radius() - 0.46) * 0.6;
            let ambush = kind == Strike::Pounce && hunting && e.climb > 0. && v.walkable(target);
            if (direct || ambush)
                && d <= reach
                && e.cooldown == 0.
                && (kind.windup() < 1. || heavy < 3)
            {
                if kind.windup() >= 1. {
                    heavy += 1;
                }
                e.face = (target - e.p).normalize_or(e.face);
                e.jump_from = e.p;
                e.windup = Some(Windup {
                    strike: kind,
                    left: kind.windup(),
                    target,
                    site: (!hunting).then_some(site),
                });
                continue;
            }
            let pause_at = if e.family.flies() && e.hits > 0 {
                (reach * 0.9).min(2.2)
            } else {
                (reach * 0.69).max(1.2)
            };
            if e.root > 0. || (direct && d <= pause_at) {
                continue;
            }
            let march = 1. + ((hd.min(gate_dist) - 17.) / 12.).clamp(0., 1.) * 1.22;
            let speed = e.speed
                * march
                * if e.slow > 0. {
                    0.45
                } else if e.climb > 0. {
                    0.66
                } else {
                    1.
                };
            let q = if direct || e.family.flies() || climbing {
                target
            } else {
                guide(e, v, objective)
            };
            let dir = (q - e.p).normalize_or_zero();
            let mut spread = Vec2::ZERO;
            for other in others.iter() {
                let away = e.p - other.p;
                let r = e.radius() + other.radius() + 0.22;
                if away.length_squared() < r * r {
                    let lean = if e.id.is_multiple_of(2) { 1. } else { -1. };
                    spread += away.normalize_or(dir.perp() * lean) * (1. - away.length() / r);
                }
            }
            let steer = if e.stuck > 0.08 || e.p.distance(q) < 1. {
                dir
            } else {
                (dir + spread.clamp_length_max(0.58)).normalize_or(dir)
            };
            let step = steer * (speed * dt).min(e.p.distance(q));
            let next = if e.family.flies() || climbing {
                e.p + step
            } else {
                v.advance(e.p, step)
            };
            let moved = next.distance(e.p);
            e.stuck = if moved < 0.001 || (q - next).length() >= (q - e.p).length() {
                e.stuck + dt
            } else {
                0.
            };
            if e.stuck > 0.4 {
                e.p = position(index(e.p));
                e.path.clear();
                e.stuck = 0.;
            } else {
                e.p = next;
            }
            if climbing {
                e.climb = roof(v, e.p);
            }
            if moved > 0. {
                e.moving = true;
                e.face = e.face.lerp(steer, (dt * 13.).min(1.)).normalize_or(steer);
                e.stride += moved * 2.31 / e.scale();
            }
        }
        for (i, w) in strikes {
            if self.enemies[i].hp > 0. && self.enemies[i].stun <= 0. {
                self.strike(i, w);
            }
        }
    }
    fn strike(&mut self, i: usize, w: Windup) {
        use Strike::*;
        let e = &self.enemies[i];
        let p = if matches!(w.strike, Pounce | Rush) {
            e.jump_from
        } else {
            e.p
        };
        let q = w.target;
        let dir = e.face;
        let dmg = e.damage;
        let r = w.strike.radius();
        let alt = e.alt;
        let family = e.family;
        let boss = e.boss;
        let mut finish = q;
        match w.strike {
            Arrow | Thorns | Web | Hex | Venom => {
                self.nearby(p, "bow");
                let speed = if matches!(w.strike, Arrow | Thorns) {
                    17.5
                } else {
                    12.
                };
                self.launch(p, q, Shot::Enemy(w.strike, dmg, w.site), speed);
                if w.strike == Thorns {
                    for sign in [-1., 1.] {
                        self.launch(
                            p,
                            q + dir.perp() * 3. * sign,
                            Shot::Enemy(Thorns, dmg, None),
                            speed,
                        );
                    }
                }
                return;
            }
            Rush => {
                let reach = (q - e.p).clamp_length_max(e.rush_reach());
                finish = self.valley.advance(e.p, reach);
                self.fx
                    .push(Fx::new(Effect::Dash, p, Tint::Blood, 1., 0.28).to(finish));
                self.nearby(finish, "heavy");
            }
            Burn | Frost => {
                let tint = if w.strike == Burn {
                    Tint::Flame
                } else {
                    Tint::Frost
                };
                self.fx
                    .push(Fx::new(Effect::Breath(e.id), p, tint, r, 0.54).to(q));
                self.nearby(p, "roar");
                for j in 1..=5 {
                    let t = j as f32 / 5.;
                    let at = p.lerp(q, t);
                    if w.strike == Burn {
                        self.ignite(at, r * t, 3.7);
                    } else {
                        self.field(Zone::Ice, at, r * t, 5.);
                    }
                }
                if w.strike == Burn {
                    self.smash_houses(q, r, 24.);
                }
            }
            Pounce => {
                self.enemies[i].stun = 0.25;
                self.field(Zone::Silk, q, r, 2.8);
                self.fx
                    .push(Fx::new(Effect::Dash, p, Tint::Toxic, r, 0.28).to(q));
                self.nearby(q, "landing");
            }
            _ => {
                if matches!(w.strike, Smash | Quake) {
                    self.nearby(q, "heavy");
                    self.fx.push(Fx::new(Effect::Ring, q, Tint::Blood, r, 0.5));
                    self.impact(q, r);
                    if w.strike == Quake {
                        self.nearby(q, "blast");
                        self.fx
                            .push(Fx::new(Effect::Shatter, q, Tint::Flame, r, 0.69));
                    }
                    if !matches!(w.site, Some(Site::House(_))) {
                        self.smash_houses(q, r, dmg);
                    }
                    if boss {
                        self.conduct(q);
                    }
                    if alt && family == Family::Goblin {
                        self.ignite(q, 1.35, 2.);
                    }
                    if alt && family == Family::Troll {
                        self.enemies[i].stun = 1.26;
                    }
                    if self.hero.p.distance(q) < 8. {
                        self.shake = 0.22;
                    }
                } else {
                    self.nearby(q, "sword");
                    self.fx.push(
                        Fx::new(Effect::Sweep, p, Tint::Blood, p.distance(q).max(1.65), 0.25).to(q),
                    );
                }
            }
        };
        if let Some(site) = w.site
            && finish.distance(q) < r
        {
            self.strike_site(site, q, dmg, w.strike);
        }
        let affect = |g: &mut Game| {
            let h = g.hero.p;
            let hit = match w.strike {
                Rush => {
                    let along = (h - p).dot(dir).clamp(0., finish.distance(p));
                    h.distance(p + dir * along) < r
                        && (family.flies() || g.hero.foot_y(&g.valley) < g.valley.floor(h) + 1.8)
                }
                Burn | Frost => {
                    let t = ((h - p).dot(dir) / q.distance(p).max(0.1)).clamp(0.1, 1.);
                    h.distance(p.lerp(q, t)) < r * t + 0.4
                }
                _ => h.distance(q) < r,
            };
            if hit && g.hurt(dmg, Some(p)) && w.strike == Drain {
                let e = &mut g.enemies[i];
                e.hp = (e.hp + 23.).min(e.max_hp);
                g.fx.push(Fx::new(Effect::Heal, p, Tint::Blood, 1., 0.6));
            }
        };
        affect(self);
        self.other(affect);
    }
}
