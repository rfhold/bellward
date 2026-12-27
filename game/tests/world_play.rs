//! Random input for two characters in the real world, repeatable by its seed. They are set down at
//! doors, on stairs, upper storeys, bridges, docks, shores and the edge of the world.
//! The long version, 24 minutes of play:
//! `cargo test --release --test world_play -- --ignored --nocapture`
//! `WORLD_AREA` selects a land file (e.g. `desert`), `caves`, or `world` for the original tour.
mod fixed;
use bellward_effects::{
    build::{STOREY, TOWN},
    sim::{
        Action::Cast,
        Spell::*,
        items::{ITEMS, Pick, Thing, index},
        land::depth_at,
        teleport::CIRCLES,
        *,
    },
    terrain::{TERRAIN, cave},
};
use glam::{Vec2, Vec3, vec2};
use std::collections::{BTreeMap, HashSet};

const SPELLS: [Spell; 21] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Burst, Strike, Shield, Wall, Dome, Link, Mend,
    Revive, Push, Gust, Vortex, Ice, Flash, Lance,
];
/// Feet may be this far above what they stand on without falling.
const STEP: f32 = 0.45;

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 >> 11
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
    fn way(&mut self) -> Vec2 {
        Vec2::from_angle(self.below(6283) as f32 * 0.001)
    }
}

type Spot = (String, Vec2, f32);

/// All places in and around a building that one gets to by walking in from outside.
fn walked(middle: Vec2, reach: f32) -> Vec<(Vec2, f32)> {
    walked_from(middle, reach, 0.)
}

fn walked_from(middle: Vec2, reach: f32, base: f32) -> Vec<(Vec2, f32)> {
    const CELL: f32 = 0.1;
    let n = ((reach + 1.) / CELL).ceil() as i32;
    let at = |k: (i32, i32)| middle + vec2(k.0 as f32, k.1 as f32) * CELL;
    let mut seen = HashSet::new();
    let mut open = vec![];
    for i in -n..=n {
        for k in [(i, -n), (i, n), (-n, i), (n, i)] {
            if base < 0. && !cave::PLAN.under(at(k)) {
                continue;
            }
            let lift = WORLD.stand(at(k), base);
            if WORLD.room(at(k), lift) && seen.insert((k, (lift * 10.) as i32)) {
                open.push((k, lift));
            }
        }
    }
    let mut out = vec![];
    while let Some((k, lift)) = open.pop() {
        out.push((at(k), lift));
        for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let to = (k.0 + x, k.1 + z);
            if to.0.abs() > n || to.1.abs() > n {
                continue;
            }
            // Only level ways, steps and climbs. Falls come from play.
            let high = WORLD.stand(at(to), lift);
            if lift - high < STEP
                && high - lift < STEP + 0.23
                && WORLD.room(at(to), high)
                && WORLD.slide(at(k), at(to), lift).0.distance(at(to)) < 0.01
                && seen.insert((to, (high * 10.) as i32))
            {
                open.push((to, high));
            }
        }
    }
    out
}

/// Places to start from, in groups of one kind each.
fn spots(area: &str) -> Vec<Vec<Spot>> {
    let sites: &[(&str, Vec2, f32)] = match area {
        "desert" => &[
            ("oasis", vec2(-268., 118.), 10.),
            ("tomb", vec2(-276., 98.), 6.),
            ("caravan camp", vec2(-212., 80.), 7.),
            ("dunes", vec2(-300., 47.), 9.),
            ("circle", vec2(-235., 60.), 6.),
            ("sandstone", vec2(-315., 64.), 5.),
            ("scorpions", vec2(-256., 84.), 6.),
        ],
        "beach" => &[
            ("wreck", vec2(-51., 189.), 9.),
            ("cave", cave::SMALL[1], 8.),
            ("pools", vec2(-11., 180.), 8.),
            ("palms", vec2(36., 156.), 7.),
            ("circle", vec2(-34., 148.), 6.),
        ],
        "meadows" => &[
            ("flower ring", vec2(186., -166.), 8.),
            ("unicorn hollow", cave::SMALL[2], 7.),
            ("orchard", vec2(125., -104.), 8.),
            ("hives", vec2(98., -135.), 6.),
            ("hay", vec2(199., -62.), 7.),
            ("circle", vec2(150., -205.), 6.),
        ],
        "hills" => &[
            ("goblin burrow", cave::SMALL[0], 8.),
            ("ogre camp", vec2(-23., -205.), 9.),
            ("rapids", vec2(-74., -202.), 11.),
            ("ford", vec2(-89., -155.), 8.),
            ("stone bridge", vec2(-94., -107.), 9.),
            ("mine", cave::MINE, 6.),
        ],
        "swamp" => &[
            ("huts", vec2(-430., 33.), 10.),
            ("west crossing", vec2(-501., 2.), 9.),
            ("sinkhole", cave::GREAT[3], 8.),
            ("east crossing", vec2(-442., 33.), 9.),
            ("circle", vec2(-385., 30.), 6.),
        ],
        "tundra" => &[
            ("Troll", cave::GREAT[1], 8.),
            ("Bear den", cave::SMALL[3], 7.),
            ("hot spring", vec2(-96., -365.), 7.),
            ("hut", vec2(-79., -356.), 7.),
            ("ice holes", vec2(-50., -367.), 8.),
            ("upper bridge", vec2(-60., -330.), 9.),
            ("circle", vec2(-20., -345.), 6.),
        ],
        "haunted" => &[
            ("crypt", cave::GREAT[2], 8.),
            ("graveyard", vec2(-505., -235.), 10.),
            ("chapel", vec2(-466., -247.), 8.),
            ("circle", vec2(-420., -122.), 6.),
        ],
        "waste" => &[
            ("crater", vec2(-225., -150.), 10.),
            ("old smelter", vec2(-177., -84.), 8.),
            ("shaft", cave::GREAT[5], 8.),
            ("vents", vec2(-171., -143.), 11.),
            ("lava", vec2(-178., -174.), 9.),
            ("west rim", vec2(-294., -143.), 10.),
        ],
        "caves" => &[
            ("mine", cave::MINE, 5.),
            ("Troll stairs", cave::GREAT[1], 6.),
            ("crypt stairs", cave::GREAT[2], 6.),
            ("sinkhole stairs", cave::GREAT[3], 6.),
            ("tomb stairs", cave::GREAT[4], 6.),
            ("shaft", cave::GREAT[5], 6.),
            ("pool", cave::POOL, 8.),
            ("Queen's hall", cave::HALL, 9.),
            ("slate", vec2(-224., -110.), 5.),
            ("quartz", vec2(-257., 26.), 6.),
            ("burrow", cave::SMALL[0] - Vec2::Y * 9., 8.),
            ("Smugglers", cave::SMALL[1] - Vec2::Y * 9., 8.),
            ("hollow", cave::SMALL[2] - Vec2::Y * 9., 8.),
            ("den", cave::SMALL[3] - Vec2::Y * 9., 8.),
        ],
        "world" => &[],
        _ => panic!("unknown WORLD_AREA {area}"),
    };
    if !sites.is_empty() {
        let base = if area == "caves" { cave::FLOOR } else { 0. };
        return sites
            .iter()
            .map(|&(name, middle, reach)| {
                let group: Vec<_> = walked_from(middle, reach, base)
                    .into_iter()
                    .filter(|&(p, lift)| {
                        (base == 0. || lift < 0.)
                            && WORLD.room(p, lift)
                            && (WORLD.stand(p, lift) - lift).abs() < 0.02
                    })
                    .map(|(p, lift)| (name.to_owned(), p, lift))
                    .collect();
                assert!(!group.is_empty(), "no room at {name}");
                group
            })
            .collect();
    }
    let mut groups = vec![];
    let fine =
        |p: Vec2, lift: f32| WORLD.room(p, lift) && (WORLD.stand(p, lift) - lift).abs() < 0.02;
    for place in TOWN.iter().filter(|p| p.is_building()) {
        // By storey: floors, and what lies between two floors: stairs, benches, beds.
        let mut kinds: BTreeMap<String, Vec<Spot>> = Default::default();
        for (p, lift) in walked(place.middle(), place.reach) {
            let storey = ((lift + 0.3) / STOREY) as usize;
            if place.site.plan.storeys.len() <= storey || !place.inside(p, storey) {
                continue;
            }
            let floor = lift - storey as f32 * STOREY < 0.3;
            let name = format!(
                "{} {} {storey}",
                place.label,
                ["steps", "floor"][usize::from(floor)]
            );
            kinds.entry(name.clone()).or_default().push((name, p, lift));
        }
        groups.extend(kinds.into_values());
    }
    for (i, d) in TERRAIN.decks.iter().enumerate() {
        let n = (d.length() / 0.4) as i32;
        let all = (0..=n).flat_map(|k| {
            let along = k as f32 / n as f32;
            let across = (d.b - d.a).normalize().perp();
            [-1.3f32, -0.9, -0.3, 0., 0.3, 0.9, 1.3].map(|w| {
                let p = d.a.lerp(d.b, along) + across * w * d.width / 2.;
                (format!("deck {i}"), p, WORLD.stand(p, 1.2))
            })
        });
        groups.push(all.filter(|s| fine(s.1, s.2)).collect());
    }
    let (low, high) = (WORLD.low, WORLD.high);
    let (mut shores, mut edges, mut cliffs) = (vec![], vec![], vec![]);
    let n = ((high - low) / 0.7).as_ivec2();
    for z in 0..=n.y {
        for x in 0..=n.x {
            let p = low + vec2(x as f32, z as f32) * 0.7;
            let lift = WORLD.stand(p, 0.);
            if !fine(p, lift) {
                continue;
            }
            if TERRAIN.shore(p).abs() < 0.7 {
                shores.push(("shore".into(), p, lift));
            }
            let margin = TERRAIN.ocean(p);
            if (margin - bellward_effects::terrain::TIDE).abs() < 1.2 {
                edges.push(("edge".into(), p, lift));
            }
            let near = (0..8).any(|i| {
                TERRAIN
                    .cliff(p + Vec2::from_angle(i as f32 * 0.785))
                    .is_some()
            });
            if near {
                cliffs.push(("cliff".into(), p, lift));
            }
        }
    }
    groups.extend([shores, edges, cliffs]);
    groups.retain(|g| !g.is_empty());
    groups
}

#[derive(Clone, Copy, Default)]
struct Watch {
    left: usize,
    pad: Pad,
    /// Where it was when it last got on, and ticks of pressing since then.
    anchor: Vec2,
    pressed: u32,
    hover: u32,
    /// Ticks inside a wall, the deepest so far, and where it began.
    walled: u32,
    deep: f32,
    begun: Vec2,
    down: u32,
    dead: u32,
}

struct Game {
    s: Server,
    dice: Dice,
    seed: u32,
    tick: u32,
    who: [Watch; 2],
    from: [String; 2],
    faults: BTreeMap<&'static str, Vec<String>>,
    count: [u32; 7],
}
impl Game {
    fn new(seed: u32) -> Self {
        let mut s = fixed::world();
        s.endless(0, true);
        s.endless(1, true);
        Self {
            s,
            dice: Dice(u64::from(seed).wrapping_mul(0x9e3779b97f4a7c15) | 1),
            seed,
            tick: 0,
            who: Default::default(),
            from: Default::default(),
            faults: Default::default(),
            count: [0; 7],
        }
    }
    fn fault(&mut self, kind: &'static str, id: usize, more: String) {
        let a = &self.s.snapshot().actors[id];
        let line = format!(
            "seed {} tick {} from {}: character {id} at {:.2},{:.2} lift {:.3}: {more}",
            self.seed, self.tick, self.from[id], a.at.x, a.at.y, a.lift
        );
        self.faults.entry(kind).or_default().push(line);
    }
    /// Both characters go to one group of spots, with new things in their hands.
    fn place(&mut self, groups: &[Vec<Spot>]) {
        let group = &groups[self.dice.below(groups.len())];
        for id in 0..2 {
            let (name, at, lift) = &group[self.dice.below(group.len())];
            let things: Vec<_> = (0..4).map(|_| self.dice.below(ITEMS.len())).collect();
            let (actors, play) = self.s.stage();
            if play.fighters[id].doll.is_some() || actors[id].kind == Body::Gone {
                // Leave a falling body or a grave in place.
                continue;
            }
            actors[id].at = *at;
            actors[id].lift = *lift;
            actors[id].velocity = Vec2::ZERO;
            actors[id].hp = 100.;
            play.fighters[id].stamina = 100.;
            (play.fighters[id].start_pose, play.fighters[id].recovery) = (None, 0);
            for item in things {
                play.fighters[id].gear.equip(item as u16);
            }
            play.fighters[id].gear.equip(index("P08").unwrap());
            play.fighters[id].gear.pack.truncate(8);
            let _ = play.fighters[id]
                .gear
                .stow(Thing::new(index("U05").unwrap()));
            for c in CIRCLES.iter() {
                let gear = &mut play.fighters[id].gear;
                if gear.count(c.tablet) == 0 {
                    let _ = gear.stow(Thing::new(c.tablet));
                }
            }
            (play.fighters[id].circles, play.fighters[id].party) = (u32::MAX, 1);
            self.from[id] = name.clone();
            self.who[id] = Watch {
                anchor: *at,
                ..Default::default()
            };
        }
    }
    fn wish(&mut self, id: usize) -> Pad {
        let v = self.s.snapshot();
        let f = &v.play.as_ref().unwrap().fighters[id];
        let gear = &f.gear;
        let (me, other) = (v.actors[id].at, v.actors[1 - id].at);
        let dice = &mut self.dice;
        // For a teleport it stands still, but does not always hold out.
        let begins = dice.one_in(400);
        if begins || f.travel.is_some() && !dice.one_in(600) {
            let tablet = CIRCLES[dice.below(CIRCLES.len())].tablet;
            let party = dice.one_in(2);
            return Pad {
                aim: me + Vec2::X,
                pick: begins.then_some(Pick::Travel { tablet, party }),
                ..Default::default()
            };
        }
        if self.who[id].left == 0 {
            let action = match dice.below(10) {
                0 | 1 => Some(Cast(SPELLS[dice.below(21)])),
                2 => gear.action(dice.below(2)),
                _ => None,
            };
            let movement = if dice.one_in(6) {
                Vec2::ZERO
            } else {
                dice.way()
            };
            self.who[id].left = 10 + dice.below(if action.is_some() { 60 } else { 90 });
            self.who[id].pad = Pad {
                action,
                power: 1 + dice.below(3) as u8,
                movement,
                sprint: dice.one_in(2),
                off: dice.one_in(2),
                ..Default::default()
            };
        }
        self.who[id].left -= 1;
        let mut pad = self.who[id].pad;
        pad.aim = if dice.one_in(3) {
            other + dice.way() * 0.2
        } else {
            me + (pad.movement + Vec2::X * 0.01) * dice.below(9) as f32
        };
        pad.ground = pad.aim;
        pad.roll = dice.one_in(80);
        if dice.one_in(60) {
            // Shift tapped.
            self.who[id].pad.sprint = !self.who[id].pad.sprint;
        }
        pad.ring = dice.one_in(90).then_some(dice.below(2));
        pad.own = dice.one_in(200).then_some(dice.below(7));
        pad.drop = dice.one_in(200);
        pad.pickup = dice.one_in(20);
        pad
    }
    /// How far someone gets from here by only walking, one second each way.
    fn probe(&self, id: usize) -> f32 {
        let (at, lift) = {
            let a = &self.s.snapshot().actors[id];
            (a.at, a.lift)
        };
        // Advancing the tour here would skip the other character's teleport events.
        let mut test = fixed::world();
        let mut far = 0f32;
        for i in 0..16 {
            let a = &mut test.stage().0[id];
            (a.at, a.lift, a.velocity, a.locomotion) = (at, lift, Vec2::ZERO, Vec2::ZERO);
            let mut pads = [Pad::default(); 2];
            pads[id].movement = Vec2::from_angle(i as f32 * 0.3927);
            pads[id].aim = at + pads[id].movement;
            for _ in 0..60 {
                test.play_step(pads);
            }
            far = far.max(test.snapshot().actors[id].at.distance(at));
        }
        far
    }
    fn tick(&mut self) {
        self.tick += 1;
        let stands = |s: &Server, id: usize| {
            let v = s.snapshot();
            v.play.as_ref().unwrap().fighters[id].doll.is_none()
        };
        for id in 0..2 {
            if self.s.snapshot().actors[id].kind == Body::Gone {
                continue;
            }
            // Hurled, as by a heavy hit.
            if self.dice.one_in(1500) {
                let force = 100. + self.dice.below(300) as f32;
                let push = self.dice.way() * force;
                self.s.shove(id, Vec3::new(push.x, force * 0.4, push.y));
            }
            // Someone who lay dead for two seconds gets up again.
            let dead = self.s.snapshot().actors[id].hp <= 0.;
            self.who[id].dead = if dead { self.who[id].dead + 1 } else { 0 };
            if self.who[id].dead > 120 {
                self.s.stage().0[id].hp = 100.;
                self.count[3] += 1;
            }
        }
        let was = [0, 1].map(|id| self.s.snapshot().actors[id].clone());
        let stood = [0, 1].map(|id| stands(&self.s, id));
        let mut pads = [self.wish(0), self.wish(1)];
        for id in 0..2 {
            if was[id].kind == Body::Gone {
                // The waterfall leaves only a grave. Send the ghost there to take its things back.
                let play = self.s.stage().1;
                let at = play.grave_of(id).unwrap().stand();
                let g = play.fighters[id].ghost.as_mut().unwrap();
                assert!(!g.bound && g.age <= ghost::HOLD_TICKS + 2);
                (g.me.at, g.me.lift, g.me.locomotion) = (at, 0., Vec2::ZERO);
                pads[id] = Pad {
                    hold: g.age > 1,
                    aim: at + Vec2::Y,
                    ..Pad::default()
                };
            }
        }
        self.s.play_step(pads);
        for id in 0..2 {
            let v = self.s.snapshot();
            let a = v.actors[id].clone();
            let f = &v.play.as_ref().unwrap().fighters[id];
            let (blinked, doll, frozen) = (f.blink_cd == 300, f.doll.is_some(), f.frozen > 0.);
            let busy = f.gesture.action.is_some() || f.stagger > 0 || f.recovery > 0;
            let joints = f.joints(&a, v.tick);
            let fell = f.fell.0;
            let travelled = (f.events.iter()).any(|e| matches!(e, Event::Teleported { .. }));
            let apart = a.at.distance(v.actors[1 - id].at) > 0.75;
            self.count[0] += u32::from(blinked);
            self.count[6] += u32::from(travelled);
            self.count[1] += u32::from(f.roll == 1);
            self.count[2] += u32::from(f.dash == 1);
            self.count[4] += u32::from(doll && stood[id]);
            self.count[5] += u32::from(a.lift > 2.);
            let numbers = [
                a.at.x,
                a.at.y,
                a.lift,
                a.velocity.x,
                a.velocity.y,
                a.hp,
                a.speed,
            ];
            if !numbers.iter().all(|n| n.is_finite()) || !joints.iter().all(|q| q.is_finite()) {
                self.fault("not finite", id, format!("{numbers:?}"));
            }
            if a.kind == Body::Gone || was[id].kind == Body::Gone {
                assert!(WORLD.room(a.at, a.lift) && depth_at(a.at, a.lift) == 0.);
                assert_eq!(a.hp > 0., a.kind == Body::Person);
                self.who[id] = Watch {
                    anchor: a.at,
                    ..Default::default()
                };
                continue;
            }
            let below = a.lift < -0.01;
            if a.at.cmplt(WORLD.low).any()
                || a.at.cmpgt(WORLD.high).any()
                || below && (a.lift < cave::FLOOR - 0.01 || !cave::PLAN.under(a.at))
            {
                self.fault("outside", id, String::new());
            }
            if travelled {
                if !WORLD.room(a.at, a.lift) || depth_at(a.at, a.lift) > 0. || !apart {
                    self.fault("arrived in something", id, String::new());
                }
                self.who[id].anchor = a.at;
                self.who[id].pressed = 0;
                continue;
            }
            let gone = was[id].at.distance(a.at);
            if (a.lift - was[id].lift).abs() > 1.5
                && a.lift.min(was[id].lift) < -1.5
                && cave::ramp(a.at).is_none()
                && cave::ramp(was[id].at).is_none()
            {
                self.fault(
                    "changed cave floor",
                    id,
                    format!(
                        "from {} lift {} doll {doll} blink {blinked}",
                        was[id].at, was[id].lift
                    ),
                );
            }
            // Someone who gets up may be moved a little to where there is room.
            let most = if stood[id] { 0.7 } else { 1.3 };
            if gone > most && !blinked {
                self.fault("jumped", id, format!("{gone:.2} m in a tick, doll {doll}"));
            }
            // A blink goes along the ground, so only the height it starts at counts.
            let height = if blinked {
                was[id].lift
            } else {
                was[id].lift.max(a.lift)
            };
            // Limbs count by the hips, which lean over the feet. Only someone on foot is held to this.
            // Wedged into a wall, one gets up where one fell.
            let returned = !stood[id] && !doll && a.at.distance(fell) < 0.01;
            if returned && gone > most {
                println!(
                    "seed {} tick {}: {id} got up where it fell, {gone:.2} m away",
                    self.seed, self.tick
                );
            }
            if gone > 1e-3 && !doll && !returned && !WORLD.clear(was[id].at, a.at, height) {
                let how = format!(
                    "from {} lift {:.3} blink {blinked} fell at {fell} stood {} doll {doll}",
                    was[id].at, was[id].lift, stood[id]
                );
                self.fault("through a wall", id, how);
            }
            if doll {
                self.who[id].hover = 0;
                self.who[id].pressed = 0;
                self.who[id].anchor = a.at;
                self.who[id].down += 1;
                if a.hp > 0. && !frozen && self.who[id].down == 900 {
                    self.fault("lies for 15 s", id, String::new());
                }
                continue;
            }
            self.who[id].down = 0;
            let out = WORLD.slide(a.at, a.at, a.lift).0;
            if WORLD.room(a.at, a.lift) {
                let w = self.who[id];
                if w.walled > 10 || w.deep > 0.1 {
                    let (n, deep, begun) = (w.walled, w.deep, w.begun);
                    let how = format!("{n} ticks, {deep:.2} m deep, began at {begun:.2}");
                    self.fault("in a wall", id, how);
                }
                (self.who[id].walled, self.who[id].deep) = (0, 0.);
            } else {
                if self.who[id].walled == 0 {
                    self.who[id].begun = a.at;
                }
                self.who[id].walled += 1;
                self.who[id].deep = self.who[id].deep.max(out.distance(a.at));
                if self.who[id].walled == 300 {
                    self.fault("in a wall for 5 s", id, format!("way out {out:.2}"));
                }
            }
            let over = a.lift - WORLD.stand(a.at, a.lift);
            let still = (a.lift - was[id].lift).abs() < 1e-5;
            let hangs = still && over > 0.02 && {
                let s = self.s.snapshot();
                !s.play.as_ref().unwrap().fighters[id].on_ledge(&a, &s.actors, s.solid())
            };
            self.who[id].hover = if hangs { self.who[id].hover + 1 } else { 0 };
            // Two seconds: for a moment one may balance on an edge.
            if self.who[id].hover == 120 {
                self.fault("hangs in the air", id, format!("{over:.2} m up"));
            }
            // Onto a stair from the side one may step up 0.225 m more.
            if over < -STEP - 0.23 {
                self.fault("under a floor", id, format!("{over:.2}"));
            }
            // Stuck: seven seconds of pressing all kinds of ways without half a metre of gain.
            if a.at.distance(self.who[id].anchor) > 0.5 {
                self.who[id].anchor = a.at;
                self.who[id].pressed = 0;
            } else if pads[id].movement != Vec2::ZERO && !frozen && !busy && a.hp > 0. {
                self.who[id].pressed += 1;
                if self.who[id].pressed == 420 {
                    let far = self.probe(id);
                    let wet = depth_at(a.at, a.lift);
                    let how = format!("depth {wet:.2}, walks at most {far:.2} m in any of 16 ways");
                    self.fault(
                        if far < 0.5 {
                            "stuck"
                        } else {
                            "slow to get out"
                        },
                        id,
                        how,
                    );
                    self.who[id].pressed = 0;
                }
            }
        }
    }
}

fn play(
    area: &str,
    seeds: std::ops::Range<u32>,
    seconds: u32,
) -> BTreeMap<&'static str, Vec<String>> {
    let groups = spots(area);
    println!("{area}: {} groups of places", groups.len());
    let mut all: BTreeMap<&str, Vec<String>> = Default::default();
    for seed in seeds {
        let begun = std::time::Instant::now();
        let mut g = Game::new(seed);
        let (mut worst, mut at) = (0., 0);
        for t in 0..seconds * 60 {
            if t % 720 == 0 {
                g.place(&groups);
            }
            let one = std::time::Instant::now();
            g.tick();
            let one = one.elapsed().as_secs_f32() * 1000.;
            if one > worst {
                (worst, at) = (one, t);
            }
        }
        let play = g.s.snapshot().play.as_ref().unwrap();
        println!(
            "seed {seed}: {seconds} s of play in {:.1} s, slowest tick {worst:.1} ms at {at}, \
             blinks/rolls/dashes/revived/falls/ticks upstairs/teleports {:?}, {} items, {} effects",
            begun.elapsed().as_secs_f32(),
            g.count,
            play.items.len(),
            g.s.snapshot().effects.len()
        );
        for (kind, lines) in g.faults {
            all.entry(kind).or_default().extend(lines);
        }
    }
    for (kind, lines) in &all {
        println!("== {kind}: {}", lines.len());
        // One line for each stay at a place.
        let mut last = String::new();
        for l in lines {
            let stay = l.split(" at ").next().unwrap();
            let words: Vec<_> = stay.split(' ').collect();
            let key = format!("{} {}", words[1], words[3].parse::<u32>().unwrap() / 720);
            if key != last {
                println!("   {l}");
            }
            last = key;
        }
    }
    all
}

#[test]
fn random_play_in_the_world() {
    let faults = play("world", 1..5, 60);
    for kind in [
        "not finite",
        "outside",
        "under a floor",
        "arrived in something",
    ] {
        assert!(!faults.contains_key(kind), "{kind}");
    }
}
#[test]
#[ignore = "24 minutes of play"]
fn long_random_play_in_the_world() {
    // WORLD_SEEDS=400 plays that many seeds of three minutes each.
    let seeds = std::env::var("WORLD_SEEDS").map_or(8, |n| n.parse().unwrap());
    let first = std::env::var("WORLD_FIRST").map_or(100, |n| n.parse().unwrap());
    let area = std::env::var("WORLD_AREA").unwrap_or_else(|_| "world".to_owned());
    assert!(seeds > 0);
    let mut faults = play(&area, first..first + seeds, 180);
    // Printed, but allowed: help out of a tight spot moves a body up to two metres, and random
    // input may stay in a small room.
    for kind in ["jumped", "slow to get out", "in a wall"] {
        faults.remove(kind);
    }
    faults.retain(|_, all| {
        // A blink starts where the walk of the same tick ended, so its line is only roughly known.
        all.retain(|how| !how.contains("blink true"));
        !all.is_empty()
    });
    assert!(faults.is_empty(), "{faults:?}");
}
