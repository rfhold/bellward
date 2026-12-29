//! What the cursor is on: the first thing that one sees on the line from the eye through it. What
//! the window takes off an open house, see `range/houses.rs`, is not in the way. Through the roof of
//! a closed house one gets to the floor under it.
use crate::{
    build::{
        CELL, Cut, Part, Place, Recipe, STOREY, TOWN,
        plan::{self, Top},
        roof::Roof,
        storey_at,
    },
    draw::{Frame, rand},
    sim::{Actor, Body, Snapshot, Solid},
    terrain::{Cliff, TERRAIN, Tree, cave, to_rim},
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2};

/// Metres that the line goes down in one step.
const PACE: f32 = 0.05;
/// Slopes rise against the line, so a surface this much above a step still counts for it.
const RISE: f32 = 0.12;
/// So much stays of a wall that is drawn low.
const LOW: f32 = 1.;
/// A roof is so thick for a line that comes from above. Under its eaves there is air.
const THICK: f32 = 0.2;
/// Walls and rails reach so far out of the rooms and balconies that they are around.
const EDGE: f32 = 0.4;
/// Nothing low stops the look over a floor at this height, and at the second one only walls and
/// what is as high as they are.
const EYES: f32 = 1.2;
const HEAD: f32 = 1.8;
/// The highest tree.
const CROWN: f32 = 6.4;

/// What the cursor is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub at: Vec2,
    /// Of the ground or the floor there.
    pub height: f32,
    /// A thing or somebody, and how far it reaches around the place. None: it is open ground.
    pub thing: Option<f32>,
    /// In front of a thing, on the side that one sees.
    pub from: Vec2,
    /// The very place that is under the cursor, with its height.
    pub seen: (Vec2, f32),
}
impl Spot {
    pub fn ground(at: Vec2, height: f32) -> Self {
        Self {
            at,
            height,
            thing: None,
            from: at,
            seen: (at, height),
        }
    }
}

/// A wall that is drawn low, or not at all, in metres of the plan.
struct Low {
    at: Vec2,
    along: Vec2,
    half: f32,
    top: f32,
}
/// A building near the line.
struct House<'a> {
    b: &'a Place,
    roofs: Vec<(&'a Roof, &'a Part)>,
    /// The storey into which one looks. All above it is taken off.
    open: Option<usize>,
    low: Vec<Low>,
}
impl<'a> House<'a> {
    fn new(b: &'a Place) -> Self {
        let roof = |part: &'a Part| match &part.recipe {
            Recipe::Roof(roof) => Some((roof, part)),
            _ => None,
        };
        Self {
            b,
            roofs: b.house.parts.iter().filter_map(roof).collect(),
            open: None,
            low: vec![],
        }
    }
    /// Takes off all above a storey, and the upper part of the walls in front of its rooms and of
    /// the player outside.
    fn open(&mut self, storey: usize, eye: Vec3, outside: Option<&Actor>) {
        let (site, parts) = (&self.b.site, &self.b.house.parts);
        let flat = site.turned(eye.xz());
        let mut low = vec![false; parts.len()];
        self.low.clear();
        for (k, part) in parts.iter().enumerate() {
            let (long, half) = match &part.recipe {
                Recipe::Run(run) => {
                    let thick = run.bands.iter().map(|b| b.of().thick);
                    (run.length as f32 / 100., thick.fold(0., f32::max) / 2.)
                }
                Recipe::Corner(corner) => (0., corner.thick as f32 / 200.),
                _ => continue,
            };
            let (at, along) = (part.at.xz(), Vec2::from_angle(-part.turn) * long);
            let hides = |a: &Actor| {
                let from = site.to_plan(a.at);
                [-0.3, 0., 0.3].iter().any(|side| {
                    let line = |y: f32| {
                        let up = ((y - a.lift - 0.5) / eye.y).max(0.);
                        from + flat.perp() * *side + flat * up
                    };
                    let line = [line(part.at.y), line(part.at.y + STOREY)];
                    crosses(line, [at, at + along])
                })
            };
            low[k] = usize::from(part.level) == storey
                && match &part.cut {
                    Cut::Keep => false,
                    Cut::Wall(rooms) => {
                        rooms.iter().any(|way| way.dot(flat) < -0.2) || outside.is_some_and(hides)
                    }
                    Cut::With(walls) => walls.iter().all(|k| low[*k]),
                };
            if low[k] {
                let left = if part.low.is_some() { LOW } else { 0. };
                let top = part.at.y + left;
                self.low.push(Low {
                    at,
                    along,
                    half,
                    top,
                });
            }
        }
        self.open = Some(storey);
    }
    /// How high a wall is here that is drawn low.
    fn low(&self, p: Vec2) -> Option<f32> {
        let p = self.b.site.to_plan(p);
        let here = |w: &&Low| {
            let along = (p - w.at).dot(w.along) / w.along.length_squared().max(1e-6);
            p.distance(w.at + w.along * along.clamp(0., 1.)) < w.half + 0.05
        };
        self.low.iter().find(here).map(|w| w.top)
    }
    /// Whether the window does not show what the house has here.
    fn gone(&self, p: Vec2, h: f32) -> bool {
        let Some(s) = self.open else { return false };
        let covers = || {
            let p = self.b.site.to_plan(p) / CELL;
            let by = EDGE / CELL;
            let around = [(0., 0.), (by, by), (by, -by), (-by, by), (-by, -by)];
            let mut above = self.b.site.plan.storeys.iter().skip(s + 1);
            above.any(|s| {
                let on = |p: Vec2| plan::covers(&s.rooms, p) || plan::covers(&s.decks, p);
                around.iter().any(|&(x, z)| on(p + vec2(x, z)))
            })
        };
        h > (s + 1) as f32 * STOREY && covers() || self.low(p).is_some_and(|top| h > top)
    }
    /// The storey under the roof, or with the room, that this point is in. An open house still has
    /// the roofs over its lower storeys.
    fn closed(&self, p: Vec2, h: f32) -> Option<usize> {
        let place = self.b.site.to_plan(p);
        let roof = self.roofs.iter().find(|(roof, part)| {
            let top = roof.height(place - part.at.xz()).map(|top| part.at.y + top);
            let shown = self.open.is_none_or(|s| usize::from(part.level) <= s);
            shown && top.is_some_and(|top| h < top && h > part.at.y.min(top - THICK))
        });
        roof.map(|(_, part)| usize::from(part.level) - 1)
            .or_else(|| {
                let s = (h / STOREY) as usize;
                let top = self.b.site.plan.storeys.get(s)?.top;
                let room = self.b.inside(p, s) && (top != Top::None || self.b.inside(p, s + 1));
                (room && self.open.is_none()).then_some(s)
            })
    }
    /// The lowest storey that has rooms. Some houses stand on stilts.
    fn first(&self) -> usize {
        let mut storeys = self.b.site.plan.storeys.iter();
        storeys.position(|s| !s.rooms.is_empty()).unwrap_or(0)
    }
    /// Whether a height is that of a floor in this house.
    fn floor(&self, p: Vec2, h: f32) -> bool {
        let storey = ((h - 0.1) / STOREY).round();
        storey >= 0.
            && (h - 0.1 - storey * STOREY).abs() < 0.02
            && self.b.inside(p, storey as usize)
    }
}
fn crosses([a, b]: [Vec2; 2], [c, d]: [Vec2; 2]) -> bool {
    let side = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    side(a, b, c) * side(a, b, d) < 0. && side(c, d, a) * side(c, d, b) < 0.
}

/// `feet`: whether they get to a surface of this height at this place. `bodies`: also people,
/// animals, trees and rocks count. Else it is the ground behind them.
pub(super) fn under(
    frame: &Frame,
    cursor: Vec2,
    state: &Snapshot,
    feet: &dyn Fn(Vec2, f32) -> bool,
    bodies: bool,
) -> Spot {
    let (cam, me) = (&frame.cam, state.self_of(state.you()));
    let foot = cam.mouse(cursor, 0.);
    let lean = cam.mouse(cursor, 1.) - foot;
    let on = |h: f32| foot + lean * h;
    let toward = lean.normalize_or_zero();
    // Metres from a place to the shadow of the line.
    let aside = |p: Vec2| {
        let along = (p - foot).dot(lean) / lean.length_squared().max(1e-6);
        p.distance(on(along.clamp(cave::FLOOR - cave::DROP, 30.)))
    };
    let mut around: Vec<(&Actor, [f32; 4])> = vec![];
    if bodies {
        let there = |(i, a): &(usize, &Actor)| {
            let near = aside(a.at) < 3. && a.hp > 0. && a.kind != Body::Gone;
            near && !frame.covered(a.at, a.lift)
                && !state
                    .play
                    .as_ref()
                    .and_then(|p| p.fighters.get(*i))
                    .and_then(|f| f.beast.as_ref())
                    .is_some_and(|b| b.buried())
        };
        let all = state
            .actors
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != state.you())
            .filter(there);
        around.extend(all.map(|(i, a)| (a, crown(frame, a, i))));
    }
    let somebody = |h: f32| {
        let mut all = around.iter();
        let hit = all.find(|(a, crown)| holds(a, crown, on(h), h));
        hit.map(|(a, _)| body(a))
    };
    let Some(solid) = state.solid() else {
        let steps = (0..(CROWN / PACE) as i32).rev();
        let hit = steps.map(|k| k as f32 * PACE).find_map(somebody);
        return hit.unwrap_or(Spot::ground(foot, 0.));
    };
    if cave::below(me.at, me.lift) {
        for k in (((cave::FLOOR - cave::DROP) / PACE) as i32..=(2. / PACE) as i32).rev() {
            let h = k as f32 * PACE;
            if let Some(hit) = somebody(h) {
                return hit;
            }
            let at = on(h);
            if let Some(y) = cave::ramp(at).filter(|y| h <= *y) {
                return Spot::ground(at, y);
            }
            let y = cave::ground(at, h.min(me.lift) + 0.5);
            if h <= y && cave::PLAN.under(at) && feet(at, y) {
                return Spot::ground(at, y);
            }
        }
        return Spot::ground(on(cave::FLOOR), cave::FLOOR);
    }
    // The storey that open houses show.
    let shown = usize::from(
        frame
            .open
            .map_or(storey_at(TERRAIN.over(me.at, me.lift)), |o| o.1),
    );
    let mut near: Vec<House> = vec![];
    let touches = |b: &Place| b.is_building() && aside(b.middle()) < b.reach;
    for (i, b) in TOWN.iter().enumerate().filter(|(_, b)| touches(b)) {
        let mut house = House::new(b);
        let mine = frame.open.is_some_and(|o| o.0 == i);
        if mine || frame.cut.iter().any(|c| c.0 == i) {
            house.open(shown, cam.eye, (!mine).then_some(me));
        }
        near.push(house);
    }
    let touches = |c: &&Cliff| {
        let middle = c.rim.iter().sum::<Vec2>() / c.rim.len() as f32;
        let far = (c.rim.iter()).map(|p| p.distance(middle));
        aside(middle) < far.fold(0., f32::max)
    };
    let cliffs: Vec<&Cliff> = TERRAIN.cliffs.iter().filter(touches).collect();
    let top = (near.iter().map(|n| n.b.tall))
        .chain(cliffs.iter().map(|c| c.height + CROWN))
        .fold(CROWN, f32::max);
    let beside = |near: &[House], at: Vec2, h: f32, out: Vec2| {
        let (from, height) = free(solid, near, (at, h), out, me.at, feet);
        Spot {
            at,
            height,
            thing: Some(0.),
            from,
            seen: (at, h),
        }
    };
    // The house whose roof the line went through, and the last place in it.
    let mut through: Option<(usize, Option<Vec2>)> = None;
    for k in (0..(top / PACE).ceil() as i32).rev() {
        let (low, high) = (k as f32 * PACE, (k + 1) as f32 * PACE);
        let h = (low + high) * 0.5;
        let p = on(h);
        if through.is_none() {
            let mut all = near.iter().enumerate();
            if let Some((i, s)) = all.find_map(|(i, n)| Some((i, n.closed(p, h)?))) {
                let s = s.min(shown.max(near[i].first()));
                near[i].open(s, cam.eye, None);
                through = Some((i, None));
                // Over the far eave there is no more of the house to come.
                let mut line = (-20..=20).map(|k| p + toward * (k as f32 * PACE));
                let first = line.find(|&p| near[i].b.inside(p, s));
                if let Some(at) = first.filter(|at| (*at - p).dot(toward) > 0.) {
                    return beside(&near, at, s as f32 * STOREY + 0.5, toward);
                }
            } else if let Some(body) = somebody(h) {
                return body;
            }
        }
        if let Some((i, last)) = &mut through {
            let s = near[*i].open.unwrap_or(0);
            if near[*i].b.inside(p, s) {
                *last = Some(p);
            } else if let Some(last) = *last {
                // Out over the far wall. The roof hides all that is behind it.
                return beside(&near, last, s as f32 * STOREY + 0.5, toward);
            }
        }
        let cliff = cliffs.iter().find(|c| to_rim(&c.rim, p) > 0.);
        let cliff = cliff.map(|c| c.height).filter(|&s| s >= low);
        if low > 0.1 && cliff.is_none() && solid.bare(p) && TERRAIN.soil(p).height < low {
            continue;
        }
        let gone = |p: Vec2, h: f32| near.iter().any(|n| n.gone(p, h));
        // Not the top of a wall or a table. One stands beside those.
        let open = |s: f32| solid.ray(p, toward, 1e-3, s - 0.02).is_none();
        let floor = |s: f32| near.iter().any(|n| n.floor(p, s)) || feet(p, s);
        let ground = (solid.surfaces(p).into_iter())
            .filter(|&s| s >= low && !gone(p, s) && (s < 0.1 || open(s) && floor(s)))
            .chain(cliff)
            .filter(|&s| s < high + RISE)
            .reduce(f32::max);
        if let Some(s) = ground {
            // Under a counter there is no room, and some corners of closed houses have no door.
            let room = solid.ray(on(s), toward, 1e-3, s + EYES).is_none();
            if !room || through.is_some() && !feet(on(s), s) {
                return beside(&near, on(s), s + 0.05, toward);
            }
            return Spot::ground(on(s), s);
        }
        let Some((t, out)) = solid.ray(on(high), -toward, PACE * lean.length(), h) else {
            continue;
        };
        let hit = on(high) - toward * t;
        if !gone(hit, h) {
            // Over a low wall one sees both sides, so it is the one on which the player is.
            let low = near.iter().any(|n| n.low(hit).is_some());
            let behind = low && (me.at - hit).dot(out) < 0.;
            return beside(&near, hit, h, if behind { -out } else { out });
        }
    }
    if let Some(y) = cave::ramp(foot) {
        let mut seen = Spot::ground(foot, y);
        for k in 1..=(-cave::FLOOR / PACE) as i32 {
            let h = -PACE * k as f32;
            let p = on(h);
            let Some(y) = cave::ramp(p) else { break };
            seen = Spot::ground(p, y);
            if h <= y {
                break;
            }
        }
        return seen;
    }
    Spot::ground(foot, 0.)
}
/// First living body under the pointer, including one above the ground.
pub fn pointed(frame: &Frame, cursor: Vec2, state: &Snapshot) -> Option<usize> {
    let me = state.you();
    let aim = |h| frame.cam.mouse(cursor, h);
    let (foot, lean) = (aim(0.), aim(1.) - aim(0.));
    let hit = |(i, a): (usize, &Actor)| {
        if i == me || !a.kind.living() || a.hp <= 0. || frame.covered(a.at, a.lift) {
            return None;
        }
        let tall = a.kind.beast().map_or(1.85, |b| b.model().shoulder * 1.5);
        let h = (a.at - foot).dot(lean) / lean.length_squared().max(1e-6);
        let h = h.clamp(a.lift, a.lift + tall);
        let at = foot + lean * h;
        let d = at.distance(a.closest(at));
        (d < a.radius().max(0.36) + 0.12).then_some((i, h, d))
    };
    state.actors[..state.play.as_ref()?.fighters.len()]
        .iter()
        .enumerate()
        .filter_map(hit)
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.2.total_cmp(&a.2)))
        .map(|(i, ..)| i)
}
fn body(a: &Actor) -> Spot {
    Spot {
        at: a.at,
        height: a.lift,
        thing: Some(a.radius()),
        from: a.at,
        seen: (a.at, a.lift),
    }
}
/// The closest free place beside a wall or a piece of furniture that the line meets at this height,
/// and the height of the floor there. `out` leads out of a wall on the side that one wants.
fn free(
    solid: &Solid,
    near: &[House],
    (at, h): (Vec2, f32),
    out: Vec2,
    me: Vec2,
    feet: &dyn Fn(Vec2, f32) -> bool,
) -> (Vec2, f32) {
    let storey = (h / STOREY) as usize;
    let room = |p: Vec2| near.iter().position(|n| n.b.inside(p, storey));
    let head = storey as f32 * STOREY + HEAD;
    let from = at + out * 0.02;
    // The line can also come down inside a wall.
    let wall = [from, at - out * 0.03]
        .iter()
        .any(|&p| solid.ray(p, out, 1e-3, head).is_some());
    // Of a table one wants the own side.
    let way = if wall {
        out
    } else {
        (me - at).normalize_or(out)
    };
    let side = way.perp() * 1f32.copysign((me - at).dot(way.perp()));
    let ways = [way, way + side, way - side, side, -side].map(Vec2::normalize);
    // Not through the wall behind a table.
    let fair = |(way, p): &(Vec2, Vec2)| {
        let open = || solid.ray(from, *way, from.distance(*p), head).is_none();
        if wall {
            way.dot(out) > -0.1
        } else {
            room(*p) == room(at) && open()
        }
    };
    let all = (0..60).flat_map(|k| ways.map(|way| (way, from + way * (0.05 * k as f32))));
    let floor = |(_, p): (Vec2, Vec2)| (p, solid.floor(p, h));
    let clear = |&(p, floor): &(Vec2, f32)| solid.ray(p, way, 1e-3, floor + EYES).is_none();
    // The steps of a furnace are no place to stand on, so it is rather the ground before them.
    let ground = |place: &(Vec2, f32)| clear(place) && feet(place.0, place.1);
    let mut fair = all.clone().filter(fair).map(floor);
    let place = fair.clone().find(ground);
    // A store that is full to its walls has none inside.
    let place = place.or_else(|| all.map(floor).find(ground));
    place.or_else(|| fair.find(clear)).unwrap_or((at, h))
}
/// From which height to which a tree has leaves, and how far they reach at both.
fn crown(frame: &Frame, a: &Actor, i: usize) -> [f32; 4] {
    if a.kind != Body::Post {
        return [0.; 4];
    }
    // The height of each one, as `world/landscape.rs` draws it.
    let (habit, key) = (frame.habit(a.at), i * 37);
    let scale = (0.86 + rand(key) * 0.28 + 0.18 * rand(key + 191)) * habit.tall;
    let up = |y: f32| 1.31 + (y - 0.71) * scale;
    match habit.tree {
        Tree::Pine => [up(1.4), up(3.7), 1.1, 0.2],
        Tree::Oak => [up(2.15) - 0.5, up(4.05) + 0.4, 1.8, 0.6],
        Tree::Gold => [up(1.95) - 0.4, up(3.9) + 0.3, 1.1, 0.4],
        Tree::Fruit => [up(2.45) - 0.4, up(3.55) + 0.4, 1.1, 0.6],
    }
}
/// Whether a point at this height is in somebody, a tree or a rock, about as they are drawn.
fn holds(a: &Actor, crown: &[f32; 4], p: Vec2, h: f32) -> bool {
    let h = h - a.lift;
    // From one height to another, with the reach at both.
    let round = |[low, high, wide, narrow]: [f32; 4], off: f32| {
        h > low && h < high && off < wide + (narrow - wide) * (h - low) / (high - low)
    };
    let off = p.distance(a.at);
    match a.kind {
        Body::Person => round([0., 1.8, 0.42, 0.3], off),
        Body::Beast(b) => {
            let m = b.model();
            let high = m.shoulder * 1.3;
            round([0., high, m.radius, m.radius], p.distance(a.closest(p)))
        }
        Body::Rock => round([0., 1.2, 1., 0.5], off),
        Body::Post => round([0., crown[0], 0.36, 0.25], off) || round(*crown, off),
        Body::Gone => false,
    }
}
