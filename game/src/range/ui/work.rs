//! What stands at a tree, a rock or a plant within reach, and how far the work there is.
use super::page::*;
use crate::grounds::Session;
use bellward_effects::{
    Range,
    bots::spots::a_tool,
    sim::{Fighter, Refusal, Sort, Spot},
};
use bevy::math::{Vec2, Vec3};

/// Metres from the ground to the progress over a spot.
fn high(sort: Sort) -> f32 {
    match sort {
        _ if sort.tree() => 2.5,
        _ if sort.rock() => 1.8,
        _ => 1.2,
    }
}
/// Name and tool of the spot that F would work, or what is missing for it.
pub fn label(o: &mut Page, p: &Session, g: &Range, f: &Fighter) {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    // Who fights does not want to read about trees.
    if p.queued.is_some() || f.gesture.action.is_some_and(|a| !a.tool()) {
        return;
    }
    let Some(spot) = play.spot(0, &s.actors) else {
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
    let w = widest.fold(Page::width(sort.name(), SMALL) + 24., f32::max) + 16.;
    let h = 25. + 15. * lines.len() as f32;
    let (wide, lift) = match spot {
        Spot::Rooted(id) => (s.actors[id].radius(), s.actors[id].lift),
        Spot::Plant(_) => (0.4, 0.),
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
    let end = o.key(r.x + 6., r.y + 14.5, "F");
    o.text(end + 6., r.y + 19., sort.name(), SMALL, tone);
    for (i, (line, tone)) in lines.iter().enumerate() {
        o.text(r.x + 7., r.y + 35. + 15. * i as f32, line, SMALL, *tone);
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
        Spot::Plant(i) => (play.plants[i].done, 0.),
    };
    let size = Vec2::new(o.w, o.h);
    let place = Vec3::new(at.x, lift + high(sort), at.y);
    let at = project(&g.frame.uniforms, size, place);
    let r = o.crisp(Rect::new(at.x - 66., at.y, 132., 9.));
    o.rimmed(r.middle().x, r.y - 7., sort.name(), SMALL, CREAM);
    o.fill(r.grow(1.), 0., INK, 0.92);
    let part = Rect {
        w: r.w * done.clamp(0., 1.),
        ..r
    };
    o.fill(part, 0., 0x8a9a6c, 1.);
}
