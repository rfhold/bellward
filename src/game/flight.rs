use super::*;

#[derive(Clone, Copy)]
enum Contact {
    Keeper(bool),
    Mob(usize),
    Pot(usize),
    Scenery,
    Ward,
}

// Clip the parabola to the interval inside the target's vertical cylinder.
fn entry(m: Missile, prev: f32, p: Vec2, radius: f32, low: f32, high: f32) -> Option<f32> {
    let d = m.target - m.from;
    let delta = p - m.from;
    let len = d.length();
    let (first, last) = if len > 1e-6 {
        let dir = d / len;
        let half = radius * radius - delta.perp_dot(dir).powi(2);
        if half < 0. {
            return None;
        }
        let along = delta.dot(dir);
        ((along - half.sqrt()) / len, (along + half.sqrt()) / len)
    } else if delta.length_squared() <= radius * radius {
        (0., 1.)
    } else {
        return None;
    };
    let start = first.max(prev);
    let end = last.min(m.t);
    if start > end {
        return None;
    }
    let y = m.at(start).y;
    if (low..=high).contains(&y) {
        return Some(start);
    }
    let boundary = if y < low { low } else { high };
    let b = m.y1 - m.y0 + 4. * m.rise;
    let c = m.y0 - boundary;
    let t = if m.rise > 0.00001 {
        let discriminant = b * b + 16. * m.rise * c;
        if discriminant < 0. {
            return None;
        }
        (b + if y > high {
            discriminant.sqrt()
        } else {
            -discriminant.sqrt()
        }) / (8. * m.rise)
    } else {
        -c / b
    };
    (start..=end).contains(&t).then_some(t)
}

impl Missile {
    fn trace_cover(&mut self, v: &Valley) {
        self.stop = 1.;
        if matches!(self.shot, Shot::Enemy(_, _, Some(_)) | Shot::Echo(_)) {
            return;
        }
        // Keep the original parabola when cover changes in flight.
        let steps = (self.from.distance(self.target) / 0.12).ceil().max(1.) as usize;
        let first = ((self.t * steps as f32).ceil() as usize).max(1);
        for i in first..=steps {
            let t = (i as f32 / steps as f32).max(self.t);
            let q = self.at(t);
            let p = q.xz();
            let height = q.y - v.floor(p);
            if p.abs().max_element() > EDGE
                || height < 0.05
                || (!v.walkable(p) && height < roof(v, p).max(if self.lob() { 1.7 } else { 2.4 }))
            {
                self.stop = t;
                break;
            }
        }
    }
}

impl Game {
    pub(super) fn retrace_shots(&mut self) {
        for m in &mut self.missiles {
            m.trace_cover(&self.valley);
        }
        self.shafts.retain(|s| {
            !self.valley.walkable(s.tip.xz())
                || (s.tip.y - self.valley.floor(s.tip.xz())).abs() <= 0.12
        });
    }

    pub(super) fn retort(&self, aim: Vec2, reach: f32, damage: f32) -> Missile {
        self.trajectory(
            self.hero.p,
            self.target(aim, reach),
            Shot::Glass(damage),
            27.,
            None,
        )
    }

    pub fn retort_impact(&self, aim: Vec2, reach: f32) -> Vec2 {
        self.predicted(self.retort(aim, reach, 0.)).xz()
    }

    pub fn predicted(&self, mut shot: Missile) -> Vec3 {
        let prev = shot.t;
        shot.t = shot.stop;
        self.contact(shot, prev)
            .map_or_else(|| shot.landing(), |(t, _)| shot.at(t))
    }

    pub(super) fn launch(&mut self, from: Vec2, target: Vec2, shot: Shot, speed: f32) {
        self.missiles
            .push(self.trajectory(from, target, shot, speed, None));
    }

    pub fn enemy_at(&self, aim: Vec2) -> Option<&Enemy> {
        self.enemies
            .iter()
            .filter(|e| e.hp > 0. && e.p.distance(aim) < e.radius() + 0.39)
            .min_by(|a, b| {
                a.p.distance_squared(aim)
                    .total_cmp(&b.p.distance_squared(aim))
            })
    }

    pub(super) fn aimed(&self, aim: Vec2, range: f32, shot: Shot, speed: f32) -> Missile {
        let from = self.hero.p;
        let end = if self.hero.vault > 0. || matches!(shot, Shot::Fireball(_)) {
            self.target(aim, range)
        } else {
            from + (aim - from).normalize_or(self.hero.face) * range
        };
        let focus = self.enemy_at(aim).map(|e| e.aim_point(&self.valley));
        self.trajectory(from, end, shot, speed, focus)
    }

    fn trajectory(
        &self,
        from: Vec2,
        target: Vec2,
        shot: Shot,
        speed: f32,
        focus: Option<Vec3>,
    ) -> Missile {
        let rune = match shot {
            Shot::Arrow(..)
            | Shot::Glass(_)
            | Shot::Echo(_)
            | Shot::Bolt(..)
            | Shot::Fireball(_) => self.kit.rune(),
            _ => None,
        };
        let v = &self.valley;
        let source = if matches!(shot, Shot::Enemy(..)) {
            self.enemies
                .iter()
                .find(|e| e.p == from)
                .map_or(1.2, |e| e.elevation(v) + 1.19 * e.scale())
        } else {
            1.27 + self.hero.foot_y(v) - v.floor(self.hero.p)
        };
        let len = from.distance(target);
        let mut m = Missile {
            from,
            target,
            shot,
            rune,
            guest: self.guest,
            t: 0.,
            stop: 1.,
            duration: (len / speed).max(0.085),
            y0: v.floor(from) + source,
            y1: v.floor(target) + 0.94,
            rise: 0.,
        };
        if matches!(shot, Shot::Echo(_)) {
            m.duration = 0.29;
        } else if matches!(shot, Shot::Fireball(_)) {
            m.y1 = v.floor(target) + 0.22;
            m.rise = 0.18;
        } else if m.lob() {
            m.duration = (len / speed + 0.19).clamp(0.28, 1.38);
            m.rise = 0.32 + 3.1 * m.duration * m.duration;
            m.y1 = v.floor(target) + 0.09;
        } else if matches!(shot, Shot::Arrow(..) | Shot::Enemy(..)) {
            m.rise = 0.81 * m.duration * m.duration;
            if matches!(shot, Shot::Arrow(..)) {
                m.y1 = v.floor(target) + 0.06
            }
        }
        if let Some(point) = focus {
            // Solve for the height at maximum range once. Cover and bodies can still intercept.
            let t = (point.xz() - from).dot(target - from) / len.powi(2).max(0.0001);
            if t > 0. && t <= 1.01 {
                let delta = point.y - m.at(t).y;
                m.y1 = (m.y1 + delta / t).clamp(-96., 96.);
            }
        }
        m.trace_cover(v);
        m
    }

    pub(super) fn projectiles(&mut self, dt: f32) {
        self.reel(dt);
        self.shafts.retain_mut(|s| {
            s.age += dt;
            s.age < 6.
        });
        for i in (0..self.missiles.len()).rev() {
            let mut m = self.missiles[i];
            let prev = m.t;
            m.t = (m.t + dt / m.duration).min(m.stop);
            if m.guest {
                self.swap_view();
            }
            let contact = self.contact(m, prev);
            if let Some((t, target)) = contact {
                m.t = t;
                self.strike_projectile(m, target);
            } else if m.t >= m.stop {
                self.finish_shot(m);
            }
            if m.guest {
                self.swap_view();
            }
            if contact.is_some() || m.t >= m.stop {
                self.missiles.swap_remove(i);
            } else {
                self.missiles[i] = m;
            }
        }
    }

    fn contact(&self, m: Missile, prev: f32) -> Option<(f32, Contact)> {
        if matches!(m.shot, Shot::Echo(_)) {
            return None;
        }
        let mut first = None;
        let mut check = |p: Vec2, r: f32, low: f32, high: f32, c: Contact| {
            if let Some(t) = entry(m, prev, p, r, low, high)
                && first.is_none_or(|(old, _)| t < old)
            {
                first = Some((t, c));
            }
        };
        let hostile = matches!(m.shot, Shot::Enemy(..));
        if hostile {
            for f in &self.fields {
                if f.zone == Zone::Shelter && f.delay <= 0. {
                    check(f.p, f.radius, -128., 128., Contact::Ward);
                }
            }
        }
        if !hostile || !m.lob() {
            let mut keeper = |h: &Hero, other| {
                if h.hp > 0. {
                    let base = h.foot_y(&self.valley);
                    check(
                        h.p,
                        if hostile { 0.7 } else { 0.8 },
                        base - 0.18,
                        base + 2.05,
                        Contact::Keeper(other),
                    );
                }
            };
            if hostile || self.guest != m.guest {
                keeper(&self.hero, false);
            }
            if (hostile || self.guest == m.guest)
                && let Some(a) = &self.ally
            {
                keeper(&a.hero, true);
            }
            if !hostile {
                for (i, e) in self.enemies.iter().enumerate() {
                    if e.hp > 0. {
                        let base = self.valley.floor(e.p) + e.elevation(&self.valley);
                        let top = base
                            + (e.radius() * 3.4).max(1.65)
                            + if e.family.flies() { 1.6 } else { 0. };
                        check(e.p, 0.29 + e.radius(), base - 0.52, top, Contact::Mob(i));
                    }
                }
                for (i, pot) in self.valley.pots.iter().enumerate() {
                    if pot.full {
                        let base = self.valley.floor(pot.p);
                        check(pot.p, 0.59, base - 0.18, base + 1.38, Contact::Pot(i));
                    }
                }
                let start = m.at(prev).xz();
                let end = m.p();
                let min = start.min(end) - Vec2::splat(2.);
                let max = start.max(end) + Vec2::splat(2.);
                let close = |p: Vec2| p.cmpge(min).all() && p.cmple(max).all();
                for (i, chest) in self.valley.chests.iter().enumerate() {
                    if !self.fort.smashed[i] && close(chest.p) {
                        let base = self.valley.floor(chest.p);
                        check(chest.p, 0.81, base - 0.12, base + 1.44, Contact::Scenery);
                    }
                }
                for (i, prop) in self.valley.props.iter().enumerate() {
                    if self.fort.broken[i] || !close(prop.p) {
                        continue;
                    }
                    let base = self.valley.floor(prop.p);
                    let mut piece = |p, radius: f32, height: f32| {
                        check(
                            p,
                            radius * prop.scale + 0.12,
                            base - 0.12,
                            base + height * prop.scale + 0.29,
                            Contact::Scenery,
                        );
                    };
                    let axis = Vec2::from_angle(-prop.yaw) * prop.scale;
                    match prop.model {
                        "fence" => {
                            for j in -2..=2 {
                                piece(prop.p + axis * (j as f32 * 0.59), 0.34, 1.13);
                            }
                        }
                        "cart" => {
                            for offset in [-0.6, 0.6] {
                                piece(prop.p + axis.perp() * offset, 0.89, 1.46);
                            }
                        }
                        "lamp" | "banner" => piece(prop.p, 0.26, 3.1),
                        "barrel" => piece(prop.p, 0.46, 1.14),
                        _ => piece(prop.p, 0.57, 0.96),
                    }
                }
            }
        }
        first
    }

    fn strike_projectile(&mut self, m: Missile, target: Contact) {
        let p = m.p();
        if matches!(target, Contact::Ward) {
            self.fx.push(Fx::new(Effect::Burst, p, Tint::Gold, 1., 0.4));
            return;
        }
        if let Contact::Pot(i) = target {
            self.smash_pot(i);
        }
        match m.shot {
            Shot::Enemy(_, damage, _) => {
                if matches!(target, Contact::Keeper(true)) {
                    self.other(|g| {
                        g.hurt(damage, Some(m.from));
                    });
                } else {
                    self.hurt(damage, Some(m.from));
                }
            }
            Shot::Arrow(damage, root) => match target {
                Contact::Mob(i) => {
                    if root {
                        self.enemies[i].root = 2.;
                    }
                    self.hit(i, damage, 0., m.rune);
                }
                Contact::Keeper(_) => self.friendly(damage, m.from, m.rune),
                Contact::Scenery => self.fx.push(
                    Fx::new(Effect::Splinters, p, Tint::Gold, 0.48, 0.34)
                        .raised(m.at(m.t).y - self.valley.floor(p)),
                ),
                _ => (),
            },
            Shot::Bolt(w, damage) => {
                let (radius, tint) = match w {
                    Item::Tidefork => (1.22, Tint::Frost),
                    Item::Censer => (1.55, Tint::Gold),
                    _ => (2.18, Tint::Magic),
                };
                if let Contact::Mob(i) = target {
                    self.hit(i, damage, 0., m.rune);
                    if w == Item::Censer {
                        self.heal(3.)
                    }
                }
                if matches!(target, Contact::Keeper(_)) {
                    self.friendly(damage, m.from, m.rune);
                } else if self
                    .ally
                    .as_ref()
                    .is_some_and(|a| a.hero.p.distance(p) < radius + 0.46)
                {
                    self.friendly(damage * 0.64, m.from, m.rune);
                }
                for i in 0..self.enemies.len() {
                    let e = &self.enemies[i];
                    if !matches!(target,Contact::Mob(j) if i==j)
                        && e.p.distance(p) < radius + e.radius()
                    {
                        self.hit(i, damage * 0.64, 0., m.rune);
                    }
                }
                if w == Item::Tidefork {
                    let enemy = match target {
                        Contact::Mob(i) if self.valley.water(self.enemies[i].p) => {
                            Some(self.enemies[i].id)
                        }
                        _ => None,
                    };
                    let tip = match target {
                        Contact::Mob(i) => {
                            self.valley.at(self.enemies[i].p) + Vec3::Y * self.enemies[i].scale()
                        }
                        _ => m.at(m.t),
                    };
                    self.tethers.push(Tether {
                        guest: m.guest,
                        enemy,
                        tip,
                        age: 0.,
                        distance: 3.6,
                    });
                    self.conduct(tip.xz());
                }
                self.splatter(&m, tint, radius);
                if matches!(target, Contact::Scenery) {
                    self.break_cover(p, 1.16, damage * 0.56);
                }
            }
            _ => self.land(m),
        }
    }

    pub(super) fn splatter(&mut self, m: &Missile, tint: Tint, radius: f32) {
        let p = m.p();
        let dir = (m.from - m.target).normalize_or(Vec2::X);
        self.fx.push(
            Fx::new(Effect::Splash, p, tint, radius, 0.46)
                .to(p + dir)
                .raised(m.at(m.t).y - self.valley.floor(p)),
        );
    }

    pub(super) fn sorcery(&mut self, dt: f32, input: Control) {
        if self.hero.silenced {
            if input.fireball {
                self.say("Leave the silence");
            }
            return;
        }
        let p = self.hero.p;
        let arcane = self.kit.rank(Skill::Arcane) as f32;
        if input.fireball && self.hero.fire_cd == 0. {
            if self.hero.mana < FIRE_COST {
                self.say("Low mana");
            } else {
                self.hero.mana -= FIRE_COST;
                self.hero.fire_cd = FIRE_COOLDOWN;
                self.hero.casting = 0.39;
                self.hero.charge = 0.;
                self.missiles.push(self.aimed(
                    input.aim,
                    24.,
                    Shot::Fireball(77. + 6. * arcane),
                    31.,
                ));
                self.nearby(p, "pyre");
            }
        }
        if !input.beam || (self.hero.beam_cd == 0. && self.hero.mana < BEAM_COST) {
            return;
        }
        let aim = input.aim;
        let shot = Shot::Bolt(Item::Wand, 0.);
        // Aiming at bare planks cuts the deck. Aiming past them shoots across it.
        let mut ray = if self.valley.bridge(aim)
            && p.distance(aim) <= 26.
            && self.enemy_at(aim).is_none()
            && !self
                .ally
                .as_ref()
                .is_some_and(|a| a.hero.p.distance(aim) < 0.8)
        {
            self.trajectory(p, aim, shot, 1., Some(self.valley.at(aim) + Vec3::Y * 0.08))
        } else {
            self.aimed(aim, 26., shot, 1.)
        };
        ray.t = ray.stop;
        let target = self.contact(ray, 0.);
        let tip = ray.at(target.map_or(ray.t, |(t, _)| t));
        let h = &mut self.hero;
        h.charge = 0.;
        h.beam_heat = (h.beam_heat + dt * 0.92).min(1.);
        let anchored = h.beam_anchored && h.beam > 0. && h.beam_cd > 0.;
        h.beam = 0.094;
        // A single pulse ends at its impact, even after the target breaks.
        if anchored {
            let old = h.beam_end.xz() - p;
            let new = tip.xz() - p;
            if new.length_squared() >= old.length_squared()
                && old.normalize_or_zero().dot(new.normalize_or_zero()) > 0.985
            {
                return;
            }
        }
        h.beam_anchored = false;
        h.beam_end = tip;
        if h.beam_cd > 0. {
            return;
        }
        h.mana -= BEAM_COST;
        h.beam_cd = 0.128;
        let damage = 15. + 2. * arcane + 11. * h.beam_heat;
        let q = tip.xz();
        self.hero.beam_anchored = match target {
            Some((_, Contact::Mob(i))) => {
                self.hit(i, damage, 0., ray.rune);
                self.enemies[i].hp <= 0.
            }
            Some((_, Contact::Keeper(_))) => {
                self.friendly(damage, p, ray.rune);
                self.ally.as_ref().is_some_and(|a| a.hero.hp <= 0.)
            }
            Some((_, Contact::Pot(i))) => {
                self.smash_pot(i);
                true
            }
            Some((_, Contact::Scenery)) => true,
            _ => ray.stop < 1. || self.valley.bridge(q),
        };
        if matches!(target, Some((_, Contact::Scenery)))
            || (target.is_none() && ray.stop < 1.)
            || tip.y - self.valley.floor(q) < 2.4
        {
            self.break_cover(q, 1.58, damage * 1.14);
        }
        self.fx.push(
            Fx::new(Effect::Splash, q, Tint::Frost, 0.89, 0.23)
                .raised(tip.y - self.valley.floor(q))
                .to(p),
        );
        self.nearby(p, "ray");
    }

    fn finish_shot(&mut self, m: Missile) {
        let tip = m.at(m.t);
        if matches!(m.shot, Shot::Arrow(..) | Shot::Bolt(..))
            && m.stop == 1.
            && tip.y - self.valley.floor(m.p()) > 0.99
        {
            if matches!(m.shot, Shot::Bolt(..)) {
                self.splatter(&m, Tint::Magic, 0.47);
            }
            return;
        }
        // Site targets mark approach points, not surfaces that can hold a shaft.
        if matches!(
            m.shot,
            Shot::Arrow(..) | Shot::Enemy(Strike::Arrow, _, None)
        ) && !self.valley.water(m.p())
        {
            if self.shafts.len() >= 48 {
                self.shafts.remove(0);
            }
            let hostile = matches!(m.shot, Shot::Enemy(..));
            let mut axis = (tip - m.at(m.t - 0.01)).normalize_or(-Vec3::Y);
            let mut tip = tip;
            if m.stop == 1. && self.valley.walkable(m.p()) {
                tip.y = self.valley.floor(m.p());
                if hostile {
                    axis = (axis - Vec3::Y * 0.65).normalize_or(-Vec3::Y);
                }
            }
            self.shafts.push(Shaft {
                tip,
                axis,
                age: 0.,
                hostile,
            });
        }
        match m.shot {
            Shot::Bolt(weapon, damage) => {
                if weapon == Item::Tidefork {
                    self.tethers.push(Tether {
                        guest: m.guest,
                        enemy: None,
                        tip,
                        age: 0.,
                        distance: 0.,
                    });
                }
                self.splatter(&m, Tint::Magic, 1.1);
                self.break_cover(m.p(), 1.16, damage * 0.56);
            }
            Shot::Arrow(..) => self
                .fx
                .push(Fx::new(Effect::Burst, m.p(), Tint::Gold, 0.4, 0.24)),
            _ => self.land(m),
        }
    }

    fn reel(&mut self, dt: f32) {
        for i in (0..self.tethers.len()).rev() {
            let mut c = self.tethers[i];
            let owner = if c.guest {
                self.ally.as_ref().map(|a| &a.hero)
            } else {
                Some(&self.hero)
            };
            let Some(owner) = owner.filter(|h| h.hp > 0. && h.p.distance(c.tip.xz()) < 27.) else {
                self.tethers.swap_remove(i);
                continue;
            };
            let p = owner.p;
            c.age += dt;
            if let Some(id) = c.enemy {
                if let Some(j) = self.enemies.iter().position(|e| e.id == id && e.hp > 0.) {
                    let e = &self.enemies[j];
                    let d = p - e.p;
                    let amount = (dt * 13.).min(c.distance).min((d.length() - 0.95).max(0.));
                    if self.valley.clear(p, e.p) {
                        self.push(j, d.normalize_or_zero() * amount);
                        c.distance -= amount;
                        let e = &self.enemies[j];
                        c.tip = self.valley.at(e.p) + Vec3::Y * e.scale();
                    } else {
                        c.enemy = None;
                    }
                } else {
                    c.enemy = None;
                }
                if c.age >= 0.31 {
                    c.enemy = None;
                }
                if c.enemy.is_none() {
                    c.age = 0.;
                }
            }
            if c.enemy.is_none() && c.age >= 0.20 {
                self.tethers.swap_remove(i);
            } else {
                self.tethers[i] = c;
            }
        }
    }
}
