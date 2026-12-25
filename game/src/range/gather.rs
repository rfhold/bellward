//! Scenes of work at the trees, rocks and plants of the world, for captures.
//!
//! `work/slate` stands beside the first slate. More words follow after slashes: `nth:3` takes
//! another one, `half` and `gone` show it worked on, `level:20` is the level of its skill,
//! `hand:A01` and `belt:I02+I11` give things, `full` fills the pack, `hold:30` holds the key from
//! tick 30 on, `until:90` lets go of it then, and `side:90` stands at that angle.
//!
//! `tab:worn` and `tab:skills` open the panel, `on:3` points at that place of the belt,
//! `on:Arcana` at that skill, and `skills:21+18` sets levels, half way to the next.
use crate::{
    grounds::Session,
    ui::{
        layout::{self, Screen, Spot as Part},
        page::Page,
    },
};
use bellward_effects::{
    Range,
    sim::{
        Pad, Skill, Sort, Spot, WORLD, foot,
        items::{self, Thing},
    },
};
use bevy::math::Vec2;

pub fn scene(p: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let Some(spec) = name.strip_prefix("work/") else {
        return false;
    };
    let mut words = spec.split('/');
    let sort = Sort::named(words.next().unwrap()).expect("a kind of world.txt");
    let words: Vec<_> = words
        .map(|w| w.split_once(':').unwrap_or((w, "")))
        .collect();
    let word = |name: &str| words.iter().find(|w| w.0 == name).map(|w| w.1);
    let number = |name: &str| word(name).and_then(|n| n.parse::<f32>().ok());
    let nth = number("nth").unwrap_or(0.) as usize;
    let (spot, at) = {
        let s = g.server.snapshot();
        let play = s.play.as_ref().unwrap();
        let all = (0..s.actors.len())
            .map(Spot::Rooted)
            .chain((0..play.plants.len()).map(Spot::Plant));
        all.filter_map(|spot| Some((spot, play.spot_at(spot, &s.actors)?)))
            .filter(|(_, (kind, _))| *kind == sort)
            .map(|(spot, (_, at))| (spot, at))
            .nth(nth)
            .expect("that many of the kind")
    };
    if t == 0 {
        let far = if sort.plant() { 0.95 } else { 1.55 };
        let first = number("side").unwrap_or(90.).to_radians();
        let me = (0..48)
            .map(|k| at + Vec2::from_angle(first + k as f32 * 0.1309) * far)
            .find(|&q| foot::walkable(q))
            .unwrap_or(at + Vec2::Y * far);
        let n = g.server.snapshot().balance();
        g.server.endless(0, false);
        let (actors, play) = g.server.stage();
        (actors[0].at, actors[0].lift) = (me, WORLD.stand(me, 0.));
        actors[0].dir = (at - me).normalize_or(Vec2::X);
        g.frame.cam.lift = actors[0].lift;
        let f = &mut play.fighters[0];
        f.aim = actors[0].dir;
        let work = n.work(sort);
        let level = number("level").map_or(work.level, |l| l as u8);
        f.skills.set(work.skill, n.levels.start(level));
        for (skill, level) in Skill::ALL
            .into_iter()
            .zip(word("skills").unwrap_or("").split('+'))
        {
            if let Ok(level) = level.parse::<u8>() {
                let (from, to) = (n.levels.start(level), n.levels.start(level + 1));
                f.skills.set(skill, (from + to) * 0.5);
            }
        }
        for id in word("hand").into_iter().flat_map(|w| w.split('+')) {
            f.gear.equip(items::index(id).expect("an item"));
        }
        for id in word("belt").into_iter().flat_map(|w| w.split('+')) {
            let item = items::index(id).expect("an item");
            f.gear.belt[items::belt_place(item).expect("a tool")] = Some(item);
        }
        if word("full").is_some() {
            let stone = Thing::new(items::index("U06").unwrap());
            f.gear.pack.resize(items::PACK_SLOTS, stone);
        }
        let how = [("half", 0.5), ("gone", 1.)]
            .into_iter()
            .find(|w| word(w.0).is_some());
        if let Some((_, share)) = how {
            play.wear_down(spot, share, actors);
        }
    }
    let mut pad = Pad {
        aim: at,
        ground: at,
        ..Pad::default()
    };
    if let Some(from) = number("hold") {
        let until = number("until").unwrap_or(f32::MAX);
        pad.pickup = t as f32 == from;
        pad.hold = (from..until).contains(&(t as f32));
    }
    g.server.play_step([pad]);
    p.listen(g);
    p.screen = match word("tab") {
        Some("worn") => Some(Screen::Worn),
        Some("skills") => Some(Screen::Skills),
        _ => None,
    };
    let part = word("on").map(|on| match Skill::named(on) {
        Some(skill) => Part::Skill(skill),
        None => Part::Belt(on.parse().expect("a place of the belt")),
    });
    if let Some(part) = part {
        let size = Page::size(g.frame.cam.ratio);
        let r = layout::find(&layout::spots(&p.view(g, size)), part);
        g.cursor = r.middle() / size * 2. - Vec2::ONE;
        p.hover = Some(part);
    }
    true
}
