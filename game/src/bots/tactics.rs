//! Optional trial policies. Every estimate comes from the same View the controller received.
use super::{Flying, Me, Orders, Person, Response, Shape, Target, View, view::BODY, way};
use crate::sim::{Action, DT, Spell, solid::level};
use glam::Vec2;

#[derive(Clone, Debug, Default)]
pub(super) struct Spacing {
    band: Option<(usize, f32, f32)>,
    pull: f32,
    yield_until: f32,
}

impl Spacing {
    pub fn reset_band(&mut self) {
        self.band = None;
    }
    pub fn forget(&mut self, who: usize) {
        if self.band.is_some_and(|b| b.0 == who) {
            self.reset_band();
        }
    }
    pub fn pull(&mut self, view: &View, who: usize, near: f32, far: f32, to: Vec2) -> f32 {
        let dist = to.length();
        let band = Some((who, near, far));
        let same = self.band == band;
        let margin = if same && self.pull == 0. { 0.13 } else { 0. };
        // Allow for braking along the line of approach, without slowing crosswise travel.
        let along = view.me.speed.dot(to.normalize_or_zero());
        let coast = along * along.abs() / (2. * 74.);
        self.pull = if dist > far + margin && dist - coast > far {
            1.
        } else if dist < near - margin && dist - coast < near {
            -1.
        } else {
            0.
        };
        self.band = band;
        self.pull
    }

    /// Give a crossing walker one short head start. Retry the original goal even if it stopped.
    pub fn yield_to(&mut self, view: &View, goal: Vec2) -> bool {
        let me = &view.me;
        if view.time < self.yield_until {
            return true;
        }
        if self.yield_until > 0. && view.time < self.yield_until + 0.6 {
            return false;
        }
        let dir = (goal - me.at).normalize_or_zero();
        if view.others.iter().any(|p| {
            p.id < me.id
                && !p.down
                && level(p.height, me.height)
                && p.speed.perp_dot(dir).abs() > 1.
                && view.guess(p, 0.15).distance(me.at + dir * 0.7) < 2. * BODY
        }) {
            self.yield_until = view.time + 0.16;
            return true;
        }
        false
    }
}

/// Approach on the outside of a nearby companion's lane.
pub(super) fn spread(view: &View, who: usize, to: Vec2) -> f32 {
    if to.length() < 1.8 {
        return 0.;
    }
    let dir = to.normalize_or_zero();
    let side = view
        .others
        .iter()
        .filter(|p| {
            p.id != who
                && !p.down
                && level(p.height, view.me.height)
                && p.at.distance(view.me.at) < 1.6
        })
        .min_by_key(|p| p.id);
    let Some(p) = side else { return 0. };
    let cross = dir.perp_dot(p.at - view.me.at);
    let sign = if cross.abs() > 0.1 {
        -cross.signum()
    } else if view.me.id < p.id {
        -1.
    } else {
        1.
    };
    let end = view.me.at + (dir + dir.perp() * sign * 0.45).normalize() * 1.4;
    if view.open(end, view.me.height)
        && view.dry(end) == end
        && way::clear(view.me.at, end, &view.solids, BODY)
    {
        sign * 0.45
    } else {
        0.
    }
}

pub(super) fn harms(me: &Me, v: &Flying) -> bool {
    !matches!(
        v.what,
        Action::Cast(Spell::Link | Spell::Mend | Spell::Revive | Spell::Gust)
    ) && v.owner != me.id
        && level(
            crate::terrain::TERRAIN.over(v.at, v.height),
            crate::terrain::TERRAIN.over(me.at, me.height),
        )
}

/// Allow for a running start on the 3.12 m roll.
pub(super) const ROLL_PATH: f32 = 3.4;
pub(super) fn roll_clear(view: &View, threat: Option<&Flying>, dir: Vec2) -> bool {
    clear(
        view,
        threat,
        dir,
        ROLL_PATH,
        crate::sim::ROLL_TICKS as f32 * DT,
    )
}

/// Sample the route including its landing. A different projectile can close an otherwise free exit.
pub(super) fn clear(
    view: &View,
    threat: Option<&Flying>,
    dir: Vec2,
    distance: f32,
    time: f32,
) -> bool {
    let me = &view.me;
    let end = me.at + dir * distance;
    if !view.open(end, me.height) || !way::clear(me.at, end, &view.solids, BODY) {
        return false;
    }
    let steps = (distance / 0.25).ceil() as usize;
    (1..=steps).all(|i| {
        let f = i as f32 / steps as f32;
        let at = me.at.lerp(end, f);
        let t = time * f;
        view.dry(at) == at
            && view
                .solids
                .iter()
                .all(|s| at.distance(s.at) > BODY + s.radius)
            && view.others.iter().chain(&view.bodies).all(|p| {
                p.down || !level(p.height, me.height) || view.guess(p, t).distance(at) > 2. * BODY
            })
            && view.spells.iter().all(|v| {
                if threat.is_some_and(|a| std::ptr::eq(a, v)) || !harms(me, v) {
                    return true;
                }
                let radius = BODY + v.size;
                match v.shape {
                    Shape::Ball { left } => {
                        let travel = v.speed * (view.lag + t);
                        travel.length() > left || (v.at + travel).distance(at) > radius
                    }
                    Shape::Stream { to } => {
                        let axis = to - v.at;
                        let u = (at - v.at).dot(axis) / axis.length_squared().max(0.001);
                        v.at.lerp(to, u.clamp(0., 1.)).distance(at) > radius
                    }
                    Shape::Ring | Shape::Whirl => at.distance(v.at) > radius,
                }
            })
    })
}

pub(super) fn evade(view: &View, orders: &mut Orders, v: &Flying, meets: f32) {
    let me = &view.me;
    if meets < DT {
        orders.response = Some(Response::TooLate);
        return;
    }
    let path = v.speed.normalize_or(me.facing);
    let lateral = path.perp_dot(me.at - v.at);
    let side = path.perp() * lateral.signum();
    let radius = BODY + v.size + 0.12;
    let splash = match v.what {
        Action::Cast(Spell::Inferno) => 2.4 + BODY,
        Action::Cast(Spell::Spark) => 1.2 + BODY,
        _ => 0.,
    };
    let room = radius.max(splash);
    let busy = me
        .doing
        .is_some_and(|d| !d.action.channel() && d.gathered < 1.);
    for response in [Response::Step, Response::Dash, Response::Roll] {
        for dir in [side, -side] {
            let need = room - dir.dot(me.at - v.at);
            let (distance, duration) = match response {
                Response::Step => {
                    let wait = (4.3 - me.speed.dot(dir)).clamp(0., 9.) / 52.;
                    (need.max(0.45), wait + need.max(0.) / 4.3)
                }
                Response::Dash if !busy && !me.wet && me.stamina > 35. && need <= 1.5 => {
                    (1.5, crate::sim::DASH_TICKS as f32 * DT)
                }
                Response::Roll if !busy && me.can_roll && me.stamina > 45. && need <= 3.12 => {
                    (ROLL_PATH, crate::sim::ROLL_TICKS as f32 * DT)
                }
                _ => continue,
            };
            let ready = match response {
                Response::Dash => 2. * DT + need / 9.,
                Response::Roll => 0.07 + need / 8.,
                _ => duration,
            };
            if ready > meets || !clear(view, Some(v), dir, distance, duration) {
                continue;
            }
            if response != Response::Step && !orders.once.is_empty() {
                continue;
            }
            orders.response = Some(response);
            if !busy {
                orders.let_go();
            }
            match response {
                Response::Dash => orders.dash(dir),
                Response::Roll => orders.roll(dir),
                _ => orders.go(me.at + dir * distance, 0.05, false),
            }
            return;
        }
    }
    if !busy && !me.broken && me.sliding + 3. * DT < meets && me.stamina > 25. {
        let target = Target::Place(v.at);
        if me.weapons.off == Some(Action::Block) {
            orders.block(target);
        } else if me.stamina > 30. && me.can(Spell::Shield, 1) {
            orders.hold(Spell::Shield, 1, target, meets + 0.1);
        } else {
            orders.response = Some(Response::Pinned);
            return;
        }
        orders.stay();
        orders.response = Some(Response::Guard);
    } else {
        orders.response = Some(Response::Pinned);
    }
}

/// An estimated pause from a visible wind-up. The server still decides readiness.
pub(super) fn pause(me: &Me) -> f32 {
    let weapon = me.weapons.main.unwrap_or(Action::Punch);
    (weapon.delay() as f32 * 3.5).max(16.) * DT
}

pub(super) fn strike(view: &View, foe: &Person, orders: &mut Orders, allies: &[usize]) -> bool {
    let me = &view.me;
    let weapon = me.weapons.main.unwrap_or(Action::Punch);
    let delay = weapon.delay() as f32 * DT;
    let aim = view.guess(foe, delay);
    let gap = foe.gap(me.at - (aim - foe.at));
    orders.face = Target::Who(foe.id);
    let response = if me.doing.is_some() || me.rolling || me.helpless || me.sliding > 0. {
        Response::Recover
    } else if me.stamina < 15. {
        Response::PreserveStamina
    } else if foe.down
        || gap > weapon.reach()
        || !level(
            crate::terrain::TERRAIN.over(me.at, me.height),
            crate::terrain::TERRAIN.over(foe.at, foe.height),
        )
    {
        Response::OutOfReach
    } else if !view.open(aim, foe.height)
        || !view.open(foe.at, foe.height)
        || !way::clear(me.at, aim, &view.solids, 0.15)
        || view.others.iter().any(|p| {
            if p.down || !allies.contains(&p.id) || !level(me.height, p.height) {
                return false;
            }
            let axis = aim - me.at;
            let at = view.guess(p, delay);
            let f = (at - me.at).dot(axis) / axis.length_squared().max(0.001);
            at.distance(me.at.lerp(aim, f.clamp(0., 1.))) < BODY + 0.15
        })
    {
        Response::LineBlocked
    } else if me.facing.dot((aim - me.at).normalize_or_zero()) < 0.8 {
        Response::Turn
    } else {
        orders.strike(Target::Who(foe.id), false);
        Response::Strike
    };
    orders.response = Some(response);
    response == Response::Strike
}
