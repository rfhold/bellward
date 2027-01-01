//! What the keys do with a mob, whether its brain, a script or a player presses them.
use super::{
    Beast, Wing,
    ground::{Ground, open, sky},
    model::Clip,
    moves::{Button, Way, What},
    pose::{Animal, Place, Press},
};
use crate::sim::{
    Actor, Balance, Body, Command, DT, Spell,
    ails::Ail,
    land::{self, Land},
    play::{Action, Fighter, Pad},
    rules::{Event, Refusal},
};
use glam::Vec2;

/// Depth against the shoulder height from which an animal swims and does nothing else.
const SWIMS: f32 = 0.7;
/// Depth of the water that hides a whole body.
const DEEP: f32 = 1.7;
/// Metres to a tree that holds a thread.
const BOUGH: f32 = 3.;
/// Seconds of its pace that a hop goes on along the ground.
const GLIDES: f32 = 0.145;

/// Share of its pace that somebody keeps who goes backwards with their face to a foe.
const BACKWARDS: f32 = 0.7;

impl Pad {
    /// The key for a mob that is down. Whoever knows only the keys of people has the left one for
    /// every weapon, the right one for a shield and Space for a roll.
    fn button(&self) -> Option<Button> {
        self.press.or(match self.action {
            _ if self.roll => Some(Button::Space),
            None | Some(Action::Cast(_)) => None,
            Some(Action::Block) => Some(Button::Right),
            Some(_) => Some(Button::Left),
        })
    }
}
/// So many ticks ahead the dragon looks for a wall. She needs the last one to stop.
const BRAKES: [f32; 5] = [3., 6., 9., 12., 15.];
fn roofed(at: Vec2, land: &Land) -> bool {
    land.solid.is_some() && !sky(at)
}
/// Whether a ceiling or a tree is over this place and holds a thread. A tree also has to hold one
/// `spare` metres further off.
pub(super) fn bough(at: Vec2, spare: f32, land: &Land, actors: &[Actor]) -> bool {
    let near = land::around(Some(land), actors.len(), at, at, BOUGH);
    let tree = |t: &Actor| t.kind == Body::Post && t.hp > 0. && t.at.distance(at) < BOUGH - spare;
    roofed(at, land) || near.into_iter().any(|j| tree(&actors[j]))
}
/// Whether the place allows it to go there.
pub(super) fn leads(to: Place, p: &Actor, depth: f32, land: &Land, actors: &[Actor]) -> bool {
    match to {
        Place::Ground => true,
        Place::Air => p.lift >= 0. && depth == 0. && !roofed(p.at, land),
        Place::Under => depth > DEEP,
        Place::Sand => {
            depth == 0.
                && !roofed(p.at, land)
                && (land.solid.is_none()
                    || open(p.at) && crate::terrain::TERRAIN.soil(p.at).sand > 0.5)
        }
        Place::Thread => {
            depth == 0.
                && (p.kind == Body::Beast(super::Beast::SpiderQueen)
                    || p.lift < -1.75
                    || bough(p.at, 0., land, actors))
        }
    }
}
/// Reads a pad for a mob and keeps only what its body can do. It has no hands, so everything about
/// items, spells and rings is left out without a word.
pub(crate) fn drive(
    p: &mut Actor,
    f: &mut Fighter,
    pad: &mut Pad,
    n: &Balance,
    land: &Land,
    actors: &[Actor],
) -> Command {
    let wild = super::Beast::wild(f);
    let mut b = f.beast.take().unwrap();
    let (row, m) = (b.kind.row(), b.model());
    let swimmer = m.has(Clip::Swimming);
    let deep = f.depth > m.shoulder * SWIMS && !swimmer;
    if f.stagger > 0 {
        pad.press = None;
        pad.action = None;
        pad.roll = false;
        pad.sprint = false;
        pad.movement *= crate::sim::rules::STAGGER_PACE;
        if b.dazed {
            (pad.movement, pad.aim) = (Vec2::ZERO, p.at + p.dir);
        }
    } else if b.dazed {
        b.comes_to();
    }
    if b.squares(wild) && pad.movement.length() > 0.1 && b.recovered() {
        b.steps_out(p, f.depth);
    }
    let (press, eat) = (pad.button(), pad.pickup);
    let fresh = press != b.down.key;
    if fresh {
        b.down = Press {
            key: press,
            ..Default::default()
        };
    }
    b.mark = pad.aim;
    b.rests.iter_mut().for_each(|r| *r = r.saturating_sub(1));
    *pad = Pad {
        aim: pad.aim,
        ground: pad.ground,
        movement: pad.movement.clamp_length_max(1.),
        sprint: pad.sprint,
        ..Default::default()
    };
    let enabled = p.hp > 0. && f.doll.is_none() && f.frozen == 0.;
    if !enabled {
        pad.movement = Vec2::ZERO;
        b.eating = false;
        p.locomotion = Vec2::ZERO;
        if f.doll.is_some() {
            p.velocity = Vec2::ZERO;
        }
        f.beast = Some(b);
        return Command::idle(Spell::Beam, pad.aim);
    }
    let held = f.ails.has(Ail::Hold);
    if held {
        if fresh && press == Some(Button::Space) {
            f.ails.pull();
            // That is all that this press does.
            (b.down.served, b.down.spent) = (true, true);
        }
        pad.movement = Vec2::ZERO;
    }
    let mut told = None;
    // It is no longer over ground on which it could land. A key that is still down tries it again.
    if let Some(i) = b.next.filter(|_| !Animal::lands(p, land.solid)) {
        b.next = None;
        b.down.served &= press != Some(row.moves[i].button);
        told = Some(Refusal::Nowhere(Place::Ground));
    }
    let behind = (pad.aim - p.at).dot(p.dir) < 0.;
    // The next blow of a string begins before the last one is over.
    let links = fresh && b.links();
    let ready =
        (links || b.free() && b.rest == 0) && (!deep || b.place == Place::Sand) && b.next.is_none();
    let number = press.and_then(|key| b.kind.on(key, behind, b.place));
    let number = number.map(|i| if links { b.kind.strings(i) } else { i });
    let number = number.filter(|i| !links || matches!(row.moves[*i].what, What::Blow(_)));
    let number = number.filter(|i| f.holds(&row.moves[*i]));
    if let Some(number) = number.filter(|_| ready)
        && b.rests[number] == 0
    {
        let what = row.moves[number].what;
        let jumps = match what {
            What::Leap
            | What::Hop(_)
            | What::Go(_)
            | What::Boss(super::Boss::Charge | super::Boss::Mist)
            | What::Wing(Wing::Step)
            | What::Hoof(super::Hoof::Climb | super::Hoof::Charge | super::Hoof::Burst) => true,
            What::Upright(u) => u.step(&b).is_some(),
            What::Blow(blow) => blow.far > 0.,
            _ => false,
        };
        // A key that stays down waits until its move can begin. Then it strikes again and again,
        // and does everything else once.
        let blow = matches!(what, What::Blow(_));
        let wanted = !b.down.served || blow && !b.down.spent;
        // Where the place does not let it go.
        let barred = match what {
            // From the air everything ends on the ground.
            _ if b.place == Place::Air => (!Animal::lands(p, land.solid)).then_some(Place::Ground),
            _ if b.kind == Beast::Owl && row.moves[number].clip == Clip::Dive => {
                (!leads(Place::Air, p, f.depth, land, actors) || !Animal::lands(p, land.solid))
                    .then_some(Place::Air)
            }
            What::Go(to) => (!leads(to, p, f.depth, land, actors)).then_some(to),
            What::Blow(_) if b.kind == Beast::Scorpion && row.moves[number].clip == Clip::Dash => {
                (!leads(Place::Sand, p, f.depth, land, actors)).then_some(Place::Sand)
            }
            _ => None,
        };
        if matches!(what, What::Wing(Wing::Guard)) && f.broken {
            told = Some(Refusal::Guard);
        } else if let Some(to) = barred {
            told = told.or(Some(Refusal::Nowhere(to)).filter(|_| wanted));
        } else if wanted && !(held && jumps) {
            let might = n.animal(b.kind).moves[number];
            if might.stamina == 0. || f.exert(might.stamina, n) {
                b.down.served = true;
                b.down.spent |= !blow;
                b.rests[number] = might.rest;
                b.back |= b.place == Place::Under;
                if b.kind == Beast::Owl && row.moves[number].clip == Clip::Dive {
                    // From the ground it first flies up to the start of the dive.
                    b.place = Place::Air;
                    b.next = Some(number);
                } else if b.place == Place::Air {
                    // First it comes down as far as the clip begins.
                    b.next = Some(number);
                } else if let What::Go(Place::Thread) = what {
                    (b.place, b.eating) = (Place::Thread, false);
                } else if links {
                    b.strings(p, f.depth, number);
                } else {
                    b.start(number, p.lift);
                }
                f.roll_dir = p.dir;
                f.enter = match what {
                    What::Leap => p.locomotion.dot(p.dir).max(row.paces[1]),
                    _ => 0.,
                };
            } else {
                told = Some(Refusal::Tired);
            }
        }
    }
    // The key that took it under brings it up again.
    let under = |i: usize| matches!(row.moves[i].what, What::Go(Place::Under));
    if b.place == Place::Under && !b.down.served && b.free() {
        let mut dives = (0..row.moves.len()).filter(|i| under(*i));
        if dives.any(|i| Some(row.moves[i].button) == press) {
            (b.back, b.down.served, b.down.spent) = (true, true, true);
        }
    }
    if let Some(act) = &mut b.act {
        act.held &= press.is_some() && act.key == press;
        // Another round of a clip that goes on costs the same again, and that before it begins.
        let cost = (act.number).map_or(0., |i| n.animal(b.kind).moves[i].stamina);
        let ends = m.hold(act.clip).is_some_and(|h| act.time + DT >= h[1]);
        if act.held && ends && act.paid == act.rounds {
            act.paid += 1;
            if cost > 0. && !f.exert(cost, n) {
                act.held = false;
                told = Some(Refusal::Tired);
            }
        }
    }
    if let Some(act) = b
        .act
        .filter(|a| b.grip.is_some() && a.held && a.clip != Clip::Roll)
        && let Some((roll, after)) = b.kind.follows_up().filter(|_| act.clip != Clip::Sting)
        && (m.hits(act.clip).first()).is_none_or(|hit| act.time > hit + after)
    {
        let cost = n.animal(b.kind).moves[roll].stamina;
        if cost == 0. || f.exert(cost, n) {
            b.pass(p, f.depth, roll);
        } else {
            b.act.as_mut().unwrap().held = false;
            told = Some(Refusal::Tired);
        }
    }
    if let Some(why) = told.filter(|_| !b.down.told) {
        b.down.told = true;
        f.events.push(Event::Refused(why));
    }
    if let (Some(act), Some(now)) = (b.act, b.current()) {
        let [up, down] = m.air(act.clip);
        match now.what {
            What::Hoof(_) => {
                if wild {
                    b.measures(pad.aim.distance(p.at));
                }
                if let Some(speed) = b.hoof_speed(p, pad.aim, land.solid) {
                    (f.roll_dir, f.enter) = (p.dir, if held { 0. } else { speed * f.ails.pace() });
                }
            }
            What::Wing(Wing::Step) => {
                if act.time == 0. {
                    let left = -p.dir.perp();
                    f.roll_dir = if pad.movement.dot(left) < 0. {
                        -left
                    } else {
                        left
                    };
                }
                let len = m.length(act.clip);
                let phase = std::f32::consts::PI * act.time / len;
                f.enter = if held { 0. } else { 3. * phase.sin() / len };
            }
            What::Hop(far) => {
                let aloft = (up..down).contains(&act.time) && !held;
                f.roll_dir = -p.dir;
                // It slides on a little once its feet are down.
                f.enter = if aloft {
                    far / (down - up + GLIDES)
                } else {
                    0.
                };
            }
            What::Boss(_) if b.boss_rush() => {
                f.enter = if held {
                    0.
                } else if act.clip == Clip::Charge {
                    7.066
                } else {
                    10.
                };
            }
            What::Blow(blow) if blow.far > 0. => {
                let hit = m.hits(act.clip)[0].min(down);
                let steers = blow.runs() && b.settles().is_some_and(|t| act.time < t);
                if act.time <= up {
                    // It jumps at what it aims at, and is there when it strikes.
                    let to = pad.aim - p.at;
                    let (way, gap) = if blow.way == Way::Round {
                        (to.normalize_or(p.dir), to.length().min(blow.far))
                    } else {
                        // Whoever goes round it drifts off a little while it comes.
                        let spare = if b.kind.strong() { 0.5 } else { -0.25 };
                        let past =
                            m.tip(act.clip).unwrap_or(m.reach[1]) + blow.reach * spare - blow.step;
                        let least = if b.kind == Beast::Owl {
                            0.
                        } else {
                            blow.far * 0.3
                        };
                        let gap = (to.length() - past).clamp(least, blow.far);
                        (p.dir, gap)
                    };
                    (f.roll_dir, f.enter) = (way, gap / (hit - up));
                } else if steers {
                    f.roll_dir = p.dir;
                    if wild && blow.hunts(b.kind) {
                        let past = m.tip(act.clip).unwrap_or(m.reach[1]) - blow.step;
                        let gap = (pad.aim.distance(p.at) - past).max(0.);
                        let most = blow.far / (hit - up);
                        f.enter = (gap / (hit - act.time).max(DT)).min(most);
                    }
                } else if act.time > hit {
                    f.enter *= 0.8;
                }
            }
            What::Blow(blow) if let Some([from, hit]) = b.snaps(wild) => {
                // Well into its reach, for whoever backs away.
                let past = m.tip(act.clip).unwrap_or(m.reach[1]) + blow.reach * 0.1;
                let gap = (pad.aim.distance(p.at) - past).max(0.);
                let left = (hit - act.time).max(DT);
                (f.roll_dir, f.enter) = (
                    p.dir,
                    (gap / left).min(b.stride(wild).unwrap_or(0.) / (hit - from)),
                );
            }
            // It gathers way while it rises.
            What::Go(Place::Air) => {
                let gone = ((act.time - up) / (down - up)).clamp(0., 1.);
                let pace = row.flies.map_or(0., |w| w.pace);
                (f.roll_dir, f.enter) = (p.dir, pace * 0.7 * gone * pad.movement.length());
            }
            // It comes in the way it flew, and slower and slower.
            _ if act.clip == Clip::Landing && act.time == 0. => {
                let way = p.locomotion;
                (f.roll_dir, f.enter) = (way.normalize_or(p.dir), way.length());
            }
            _ if act.clip == Clip::Landing => f.enter *= 0.94,
            _ => {}
        }
        // What comes down stays over ground on which it can stand.
        let ahead = p.at + f.roll_dir * f.enter * DT * 3.;
        if b.place == Place::Air && land.solid.is_some() && !open(ahead) {
            f.enter = 0.;
        }
        // The dragon stops before a wall and a rock, on her way up and on her way down.
        if b.kind == super::Beast::Dragon
            && (b.place == Place::Air || act.clip == Clip::TakeOff)
            && let Some(s) = land.solid
        {
            let lands = |q: Vec2| s.room(q, s.stand(q, b.base));
            let left = m.hits(act.clip).first().map_or(0., |t| t - act.time);
            let dives = act.clip == Clip::Dive && left > 0.;
            if dives {
                // She goes over what is lower, and comes down on the last place with room.
                let far = f.roll_dir * f.enter * left;
                let mut share = (0..=8).rev().map(|i| i as f32 / 8.);
                f.enter *= share.find(|i| lands(p.at + far * *i)).unwrap_or(1.);
            }
            let high = b.base + row.flies.map_or(0., |w| w.height);
            let fits = |q: Vec2| match act.clip {
                Clip::TakeOff => s.room(q, p.lift),
                _ if dives => s.room(q, high),
                _ => lands(q),
            };
            // From full speed she needs more than a metre until she stands.
            let way = f.roll_dir * f.enter * DT;
            if fits(p.at) && BRAKES.iter().any(|t| !fits(p.at + way * *t)) {
                f.enter = 0.;
            }
        }
        // No blow and no mist carries it up the stairs of its own house.
        if wild && Ground::of(b.kind, land).strays(ahead, p.lift) {
            f.enter = 0.;
        }
    }
    let grounded = b.place == Place::Ground && !deep;
    if eat && b.free() && grounded {
        b.eating = !b.eating;
    }
    b.eating &= pad.movement == Vec2::ZERO && grounded && f.depth == 0.;
    // The body goes where it faces, so it slows down to turn.
    if b.place == Place::Sand {
        pad.movement = Vec2::ZERO;
    }
    // The crab's clips travel along local +X. On the other side they play backwards.
    let mut travel = p.dir;
    if b.kind == super::Beast::Crab {
        let left = -p.dir.perp();
        let side = if pad.movement.dot(left) < 0. { -1. } else { 1. };
        travel = left * side;
        pad.movement = pad.movement.perp() * side;
    }
    let facing = pad.movement.normalize_or_zero().dot(p.dir);
    let squares = b.squares(wild);
    if squares {
        travel = pad.movement.normalize_or(p.dir);
    }
    let slowest = if b.place == Place::Air { 0.35 } else { 0. };
    let share = if squares {
        // Nobody is as quick backwards.
        BACKWARDS + (1. - BACKWARDS) * (facing + 1.) * 0.5
    } else {
        (facing * 1.5 - 0.5).clamp(slowest, 1.)
    };
    let mut share = pad.movement.length() * share;
    if !swimmer {
        share *= 1. - 0.54 * (f.depth / m.shoulder).min(1.);
    }
    if !b.free() && !b.leaping() {
        share = 0.;
    }
    // Haste takes the same as from people. Wings and threads know none.
    f.spent &= pad.sprint;
    let runs = matches!(b.place, Place::Ground | Place::Under);
    let hastes = pad.sprint && !deep && share > 0. && runs;
    f.sprinting = hastes && !f.spent && !f.tired;
    if f.sprinting && !f.run(n) {
        (f.sprinting, f.spent) = (false, true);
    }
    f.beast = Some(b);
    Command {
        movement: travel * share * f.ails.pace(),
        aim: pad.aim,
        spell: Spell::Beam,
        pressed: false,
        sprint: f.sprinting,
    }
}
/// Reads a pad for a mob that is built like a person, and keeps what its table names and its hands
/// hold. The rules for people do the rest.
pub(crate) fn wield(p: &Actor, f: &Fighter, pad: &mut Pad) {
    let Some(b) = &f.beast else { return };
    let row = b.kind.row();
    let arm = |key: Button| {
        let mut all = row.moves.iter().filter(|m| m.button == key);
        all.find_map(|m| match m.what {
            What::Arm(action) => f.hand_for(action, false).map(|_| action),
            _ => None,
        })
    };
    // It turns in its own time.
    let to = pad.aim - p.at;
    let was = f.aim.normalize_or(p.dir);
    let most = row.turn * DT;
    let turn = was.angle_to(to.normalize_or(was)).clamp(-most, most);
    // Until it stands it does nothing else.
    let key = pad.button();
    let stands = f.recovery == 0;
    *pad = Pad {
        aim: p.at + Vec2::from_angle(turn).rotate(was) * to.length().max(0.1),
        ground: pad.ground,
        movement: if stands {
            pad.movement.clamp_length_max(1.)
        } else {
            Vec2::ZERO
        },
        sprint: pad.sprint,
        action: key.filter(|_| stands).and_then(arm),
        // That only tears at what holds it.
        roll: key == Some(Button::Space) && f.ails.has(Ail::Hold),
        ..Default::default()
    };
}
