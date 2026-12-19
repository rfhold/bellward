use super::*;

impl Hero {
    pub fn foot_y(&self, valley: &Valley) -> f32 {
        if self.vault == 0. {
            return valley.floor(self.p);
        }
        let u = 1. - self.vault / VAULT_TIME;
        let height = if self.second_jump { 2.12 } else { 2.52 };
        self.arc_base + height * 4. * u * (1. - u)
    }

    pub(super) fn stop_motion(&mut self) {
        self.velocity = Vec2::ZERO;
        self.walk = Vec2::ZERO;
        self.brake = 0.;
        self.vault = 0.;
        self.second_jump = false;
        self.diving = false;
        self.touchdown = 0.;
        self.slam = 0.;
        self.dash = 0.;
        self.beam = 0.;
        self.beam_heat = 0.;
    }
}

impl Game {
    pub(super) fn jump(&mut self, input: Control) -> bool {
        let h = &self.hero;
        let double = h.vault > 0.;
        let cost = if double { 14. } else { 10. };
        if h.vault_cd > 0.
            || h.dash > 0.
            || h.stamina < cost
            || h.diving
            || (double && (h.second_jump || h.vault > VAULT_TIME - 0.065))
        {
            return false;
        }
        let d = input.movement.normalize_or(h.face);
        let length = if double {
            5.8
        } else if input.sprint {
            7.8
        } else {
            6.4
        };
        let landing = self
            .landing_point(d, length, true)
            .or_else(|| self.valley.walkable(h.p).then_some(h.p));
        let Some(landing) = landing else { return false };
        let h = &mut self.hero;
        h.arc_base = h.foot_y(&self.valley);
        h.landing = landing;
        h.vault = VAULT_TIME;
        h.second_jump = double;
        if !double {
            h.attack_at_takeoff = input.attack;
        }
        h.brake = 0.;
        h.touchdown = 0.;
        h.slam = 0.;
        h.charge = 0.;
        h.guard = false;
        h.stamina -= cost;
        h.invulnerable = h.invulnerable.max(if double { 0.12 } else { 0.22 });
        h.velocity = (landing - h.p) / VAULT_TIME;
        h.walk = Vec2::ZERO;
        let p = h.p;
        self.fx.push(
            Fx::new(
                Effect::Launch,
                p,
                if double { Tint::Frost } else { Tint::Gold },
                1.2,
                0.43,
            )
            .raised(h.arc_base - self.valley.floor(p))
            .to(p + d),
        );
        self.nearby(p, if double { "vault" } else { "launch" });
        true
    }

    pub(super) fn airborne(&mut self, dt: f32, input: Control) {
        let redirected = input.vault && self.jump(input);
        self.hero.attack_at_takeoff &= input.attack && !input.attack_pressed;
        let h = &self.hero;
        if input.attack && !h.attack_at_takeoff && !h.diving {
            let offset = input.aim - h.p;
            let reach = (h.vault * 18.).min(6.5);
            let goal = if offset.length() < 0.8 && self.valley.walkable(h.p) {
                h.p
            } else {
                self.landing_point(
                    offset.normalize_or(h.face),
                    reach.min(offset.length()),
                    true,
                )
                .unwrap_or(h.landing)
            };
            let h = &mut self.hero;
            h.landing = goal;
            h.diving = true;
            h.velocity = (goal - h.p) / h.vault.max(0.001);
        }
        if redirected {
            return;
        }
        let h = &mut self.hero;
        let plunge = h.diving && h.vault < VAULT_TIME * 0.64;
        let remaining = h.vault;
        decrease(&mut h.vault, dt * if plunge { 1.64 } else { 1. });
        // A redirected dive or a collapsing bridge changes the destination, never the current height.
        let fraction = 1. - h.vault / remaining;
        h.p = h.p.lerp(h.landing, fraction);
        h.arc_base = h.arc_base.lerp(self.valley.floor(h.landing), fraction);
        if h.vault > 0. {
            return;
        }
        h.p = h.landing;
        h.velocity = if h.diving {
            Vec2::ZERO
        } else {
            h.velocity.clamp_length_max(self.kit.speed() * 0.86)
        };
        h.touchdown = 0.24;
        h.vault_cd = JUMP_RECOVERY;
        h.foot = 0.12;
        let p = h.p;
        if !h.diving {
            let wet = self.valley.water(p);
            self.fx.push(if wet {
                Fx::new(Effect::Spray, p, Tint::Frost, 1.24, 0.48)
            } else {
                Fx::new(Effect::Smoke, p, Tint::Gold, 0.78, 0.29)
            });
            self.nearby(p, if wet { "splash" } else { "landing" });
        }
    }

    pub(super) fn plunge(&mut self) {
        let h = &mut self.hero;
        let p = h.p;
        let double = h.second_jump;
        h.diving = false;
        h.slam = 0.37;
        h.weapon_cd = 0.18;
        h.combo_left = 1.2;
        h.invulnerable = h.invulnerable.max(0.14);
        let r = if double { 4.85 } else { 3.7 };
        let damage = self.damage(self.kit.weapon) * 0.74 + if double { 66. } else { 33. };
        self.blast(p, r, damage, self.kit.rune(), 0.7);
        self.impact(p, r * 0.76);
        self.break_cover(p, r * 0.83, if double { 120. } else { 72. });
        self.fx.push(Fx::new(
            Effect::Crater,
            p,
            if double { Tint::Frost } else { Tint::Gold },
            r,
            0.68,
        ));
        self.shake = self.shake.max(0.21);
        self.nearby(p, "dive");
    }
}
