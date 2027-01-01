//! The jump from the island in the sky. Whoever stands beside its edge falls, for whatever reason, and comes
//! down at one place by the village, or where a pupil has used the tablet of the island. Nothing happens to anybody on the way.
//!
//! Under the island the body keeps its height of 0 for the rules, and `Leap::height` says how far it has
//! gone down. In the cloud it changes over to the place of its landing, high above the ground.
use super::{
    Actor, DT, Snapshot, Vec2, WORLD,
    doll::Physics,
    foot,
    play::{Fighter, Pad},
};
use crate::terrain::{TERRAIN, cave};
use glam::vec2;

/// Ticks until the cloud, where the body changes over to the place of its landing. In a crack between two
/// pieces it comes sooner, for they soon hide the body.
const CHANGE: [u32; 2] = [96, 62];
/// Ticks after the thud. Whoever wants to go on gets up faster from the first on. From the second on one
/// stands and can move, and until the third one is a little shaken.
const LIES: u32 = 24;
const STANDS: u32 = 72;
const SHAKEN: u32 = 104;
/// So many ticks pass in one while somebody hurries to its feet.
const HURRY: u32 = 4;
/// Everybody comes down here, from this height, the first time and later.
pub const LANDING: Vec2 = vec2(46.4, -8.4);
/// Above every roof.
const SKY: f32 = 90.;
const HIGH: [f32; 2] = [32., 21.];
/// Metres per second below the cloud.
const SPEED: f32 = 16.;
/// The bell takes so many ticks to the cloud and from there to the ground, from this height.
pub const RUNG: [u32; 2] = [165, 140];
const LOW: f32 = 15.;
/// Under a roof or in a cave there is no more room than this.
const ROOF: f32 = 2.4;
/// So far beside the edge the feet still hold.
const HOLD: f32 = 0.12;

/// How somebody left the edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Off {
    #[default]
    Tip,
    Run,
    Roll,
    Thrown,
    /// The bell of the island carries it out and down.
    Bell,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Leap {
    pub age: u32,
    pub off: Off,
    /// Where it began, which way it goes, how far out, and where the body looks.
    pub from: Vec2,
    pub way: Vec2,
    pub far: f32,
    pub face: Vec2,
    /// The place of the landing, its height, and how high above it the cloud ends.
    pub at: Vec2,
    pub ground: f32,
    pub high: f32,
    /// Ticks from the edge to the cloud.
    pub change: u32,
    /// Ticks since the face is on the ground.
    pub down: u32,
}
impl Leap {
    /// Ticks since the edge as a picture shows them that lies `lag` before its tick.
    pub fn time(&self, lag: f32) -> f32 {
        let least = if self.below() { self.change as f32 } else { 0. };
        (self.age as f32 - lag).max(least)
    }
    /// In the air or not yet on its feet again. One can do nothing, and nothing can be done to one.
    pub fn busy(&self) -> bool {
        self.down < STANDS
    }
    /// How far the body lies on its belly, or is about to. 0 for whoever is upright.
    pub fn prone(&self, lift: f32) -> f32 {
        let ease = |t: f32| t * t * (3. - 2. * t);
        if self.off == Off::Bell || !self.below() {
            0.
        } else if self.down == 0 {
            1. - ease((self.left(lift) / 0.1).min(1.))
        } else {
            1. - ease(((self.down as f32 - 34.) / 28.).clamp(0., 1.))
        }
    }
    /// The body needs its length on the ground: nothing may stand before it or behind it.
    fn turns(&mut self) {
        let free = |d: Vec2| {
            [1.15, -0.85].into_iter().all(|far| {
                let end = self.at + d * far;
                WORLD.clear(self.at, end, self.ground)
                    && (WORLD.stand(end, self.ground) - self.ground).abs() < 0.4
            })
        };
        let ways = (0..16).map(|i| {
            let turn = (i + 1) / 2 * if i % 2 == 0 { 1 } else { -1 };
            Vec2::from_angle(turn as f32 * std::f32::consts::TAU / 16.).rotate(self.face)
        });
        self.face = ways.into_iter().find(|d| free(*d)).unwrap_or(self.face);
    }
    /// One tick of the fall for this body. The world and the window of whoever falls go by it.
    pub(super) fn step(&mut self, p: &mut Actor, pad: Option<&Pad>) -> Fall {
        // Something else has put this body elsewhere.
        let home = if self.below() {
            self.at
        } else {
            self.from + self.way * (self.far * self.out())
        };
        if p.at.distance(home) > 5. {
            return Fall::Over;
        }
        self.age += 1;
        if self.down > 0 {
            // Whoever wants to go on or to act gets up faster.
            let goes = pad.is_some_and(|p| {
                p.movement != Vec2::ZERO
                    || p.action.is_some()
                    || p.roll
                    || p.hold
                    || p.ring.or(p.own).is_some()
            });
            self.down += if goes && self.down >= LIES { HURRY } else { 1 };
            if self.down >= SHAKEN || goes && self.down >= STANDS {
                return Fall::Over;
            }
            if self.down >= STANDS {
                return Fall::Shaken(goes);
            }
        } else if self.age < self.change {
            p.at = self.from + self.way * (self.far * self.out());
        } else {
            if self.age == self.change {
                p.at = self.at;
                if self.off != Off::Bell {
                    self.turns();
                }
            }
            let lift = self.sinks(self.age - self.change);
            p.lift = self.ground + lift;
            p.fall = 0.;
            self.down = u32::from(lift <= 0.);
            if self.down > 0 && self.off == Off::Bell {
                // The light sets it down on its feet.
                return Fall::Over;
            }
        }
        p.dir = self.face;
        Fall::Busy
    }
    /// Is the body over the place of its landing already?
    pub fn below(&self) -> bool {
        self.age >= self.change
    }
    /// Metres over the turf that was left, after so many ticks. Less than zero under it.
    pub fn height(&self, ticks: f32) -> f32 {
        let (wait, up) = match self.off {
            Off::Run => (0., 4.2),
            Off::Tip => (0.20, 0.),
            Off::Roll => (0., 1.8),
            Off::Thrown => (0., 3.2),
            Off::Bell => {
                let t = ticks.min(self.change as f32) / 60.;
                let up = (t / 1.3).min(1.);
                return 1.5 * up * up * (3. - 2. * up) - 5.2 * (t - 1.2).max(0.).powi(2);
            }
        };
        let t = (ticks.min(self.change as f32) / 60. - wait).max(0.);
        up * t - 9. * t * t
    }
    /// Metres above the ground below the cloud, so many ticks after it.
    fn sinks(&self, ticks: u32) -> f32 {
        if self.off == Off::Bell {
            let t = 1. - ticks as f32 / RUNG[1] as f32;
            return self.high * t.max(0.).powf(1.5);
        }
        (self.high - SPEED * DT * ticks as f32).max(0.)
    }
    /// How far it has gone out from the edge, from 0 to 1.
    fn out(&self) -> f32 {
        if self.off == Off::Bell {
            let t = ((self.age as f32 - 15.) / 70.).clamp(0., 1.);
            return t * t * (3. - 2. * t);
        }
        1. - (-(self.age as f32) / 36.).exp()
    }
    /// The bell carries somebody over the nearest edge that no rib stands before.
    pub(super) fn rung(p: &Actor) -> Self {
        let ways = (0..32).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 32.));
        let far = |way: Vec2| {
            let mut steps = (4..120).map(|i| i as f32 * 0.25);
            steps.find(|d| (0..5).all(|k| TERRAIN.shore(p.at + way * (d + k as f32 * 0.4)) > 0.3))
        };
        let open = ways.filter_map(|w| Some((w, far(w)?)));
        let near = open
            .filter(|(w, d)| WORLD.clear(p.at, p.at + *w * *d, 0.))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let (way, far) = near.unwrap_or((Vec2::Y, 12.));
        Self {
            off: Off::Bell,
            from: p.at,
            way,
            far: far + 0.8,
            face: p.dir,
            high: LOW,
            change: RUNG[0],
            ..Default::default()
        }
        .lands(None)
    }
    /// Finds the place of the landing.
    fn lands(mut self, back: Option<(Vec2, f32)>) -> Self {
        let place = back.and_then(|(at, lift)| foot::dry(at, lift, |_| true));
        (self.at, self.ground) = place
            .or_else(|| foot::nearest(LANDING, |_| true))
            .unwrap_or((LANDING, WORLD.stand(LANDING, 0.)));
        let covered =
            cave::below(self.at, self.ground) || WORLD.floor(self.at, SKY) > self.ground + 1.5;
        if covered {
            self.high = ROOF;
        }
        self
    }
    /// Where it comes down, and how high that is.
    pub fn landing(&self) -> (Vec2, f32) {
        (self.at, self.ground)
    }
    /// Share of the height below the cloud that is left.
    pub fn left(&self, lift: f32) -> f32 {
        if self.high == 0. {
            return 0.;
        }
        ((lift - self.ground) / self.high).clamp(0., 1.)
    }
}
/// What a tick leaves of a leap.
pub(super) enum Fall {
    Busy,
    /// On its feet, and does it go on already?
    Shaken(bool),
    Over,
}
/// Is nothing under these feet?
pub fn beside(p: &Actor) -> bool {
    p.lift < 0.3 && TERRAIN.sky(p.at) && TERRAIN.shore(p.at) > HOLD
}
/// How somebody goes over the edge who has this speed of its own and this one from a push.
fn begin(p: &Actor, f: &Fighter) -> Leap {
    let push = p.velocity.length();
    let off = if f.roll > 0 {
        Off::Roll
    } else if push > 1.5 {
        Off::Thrown
    } else if f.sprinting || p.locomotion.length() > 3.6 {
        Off::Run
    } else {
        Off::Tip
    };
    let from = p.at;
    let slope = |d: Vec2| TERRAIN.shore(from + d * 0.25) - TERRAIN.shore(from - d * 0.25);
    let out = vec2(slope(Vec2::X), slope(Vec2::Y)).normalize_or(p.dir);
    let way = match off {
        Off::Roll => f.roll_dir,
        Off::Thrown => p.velocity,
        _ => p.locomotion,
    };
    // Along an edge one still falls away from it.
    let way = way.normalize_or(out);
    let way = (way + out * (0.55 - way.dot(out)).max(0.)).normalize_or(out);
    let far = match off {
        Off::Run => 3.,
        Off::Tip => 0.9,
        Off::Roll => 2.1,
        Off::Thrown | Off::Bell => 2.4,
    };
    // A crack may be narrow.
    let steps = (2..24).map(|i| i as f32 * 0.25);
    let wall = steps
        .into_iter()
        .find(|d| TERRAIN.shore(from + way * *d) < 0.);
    Leap {
        off,
        from,
        way,
        far: wall.map_or(far, |w| far.min(w * 0.6)),
        face: if off == Off::Thrown { p.dir } else { way },
        high: HIGH[usize::from(f.jumps > 0)],
        change: CHANGE[usize::from(wall.is_some())],
        ..Default::default()
    }
    .lands(f.back)
}
/// Lets everybody fall who left the edge. Gives those who can do nothing now.
pub(super) fn leaps(
    s: &mut Snapshot,
    physics: &mut Option<Box<Physics>>,
    pads: &mut [Pad],
) -> Vec<usize> {
    let play = s.play.as_mut().unwrap();
    let mut busy = vec![];
    for (id, (p, f)) in s.actors.iter_mut().zip(&mut play.fighters).enumerate() {
        let Some(leap) = &mut f.leap else {
            if p.kind.living() && f.beast.is_none() && f.mount.is_none() && beside(p) {
                f.leap = Some(begin(p, f));
                f.back = None;
                f.jumps += 1;
                hold(f, p, pads, id);
                if f.doll.take().is_some()
                    && let Some(physics) = physics
                {
                    physics.remove(id);
                }
                busy.push(id);
            }
            continue;
        };
        match leap.step(p, pads.get(id)) {
            Fall::Over => {
                f.leap = None;
                continue;
            }
            Fall::Shaken(goes) => {
                // It has to come to itself before it turns with the cursor.
                if !goes && let Some(pad) = pads.get_mut(id) {
                    pad.aim = p.at + leap.face * 5.;
                }
                continue;
            }
            Fall::Busy => {}
        }
        hold(f, p, pads, id);
        busy.push(id);
    }
    for f in &mut play.fighters {
        if f.tether.is_some_and(|t| busy.contains(&t.target)) {
            f.tether = None;
        }
    }
    for &id in &busy {
        play.fighters[id].tether = None;
        play.land.stray(id);
    }
    busy
}
/// Neither the feet nor the hands nor the cursor move this body now.
fn hold(f: &mut Fighter, p: &mut Actor, pads: &mut [Pad], id: usize) {
    (p.velocity, p.locomotion) = (Vec2::ZERO, Vec2::ZERO);
    f.sprinting = false;
    if let Some(pad) = pads.get_mut(id) {
        pad.move_by(Vec2::ZERO);
        let ahead = f.leap.map_or(p.dir, |l| l.face);
        (pad.aim, pad.ground) = (p.at + ahead * 5., p.at + ahead * 5.);
        f.uproot(p.at, p.lift, pad.action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Part, Server, start::START};

    fn part(at: Vec2) -> Part {
        Part {
            name: format!("At {at}"),
            at,
            dir: Vec2::Y,
            human: 0,
            kit: vec!["A01", "H01"],
            runes: 100,
            skills: Default::default(),
        }
    }
    /// Goes this way from the middle of a piece. Gives the ticks from the edge to the ground.
    fn jump(from: Vec2, way: Vec2, rolls: bool) -> u32 {
        let mut s = Server::river_with(&[part(from), part(START)], |_| false);
        let worth = |s: &Server| {
            let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
            format!("{:?} {:?}", f.gear, f.circles)
        };
        let had = worth(&s);
        let mut left = None;
        for t in 0..1200 {
            let me = &s.snapshot().actors[0];
            let falls = s.snapshot().play.as_ref().unwrap().fighters[0].leap;
            assert!(me.hp >= 100., "{me:?}");
            if falls.is_some_and(|l| !l.below()) {
                left.get_or_insert(t);
                assert_eq!(me.lift, 0.);
            } else if let Some(begin) = left
                && falls.is_none_or(|l| l.down > 0)
                && !TERRAIN.sky(me.at)
            {
                assert_eq!(me.lift, WORLD.stand(me.at, me.lift));
                assert!(me.at.distance(LANDING) < 1., "{}", me.at);
                assert_eq!(worth(&s), had);
                return t - begin;
            }
            let pad = Pad {
                movement: way,
                sprint: true,
                aim: me.at + way * 5.,
                roll: rolls && t % 45 == 30,
                ..Default::default()
            };
            s.play_step([pad, Pad::default()]);
        }
        panic!("nobody fell from {from} toward {way}");
    }
    /// Metres around this place where one can stand on level ground.
    fn open(at: Vec2, most: f32) -> f32 {
        let ground = WORLD.stand(at, 0.);
        let free = |p: Vec2| {
            foot::walkable(p)
                && WORLD.room(p, ground)
                && (WORLD.stand(p, ground) - ground).abs() < 0.3
        };
        let rings = (0..=(most * 2.) as usize).map(|i| i as f32 * 0.5);
        let mut last = 0.;
        for r in rings {
            let n = (r * 10.) as usize + 1;
            if !(0..n).all(|i| {
                let turn = i as f32 * std::f32::consts::TAU / n as f32;
                free(at + Vec2::from_angle(turn) * r)
            }) {
                break;
            }
            last = r;
        }
        last
    }
    #[test]
    fn the_place_of_the_landing_is_open() {
        assert!(open(LANDING, 6.) >= 4.);
    }
    /// Ticks from the ground until one can walk, and until one stands again.
    fn gets_up(goes: bool) -> (u32, u32) {
        let from = TERRAIN.piece("wake").unwrap();
        let mut s = Server::river_with(&[part(from)], |_| false);
        let (mut down, mut walks) = (None, None);
        for t in 0..2000 {
            let me = s.snapshot().actors[0];
            let leap = s.snapshot().play.as_ref().unwrap().fighters[0].leap;
            if leap.is_some_and(|l| l.down > 0) {
                down.get_or_insert(t);
            }
            if let Some(down) = down {
                if me.at.distance(LANDING) > 1.05 {
                    walks.get_or_insert(t - down);
                }
                if leap.is_none() && (walks.is_some() || !goes) {
                    return (walks.unwrap_or(0), t - down);
                }
            }
            let pad = Pad {
                movement: if goes || down.is_none() {
                    Vec2::X
                } else {
                    Vec2::ZERO
                },
                aim: me.at + Vec2::X * 5.,
                ..Default::default()
            };
            s.play_step([pad]);
        }
        panic!("nobody got up");
    }
    #[test]
    fn whoever_walks_on_gets_up_sooner() {
        let (walks, _) = gets_up(true);
        assert!((36..=80).contains(&walks), "{walks}");
        let (_, stands) = gets_up(false);
        assert!((100..=108).contains(&stands), "{stands}");
    }
    #[test]
    fn whoever_leaves_the_edge_lands_unharmed_by_the_village() {
        for name in ["wake", "garden", "works", "ring", "runes", "tower", "rest"] {
            let from = TERRAIN.piece(name).unwrap();
            for i in 0..6 {
                let way = Vec2::from_angle(0.6 + i as f32 * std::f32::consts::TAU / 6.);
                // The fence of the ring stands in all ways but those to the east.
                if name == "ring" && way.x < 0.3 {
                    continue;
                }
                let ticks = jump(from, way, i % 2 == 1);
                assert!((135..=225).contains(&ticks), "{name} {ticks}");
            }
        }
    }
}
