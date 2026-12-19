use super::*;

pub const WALL_HP: f32 = 105.;
pub const HOUSE_HP: f32 = 78.;
pub const COST: u32 = 4;
pub const MEND_TIME: f32 = 0.76;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Site {
    Wall(usize),
    Keep,
    House(usize),
}

impl Site {
    pub fn name(self, valley: &Valley) -> &'static str {
        match self {
            Self::Wall(i) => WALLS[i],
            Self::Keep => "Keep",
            Self::House(i) => valley.plots[i].model,
        }
    }
    pub fn max(self) -> f32 {
        match self {
            Self::Wall(_) => WALL_HP,
            Self::Keep => MAX_GATE,
            Self::House(_) => HOUSE_HP,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Fort {
    pub walls: [f32; 4],
    pub houses: Vec<f32>,
    pub scars: Vec<(Vec2, f32)>,
    pub cuts: Vec<u16>,
    pub bridges_down: [bool; 3],
    pub broken: Vec<bool>,
    pub smashed: Vec<bool>,
    pub flash: [f32; 4],
    pub alarm: Option<(Vec2, f32)>,
    pub saved: u32,
}
impl Fort {
    pub fn new(v: &Valley) -> Self {
        Self {
            walls: [WALL_HP; 4],
            houses: vec![HOUSE_HP; v.plots.len()],
            scars: vec![],
            cuts: vec![],
            bridges_down: [false; 3],
            broken: vec![false; v.props.len()],
            smashed: vec![false; v.chests.len()],
            flash: [0.; 4],
            alarm: None,
            saved: 0,
        }
    }
    pub fn age(&mut self, dt: f32) {
        for flash in &mut self.flash {
            decrease(flash, dt);
        }
        if let Some((_, t)) = &mut self.alarm {
            *t -= dt;
            if *t <= 0. {
                self.alarm = None;
            }
        }
    }
    pub fn weakest(&self) -> usize {
        (0..4)
            .min_by(|&a, &b| self.walls[a].total_cmp(&self.walls[b]))
            .unwrap()
    }
}
impl Game {
    pub fn site_hp(&self, site: Site) -> f32 {
        match site {
            Site::House(i) => self.fort.houses[i],
            Site::Keep => self.gate,
            Site::Wall(i) => self.fort.walls[i],
        }
    }

    pub(super) fn repair_site(&self) -> Option<Site> {
        let p = self.hero.p;
        let mut closest = None;
        let mut offer = |site: Site, d: f32| {
            if d < 3.25 && self.site_hp(site) < site.max() && closest.is_none_or(|(_, old)| d < old)
            {
                closest = Some((site, d));
            }
        };
        for i in 0..4 {
            let center = wall(i);
            let axis = if i == 0 || i == 3 { Vec2::X } else { Vec2::Y };
            let edge = center + axis * (p - center).dot(axis).clamp(-6., 6.);
            offer(Site::Wall(i), p.distance(edge));
        }
        offer(Site::Keep, p.distance(GATE));
        for (i, a) in self.valley.plots.iter().enumerate() {
            if i != 0 {
                offer(Site::House(i), a.distance(p));
            }
        }
        closest.map(|(site, _)| site)
    }
    pub(super) fn can_rebuild(&self, site: Site) -> bool {
        if self.site_hp(site) > 0. {
            return true;
        }
        let blocks = |p| match site {
            Site::Wall(i) => castle_side(p) == Some(i),
            Site::House(i) => self.valley.plots[i].distance(p) <= 0.85,
            Site::Keep => false,
        };
        let inside = |h: &Hero| blocks(h.p) || h.vault > 0. && blocks(h.landing);
        !inside(&self.hero)
            && !self.ally.as_ref().is_some_and(|a| inside(&a.hero))
            && !self.enemies.iter().any(|e| blocks(e.p))
    }
    pub(super) fn work(&mut self, dt: f32, site: Site) {
        if self.hero.helping != Some(site) {
            self.hero.helping = Some(site);
            self.hero.work = 0.;
        }
        let cost = if self.kit.salvage > 0 { 0 } else { COST };
        if self.kit.gold < cost {
            self.say("Need 1 salvage or 4 gold");
            return;
        }
        if !self.can_rebuild(site) {
            self.say("Clear the foundations to rebuild");
            return;
        }
        self.hero.work += dt;
        if self.hero.work < MEND_TIME {
            return;
        }
        self.hero.work = 0.;
        if cost == 0 {
            self.kit.salvage -= 1;
        } else {
            self.kit.gold -= cost;
        }
        self.mend(site, if site == Site::Keep { 18. } else { 36. });
    }
    pub fn mend(&mut self, site: Site, amount: f32) {
        if !self.can_rebuild(site) {
            return;
        }
        let rebuild = self.site_hp(site) <= 0.;
        let hp = (self.site_hp(site) + amount).min(site.max());
        let p = match site {
            Site::Keep => {
                self.gate = hp;
                GATE
            }
            Site::Wall(i) => {
                self.fort.walls[i] = hp;
                wall(i)
            }
            Site::House(i) => {
                self.fort.houses[i] = hp;
                if rebuild {
                    for (j, prop) in self.valley.props.iter().enumerate() {
                        if prop.plot == Some(i) {
                            self.fort.broken[j] = false;
                        }
                    }
                }
                self.valley.plots[i].p
            }
        };
        if rebuild {
            self.sync_damage();
        }
        self.nearby(p, "mend");
        self.fx.push(Fx::new(Effect::Mason, p, Tint::Life, 2., 0.7));
    }
    pub fn sync_damage(&mut self) {
        let fort = &self.fort;
        if self
            .valley
            .sync_damage(&fort.houses, fort.walls, fort.bridges_down, &fort.cuts)
        {
            self.routes = std::array::from_fn(|i| self.valley.approach(i));
            self.retrace_shots();
        }
    }
    pub(super) fn strike_site(&mut self, site: Site, at: Vec2, damage: f32, kind: Strike) {
        match site {
            Site::House(i) => {
                if self.fort.houses[i] <= 0. {
                    return;
                }
                self.fort.houses[i] = (self.fort.houses[i] - damage).max(0.);
                self.fort.alarm = Some((at, 2.6));
                self.nearby(at, "heavy");
                if self.fort.houses[i] == 0. {
                    self.sync_damage();
                    self.collapse(self.valley.plots[i].p);
                }
            }
            Site::Wall(i) => {
                self.fort.flash[i] = 0.32;
                self.gate_flash = 1.15;
                if self.fort.walls[i] <= 0. {
                    self.hit_gate(damage, kind);
                    self.last_raider = format!("Keep exposed · {}", WALLS[i]);
                } else {
                    let before = self.fort.walls[i];
                    self.fort.walls[i] = (before - damage).max(0.);
                    self.sound("gate");
                    self.last_raider = format!("{} under attack", WALLS[i]);
                    if self.fort.walls[i] <= 0. {
                        self.sync_damage();
                        self.last_raider = format!("{} breached", WALLS[i]);
                        self.collapse(at);
                        if damage > before {
                            self.hit_gate(damage - before, kind);
                        }
                    }
                }
            }
            Site::Keep => self.hit_gate(damage, kind),
        }
        self.fx
            .push(Fx::new(Effect::Splinters, at, Tint::Gold, 1.45, 0.55));
    }
    fn collapse(&mut self, p: Vec2) {
        self.fx
            .push(Fx::new(Effect::Splinters, p, Tint::Dark, 5., 1.55));
        self.fx
            .push(Fx::new(Effect::Smoke, p, Tint::Dark, 4.8, 2.3));
        self.nearby(p, "collapse");
        if self.hero.p.distance(p) < 16. {
            self.shake = 0.35;
        }
    }
    pub(super) fn impact(&mut self, p: Vec2, r: f32) {
        if self.valley.water(p) {
            self.fx
                .push(Fx::new(Effect::Spray, p, Tint::Frost, r, 0.94));
            self.nearby(p, "splash");
            return;
        }
        self.fx
            .push(Fx::new(Effect::Splinters, p, Tint::Dark, r, 0.88));
        if self.valley.bridge(p)
            || self
                .fort
                .scars
                .iter()
                .any(|&(q, old)| q.distance(p) < 1.25 && r <= old)
        {
            return;
        }
        if self.fort.scars.len() >= 96 {
            self.fort.scars.remove(0);
        }
        self.fort.scars.push((p, r));
        self.valley.sculpt_impacts(&self.fort.scars);
        self.retrace_shots();
    }
}
