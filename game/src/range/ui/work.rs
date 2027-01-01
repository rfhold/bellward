//! What stands at a tree, a rock, a plant or a station within reach, and how far the work there is.
use super::{atlas::Icon, page::*};
use crate::{grounds::Session, keys::Act};
use bellward_effects::{
    Range,
    bots::{bonds, spots::a_tool},
    sim::{
        BENCHES, Fighter, Making, Refusal, Sort, Spot, Station, bell,
        items::ITEMS,
        teleport::{self, CIRCLES, Travel},
        trade,
    },
};
use bevy::math::{Vec2, Vec3};

/// The color of work that goes on.
const WORK: u32 = 0x8a9a6c;
/// Metres from the ground to the bar over the head of somebody who stands.
const HEAD: f32 = 2.3;

/// Metres from the ground to the progress over a spot.
fn high(sort: Sort) -> f32 {
    match sort {
        _ if sort.tree() => 2.5,
        _ if sort.rock() => 1.8,
        _ => 1.2,
    }
}
/// Name and tool of the spot that one could work, or what is missing for it.
pub fn label(o: &mut Page, p: &Session, g: &Range, f: &Fighter) {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    // Who fights does not want to read about trees.
    if p.queued.is_some() || f.gesture.action.is_some_and(|a| !a.tool()) {
        return;
    }
    if let Some(bench) = play.bench(&s.actors[s.you()]) {
        return station(o, p, g, bench);
    }
    let me = &s.actors[s.you()];
    if p.store.is_some() || p.shop.is_some() || p.stake.is_some() {
        return;
    }
    if let Some(chest) = trade::chest(me.at, me.lift) {
        let at = project(
            &g.frame.uniforms,
            Vec2::new(o.w, o.h),
            Vec3::new(chest.x, 2.2, chest.y),
        );
        let key = p.keys.name(Act::Use).unwrap_or_else(|| "Use".into());
        o.rimmed(at.x, at.y, &format!("{key}: open your chest"), SMALL, CREAM);
        return;
    }
    if let Some(pupil) = f.pupil
        && bell::at_bell(me.at, me.lift)
    {
        let at = project(
            &g.frame.uniforms,
            Vec2::new(o.w, o.h),
            Vec3::new(bell::BELL.x, 3.4, bell::BELL.y),
        );
        let key = p.keys.name(Act::Use).unwrap_or_else(|| "Use".into());
        let text = match pupil.left().count() {
            0 => format!("{key}: ring the bell"),
            1 => "The bell waits for 1 more lesson".into(),
            n => format!("The bell waits for {n} more lessons"),
        };
        o.rimmed(at.x, at.y, &text, SMALL, CREAM);
        return;
    }
    if super::shop::label(o, p, g) || super::stake::label(o, p, g) {
        return;
    }
    if let Some(t) = f
        .gathering
        .map(|g| g.target)
        .or_else(|| play.harvest(s.you(), &s.actors, None))
        && (t.can(f) || play.spot(s.you(), &s.actors).is_none())
    {
        let at = project(
            &g.frame.uniforms,
            Vec2::new(o.w, o.h),
            Vec3::new(t.at.x, t.lift + 1.7, t.at.y),
        );
        if let Some(g) = f.gathering {
            bar(o, at, t.name(), g.age as f32 / g.span as f32, WORK);
        } else {
            let key = p.keys.name(Act::Use).unwrap_or_else(|| "Use".into());
            let label = if !t.can(f) {
                "Equip a Fishing rod".into()
            } else if t.cow.is_some() {
                format!("Hold {key} to milk")
            } else {
                format!("Hold {key} to fish: {}", t.name())
            };
            o.rimmed(at.x, at.y, &label, SMALL, CREAM);
        }
        return;
    }
    let Some(spot) = play.spot(s.you(), &s.actors) else {
        return;
    };
    let Some((sort, at)) = play.spot_at(spot, &s.actors) else {
        return;
    };
    let n = s.balance();
    let work = n.work(sort);
    let skill = format!("{} {}", work.skill.name(), work.level);
    let (tone, lines) = match f.means(sort, &n) {
        Err(Refusal::Level(_)) => (MUTED, vec![(format!("Needs {skill}"), BAD)]),
        Err(_) => {
            let need = format!("Needs {}", a_tool(work.tool.unwrap_or(0)));
            (CREAM, vec![(skill, MUTED), (need, BAD)])
        }
        Ok(from_belt) => {
            let name = f.tool_for(sort, &n).map(|tool| tool.name);
            let how = match name {
                Some(name) if from_belt.is_some() => format!("{name}, from your belt"),
                Some(name) => name.into(),
                None => "With bare hands".into(),
            };
            (CREAM, vec![(how, MUTED)])
        }
    };
    let widest = lines.iter().map(|(l, _)| Page::width(l, SMALL));
    let key = p.keys.name(Act::Use);
    let first = Page::cap_width(&key) + Page::width(sort.name(), SMALL);
    let w = widest.fold(first, f32::max) + 16.;
    let h = 25. + 15. * lines.len() as f32;
    let (wide, lift) = match spot {
        Spot::Rooted(id) => (s.actors[id].radius(), s.actors[id].lift),
        Spot::Plant(i) => (0.4, play.plants[i].lift),
    };
    let size = Vec2::new(o.w, o.h);
    let place = Vec3::new(at.x, lift + 0.5, at.y);
    let at = project(&g.frame.uniforms, size, place);
    let x = at.x + (wide + 0.4) * o.w / g.frame.cam.width;
    // On whole pixels of the display, so it keeps to the spot while the view moves.
    let r = Rect {
        w,
        h,
        ..o.crisp(Rect::new(x.min(o.w - w - 4.), at.y - h * 0.4, w, h))
    };
    o.sheet(r);
    let x = o.cap(r.x + 6., r.y + 14.5, &key);
    o.text(x, r.y + 19., sort.name(), SMALL, tone);
    for (i, (line, tone)) in lines.iter().enumerate() {
        o.text(r.x + 7., r.y + 35. + 15. * i as f32, line, SMALL, *tone);
    }
}
/// The name of a station, what one makes there and whether a furnace is hot.
fn station(o: &mut Page, p: &Session, g: &Range, bench: usize) {
    if p.bench.is_some() {
        return;
    }
    let s = super::state(g);
    let (play, n) = (s.play.as_ref().unwrap(), s.balance());
    let b = &BENCHES[bench];
    let all = n.trades.iter().filter(|t| t.station == b.station.recipes());
    let skills: Vec<_> = all.map(|t| t.skill.name()).collect();
    let mut lines = vec![skills.join(", ")];
    if b.station == Station::Furnace {
        lines.push(if play.heat(bench) > 0 { "Hot" } else { "Cold" }.into());
    }
    let name = b.station.name();
    let widest = lines.iter().map(|l| Page::width(l, SMALL));
    let key = p.keys.name(Act::Use);
    let first = Page::cap_width(&key) + Page::width(name, SMALL);
    let w = widest.fold(first, f32::max) + 16.;
    let h = 25. + 15. * lines.len() as f32;
    let at = project(&g.frame.uniforms, Vec2::new(o.w, o.h), b.work);
    let x = at.x + 0.9 * o.w / g.frame.cam.width;
    let r = Rect {
        w,
        h,
        ..o.crisp(Rect::new(x.min(o.w - w - 4.), at.y - h * 0.4, w, h))
    };
    o.sheet(r);
    let x = o.cap(r.x + 6., r.y + 14.5, &key);
    o.text(x, r.y + 19., name, SMALL, CREAM);
    for (i, line) in lines.iter().enumerate() {
        o.text(r.x + 7., r.y + 35. + 15. * i as f32, line, SMALL, MUTED);
    }
}
/// A bar with a name over the work.
fn bar(o: &mut Page, at: Vec2, name: &str, done: f32, tone: u32) -> Rect {
    let r = o.crisp(Rect::new(at.x - 66., at.y, 132., 9.));
    o.rimmed(r.middle().x, r.y - 7., name, SMALL, CREAM);
    o.fill(r.grow(1.), 0., INK, 0.92);
    let part = Rect {
        w: r.w * done.clamp(0., 1.),
        ..r
    };
    o.fill(part, 0., tone, 1.);
    r
}
/// The piece in work at a station, and a dot for each: green made, red lost, dark still to come.
pub fn making(o: &mut Page, g: &Range, m: &Making) {
    let b = &BENCHES[m.bench];
    let mut name = ITEMS[usize::from(m.item)].name.to_string();
    if m.count > 1 {
        name += &format!(", {} of {}", m.past.len() + 1, m.count);
    }
    let size = Vec2::new(o.w, o.h);
    let top = |x: f32, height: f32, z: f32| {
        project(&g.frame.uniforms, size, Vec3::new(x, b.at.y + height, z))
    };
    let mut at = top(b.work.x, 2.15, b.work.z);
    let head = top(m.stand.x, 1.95, m.stand.y);
    if (head.x - at.x).abs() < 82. {
        // Whoever stands behind the work keeps a free face.
        at.y = at.y.min(head.y - if m.count > 1 { 32. } else { 16. });
    }
    let r = bar(o, at, &name, m.done(), WORK);
    if m.count < 2 {
        return;
    }
    let count = usize::from(m.count);
    let pitch = (r.w / (count - 1) as f32).min(15.);
    let size = (pitch * 0.38).min(4.);
    let first = r.middle().x - pitch * (count - 1) as f32 * 0.5;
    let at = |i: usize| Vec2::new(first + pitch * i as f32, r.y + 20.);
    for i in 0..count {
        o.disc(at(i), size + 1.6, INK, 1.);
    }
    for i in 0..count {
        let tone = match m.past.get(i) {
            Some(true) => GOOD,
            Some(false) => BAD,
            None => GHOST,
        };
        o.disc(at(i), size, tone, 1.);
    }
}
/// A bar over the spot that somebody works.
pub fn progress(o: &mut Page, g: &Range, f: &Fighter) {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let Some((toil, (sort, at))) =
        (f.toil).and_then(|t| Some((t, play.spot_at(t.spot, &s.actors)?)))
    else {
        return;
    };
    let (done, lift) = match toil.spot {
        Spot::Rooted(id) => (1. - s.actors[id].hp * 0.01, s.actors[id].lift),
        Spot::Plant(i) => (play.plants[i].done, play.plants[i].lift),
    };
    let place = Vec3::new(at.x, lift + high(sort), at.y);
    let at = project(&g.frame.uniforms, Vec2::new(o.w, o.h), place);
    bar(o, at, sort.name(), done, WORK);
}
/// The cast of a teleport over the head of the player: where to, and who would come along now.
pub fn travel(o: &mut Page, g: &Range, t: &Travel) {
    let s = super::state(g);
    let (me, circle) = (&s.actors[s.you()], &CIRCLES[t.to]);
    let mut name = if t.to == teleport::island() {
        "To the island".into()
    } else {
        format!("To the {} circle", circle.name)
    };
    if t.party {
        let all = s.play.as_ref().unwrap().company(s.you(), &s.actors);
        let names: Vec<_> = all.iter().map(|&j| bonds::name(s, j)).collect();
        name += &match &names[..] {
            [] => ", no party nearby".into(),
            [one] => format!(" with {one}"),
            [more @ .., last] => format!(" with {} and {last}", more.join(", ")),
        };
    }
    if t.mounts {
        let play = s.play.as_ref().unwrap();
        let n = (0..play.fighters.len())
            .filter(|&j| play.takes_mount(s.you(), j, &s.actors, t))
            .count();
        name += &format!(", {n} mount{}", if n == 1 { "" } else { "s" });
    }
    let head = Vec3::new(me.at.x, me.lift + HEAD, me.at.y);
    let at = project(&g.frame.uniforms, Vec2::new(o.w, o.h), head);
    let r = bar(o, at, &name, t.done(), circle.color);
    let beside = Vec2::new(r.x - 15., r.middle().y);
    o.icon(Icon::sigil(t.to), beside, 22., 1.);
}
