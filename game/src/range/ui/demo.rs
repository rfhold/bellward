//! Scenes that put the UI in one known state, for captures. Names start with `ui-`.
use super::{layout::*, page::Page};
use crate::grounds::Session;
use bellward_effects::{
    Range,
    sim::{
        Action::{self, Cast},
        Pad,
        Spell::*,
        items,
    },
};
use bevy::math::Vec2;

const KIT: [&str; 23] = [
    "A04", "H03", "D02", "J03", "K03", "L02", "M04", "N02", "O03", "Q05", "P08", "P01", "T01",
    "T01", "T01", "T02", "R01", "R01", "R04", "V05", "U05", "W01", "W05",
];

pub fn scene(p: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let Some(name) = name.strip_prefix("ui-") else {
        return false;
    };
    p.scripted = true;
    let gear: &[&str] = match name {
        "idle" | "start" | "help" | "elements" | "ring-empty" | "ring-take" | "map-ring" => &[],
        "kit" | "pack" | "worn" | "ring-item" | "potion" | "menu" | "tip" | "paused" => &KIT,
        "underfoot" => &["K03", "A03", "T01"],
        "bow" => &["C02", "D03", "T01", "P08"],
        "bow-empty" => &["C02"],
        "ring-ready" | "ring-cool" | "ring-done" => &["P08"],
        "ring-plain" => &["P01"],
        "ring-both" | "ring-swap" => &["P01", "P08"],
        "better" => &["A01", "B02", "T01"],
        "worse" => &["K05", "T01"],
        "status" => &["T02", "A01"],
        "took" => &["A03", "H02", "T01"],
        _ => &["A03", "H02", "T01", "T02", "T01", "P08", "K03", "D01"],
    };
    let mut pad = Pad::default();
    let south = g.frame.cam.walk(Vec2::Y);
    if t == 0 {
        for id in gear {
            g.server.equip(0, id);
        }
        // Stand on the item the prompt should offer.
        let by = match name {
            "ring-take" | "ring-swap" => "P08",
            "took" => "P08",
            "better" => "A04",
            "worse" => "K02",
            "underfoot" => "K04",
            "both" => "E03",
            _ => "",
        };
        let on = if name == "ring-swap" { "P05" } else { by };
        if let Some(index) = items::index(on) {
            g.server.stand_on(index);
        }
        if name == "start" {
            p.tip = 30.;
        }
        g.cursor = Vec2::new(0.35, -0.3);
    }
    let at = g.server.snapshot().actors[0].at;
    pad.aim = at + south * 5.;
    pad.ground = pad.aim;
    let mut rival = Pad {
        aim: at,
        ground: at,
        ..Pad::default()
    };
    let point = |p: &mut Session, g: &mut Range, screen, spot: Option<Spot>| {
        p.screen = screen;
        let size = Page::size(g.frame.cam.ratio);
        let all = spots(&p.view(g, size));
        if let Some((_, r)) = spot.and_then(|s| all.iter().find(|(o, _)| *o == s)) {
            g.cursor = r.middle() / size * 2. - Vec2::ONE;
            p.hover = spot;
        }
        mouse_at(g, size)
    };
    let foe = g.server.snapshot().actors[1].at;
    match name {
        "queue1" | "queue2" | "queue3" => {
            let runes = match name {
                "queue1" => 1,
                "queue2" => 2,
                _ => 3,
            };
            if t % 8 == 1 && t / 8 < runes {
                p.queue(1);
            }
        }
        "storm" => {
            p.slots[2] = 2;
            if t < 2 {
                p.queue(2);
            }
        }
        "cast" | "charge" => {
            let spell = if name == "cast" { Beam } else { Inferno };
            (pad.aim, pad.action, pad.power) = (foe, Some(Cast(spell)), 3);
            p.active = Some((usize::from(name == "charge") * 2, Cast(spell)));
            p.power = 3;
        }
        "bow" => {
            (pad.aim, pad.action) = (foe, Some(Action::Bow));
            p.active = Some((0, Action::Bow));
        }
        "ring-cool" => pad.ring = (t == 0).then_some(0),
        "ring-done" => pad.ring = (t == 0).then_some(0),
        "ring-plain" if t == 1 => {
            p.tell("Sun signet has no power yet");
        }
        "ring-empty" if t == 1 => {
            p.tell("No ring in slot X");
        }
        "need" if t == 1 => p.tell("Queue an element first: 1 to 5"),
        "took" => pad.pickup = t == 2,
        "hurt" | "low" | "foes" | "fallen" => {
            // The drill Keeper hits the player; the player hits back.
            rival.action = (t < if name == "hurt" { 60 } else { 999 }).then_some(Cast(Beam));
            if name == "foes" {
                rival.action = None;
                pad.aim = foe;
                pad.action = (t < 46).then_some(Cast(Beam));
                g.cursor = aim_at(g, foe);
            }
        }
        "status" => {
            if t < 70 {
                pad.movement = Vec2::NEG_Y;
            }
            pad.quaff = t == 40;
        }
        "pack" => {
            point(p, g, Some(Screen::Pack), Some(Spot::Packed(5)));
        }
        "potion" => {
            point(p, g, Some(Screen::Pack), Some(Spot::Packed(0)));
        }
        "worn" => {
            point(p, g, Some(Screen::Worn), None);
        }
        "ring-item" => {
            point(p, g, Some(Screen::Worn), Some(Spot::Worn(items::RING)));
        }
        "underfoot" => {
            point(p, g, Some(Screen::Worn), Some(Spot::Worn(items::CHEST)));
        }
        "tip" => {
            point(p, g, None, Some(Spot::Potion));
        }
        "menu" => {
            let at = point(p, g, Some(Screen::Pack), Some(Spot::Packed(1)));
            if t == 1 {
                p.list(g, Spot::Packed(1), at);
            }
            if p.menu.is_some() {
                point(p, g, Some(Screen::Pack), Some(Spot::Deed(1)));
            }
        }
        "elements" => {
            p.slot = 2;
            point(p, g, Some(Screen::Elements), Some(Spot::Base(3)));
        }
        "help" => {
            point(p, g, Some(Screen::Help), None);
        }
        "paused" => p.paused = true,
        "map-near" => p.zoom = 0,
        "map-far" => p.zoom = 2,
        // Beams at the pine beside the start until it falls.
        "map-felled" => {
            pad.aim = g.server.snapshot().actors[6].at;
            pad.action = Some(Cast(Beam));
            pad.power = 3;
        }
        "fight" => {
            if t % 8 == 1 && t < 24 {
                p.queue(1);
            }
            (pad.aim, pad.power) = (foe, 3);
            pad.action = Some(Cast(if t < 60 { Fire } else { Chain }));
            p.active = Some((0, pad.action.unwrap()));
            p.power = 3;
            p.screen = Some(Screen::Pack);
            pad.quaff = t == 70;
            pad.ring = (t == 50).then_some(0);
            rival.action = Some(Cast(Ice));
            g.cursor = aim_at(g, foe);
        }
        _ => {}
    }
    g.server.play_step([pad, rival]);
    p.listen(g);
    p.age(1. / 60.);
    true
}
/// Where the mouse is on the page.
fn mouse_at(g: &Range, size: Vec2) -> Vec2 {
    (g.cursor + Vec2::ONE) * 0.5 * size
}
fn aim_at(g: &Range, at: Vec2) -> Vec2 {
    let cam = &g.frame.cam;
    let d = at - cam.center;
    let right = Vec2::new(cam.right.x, cam.right.z);
    let down = Vec2::new(cam.eye.x, cam.eye.z).normalize();
    let half = cam.width * 0.5;
    Vec2::new(
        d.dot(right) / half,
        (d.dot(down) * cam.eye.y - 0.1 * cam.up.y) * cam.ratio / half,
    )
}
