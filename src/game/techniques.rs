use super::*;

impl Game {
    pub(super) fn friendly_circle(
        &mut self,
        at: Vec2,
        radius: f32,
        amount: f32,
        from: Vec2,
        rune: Option<Item>,
    ) {
        if self
            .ally
            .as_ref()
            .is_some_and(|a| a.hero.p.distance(at) <= radius + 0.46)
        {
            self.friendly(amount, from, rune);
        }
    }

    pub(super) fn landing_point(&self, dir: Vec2, length: f32, vault: bool) -> Option<Vec2> {
        let p = self.hero.p;
        let n = (length / 0.2).ceil() as usize;
        (1..=n)
            .rev()
            .map(|i| p + dir * (i as f32 * 0.2).min(length))
            .find(|&q| {
                q.distance(p) > 0.65
                    && self.valley.walkable(q)
                    && (!vault
                        || ((self.valley.floor(q) - self.valley.floor(p)) < 2.6
                            && (1..=10).all(|j| {
                                enemies::roof(&self.valley, p.lerp(q, j as f32 / 10.)) < 2.9
                            })))
            })
    }

    pub(super) fn technique(&mut self, skill: Skill, aim: Vec2) -> bool {
        let p = self.hero.p;
        let d = self.hero.face;
        match skill {
            Skill::Melee => {
                let q = self.trace(d, 8.);
                let len = q.distance(p);
                let inside = |v: Vec2, r: f32| {
                    let closest = p + d * (v - p).dot(d).clamp(0., len);
                    closest.distance(v) < 1.16 + r || q.distance(v) < 2.85 + r
                };
                if self.ally.as_ref().is_some_and(|a| inside(a.hero.p, 0.46)) {
                    self.friendly(64., p, self.kit.rune());
                }
                for i in 0..self.enemies.len() {
                    let e = &self.enemies[i];
                    if inside(e.p, e.radius()) {
                        self.hit(i, 64., 0.6, self.kit.rune());
                    }
                }
                self.hero.p = q;
                self.hero.swing = SWING_TIME;
                self.hero.stroke = Stroke::Lunge;
                self.hero.invulnerable = self.hero.invulnerable.max(0.24);
                self.fx
                    .push(Fx::new(Effect::Dash, p, Tint::Gold, 1.2, 0.35).to(q));
                self.fx
                    .push(Fx::new(Effect::Shatter, q, Tint::Gold, 2.85, 0.57));
                self.impact(q, 2.35);
                self.break_cover(q, 2.86, 105.);
                self.sound("landing");
            }
            Skill::Alchemy => {
                let inside = |q: Vec2, r: f32| {
                    let v = q - p;
                    let z = v.dot(d);
                    z >= 0. && v.length() < 9. + r && v.perp_dot(d).abs() < z * 0.36 + 0.45 + r
                };
                if self
                    .ally
                    .as_ref()
                    .is_some_and(|a| inside(a.hero.p, 0.46) && self.valley.clear(p, a.hero.p))
                {
                    self.friendly(22., p, None);
                }
                for i in 0..self.enemies.len() {
                    let e = &self.enemies[i];
                    if inside(e.p, e.radius()) && self.valley.clear(p, e.p) {
                        self.hit(i, 22., 0., None);
                    }
                }
                for i in -2..=2 {
                    let dir = (d + d.perp() * i as f32 * 0.17).normalize();
                    let end = self.trace(dir, 9.);
                    self.fx
                        .push(Fx::new(Effect::FlameJet, p, Tint::Flame, 0.77, 0.35).to(end));
                    if end.distance(p) > 2. {
                        self.ignite(end, 1.12, 1.25);
                    }
                }
                self.break_cover(self.trace(d, 9.), 1.69, 27.);
                self.sound("spray");
            }
            Skill::Arcane => {
                let Some(q) = self.landing_point(d, p.distance(aim).min(12.), false) else {
                    self.say("No clear landing");
                    return false;
                };
                self.hero.p = q;
                self.hero.invulnerable = self.hero.invulnerable.max(0.32);
                self.field(Zone::Rune, p, 3.1, 2.4);
                self.fx
                    .push(Fx::new(Effect::Blink, p, Tint::Magic, 1.65, 0.47).to(q));
                self.sound("blink");
            }
            Skill::Enchanting => {
                let mut points = vec![p];
                points.extend(
                    self.fields
                        .iter()
                        .filter(|z| z.zone == Zone::Rune)
                        .map(|z| z.p),
                );
                let near = |q: Vec2, r: f32| points.iter().any(|a| a.distance(q) <= 5.2 + r);
                if self.ally.as_ref().is_some_and(|a| near(a.hero.p, 0.46)) {
                    self.friendly(78., p, None);
                }
                for i in 0..self.enemies.len() {
                    let e = &self.enemies[i];
                    if near(e.p, e.radius()) {
                        self.enemies[i].root = 1.8;
                        self.hit(i, 78., 0.6, None);
                    }
                }
                for q in points {
                    self.break_cover(q, 4.85, 89.);
                    self.fx
                        .push(Fx::new(Effect::Nova, q, Tint::Frost, 5.2, 0.6));
                }
                self.sound("nova");
            }
            Skill::Defence => {
                self.hero.taunt = 4.;
                self.hero.brace = 4.;
                self.other(|g| g.hero.brace = 4.);
                self.fx
                    .push(Fx::new(Effect::Pulse, p, Tint::Gold, 14., 0.7));
                self.sound("bell");
            }
            Skill::Devotion => {
                let q = self.target(aim, 15.);
                if p.distance(q) <= 4. {
                    self.heal(52.);
                }
                self.other(|g| {
                    if g.hero.p.distance(q) <= 4. && g.hero.p.distance(p) <= 15. {
                        if g.hero.hp <= 0. {
                            g.raise();
                            g.fort.saved += 1;
                        } else {
                            g.heal(52.);
                        }
                    }
                });
                self.fx
                    .push(Fx::new(Effect::Revive, q, Tint::Life, 4., 1.1));
                self.sound("heal");
            }
        }
        true
    }
}
