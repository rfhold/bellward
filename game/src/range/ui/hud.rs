//! The console, the runes by the Keeper, the log and marks over other Keepers.
use super::{Motion, atlas::Icon, facts, fading, layout::*, map, page::*, panel};
use crate::grounds::{DRILLS, KEEPERS, Session};
use bellward_effects::{
    Range,
    sim::{
        Cue, CueKind, Fighter, MAX_STACK, Snapshot,
        items::{self, ITEMS, Kind, RINGS},
        play::Find,
        rules::{self, BLINK_TICKS, STAMINA},
    },
};
use bevy::math::{Vec2, Vec3};

/// One tone per element, in the order of `BASES`. Always beside a shape.
pub const TONES: [u32; 7] = [
    0xc07ad6, 0xe57f35, 0x7f8ff0, 0xd9a63f, 0x78b856, 0xb9cdbb, 0x6fbfe4,
];

pub fn paint(o: &mut Page, p: &Session, g: &Range, m: &Motion) {
    let s = g.server.snapshot();
    let f = &s.play.as_ref().unwrap().fighters[0];
    if !p.damage_only {
        foes(o, p, g);
    }
    damage(o, g);
    if p.damage_only {
        return;
    }
    let view = p.view(g, Vec2::new(o.w, o.h));
    let all = spots(&view);
    runes_by_the_keeper(o, p, g, m);
    prompt(o, p, g, f);
    log(o, p);
    map::paint(o, p, g, m);
    console(o, p, s, f, m, &all);
    panel::paint(o, p, g, &all);
    banner(o, p, s, &view);
    panel::note(o, p, g, &all);
}

/// Status, health, the roll line, and one strip of equal slots.
fn console(o: &mut Page, p: &Session, s: &Snapshot, f: &Fighter, m: &Motion, all: &[(Spot, Rect)]) {
    let at = |spot| find(all, spot);
    for (i, (icon, left)) in facts::chips(s, f).iter().enumerate() {
        let r = at(Spot::Chip(i));
        o.icon(Icon::glyph(icon.0), r.middle(), 24., 1.);
        if let Some(left) = left {
            o.rim_text(r.x + 27., r.y + 17., &left.to_string(), SMALL, CREAM);
        }
    }
    let c = at(Spot::Console);
    o.panel(c);

    let hp = s.actors[0].hp.max(0.);
    let r = at(Spot::Health);
    if let Some(t) = holding(f) {
        let tone = if t > 0.99 { CREAM } else { MUTED };
        o.meter(Rect::new(r.x, r.y - 4., r.w, 3.), t, tone);
    }
    let bar = Rect { h: 11., ..r };
    o.meter(bar, m.trail * 0.01, 0xcdb99c);
    let part = |t: f32| Rect {
        w: bar.w * t * 0.01,
        ..bar
    };
    o.fill(part(hp), 0., BLOOD, 1.);
    let hit = fading(m.hit, 0.3);
    if hit > 0. {
        o.fill(part(hp), 0., CREAM, hit * 0.5);
    }
    let low = hp <= 30.;
    if low {
        o.edge(bar, 0., 1., BAD, 1.);
    }
    let tone = if low { BAD } else { CREAM };
    let health = format!("{:.0}", hp.ceil());
    o.rimmed(bar.middle().x, bar.y + 10., &health, SMALL, tone);

    let line = Rect::new(r.x, r.y + 12., r.w, 9.);
    let ready = !f.broken && !f.tired && f.stamina >= rules::ROLL_COST;
    o.meter(
        line,
        f.stamina / STAMINA,
        if ready { 0x8a9a6c } else { BAD },
    );
    let stamina = format!("{:.0}", f.stamina.floor());
    o.rimmed(line.middle().x, line.y + 9., &stamina, SMALL, CREAM);
    let flash = fading(m.ready[0], 0.35);
    if flash > 0. {
        let w = line.w * f.stamina / STAMINA;
        o.fill(Rect { w, ..line }, 0., CREAM, flash * 0.6);
    }

    for (i, &base) in p.slots.iter().enumerate() {
        let spot = Spot::Element(i);
        let r = at(spot);
        o.slot(r, Some(Icon::element(base)), p.hover == Some(spot));
        o.rim_text(r.x + 4., r.y + 13., &(i + 1).to_string(), SMALL, CREAM);
        if p.queued != Some(i) {
            number(o, r, f.gear.runes()[base]);
        } else {
            o.chosen(r);
            for n in 0..MAX_STACK {
                let c = Vec2::new(r.x + r.w * 0.5 + (f32::from(n) - 1.) * 11., r.y + r.h - 8.);
                o.disc(c, 5., INK, 0.85);
                if n < p.stack {
                    o.disc(c, 3.5, CREAM, 1.);
                }
            }
        }
    }
    belongings(o, p, s, f, m, all);
}
/// How far a held charge or draw is.
fn holding(f: &Fighter) -> Option<f32> {
    f.progress()
}
/// Seconds left of a cooldown.
pub fn seconds(ticks: u32) -> String {
    format!("{:.1}", ticks as f32 / 60.)
}
/// A rune: a stone with the shape of its element.
fn orb(o: &mut Page, at: Vec2, r: f32, base: usize, a: f32) {
    o.stone(at, r, TONES[base], a);
    let name = ["arcane", "fire", "storm", "ward", "life", "wind", "ice"][base];
    o.shade(
        Icon::glyph(&format!("mark-{name}")),
        at,
        r * 1.35,
        INK,
        a * 0.92,
    );
}
/// Rings, the next potion and arrows.
fn belongings(
    o: &mut Page,
    p: &Session,
    s: &Snapshot,
    f: &Fighter,
    m: &Motion,
    all: &[(Spot, Rect)],
) {
    let over = |spot| p.hover == Some(spot);
    let picture = |o: &mut Page, r: Rect, icon: Icon, a: f32| {
        o.icon(icon, r.middle() + Vec2::new(0., 1.), 34., a);
    };
    let vacant = |o: &mut Page, r: Rect, icon: Icon| {
        o.shade(icon, r.middle() + Vec2::new(0., 1.), 27., GHOST, 1.);
    };
    for (n, &slot) in RINGS.iter().enumerate() {
        let spot = Spot::Ring(n);
        let r = find(all, spot);
        o.slot(r, None, over(spot));
        let blinks = f.gear.blinks(n);
        match f.gear.worn[slot] {
            Some(item) => picture(o, r, Icon::item(item), if blinks { 1. } else { 0.55 }),
            None => vacant(o, r, Icon::empty(slot)),
        }
        let mut tone = MUTED;
        if blinks && f.blink_cd > 0 {
            o.sweep(r, f.blink_cd as f32 / BLINK_TICKS as f32);
            let mid = r.middle();
            o.rimmed(mid.x + 1., mid.y + 8., &seconds(f.blink_cd), SMALL, CREAM);
        } else if blinks {
            tone = CREAM;
            let flash = fading(m.ready[1], 0.35);
            if flash > 0. {
                o.edge(r, 0., 1.5, CREAM, flash);
            }
        }
        o.rim_text(r.x + 3.5, r.y + 12., facts::RING_KEYS[n], SMALL, tone);
    }

    let r = find(all, Spot::Potion);
    o.slot(r, None, over(Spot::Potion));
    let health = items::index("T01").unwrap();
    let next = facts::potion(s, f);
    let count = next.map_or(0, |i| f.gear.count(i));
    match next {
        Some(item) => picture(o, r, Icon::item(item), 1.),
        None => vacant(o, r, Icon::item(health)),
    }
    if count > 0 {
        number(o, r, count);
    }
    let tone = if count > 0 { CREAM } else { MUTED };
    o.rim_text(r.x + 3.5, r.y + 12., "Q", SMALL, tone);

    let r = find(all, Spot::Ammo);
    o.slot(r, None, over(Spot::Ammo));
    if let Some(ammo) = f.gear.worn[items::AMMO] {
        picture(o, r, Icon::item(ammo), 1.);
    } else {
        vacant(o, r, Icon::empty(items::AMMO));
        if f.gear.holds(items::MAIN, Kind::Bow) {
            o.edge(r, 0., 1., BAD, 1.);
            o.rimmed(r.x + r.w * 0.5, r.y + r.h - 5., "None", SMALL, CREAM);
        }
    }
}
/// A count in the lower right corner of a slot.
pub fn number(o: &mut Page, r: Rect, n: u16) {
    let n = n.to_string();
    let x = r.x + r.w - 4. - Page::width(&n, SMALL);
    o.rim_text(x, r.y + r.h - 4., &n, SMALL, CREAM);
}

/// The queued runes on the side of the Keeper that faces away from the aim.
fn runes_by_the_keeper(o: &mut Page, p: &Session, g: &Range, m: &Motion) {
    let Some(slot) = p.queued else { return };
    let me = &g.server.snapshot().actors[0];
    let size = Vec2::new(o.w, o.h);
    let body = project(&g.frame.uniforms, size, Vec3::new(me.at.x, 0.95, me.at.y));
    let metre = o.w / g.frame.cam.width;
    let reach = Vec2::new(0.72, 1.0) * metre + 12.;
    let r = (0.15 * metre).clamp(9., 14.);
    let step = 2.5 * r / reach.min_element();
    for n in 0..p.stack {
        let turn = m.behind + (f32::from(n) - f32::from(p.stack - 1) * 0.5) * step;
        let newest = n + 1 == p.stack;
        let a = if newest {
            1. - fading(m.rune, 0.15)
        } else {
            1.
        };
        orb(
            o,
            body + Vec2::from_angle(turn) * reach,
            r,
            p.slots[slot],
            a,
        );
    }
}

/// The item underfoot, in a label beside it.
fn prompt(o: &mut Page, p: &Session, g: &Range, f: &Fighter) {
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    if s.actors[0].hp <= 0. || f.depth >= 1.1 || p.paused {
        return;
    }
    let Some(find) = play.within_reach(s.actors[0].at) else {
        return;
    };
    let (index, place) = play.found(find);
    let item = &ITEMS[usize::from(index)];
    let change = facts::change(&f.gear, index);
    let mut lines = vec![change.place];
    if let Find::Item(i) = find {
        let thing = &play.items[i].thing;
        if thing.count > 1 {
            lines.push(format!("A pile of {}", thing.count));
        }
        if thing.uses > 0 {
            lines.push(format!("{} uses left", thing.uses));
        }
        if !thing.pages.is_empty() {
            lines.push(format!("{} pages inside", thing.pages.len()));
        }
    }
    if item.id == items::BLINK_RING {
        lines.push("Blinks toward the cursor".into());
    }
    let order = change.effect.map(|(order, text)| {
        lines.push(format!("{}: {text}", facts::verdict(order)));
        order
    });
    let widest = lines
        .iter()
        .map(|l| Page::width(l, SMALL))
        .fold(0., f32::max);
    let mark = if order.is_some() { 15. } else { 0. };
    let w = (Page::width(item.name, SMALL) + 24. + mark).max(widest) + 16.;
    let h = 25. + 15. * lines.len() as f32;
    let size = Vec2::new(o.w, o.h);
    let at = project(&g.frame.uniforms, size, Vec3::new(place.x, 0., place.y));
    let x = at.x + 0.62 * o.w / g.frame.cam.width;
    let r = Rect::new(x.min(o.w - w - 4.), (at.y - h * 0.4).round(), w, h);
    o.panel(r);
    let end = o.key(r.x + 6., r.y + 14.5, "F");
    let end = o.text(end + 6., r.y + 19., item.name, SMALL, CREAM);
    if let Some(order) = order {
        o.verdict(Vec2::new(end + 10., r.y + 14.5), order);
    }
    for (n, line) in lines.iter().enumerate() {
        let tone = match order {
            Some(order) if n + 1 == lines.len() => facts::tone(order),
            _ => MUTED,
        };
        o.text(r.x + 7., r.y + 35. + 15. * n as f32, line, SMALL, tone);
    }
}

/// What just happened, newest at the bottom.
fn log(o: &mut Page, p: &Session) {
    for (n, (text, age)) in p.log.iter().rev().enumerate() {
        let first = o.dots.len();
        o.rim_text(10., o.h - 12. - n as f32 * 17., text, SMALL, CREAM);
        o.fade(first, ((facts::LOG_TIME - age) / 0.8).clamp(0., 1.));
    }
}

/// One line at the top: how to play, paused, or fallen.
fn banner(o: &mut Page, p: &Session, s: &Snapshot, view: &View) {
    let plate = |o: &mut Page, y: f32, keys: &[(&str, &str)]| {
        let part = |(key, word): &(&str, &str)| {
            let key = if key.is_empty() {
                0.
            } else {
                Page::key_width(key) + 5.
            };
            key + Page::width(word, SMALL) + 12.
        };
        let w = keys.iter().map(part).sum::<f32>() + 4.;
        let r = Rect::new(((o.w - w) * 0.5).round(), y, w, 28.);
        o.panel(r);
        let mut x = r.x + 8.;
        for (key, word) in keys {
            if !key.is_empty() {
                x = o.key(x, r.y + 14., key) + 5.;
            }
            x = o.text(x, r.y + 18.5, word, SMALL, CREAM) + 12.;
        }
    };
    if p.paused {
        plate(
            o,
            o.h * 0.3,
            &[("", "Paused"), ("Enter", "Go on"), ("H", "Keys")],
        );
    } else if s.actors[0].hp <= 0. {
        plate(o, o.h * 0.3, &[("", "You fell"), ("R", "Start again")]);
    }
    if view.tip {
        plate(
            o,
            0.,
            &[
                ("W A S D", "Move"),
                ("1 to 5", "Element"),
                ("Space", "or mouse: cast"),
                ("Shift", "Sprint"),
                ("F", "Take"),
                ("H", "All keys"),
            ],
        );
    } else if p.drill != 0 {
        plate(o, 0., &[("J", &format!("Drill: {}", DRILLS[p.drill]))]);
    }
}

/// Health of the other Keepers when hurt or under the cursor.
fn foes(o: &mut Page, p: &Session, g: &Range) {
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let size = Vec2::new(o.w, o.h);
    let cursor = g.frame.cam.mouse(g.cursor, 0.9);
    let near = (1..play.fighters.len())
        .map(|j| (j, s.actors[j].at.distance(cursor)))
        .filter(|(_, d)| *d < 0.75 && p.hover.is_none())
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(j, _)| j);
    for (j, f) in play.fighters.iter().enumerate().skip(1) {
        let hp = s.actors[j].hp;
        let aimed = near == Some(j);
        if hp >= 100. && !aimed || hp <= 0. && !aimed {
            continue;
        }
        let head = f.joints(&s.actors[j], s.tick)[4];
        let at = project(&g.frame.uniforms, size, head + Vec3::Y * 0.42);
        if at.min(size - at).min_element() < 12. {
            continue;
        }
        let name = KEEPERS[f.keeper];
        if hp <= 0. {
            o.icon(Icon::glyph("fallen"), at, 22., 1.);
            o.rimmed(at.x, at.y - 18., &format!("{name}, fallen"), SMALL, CREAM);
            continue;
        }
        let r = Rect::new(at.x - 28., at.y - 3., 56., 5.);
        o.fill(r.grow(1.), 0., INK, 0.9);
        o.meter(r, hp * 0.01, BLOOD);
        if aimed {
            o.rimmed(
                at.x,
                at.y - 12.,
                &format!("{name}  {:.0}", hp.ceil()),
                SMALL,
                CREAM,
            );
        }
    }
}

fn damage(o: &mut Page, g: &Range) {
    let s = g.server.snapshot();
    for c in &s.play.as_ref().unwrap().cues {
        if matches!(c.kind, CueKind::Hit) && c.age < 48 && c.amount > 0. {
            splat(o, g, c);
        }
    }
}
fn splat(o: &mut Page, g: &Range, c: &Cue) {
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let size = Vec2::new(o.w, o.h);
    let onto = |p: Vec3| project(&g.frame.uniforms, size, p);
    let head = Vec3::new(c.at.x, c.height, c.at.y);
    let t = c.age as f32;
    let impact = (c.impact_age as f32 / 10.).min(1.);
    let seed = ((s.tick - c.elapsed) % 59 * 37 + c.owner as u32 * 13) % 59;
    // Start clear of the health bar over the same head.
    let mut center = onto(head) + damage_drift(c.elapsed, c.age, seed) - Vec2::Y * 14.;
    for (j, fighter) in play.fighters.iter().enumerate() {
        if j == c.owner {
            continue;
        }
        let other = fighter.joints(&s.actors[j], s.tick)[4];
        let delta = center - onto(other);
        let weight = (1. - delta.length() / 72.).clamp(0., 1.);
        center += delta.normalize_or(Vec2::NEG_Y) * weight.powi(2) * 34.;
    }
    let margin = center.min(size - center).min_element();
    if margin <= 0. {
        return;
    }
    let amount = format!("{:.0}", c.shown.round().max(1.));
    let scale = 1. + 0.095 * (1. - impact).powi(2);
    let fade = ((48. - t) / 15.).min(1.) * (margin / 32.).min(1.);
    o.splat(center, &amount, scale, fade, seed as f32);
}
fn damage_drift(elapsed: u32, released: u32, seed: u32) -> Vec2 {
    let t = elapsed as f32 / 60.;
    let phase = seed as f32 * 0.83;
    let dir = if seed.is_multiple_of(2) { 1. } else { -1. };
    let lift = 1. - (-3.4 * t).exp();
    let drift = (1. - (-1.7 * t).exp()) * (22. + 7. * phase.cos());
    let away = released as f32 / 48.;
    Vec2::new(
        dir * (6. + drift + 9. * (t * 2.47 + phase).sin() * lift + away * 9.),
        -15. - (24. + 4. * phase.sin()) * lift - t.min(5.) * 3. - 19. * away * away,
    )
}
#[test]
fn damage_lifts_and_drifts_before_and_after_release() {
    for seed in 0..59 {
        let start = damage_drift(0, 0, seed);
        let held = damage_drift(36, 0, seed);
        let end = damage_drift(74, 38, seed);
        assert!(held.y < start.y - 12. && end.y < held.y - 10.);
        assert!(held.x.abs() > start.x.abs());
        assert!(end.x.abs() < 80.);
    }
}
