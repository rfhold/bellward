use super::*;

pub(super) struct Blow {
    impact: Impact,
    age: f32,
    guest: bool,
}

pub(super) enum Impact {
    Ground {
        at: Vec2,
        radius: f32,
        damage: f32,
        crater: bool,
    },
    Pot(usize),
    Keeper(enemies::Reaction),
}

impl Game {
    pub(super) fn wind_up(&mut self, at: Vec2, radius: f32, damage: f32, crater: bool) {
        self.on_contact(
            self.hero.stroke.contact(),
            Impact::Ground {
                at,
                radius,
                damage,
                crater,
            },
        );
    }

    pub(super) fn on_contact(&mut self, delay: f32, impact: Impact) {
        self.blows.push(Blow {
            impact,
            age: -delay,
            guest: self.guest,
        });
    }

    pub(super) fn resolve_blows(&mut self, dt: f32) {
        for i in (0..self.blows.len()).rev() {
            advance_age(&mut self.blows[i].age, dt);
            if self.blows[i].age < 0. {
                continue;
            }
            let hit = self.blows.swap_remove(i);
            if hit.guest {
                self.swap_view();
            }
            match hit.impact {
                Impact::Ground {
                    at,
                    radius,
                    damage,
                    crater,
                } => {
                    if crater {
                        self.impact(at, 2.6);
                        self.shake = self.shake.max(0.16);
                    }
                    self.break_cover(at, radius, damage);
                }
                Impact::Pot(i) => self.smash_pot(i),
                Impact::Keeper(reaction) => self.react(reaction),
            }
            if hit.guest {
                self.swap_view();
            }
        }
    }

    pub(super) fn blast(
        &mut self,
        p: Vec2,
        radius: f32,
        damage: f32,
        rune: Option<Item>,
        stun: f32,
    ) {
        self.friendly_circle(p, radius, damage, p, rune);
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            let d = e.p - p;
            if d.length() <= radius + e.radius() && e.hp > 0. {
                let push = d.normalize_or(self.hero.face) * radius * 0.76;
                self.hit(i, damage, stun, rune);
                self.knock_back(i, push);
            }
        }
    }

    pub(super) fn break_cover(&mut self, p: Vec2, r: f32, amount: f32) {
        // Splash near the gate is safe. Direct strikes can cut a way in.
        let q = p.clamp(KEEP - vec2(9., 5.), KEEP + vec2(9., 5.));
        if q.distance(p) < 0.82 {
            if let Some(i) = castle_side(q) {
                if self.fort.walls[i] > 0. {
                    self.strike_site(
                        Site::Wall(i),
                        q,
                        amount.min(self.fort.walls[i]),
                        Strike::Smash,
                    );
                }
            } else if self.valley.openings.contains(&true) {
                self.strike_site(Site::Keep, p, amount, Strike::Smash);
            }
        }
        self.smash_houses(p, r, amount);
    }

    pub(super) fn smash_houses(&mut self, p: Vec2, r: f32, amount: f32) {
        if amount <= 0. {
            return;
        }
        let mut wood = false;
        let mut earth = false;
        let mut paths = false;
        for tree in &mut self.valley.trees {
            if tree.fire >= 0. && tree.p.distance(p) < r + 0.55 {
                tree.fire = -1.;
                let dir = (tree.p - p).normalize_or(self.hero.face);
                self.fx.push(
                    Fx::new(Effect::Timber, tree.p, Tint::Gold, tree.size, 1.9).to(tree.p + dir),
                );
                wood = true;
                paths = true;
            }
        }
        let cut = r.max(2.85);
        let limit = cut.ceil() as i32;
        for z in -limit..=limit {
            for x in -limit..=limit {
                let q = p.round() + vec2(x as f32, z as f32);
                if q.abs().max_element() >= EDGE
                    || q.distance(p) > cut
                    || !self.valley.cell(q).cliff
                {
                    continue;
                }
                self.fort.cuts.push(index(q) as u16);
                paths = true;
                earth = true;
            }
        }
        if earth {
            self.fort.cuts.sort_unstable();
            self.fort.cuts.dedup();
            self.fx
                .push(Fx::new(Effect::Fracture, p, Tint::Dark, cut, 0.92));
            self.nearby(p, "stone");
        }
        for (i, &z) in self.valley.bridges.iter().enumerate() {
            let center = vec2(self.valley.river(z), z);
            if self.fort.bridges_down[i] || !(p - center).abs().cmplt(vec2(7.55, 2.13)).all() {
                continue;
            }
            self.fort.bridges_down[i] = true;
            for k in -3..=3 {
                self.fx.push(Fx::new(
                    Effect::Fracture,
                    center + Vec2::X * (k as f32 * 2.),
                    Tint::Gold,
                    2.25,
                    1.1,
                ));
            }
            wood = true;
            paths = true;
        }
        for (i, prop) in self.valley.props.iter().enumerate() {
            if !self.fort.broken[i] && prop.p.distance(p) < r + 0.6 {
                self.fort.broken[i] = true;
                self.fx
                    .push(Fx::new(Effect::Splinters, prop.p, Tint::Gold, 1.23, 0.55));
                wood = true;
            }
        }
        for i in 0..self.valley.chests.len() {
            let c = self.valley.chests[i];
            if !self.fort.smashed[i] && c.p.distance(p) < r + 0.5 {
                self.interact(Interaction::Chest(i));
                self.fort.smashed[i] = true;
                self.fx
                    .push(Fx::new(Effect::Splinters, c.p, Tint::Gold, 1.55, 0.7));
                wood = true;
            }
        }
        for i in 0..self.valley.pots.len() {
            if self.valley.pots[i].p.distance(p) < r + 0.28 {
                self.smash_pot(i);
            }
        }
        if wood {
            self.nearby(p, "wood");
        }
        if paths {
            self.sync_damage();
        }
        for i in 1..self.valley.plots.len() {
            let plot = self.valley.plots[i];
            if !self.valley.wrecked[i] && plot.distance(p) < r {
                self.strike_site(Site::House(i), plot.p, amount, Strike::Smash);
            }
        }
    }
}
