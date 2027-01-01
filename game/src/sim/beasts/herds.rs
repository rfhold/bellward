//! Where animals live, what is left of a dead one, and when the next one comes.
use super::{
    Beast, Coming,
    ground::{Ground, den, pasture, underground},
    mind::{Mind, Scene, think, watched},
    pose::{Animal, Bones, Doing, Place},
};
use crate::{
    draw::rand,
    sim::{
        Actor, Balance, Body, DT, Near, Numbers, Server, Snapshot, WORLD,
        items::{self, Gear, Thing},
        level,
        play::{Fighter, Pad},
        start::GROWN,
    },
    terrain::TERRAIN,
};
use glam::{Vec2, vec2};
use std::sync::{Arc, LazyLock};

/// Seconds a dead animal lies before what it gives lies beside it, and seconds until it is gone then.
const LIES: f32 = 7.;
const FADES: f32 = 1.6;
/// Metres within which somebody would see an animal come.
const SEEN: f32 = 42.;
/// Ticks from one look for lost animals to the next.
const ASTRAY: u32 = 1800;
/// Seconds until an animal that a player leads is back.
const LED: f32 = 6.;
/// Metres between two animals at the beginning.
const APART: f32 = 1.3;
/// Share of its health with which a zombie or a skeleton stands again, for a last grab at its foe.
const AGAIN: f32 = 0.25;
/// Share of the skeletons with a bow.
const BOWS: f32 = 0.4;

/// Metres around the middle of mobs that somebody let loose in which they live.
const LOOSE: f32 = 7.;

/// One line of the world file, with the places where its animals can stand.
#[derive(Clone, Debug)]
pub struct Herd {
    pub kind: Beast,
    pub count: usize,
    pub at: Vec2,
    pub lift: f32,
    pub radius: f32,
    pub spots: Vec<Vec2>,
}
/// Those of the world file. A world has its own in `Play::herds`.
pub static HERDS: LazyLock<Arc<Vec<Herd>>> = LazyLock::new(|| {
    let mut trees = Near::default();
    trees.fill(
        GROWN
            .iter()
            .enumerate()
            .map(|(i, &(at, kind))| (i, at - kind.radius(), at + kind.radius())),
    );
    let mut close = Vec::new();
    let lines = TERRAIN.herds.iter();
    let all = lines
        .map(|&(kind, count, at, radius, lift)| {
            let haunt = kind.row().haunt;
            let size = kind.model().radius;
            let area = TERRAIN.area(at);
            let spots: Vec<_> = (within(at, radius))
                .filter(|&p| {
                    if lift < 0. {
                        return underground(p)
                            && TERRAIN.below.iter().all(|(sort, q)| {
                                sort.body()
                                    .is_none_or(|body| p.distance(*q) >= size + body.radius())
                            });
                    }
                    if !pasture(haunt, p) && !den(kind, p) {
                        return false;
                    }
                    if !kind.door() && area == crate::terrain::Area::Road {
                        return true;
                    }
                    if TERRAIN.area(p) != area
                        || !WORLD.room(p, WORLD.stand(p, lift))
                        || super::returning::by_gate(p)
                    {
                        return false;
                    }
                    close.clear();
                    trees.find(p, p, size, &mut close);
                    close.iter().all(|&i| {
                        let (q, body) = GROWN[i];
                        p.distance(q) >= size + body.radius()
                    })
                })
                .collect();
            assert!(
                spots.len() >= count * 4,
                "no room for a herd: {} at {at} ({} of {} spaces)",
                kind.name(),
                spots.len(),
                count * 4
            );
            Herd {
                kind,
                count,
                at,
                lift,
                radius,
                spots,
            }
        })
        .collect();
    Arc::new(all)
});
/// Places a metre apart.
fn within(at: Vec2, radius: f32) -> impl Iterator<Item = Vec2> {
    let n = radius as i32;
    let all = (-n..=n).flat_map(move |z| (-n..=n).map(move |x| vec2(x as f32, z as f32)));
    all.filter(move |p| p.length() <= radius)
        .map(move |p| at + p)
}
/// A place in the herd where nobody stands yet.
fn spot(herd: &Herd, salt: usize, taken: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    // Close together first, then wherever there is room.
    let pick = |k: usize| herd.spots[(rand(salt + k) * herd.spots.len() as f32) as usize];
    let all = (0..60).map(pick).filter(|p| !taken(*p));
    let close = |p: &Vec2| p.distance_squared(herd.at) + 40. * rand(p.x.to_bits() as usize);
    all.min_by(|a, b| close(a).total_cmp(&close(b)))
        .or_else(|| herd.spots.iter().copied().find(|&p| !taken(p)))
}
/// Share of its health that comes back in a second while it runs home.
const MENDS: f32 = 0.2;
/// The body of an animal in full health.
pub(super) fn body(kind: Beast, at: Vec2, dir: Vec2, lift: f32, n: &Balance) -> Actor {
    let mut out = Actor::new(at, dir, Body::Beast(kind));
    (out.hp, out.lift) = (n.animal(kind).health, lift);
    out
}
fn wild(
    kind: Beast,
    home: usize,
    salt: usize,
    at: Vec2,
    lift: f32,
    n: &Balance,
) -> (Actor, Fighter) {
    let dir = Vec2::from_angle(rand(salt + 77) * std::f32::consts::TAU);
    let mut beast = Animal::new(kind, salt);
    beast.mind = Some(Mind::new(home, salt));
    let actor = body(kind, at, dir, WORLD.stand(at, lift), n);
    beast.born_lift = actor.lift;
    (actor, fighter(beast, at))
}
pub(super) fn fighter(mut beast: Animal, at: Vec2) -> Fighter {
    beast.born = at;
    Fighter {
        gear: arms(beast.kind, at),
        previous_at: at,
        stamina: Numbers::default().stamina.all,
        beast: Some(Box::new(beast)),
        ..Default::default()
    }
}
impl Animal {
    /// Somebody else leads this body from now on. Its mind forgets what it was about.
    pub(crate) fn rouse(&mut self) {
        (self.asleep, self.doing, self.glance) = (false, Doing::Standing, 0.);
        if let Some(mind) = &mut self.mind {
            *mind = Mind::new(mind.home, mind.home * 131 + 7);
        }
    }
}
/// What a mob with hands has in them: a sword and a shield, or a bow.
fn arms(kind: Beast, at: Vec2) -> Gear {
    let mut gear = Gear::default();
    let all: &[&str] = if kind != Beast::Skeleton {
        &[]
    } else if rand(at.x.to_bits() as usize) < BOWS {
        &["C01", "D01"]
    } else {
        &["A01", "H01"]
    };
    for id in all {
        gear.equip(items::index(id).unwrap());
    }
    gear
}
/// All animals of the world.
pub(crate) fn settle() -> Vec<(Actor, Fighter)> {
    let n = Numbers::default();
    let mut out: Vec<(Actor, Fighter)> = vec![];
    for (home, herd) in HERDS.iter().enumerate() {
        for k in 0..herd.count {
            let salt = home * 7919 + k * 131;
            let taken = |p: Vec2| {
                let lift = WORLD.stand(p, herd.lift);
                out.iter().any(|(a, _)| {
                    level(a.lift, lift)
                        && a.at.distance(p) < APART.max(a.radius() + herd.kind.model().radius)
                })
            };
            let at = spot(herd, salt, taken).expect("room for another mob");
            let (p, mut f) = wild(herd.kind, home, salt, at, herd.lift, &n);
            f.beast.as_mut().unwrap().member = k;
            out.push((p, f));
        }
    }
    out
}
/// What the wild ones do in the next tick goes behind the pads of the people.
pub(crate) fn think_all(
    s: &mut Snapshot,
    pads: &mut Vec<Pad>,
    controllers: &super::boss::Controllers,
) {
    let play = s.play.as_ref().unwrap();
    let Some(last) = play.fighters.iter().rposition(Beast::wild) else {
        return;
    };
    let mut hurt = vec![None; last + 1];
    for t in play.touches.iter().filter(|t| t.amount > 0.) {
        if let Some(hurt) = hurt.get_mut(t.id) {
            *hurt = Some(t.by);
        }
    }
    for p in s.actors.iter().take(last + 1).skip(pads.len()) {
        pads.push(Pad::still(p));
    }
    // All of them look at the same tick.
    let mut scene = Scene::of(s);
    scene.controllers = Some(controllers);
    let thoughts: Vec<_> = (0..=last).map(|id| think(id, &scene, hurt[id])).collect();
    let play = s.play.as_mut().unwrap();
    let (fighters, n) = (&mut play.fighters, &play.balance);
    for (id, thought) in thoughts.into_iter().enumerate() {
        let (Some(b), Some(mut t)) = (&mut fighters[id].beast, thought) else {
            continue;
        };
        if b.kind == Beast::Parrot
            && pads[id].press == Some(super::Button::Right)
            && t.pad.press.is_none()
            && t.doing != Doing::Fleeing
            && b.place == Place::Ground
        {
            t.pad.press = Some(super::Button::Right);
        }
        if t.heals {
            let all = n.animal(b.kind).health;
            let p = &mut s.actors[id];
            p.hp = (p.hp + all * MENDS * crate::sim::DT).min(all.max(p.hp));
        }
        pads[id] = t.pad;
        (b.doing, b.glance, b.asleep) = (t.doing, t.glance, t.asleep);
        b.mind = Some(t.mind);
    }
}

impl Server {
    /// Dead animals leave what they give, go away, and others come.
    pub(crate) fn tend(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let (n, herds) = (play.balance.clone(), play.herds.clone());
        for id in 0..play.fighters.len() {
            if play.fighters[id].mount.is_some() {
                if let Some(pack) = play.tend_mount(id, &mut s.actors) {
                    let p = s.actors[id];
                    for thing in pack {
                        play.shed(thing, p.at, p.lift, &s.actors);
                    }
                    if let Some(physics) = &mut self.physics {
                        physics.remove(id);
                    }
                }
                continue;
            }
            let f = &mut play.fighters[id];
            let lies = f.doll.is_some();
            let Some(b) = &mut f.beast else {
                continue;
            };
            let p = s.actors[id];
            if b.kind == Beast::Zombie && p.heat > 0. {
                b.bones = Bones::Burned;
            }
            if p.hp > 0. {
                // Nothing hurts bones before they are together.
                let gathers = lies || b.playing(super::Clip::Rising).is_some() && !b.free();
                if gathers && b.bones == Bones::Gathered && b.dead > 0. {
                    s.actors[id].hp = n.animal(b.kind).health * AGAIN;
                    continue;
                }
                b.dead = 0.;
                if let Some(c) = &mut b.coming {
                    c.age += 1;
                    if c.age > 240 && (b.place != Place::Air || c.age > 3600) {
                        b.coming = None;
                    }
                }
                let home = b.mind.as_ref().map(|m| m.home);
                // One that was thrown into a house or a river goes home once nobody looks. Whoever
                // leads it does.
                if let Some(home) = home
                    && b.coming.is_none()
                    && (s.tick + id as u32).is_multiple_of(ASTRAY)
                    && b.place == Place::Ground
                    && !Ground::of(b.kind, &play.land).at_lift(p.lift).free(p.at)
                {
                    let seen = |at: Vec2| watched(&s.actors, &play.fighters, at, SEEN);
                    let to = spot(&herds[home], id + s.tick as usize, seen);
                    if let Some(at) = to.filter(|_| !seen(p.at)) {
                        (s.actors[id].at, s.actors[id].lift) =
                            (at, WORLD.stand(at, herds[home].lift));
                        play.fighters[id].previous_at = at;
                    }
                }
                continue;
            }
            // A hit after mob_moves can still kill a carrier in this tick.
            if let Some(thing) = b.holds.take() {
                play.shed(thing, p.at, p.lift, &s.actors);
            }
            let b = play.fighters[id].beast.as_mut().unwrap();
            if b.dead == 0. {
                b.coming = None;
            }
            b.dead += DT;
            let (kind, led) = (b.kind, b.mind.is_none());
            let gathers = kind.row().gathers;
            if p.kind != Body::Gone && gathers > 0. && b.dead >= gathers && b.bones == Bones::Whole
            {
                b.bones = Bones::Gathered;
                if let Some(mind) = &mut b.mind {
                    mind.fight.rises();
                }
                s.actors[id].hp = n.animal(kind).health * AGAIN;
                continue;
            }
            if kind.door()
                && let Some(mind) = &b.mind
                && (b.dead >= LIES || p.kind == Body::Gone)
                && b.coming.is_none()
            {
                let remain = (n.animal(kind).back as f32 - (b.dead - LIES).max(0.)).max(0.);
                b.coming = Some(Coming::new(
                    b,
                    &p,
                    &herds[mind.home],
                    play.land.solid.is_some(),
                    (remain * 60.).round() as u32,
                ));
            }
            if p.kind != Body::Gone && b.dead >= LIES {
                // From now on nothing touches it.
                s.actors[id].kind = Body::Gone;
                for (thing, at) in leaves(b, p.at, &n) {
                    let skull = thing.info().id == "Z33";
                    play.shed(thing, at, p.lift, &s.actors);
                    if skull && let Some(c) = &mut play.fighters[id].beast.as_mut().unwrap().coming
                    {
                        c.skull = play.items.last().map(|l| l.at);
                    }
                }
                continue;
            }
            if p.kind != Body::Gone {
                continue;
            }
            b.left = b.left.min((1. - (b.dead - LIES) / FADES).max(0.));
            let fading = b.left > 0.;
            if let Some(mut c) = b.coming {
                c.tick(kind, play, &s.effects, &s.fire_history, &s.frost);
                play.fighters[id].beast.as_mut().unwrap().coming = Some(c);
            }
            if fading {
                continue;
            }
            if play.fighters[id].doll.take().is_some()
                && let Some(physics) = &mut self.physics
            {
                physics.remove(id);
            }
            let b = play.fighters[id].beast.as_ref().unwrap();
            let ready = if let Some(c) = b.coming {
                c.wait == 0
            } else {
                let wait = if led { LED } else { n.animal(kind).back as f32 };
                b.dead >= LIES + wait && (s.tick + id as u32).is_multiple_of(60)
            };
            if !ready {
                continue;
            }
            let salt = b.lot.wrapping_mul(131).wrapping_add(s.tick as usize) & 0xffff_ffff;
            let next = if let (Some(mind), Some(c)) = (&b.mind, b.coming) {
                let Some(c) = c.space(kind, play, &s.actors) else {
                    continue;
                };
                let (mut a, mut f) = wild(kind, mind.home, salt, c.at, c.lift, &n);
                c.enter(&mut a, f.beast.as_mut().unwrap());
                Some((a, f))
            } else if let Some(mind) = &b.mind {
                let herd = &herds[mind.home];
                let there = |at: Vec2| {
                    watched(&s.actors, &play.fighters, at, SEEN)
                        || (s.actors[..play.fighters.len()].iter())
                            .any(|a| a.hp > 0. && a.at.distance(at) < APART)
                };
                spot(herd, salt, there).map(|at| wild(kind, mind.home, salt, at, herd.lift, &n))
            } else {
                let lift = (play.land.solid).map_or(0., |solid| solid.stand(b.born, b.born_lift));
                let a = body(kind, b.born, p.dir, lift, &n);
                let mut next = Animal::new(kind, salt);
                next.born_lift = lift;
                Some((a, fighter(next, b.born)))
            };
            if let Some((a, mut f)) = next {
                let animal = f.beast.as_mut().unwrap();
                animal.member = b.member;
                animal.renewed = true;
                // Advance once per life, irrespective of how long the world has been open.
                animal.lot = (b.lot as u32).wrapping_add(0x9e37_79b9) as usize;
                play.lives += 1;
                f.life = play.lives;
                (s.actors[id], play.fighters[id]) = (a, f);
            }
        }
    }
    /// These characters become wild mobs of one herd, with their home where they stand now.
    pub fn loose(&mut self, kind: Beast, ids: &[usize]) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let n = play.balance.clone();
        let sum: Vec2 = ids.iter().map(|&id| s.actors[id].at).sum();
        let at = sum / ids.len().max(1) as f32;
        let lift = ids.first().map_or(0., |&id| s.actors[id].lift);
        let ground = Ground::of(kind, &play.land).at_lift(lift);
        let mut spots: Vec<_> = (within(at, LOOSE)).filter(|p| ground.free(*p)).collect();
        if spots.is_empty() {
            spots.push(at);
        }
        let home = play.herds.len();
        Arc::make_mut(&mut play.herds).push(Herd {
            kind,
            count: ids.len(),
            at,
            lift,
            radius: LOOSE,
            spots,
        });
        for (member, &id) in ids.iter().enumerate() {
            let p = s.actors[id];
            let mut beast = Animal::new(kind, id * 131 + home);
            beast.member = member;
            beast.born_lift = p.lift;
            beast.mind = Some(Mind::new(home, id * 131 + home));
            s.actors[id] = body(kind, p.at, p.dir, p.lift, &n);
            let life = play.fighters[id].life;
            play.fighters[id] = Fighter {
                life,
                ..fighter(beast, p.at)
            };
        }
    }
    /// Turn the first character into an animal that is led by its pad.
    pub fn become_beast(&mut self, kind: Beast) {
        let n = self.state.balance();
        let s = &mut self.state;
        let p = &mut s.actors[0];
        let a = body(kind, p.at, p.dir, p.lift, &n);
        *p = a;
        let mut beast = Animal::new(kind, 1);
        beast.born_lift = a.lift;
        s.play.as_mut().unwrap().fighters[0] = fighter(beast, a.at);
    }
}
/// Settle what is still in a bill as in Play::shed, without touching the running world.
#[cfg(feature = "minds")]
pub(crate) fn carried(s: &Snapshot) -> Vec<items::Loose> {
    use crate::sim::foot;

    let play = s.play.as_ref().unwrap();
    let mut loose = None;
    for (f, p) in play.fighters.iter().zip(&s.actors) {
        let Some(thing) = f.beast.as_ref().and_then(|b| b.holds.as_ref()) else {
            continue;
        };
        let (at, lift) = play
            .land
            .solid
            .map_or((p.at, 0.), |s| foot::landing(s, p.at, p.lift));
        let all = loose.get_or_insert_with(|| play.items.clone());
        items::settle(all, thing.clone(), at, lift, &play.land, &s.actors);
    }
    loose
        .map(|mut all| all.split_off(play.items.len()))
        .unwrap_or_default()
}
/// Every dead wild animal for a saved world: its herd, the seconds until another one comes, and
/// what it has still to give.
#[cfg(feature = "minds")]
pub(crate) fn lost(s: &Snapshot) -> Vec<(&Herd, usize, f32, Option<Coming>, Vec<items::Loose>)> {
    let play = s.play.as_ref().unwrap();
    let all = play.fighters.iter().zip(&s.actors);
    all.filter_map(|(f, p)| {
        let b = f
            .beast
            .as_ref()
            .filter(|_| p.hp <= 0. && f.mount.is_none())?;
        if p.kind != Body::Gone && b.rises() {
            return None;
        }
        let mut given = vec![];
        if p.kind != Body::Gone {
            let all = leaves(b, p.at, &play.balance).into_iter();
            given.extend(all.map(|(thing, at)| items::Loose {
                thing,
                at,
                lift: p.lift,
            }));
        }
        let wait = play.balance.animal(b.kind).back as f32 - (b.dead - LIES).max(0.);
        let home = &play.herds[b.mind.as_ref()?.home];
        let coming = b.coming.filter(|c| c.age == 0).or_else(|| {
            b.kind.door().then(|| {
                let mut c = Coming::new(
                    b,
                    p,
                    home,
                    play.land.solid.is_some(),
                    (wait.max(0.) * 60.) as u32,
                );
                c.skull = given.iter().find(|l| l.info().id == "Z33").map(|l| l.at);
                c
            })
        });
        Some((
            home,
            b.member,
            coming.map_or(wait.max(0.), |c| c.wait as f32 * DT),
            coming,
            given,
        ))
    })
    .collect()
}
/// One animal of this herd is dead, and another comes after so many seconds.
#[cfg(feature = "minds")]
pub(crate) fn lose(
    actors: &mut [Actor],
    fighters: &mut [Fighter],
    herds: &[Herd],
    n: &Balance,
    kind: Beast,
    at: Vec2,
    member: Option<usize>,
    back: f32,
    coming: Option<Coming>,
) {
    let Some(home) = (herds.iter()).position(|h| h.kind == kind && h.at.distance(at) < 1.) else {
        return;
    };
    let mut alive = fighters.iter_mut().zip(actors).filter(|(f, p)| {
        f.mount.is_none()
            && p.hp > 0.
            && f.beast.as_ref().is_some_and(|b| {
                member.is_none_or(|i| b.member == i)
                    && b.mind.as_ref().is_some_and(|m| m.home == home)
            })
    });
    if let Some((f, p)) = alive.next() {
        let b = f.beast.as_mut().unwrap();
        (p.hp, p.kind, b.left) = (0., Body::Gone, 0.);
        b.dead = LIES + (n.animal(kind).back as f32 - back).max(0.);
        b.bones = Bones::Gathered;
        b.coming = coming;
    }
}
/// What a dead animal gives, and where that lies around it. Asked twice, it gives the same.
pub(super) fn leaves(b: &Animal, at: Vec2, n: &Balance) -> Vec<(Thing, Vec2)> {
    let kind = b.kind;
    let salt = b.lot.wrapping_mul(7919) ^ (kind as usize * 15485863);
    let mut out = vec![];
    for y in &n.animal(kind).drops {
        let key = salt ^ (usize::from(y.item) * 131);
        if y.percent < 100. && rand(key) * 100. >= y.percent {
            continue;
        }
        let mut thing = Thing::new(y.item);
        if thing.info().id == items::DRAGON_BOOK {
            thing.pages.push(items::Page {
                item: items::index(items::BREATH_PAGE).unwrap(),
                uses: n.page_uses(items::BREATH_PAGE),
            });
        }
        // Only what shares a place in the pack lies in one pile.
        let piles = if thing.info().kind.counted() {
            thing.count = y.pieces;
            1
        } else {
            y.pieces
        };
        for _ in 0..piles {
            let angle = rand(key ^ 0x51f7) * 3. + out.len() as f32 * 2.1;
            let way = Vec2::from_angle(angle) * (kind.model().radius + 0.35);
            out.push((thing.clone(), at + way));
        }
    }
    out
}
