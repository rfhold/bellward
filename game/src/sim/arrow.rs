//! Arrows: real projectiles with gravity that stay where they land.
use super::{
    Actor, Balance, Body, Cue, CueKind, DT, Kind::Ward, Play, Server, Spell::Shield, items, land,
    play::Action, skills::Skill, ward_hit,
};
use crate::sim::items::ItemIndex;
use crate::terrain::cave;
use glam::{Vec2, Vec3, Vec3Swizzles, vec3};

/// Ticks to nock before the string starts to move, then ticks to full draw.
pub const NOCK: u32 = 12;
pub const DRAW: u32 = 38;
const GRAVITY: f32 = 9.81;
const SPEED: [f32; 2] = [13., 34.];
const LASTING: u32 = 1200;
/// So many lie or stick somewhere in the world. None vanishes in its flight.
const MOST: usize = 400;
/// Arrows that come lower than this hit whatever small animal is in their way.
const LOW: f32 = 1.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Rest {
    Ground,
    /// Tree or rock, by actor index.
    Body(usize),
}
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Arrow {
    /// Catalog index of the arrow.
    pub item: ItemIndex,
    pub owner: usize,
    #[serde(skip)]
    pub(crate) bow: &'static str,
    pub(crate) level: u8,
    /// Point of the head.
    pub at: Vec3,
    pub velocity: Vec3,
    /// Unit flight direction. It keeps its last value once the arrow rests.
    pub dir: Vec3,
    pub damage: f32,
    /// Ticks since release, or since landing.
    pub age: u32,
    pub rest: Option<Rest>,
    /// Turned aside by a ward or shield; it can no longer hurt.
    pub spent: bool,
    pub(super) pierced: Option<usize>,
    pub(super) marrow: bool,
    pub(crate) below: bool,
}

/// Fraction of full draw after holding for `age` ticks.
pub fn draw(age: u32) -> f32 {
    let t = (age.saturating_sub(NOCK) as f32 / DRAW as f32).min(1.);
    1. - (1. - t).powi(2)
}
fn strength(bow: u8, ammo: u8, n: &Balance) -> f32 {
    n.tier_damage(bow) * (0.5 + 0.5 * n.tier_damage(ammo))
}
/// Damage of a quick and a fully drawn shot.
pub fn damage(bow: u8, ammo: u8, n: &Balance) -> [f32; 2] {
    n.weapons.bow.map(|d| d * strength(bow, ammo, n))
}
fn mix([low, high]: [f32; 2], t: f32) -> f32 {
    low + (high - low) * t
}
/// `high` is the height that the arrow should have at the cursor.
pub(super) fn loose(play: &mut Play, id: usize, p: &Actor, aim: Vec2, high: f32, draw: f32) {
    let from = p.at;
    let f = &play.fighters[id];
    let (Some(bow), Some(ammo), Some(item)) = (
        f.gear.item(items::MAIN),
        f.gear.item(items::AMMO),
        f.gear.worn[items::AMMO],
    ) else {
        return;
    };
    let n = &play.balance;
    let gain = n.sharper(f.skills.level(Skill::Archery, n)) * f.harm(n);
    let toward = aim - from;
    let flat = toward.normalize_or(f.aim);
    let speed = mix(SPEED, draw);
    let mut start = from + flat * 0.62;
    if let Some(solid) = play.land.solid
        && let Some((t, _)) = solid.reach(from, flat, 0.62, p.lift)
    {
        start = from + flat * (t - 0.02).max(0.);
    }
    let height = 1.34 - f.depth;
    // Lob just enough to reach this height at the cursor.
    let (far, up) = ((toward.length() - 0.62).max(0.5), high - height);
    let rise = if up > 2. {
        // Something flies there.
        let t = far.hypot(up) / speed;
        (up + 0.5 * GRAVITY * t * t) / far
    } else {
        let t = (far / speed).min(2.);
        ((up + 0.5 * GRAVITY * t * t) / t / speed).clamp(-0.35, 0.42)
    };
    let dir = vec3(flat.x, rise, flat.y).normalize();
    let drawn = mix(n.weapons.bow, draw);
    let own = (f.beast.as_ref()).and_then(|b| b.kind.wields(super::play::Action::Bow, n));
    let damage = match own {
        Some(most) => most * drawn / n.weapons.bow[1] * f.harm(n),
        None => drawn * strength(bow.tier, ammo.tier, n) * bow.quality(n) * gain,
    };
    play.arrows.push(Arrow {
        item,
        owner: id,
        bow: bow.name,
        level: f.level(Skill::Archery, n),
        at: vec3(start.x, p.lift + height, start.y),
        velocity: dir * speed,
        dir,
        damage,
        age: 0,
        rest: None,
        spent: false,
        pierced: None,
        marrow: bow.id == "C04",
        below: play.land.solid.is_some() && cave::below(p.at, p.lift),
    });
}

impl Server {
    pub(super) fn fly(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let mut arrows = std::mem::take(&mut play.arrows);
        arrows.retain_mut(|a| {
            a.age += 1;
            if let Some(rest) = a.rest {
                let held = match rest {
                    Rest::Ground => true,
                    Rest::Body(j) => s.actors[j].hp > 0.,
                };
                return held && a.age < LASTING;
            }
            a.velocity.y -= GRAVITY * DT;
            a.dir = a.velocity.normalize_or(a.dir);
            let step = a.velocity * DT;
            let run = step.xz().length();
            let flat = step.xz().normalize_or(Vec2::X);
            let from = a.at.xz();
            let stair = play.land.solid.and_then(|_| cave::ramp(from));
            if let Some(ramp) = stair {
                a.below = cave::below(from, ramp);
            }
            let mut near = 1.;
            let mut struck = None;
            let roof = cave::CEILING;
            let ceiling =
                a.below && a.at.y + step.y >= roof && cave::ramp(from + step.xz()).is_none();
            if ceiling {
                near = ((roof - a.at.y) / step.y.max(0.0001)).clamp(0., 1.);
            }
            if run > 0.0001 && !a.spent {
                let end = from + step.xz();
                for j in land::around(Some(&play.land), s.actors.len(), from, end, 1.5) {
                    let p = &s.actors[j];
                    let f = play.fighters.get(j);
                    if a.at.y + step.y < p.lift - 0.4
                        || a.below != cave::below(p.at, p.lift) && cave::ramp(p.at).is_none()
                    {
                        continue;
                    }
                    if j == a.owner
                        || a.pierced == Some(j)
                        || p.hp <= 0.
                        || f.is_some_and(super::Fighter::evading)
                    {
                        continue;
                    }
                    let radius = match p.kind {
                        Body::Person | Body::Gone => 0.3,
                        // From above nobody sees that an arrow passes just over a small back.
                        Body::Beast(_) => p.radius().max(0.2),
                        Body::Post => 0.27,
                        Body::Rock => p.radius(),
                    };
                    let Some(t) = land::ray_actor(Some(&play.land), j, p, from, flat, radius)
                        .map(|t| t / run)
                        .filter(|t| *t < near)
                    else {
                        continue;
                    };
                    let top = match p.kind {
                        Body::Person | Body::Gone => {
                            f.map_or(1.8, |f| f.joints(p, s.tick)[4].y + 0.24)
                        }
                        Body::Beast(b) => b.model().height.max(LOW),
                        Body::Post => 4.,
                        Body::Rock => 1.15,
                    };
                    if a.at.y + step.y * t < p.lift + top {
                        near = t;
                        struck = Some(j);
                    }
                }
                let height = if a.below {
                    stair.unwrap_or_else(|| {
                        cave::ground(from, a.at.y).max(if a.at.y > cave::FLOOR {
                            cave::FLOOR
                        } else {
                            f32::MIN
                        })
                    })
                } else {
                    (a.at.y - 1.).max(0.)
                };
                for w in &s.effects {
                    if matches!(w.kind, Ward(_))
                        && w.owner != a.owner
                        && let Some((t, normal)) = ward_hit(from, flat, height, *w)
                        && t / run < near
                    {
                        // Wards turn arrows aside; only a guard throws them back hard.
                        let normal = if normal.dot(flat) > 0. {
                            -normal
                        } else {
                            normal
                        };
                        let keep = if w.kind == Ward(Shield) { 0.3 } else { 0.1 };
                        let out = flat.reflect(normal) * a.velocity.xz().length() * keep;
                        a.at += step * (t / run);
                        a.velocity = vec3(out.x, 1.2, out.y);
                        a.spent = true;
                        play.blows.push(super::rules::Blow {
                            owner: w.owner,
                            born: w.born,
                            damage: a.damage,
                            at: a.at.xz(),
                            height: a.at.y - w.lift,
                        });
                        play.learnt(w.owner, super::bell::Step::Block);
                        return true;
                    }
                }
            }
            let mut wall = ceiling && struck.is_none();
            if let Some(solid) = play.land.solid
                && run > 0.0001
                && let Some((t, _)) = solid.ray(from, flat, run * near, a.at.y + step.y * 0.5)
            {
                (near, struck, wall) = (t / run, None, true);
            }
            let tip = (a.at + step * near).xz();
            let ground = play.land.solid.map_or(0., |solid| {
                let y = if a.below {
                    a.at.y
                        .clamp(cave::FLOOR - cave::DROP, cave::FLOOR + cave::SHELF)
                } else {
                    (a.at.y + 0.05).max(0.)
                };
                solid.floor(tip, y)
            });
            let depth = land::depth_at(tip, ground);
            let floor = ground - depth;
            if a.at.y + step.y * near <= floor + 0.02 {
                let t = ((a.at.y - floor) / -step.y.min(-0.0001)).clamp(0., near);
                a.at += step * t;
                a.at.y = floor + 0.02;
                a.rest = Some(Rest::Ground);
                a.age = 0;
                if depth > 0.001 {
                    let at = a.at.xz();
                    play.cues
                        .push(Cue::new(CueKind::Splash, a.owner, at, at - flat * 0.3).on(ground));
                    return false;
                }
                return true;
            }
            a.at += step * near;
            if wall {
                a.at += a.dir * 0.05;
                a.rest = Some(Rest::Ground);
                a.age = 0;
                return true;
            }
            let Some(j) = struck else { return true };
            if !s.actors[j].kind.living() {
                // Sink the head in slightly so the shaft reads as stuck.
                a.at += a.dir
                    * if s.actors[j].kind == Body::Post {
                        0.1
                    } else {
                        0.04
                    };
                a.rest = Some(Rest::Body(j));
                a.age = 0;
                return true;
            }
            if play.fighters[j].guards(&s.actors[j], from) {
                play.hostile(a.owner, j, s.actors[j].hp, 0.);
                play.cues
                    .push(Cue::new(CueKind::Block, j, a.at.xz(), from).on(s.actors[j].lift));
                a.velocity = vec3(-flat.x * 2.2, 1.6, -flat.y * 2.2);
                a.spent = true;
                play.parry(j, &s.actors[j], a.damage, a.owner);
                return true;
            }
            play.memory.sources.push((j, from));
            let old = s.actors[j].hp;
            play.weapon_hit(a.owner, j, &mut s.actors[j], a.damage, flat * 1.6);
            play.trace.health(
                j,
                old,
                s.actors[j].hp,
                a.owner,
                super::trace::Via::Arrow(a.bow, a.level),
            );
            play.touches.push(super::Touch {
                id: j,
                by: a.owner,
                with: Action::Bow,
                amount: old - s.actors[j].hp,
            });
            play.on_hit(a.owner, old - s.actors[j].hp);
            if a.marrow && a.pierced.is_none() {
                a.pierced = Some(j);
                return true;
            }
            false
        });
        let lies = |a: &Arrow| a.rest.is_some();
        let mut over = (arrows.iter().filter(|a| lies(a)).count()).saturating_sub(MOST);
        arrows.retain(|a| {
            let goes = over > 0 && lies(a);
            over -= usize::from(goes);
            !goes
        });
        play.arrows = arrows;
    }
}

impl Action {
    /// Draw and block hold until released, unlike a swing.
    pub fn held(self) -> bool {
        matches!(self, Self::Bow | Self::Block)
    }
}
