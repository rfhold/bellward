//! The console, the runes by the player, the log and marks over other people.
use super::{Motion, atlas::Icon, facts, fading, layout::*, map, page::*, panel};
use crate::{
    grounds::{DRILLS, HUMANS, Session, forms},
    keys::{Act, CASTS, ELEMENTS, Press, Table, WALK},
};
use bellward_effects::{
    Range,
    sim::{
        Action, Body, Cue, CueKind, Fighter, Ghost, Numbers, Snapshot,
        bell::{self, Step},
        ghost::{GRAVE_REACH, HOLD_TICKS},
        items::{self, ITEMS, Kind, RINGS},
        play::Find,
    },
    terrain::TERRAIN,
};
use bevy::{
    input::mouse::MouseButton,
    math::{Vec2, Vec3},
};

pub fn paint(o: &mut Page, p: &Session, g: &Range, m: &Motion) {
    let s = super::state(g);
    let f = s.controlled();
    if let Some(blind) = f.ails.get(bellward_effects::sim::ails::Ail::Blind) {
        let glare = (blind.left as f32 / 35.).min(1.);
        o.fill(Rect::new(0., 0., o.w, o.h), 0., CREAM, 0.94 * glare);
    }
    if !p.damage_only {
        graves(o, p, g);
        others(o, p, g);
        if p.launcher.as_ref().is_some_and(|l| l.open) {
            let (s, size) = (super::state(g), Vec2::new(o.w, o.h));
            let (me, f) = (&s.actors[0], &s.play.as_ref().unwrap().fighters[0]);
            let head = f.joints(me, s.tick)[4] + Vec3::Y * (me.lift + 0.42);
            let at = project(&g.frame.uniforms, size, head);
            o.rimmed(at.x, at.y, "You", SMALL, CREAM);
        }
        if super::launcher::screen_of(o, p) {
            return;
        }
        super::talk::paint(o, p, g);
    }
    damage(o, g);
    if p.damage_only {
        return;
    }
    let view = p.view(g, Vec2::new(o.w, o.h));
    let all = spots(&view);
    if view.animal {
        map::paint(o, p, g, m);
        o.panel(find(&all, Spot::Console));
        health(o, s, m, find(&all, Spot::Health));
        banner(o, p, s, &view);
        panel::note(o, p, g, &all);
        return;
    }
    runes_by_the_player(o, p, g, m);
    prompt(o, p, g, f);
    super::invite::paint(o, p, g);
    lessons(o, &p.keys, s, f);
    let y = talk(o, p, s);
    log(o, p, y);
    map::paint(o, p, g, m);
    console(o, p, s, f, m, &all);
    panel::paint(o, p, g, &all);
    banner(o, p, s, &view);
    panel::note(o, p, g, &all);
    panel::dragged(o, p, g);
    super::trade::paint(o, p, g);
    super::chest::paint(o, p, g);
    super::shop::paint(o, p, g);
    super::stake::herald(o, g);
    super::stake::paint(o, p, g);
    super::launcher::over_fight(o, p);
}

/// Status, health, stamina, and one strip of equal slots.
fn console(o: &mut Page, p: &Session, s: &Snapshot, f: &Fighter, m: &Motion, all: &[(Spot, Rect)]) {
    let at = |spot| find(all, spot);
    for (i, (icon, left)) in facts::chips(s, f).iter().enumerate() {
        let r = at(Spot::Chip(i));
        let middle = Vec2::new(r.x + 12., r.y + 12.);
        o.icon(Icon::named(icon.0), middle, 24., 1.);
        if let Some(left) = left {
            o.rim_text(r.x + 27., r.y + 17., &left.to_string(), SMALL, CREAM);
        }
    }
    let c = at(Spot::Console);
    o.panel(c);

    let r = at(Spot::Health);
    // One slim line for whatever takes time: it fills, or stays full while a spell is held.
    let line = Rect::new(r.x, c.y + 2., r.w, 2.);
    match f.progress() {
        Some(t) => o.meter(line, t, if t > 0.99 { CREAM } else { MUTED }),
        None if holds(f) => o.fill(o.crisp(line), 0., BRASS, 0.8),
        None => {}
    }
    health(o, s, m, Rect { h: 13., ..r });
    stamina(o, &p.keys, f, m, Rect::new(r.x, r.y + 14.5, r.w, 10.));

    let blocked = facts::no_cast(s, f).is_some();
    let runes = f.gear.runes();
    let n = s.balance();
    for (i, &base) in p.slots.iter().enumerate() {
        let r = at(Spot::Element(i));
        let queued = p.queued == Some(i);
        let cost = n.rune_cost(if queued { p.stack } else { 1 });
        let key = Key {
            base,
            name: p.keys.short(ELEMENTS[i]).unwrap_or_default(),
            count: (!f.endless).then_some(runes[base]),
            over: p.hover == Some(Spot::Element(i)),
            chosen: queued,
            blocked: blocked || !f.endless && runes[base] < cost,
        };
        rune_key(o, r, key);
        let denied = p.denied.filter(|d| d.0 == i);
        if queued || p.queued.is_none() && denied.is_some() {
            let stack = if queued { p.stack } else { denied.unwrap().1 };
            level(o, r, f, base, stack, denied.is_some());
        }
    }
    belongings(o, p, s, f, m, all);
}
/// An element on its key.
pub struct Key {
    pub base: usize,
    pub name: String,
    pub count: Option<u16>,
    pub over: bool,
    pub chosen: bool,
    pub blocked: bool,
}
fn health(o: &mut Page, s: &Snapshot, m: &Motion, bar: Rect) {
    let hp = s.own_health();
    let most = s.play.as_ref().map_or(100., |p| p.most_health(s.you()));
    o.meter(bar, m.trail / most, 0xcdb99c);
    let part = |t: f32| Rect {
        w: bar.w * (t / most).min(1.),
        ..bar
    };
    o.fill(part(hp), 0., BLOOD, 1.);
    let hit = fading(m.hit, 0.3);
    if hit > 0. {
        o.fill(part(hp), 0., CREAM, hit * 0.5);
    }
    let low = hp <= 0.3 * most;
    if low {
        o.edge(bar, 0., 1., BAD, 1.);
    }
    let tone = if low { BAD } else { CREAM };
    let health = format!("{:.0}", hp.ceil());
    o.rimmed(bar.middle().x, bar.y + 11., &health, SMALL, tone);
}
/// The name of a key in the corner of its slot. A long one is smaller and starts at the edge.
pub fn corner(o: &mut Page, r: Rect, at: Vec2, name: &str, tone: u32) {
    let t = Page::fit(name, 24.);
    let x = at.x.min(r.w - 1.5 - Page::width(name, t));
    o.rim_text(r.x + x, r.y + at.y, name, t, tone);
}
/// A rune stone in the frame of the ring and potion slots.
pub fn rune_key(o: &mut Page, r: Rect, k: Key) {
    o.slot(r, None, k.over || k.chosen);
    let light = if k.blocked { 0.5 } else { 1.25 };
    o.sharp(Icon::rune(k.base), r.middle(), r.w - 2., light);
    if k.blocked {
        let (low, high) = (
            Vec2::new(r.x + 6., r.y + r.h - 6.),
            Vec2::new(r.x + r.w - 6., r.y + 6.),
        );
        o.line(low, high, 4., INK);
        o.line(low, high, 1.6, MUTED);
    }
    if k.chosen {
        o.chosen(r);
    }
    let tone = if k.blocked { MUTED } else { CREAM };
    corner(o, r, Vec2::new(4., 13.), &k.name, tone);
    if let Some(n) = k.count {
        number(o, r, n);
    }
}
/// What the stamina bar says before its number.
pub fn strain_word(f: &Fighter, keys: &Table) -> String {
    match keys.name(Act::Sprint) {
        _ if f.broken => "Guard broken  ".into(),
        Some(key) if f.spent => format!("Release {key}  "),
        _ if f.tired => "Winded  ".into(),
        _ => String::new(),
    }
}
/// Stamina with its number. A mark shows where a guard or sprint works again.
fn stamina(o: &mut Page, keys: &Table, f: &Fighter, m: &Motion, r: Rect) {
    let n = Numbers::default().stamina;
    let part = f.stamina / n.all;
    let word = strain_word(f, keys);
    let spent = f.broken || f.tired;
    let tone = match f.stamina {
        _ if spent => BAD,
        s if s < n.roll => 0x7d7763,
        _ => 0x8a9a6c,
    };
    o.meter(r, part, tone);
    let flash = fading(m.ready[0], 0.35);
    let w = r.w * part;
    if flash > 0. {
        o.fill(Rect { w, ..r }, 0., CREAM, flash * 0.6);
    }
    // A bright end runs along while it returns.
    if f.winded == 0. && part < 1. {
        o.fill(Rect::new(r.x + w - 2., r.y, 2., r.h), 0., CREAM, 1.);
    }
    if spent {
        let x = r.x + r.w * n.again / n.all;
        o.fill(Rect::new(x, r.y - 1., 1.5, r.h + 2.), 0., CREAM, 1.);
        o.edge(r, 0., 1., BAD, 1.);
    }
    let text = format!("{word}{:.0}", f.stamina.floor());
    o.rimmed(r.middle().x, r.y + 9., &text, TINY, CREAM);
}
/// A stream, area spell or shield is being held.
fn holds(f: &Fighter) -> bool {
    let stream = |a| matches!(a, Action::Cast(s) if s.stream());
    f.sustains().is_some() || f.gesture.release == 0 && f.gesture.action.is_some_and(stream)
}
/// The level of the queued element over its slot: cost, and the page its third spell would use.
/// A missing page is only a note until that spell was refused.
fn level(o: &mut Page, slot: Rect, f: &Fighter, base: usize, stack: u8, denied: bool) {
    const DOT: f32 = 13.;
    const PICTURE: f32 = 19.;
    let cost = Numbers::default().rune_cost(stack);
    let have = f.gear.runes()[base];
    let short = !f.endless && have < cost;
    let name = format!("Level {stack}");
    let price = match cost {
        _ if short => format!("{have} of {cost} runes"),
        1 => "1 rune".into(),
        _ => format!("{cost} runes"),
    };
    let spell = forms(base, &f.gear)[2];
    let page = spell.page().filter(|_| !f.endless).map(|item| {
        let page = f.gear.page_for(spell);
        let text = page.map_or("No page".into(), |p| p.uses.to_string());
        (item, page, text)
    });
    let first = Page::width(&name, SMALL) + DOT + Page::width(&price, SMALL);
    let last = |t: &str| 9. + PICTURE + Page::width(t, SMALL);
    let w = 14. + first + page.as_ref().map_or(0., |p| last(&p.2));
    let b = tag(Vec2::new(o.w, o.h), slot, w);
    o.panel(b);
    let (y, x) = (b.y + 14., b.x + 7.);
    let end = o.text(x, y, &name, SMALL, BRASS);
    o.disc(Vec2::new(end + DOT * 0.5, y - 4.5), 1.3, BRASS, 1.);
    let end = o.text(end + DOT, y, &price, SMALL, if short { BAD } else { BRASS });
    let Some((item, page, text)) = page else {
        return;
    };
    o.fill(Rect::new(end + 5., b.y + 3., 1., b.h - 6.), 0., LINE, 1.);
    let at = Vec2::new(end + 9. + 8., b.y + b.h * 0.5);
    let gone = if denied { BAD } else { MUTED };
    match page {
        Some(page) => o.sharp(Icon::page(item, page.uses), at, 17., 1.1),
        None => {
            o.sharp(Icon::item(item), at, 17., 0.45);
            o.line(at + Vec2::new(-7., 7.), at + Vec2::new(7., -7.), 1.6, gone);
        }
    }
    let tone = if page.is_some() { CREAM } else { gone };
    o.text(end + 9. + PICTURE, y, &text, SMALL, tone);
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
        let cooldown = f.ring_cooldown(n);
        let blinks = cooldown.is_some();
        match f.gear.worn[slot] {
            Some(item) => picture(o, r, Icon::item(item), if blinks { 1. } else { 0.55 }),
            None => vacant(o, r, Icon::empty(slot)),
        }
        let mut tone = MUTED;
        if let Some((left, full)) = cooldown.filter(|c| c.0 > 0) {
            o.sweep(r, left as f32 / full as f32);
            let text = format!("{}s", left.div_ceil(60));
            o.rimmed(r.middle().x + 1., r.middle().y + 8., &text, SMALL, CREAM);
        } else if blinks {
            tone = CREAM;
            let flash = fading(m.ready[1 + n], 0.35);
            if flash > 0. {
                o.edge(r, 0., 1.5, CREAM, flash);
            }
        }
        let key = p.keys.short(facts::RING_KEYS[n]).unwrap_or_default();
        corner(o, r, Vec2::new(3.5, 12.), &key, tone);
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
    let key = p.keys.short(Act::Drink).unwrap_or_default();
    corner(o, r, Vec2::new(3.5, 12.), &key, tone);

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

/// The queued runes on the side of the player that faces away from the aim.
fn runes_by_the_player(o: &mut Page, p: &Session, g: &Range, m: &Motion) {
    let Some(slot) = p.queued else { return };
    let me = super::state(g).self_of(super::state(g).you());
    let size = Vec2::new(o.w, o.h);
    let body = project(
        &g.frame.uniforms,
        size,
        Vec3::new(me.at.x, me.lift + 0.95, me.at.y),
    );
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
        let at = body + Vec2::from_angle(turn) * reach;
        let icon = Icon::rune(p.slots[slot]);
        let first = o.dots.len();
        o.shade(icon, at, r * 2.4 + 3., INK, 0.8);
        o.sharp(icon, at, r * 2.4, 1.35);
        o.fade(first, a);
    }
}

/// The item underfoot, in a label beside it.
fn prompt(o: &mut Page, p: &Session, g: &Range, f: &Fighter) {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    if let Some(ghost) = f.ghost.as_ref().filter(|_| !p.paused) {
        return farewell(o, p, g, ghost);
    }
    if s.actors[s.you()].hp <= 0. || f.depth >= 1.1 || p.paused {
        return;
    }
    if let Some(m) = &f.making {
        return super::work::making(o, g, m);
    }
    if f.toil.is_some() {
        return super::work::progress(o, g, f);
    }
    if let Some(t) = &f.travel {
        return super::work::travel(o, g, t);
    }
    let Some(find) = play.reachable(s.actors[s.you()].at, s.actors[s.you()].lift) else {
        return super::work::label(o, p, g, f);
    };
    let (index, place) = play.found(find);
    let item = &ITEMS[usize::from(index)];
    let change = facts::change(&f.gear, index, &p.keys);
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
    let key = p.keys.name(Act::Use);
    let first = Page::cap_width(&key) + Page::width(item.name, SMALL);
    let w = (first + mark).max(widest) + 16.;
    let h = 25. + 15. * lines.len() as f32;
    let size = Vec2::new(o.w, o.h);
    let at = project(&g.frame.uniforms, size, place);
    let x = at.x + 0.62 * o.w / g.frame.cam.width;
    // On whole pixels of the display, so it keeps to the item while the view moves.
    let r = Rect {
        w,
        h,
        ..o.crisp(Rect::new(x.min(o.w - w - 4.), at.y - h * 0.4, w, h))
    };
    o.sheet(r);
    let x = o.cap(r.x + 6., r.y + 14.5, &key);
    let end = o.text(x, r.y + 19., item.name, SMALL, CREAM);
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

/// What a ghost can do by holding the key, with how long it has been held.
fn farewell(o: &mut Page, p: &Session, g: &Range, ghost: &Ghost) {
    let s = super::state(g);
    let grave = s.play.as_ref().unwrap().grave_of(s.you());
    let grave = grave.filter(|grave| grave.at.distance(ghost.me.at) <= GRAVE_REACH);
    let (place, title, lines) = match grave {
        _ if ghost.bound => (
            ghost.me.at,
            "Give up",
            &["Hold for 2 seconds.", "Nobody can revive you after that."][..],
        ),
        Some(grave) => (grave.at, "Rise", &["Hold for 2 seconds."][..]),
        None => return,
    };
    let key = p.keys.name(Act::Use);
    let first = Page::cap_width(&key) + Page::width(title, SMALL);
    let widest = (lines.iter())
        .map(|l| Page::width(l, SMALL))
        .fold(first, f32::max);
    let (w, h) = (widest + 16., 34. + 15. * lines.len() as f32);
    let size = Vec2::new(o.w, o.h);
    let on = |at: Vec2, lift| project(&g.frame.uniforms, size, Vec3::new(at.x, lift, at.y));
    let at = on(place, ghost.me.lift);
    // On the side where the body does not lie.
    let body = on(s.actors[s.you()].at, s.actors[s.you()].lift);
    let apart = 0.9 * o.w / g.frame.cam.width;
    let x = if ghost.bound && body.x > at.x + 4. {
        (at.x - apart - w).max(4.)
    } else {
        (at.x + apart).min(o.w - w - 4.)
    };
    let r = Rect {
        w,
        h,
        ..o.crisp(Rect::new(x, at.y - h * 0.6, w, h))
    };
    o.sheet(r);
    let x = o.cap(r.x + 6., r.y + 14.5, &key);
    o.text(x, r.y + 19., title, SMALL, CREAM);
    for (n, line) in lines.iter().enumerate() {
        o.text(r.x + 7., r.y + 35. + 15. * n as f32, line, SMALL, MUTED);
    }
    let bar = Rect::new(r.x + 7., r.y + r.h - 10., r.w - 14., 4.);
    o.meter(bar, ghost.held as f32 / HOLD_TICKS as f32, CREAM);
}
/// Whose grave this is, for whoever stands near it.
fn graves(o: &mut Page, p: &Session, g: &Range) {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let me = s.self_of(s.you()).at;
    for grave in play.graves.iter().filter(|g| g.at.distance(me) < 2.6) {
        let text = match &play.fighters[grave.owner] {
            _ if grave.owner == s.you() => "Your grave".into(),
            f => format!("Grave of {}", called(p, f)),
        };
        let top = Vec3::new(grave.at.x, 1.05, grave.at.y - 0.6);
        let at = project(&g.frame.uniforms, Vec2::new(o.w, o.h), top);
        o.rimmed(at.x, at.y, &text, SMALL, CREAM);
    }
}
pub fn called<'a>(p: &Session, f: &'a Fighter) -> &'a str {
    if p.world.is_some() || p.remote.is_some() || p.launcher.is_some() {
        f.name.as_str()
    } else {
        HUMANS[f.human]
    }
}

/// Width of the open line and of what was heard, clear of the console.
const TALK: f32 = 396.;
/// The line that the player types, and over it what was heard. Returns where the log begins.
fn talk(o: &mut Page, p: &Session, s: &Snapshot) -> f32 {
    let mut y = o.h - 12.;
    if let Some(typing) = &p.chat.typing {
        let r = Rect::new(6., o.h - 28., TALK + 8., 23.);
        o.sheet(r);
        let (to, tone) = if p.chat.party {
            ("Party", PARTY)
        } else {
            ("Near", BRASS)
        };
        let x = o.text(r.x + 7., r.y + 15.5, to, SMALL, tone) + 8.;
        // The end stays in sight.
        let room = r.x + r.w - 9. - x;
        let mut text = typing.text.as_str();
        while Page::width(text, SMALL) > room {
            text = &text[1..];
        }
        let end = o.text(x, r.y + 15.5, text, SMALL, CREAM);
        o.fill(Rect::new(end + 1., r.y + 5., 1., 13.), 0., CREAM, 1.);
        y -= 25.;
    }
    // A long talk must not fill the picture.
    let top = o.h - 250.;
    for h in p.chat.heard.iter().rev() {
        let strong = match p.chat.typing {
            Some(_) => 1.,
            None => h.strong(s.tick),
        };
        let name = format!("{}:", h.name);
        let lines = Page::lines(TALK, &format!("{name} {}", h.text), SMALL);
        if strong <= 0. || y - lines.len() as f32 * 16. < top {
            break;
        }
        let first = o.dots.len();
        let tall = lines.len() as f32 * 16.;
        o.fill(
            Rect::new(6., y + 3. - tall, TALK + 8., tall + 2.),
            0.,
            COAL,
            0.7,
        );
        for (i, line) in lines.iter().enumerate().rev() {
            match line.strip_prefix(&name).filter(|_| i == 0) {
                Some(rest) => {
                    let tone = if h.party { PARTY } else { BRASS };
                    let x = o.rim_text(10., y, &name, SMALL, tone);
                    o.rim_text(x, y, rest, SMALL, if h.party { PARTY } else { CREAM });
                }
                None => {
                    o.rim_text(10., y, line, SMALL, if h.party { PARTY } else { CREAM });
                }
            }
            y -= 16.;
        }
        o.fade(first, strong);
        y -= 2.;
    }
    y
}

/// Larger than the log, for it is the one thing to read here.
const LESSON: Type = Type(16., false);
/// The one thing that a pupil on the island has to do now. The first steps go without words.
fn lessons(o: &mut Page, keys: &Table, s: &Snapshot, f: &Fighter) {
    let Some(pupil) = f.pupil else { return };
    if !TERRAIN.sky(s.actors[s.you()].at) || f.leap.is_some() {
        return;
    }
    let (all, left) = (Step::ALL.len(), pupil.left().count());
    let slow = pupil.idle > bell::SLOW;
    let mut line = |y: f32, text: &str, size: Type, tone| o.rim_text(10., y, text, size, tone);
    let Some(step) = pupil.left().next() else {
        line(24., "The bell", SMALL, BRASS);
        line(42., "Ring it. It brings you down for good.", LESSON, CREAM);
        return;
    };
    if left == all && !pupil.arrived {
        if slow {
            line(24., "Follow the lanterns", LESSON, CREAM);
        }
        return;
    }
    let count = format!("{}   {} of {all}", step.yard(), all - left + 1);
    line(24., &count, SMALL, BRASS);
    line(42., step.text(), LESSON, CREAM);
    if slow {
        line(62., &hint(keys, step), SMALL, CREAM);
    }
}
/// With which keys a lesson is done.
pub fn hint(keys: &Table, step: Step) -> String {
    // "Left" alone could be an arrow key.
    let key = |act| match keys.of(act)[0] {
        Some(Press::Mouse(MouseButton::Left)) => "the left mouse button".into(),
        Some(Press::Mouse(MouseButton::Right)) => "the right mouse button".into(),
        _ => keys.name(act).unwrap_or_else(|| "a key you choose".into()),
    };
    match step {
        Step::Gather => format!("Stand by a plant and hold {}", key(Act::Use)),
        Step::Cook => format!("Stand before the oven and press {}", key(Act::Use)),
        Step::Craft => format!("Stand at the workbench and press {}", key(Act::Use)),
        Step::Trade => format!("Stand before Marit and press {}", key(Act::Use)),
        Step::Store => format!("Stand by the chest and press {}", key(Act::Use)),
        Step::Block => format!("Wear a shield, face Roderic and hold {}", key(Act::Second)),
        Step::Roll => format!("Walk and press {}", key(Act::Roll)),
        Step::Hit => format!(
            "Roll away from its sword, then strike with {}",
            key(Act::First)
        ),
        Step::Cast => format!(
            "Choose with {}, then cast at a bowl with {}",
            keys.several(&ELEMENTS).unwrap_or_default(),
            key(Act::First)
        ),
    }
}
/// What just happened, newest at the bottom.
fn log(o: &mut Page, p: &Session, y: f32) {
    for (n, (text, age)) in p.log.iter().rev().enumerate() {
        let first = o.dots.len();
        o.rim_text(10., y - n as f32 * 17., text, SMALL, CREAM);
        o.fade(first, ((facts::LOG_TIME - age) / 0.8).clamp(0., 1.));
    }
}

/// Seconds the line about death stays.
const BANNER: f32 = 6.;
/// The line of keys after the start, without what has no key.
fn tips(keys: &Table) -> Vec<(Option<String>, &'static str)> {
    let mouse = |act| matches!(keys.of(act)[0], Some(Press::Mouse(_)));
    let all = [
        (keys.several(&WALK), "Move"),
        (keys.name(Act::Cursor), "To the cursor"),
        (keys.several(&ELEMENTS), "Element"),
        if mouse(Act::First) && mouse(Act::Second) {
            (keys.name(Act::Third), "or mouse: cast")
        } else {
            (keys.several(&CASTS), "Cast")
        },
        (keys.name(Act::Sprint), "Sprint or dash"),
        (keys.name(Act::Use), "Take or work"),
        (keys.name(Act::Help), "All keys"),
    ];
    // Very long names would push the others off the page.
    let short = |key: &String| Page::width(key, SMALL) < 110.;
    all.into_iter()
        .filter(|(key, _)| key.as_ref().is_some_and(short))
        .collect()
}
/// One line at the top: how to play, paused, or fallen.
fn banner(o: &mut Page, p: &Session, s: &Snapshot, view: &View) {
    let plate = |o: &mut Page, y: f32, parts: &[(Option<String>, &str)]| {
        let part = |(key, word): &(Option<String>, &str)| {
            let key = (key.as_ref()).map_or(0., |key| Page::key_width(key) + 5.);
            key + Page::width(word, SMALL) + 12.
        };
        let w = parts.iter().map(part).sum::<f32>() + 4.;
        let r = Rect::new(((o.w - w) * 0.5).round(), y, w, 28.);
        o.panel(r);
        let mut x = r.x + 8.;
        for (key, word) in parts {
            if let Some(key) = key {
                x = o.key(x, r.y + 14., key) + 5.;
            }
            x = o.text(x, r.y + 18.5, word, SMALL, CREAM) + 12.;
        }
    };
    if let Some(why) = &p.disconnected {
        plate(o, o.h * 0.3, &[(None, "Disconnected"), (None, why)]);
        return;
    } else if p
        .launcher
        .as_ref()
        .is_some_and(|l| !l.deeds(p.paused).is_empty())
    {
        // It has a panel of its own.
        return;
    } else if p.paused {
        // Esc goes on as well, and nobody can take that key away.
        let on = p.keys.name(Act::Talk).or(Some("Esc".into()));
        let pause = if p.remote.is_some() {
            "The world is still running"
        } else {
            "Paused"
        };
        let mut parts = vec![(None, pause), (on, "Go on")];
        let help = p.keys.name(Act::Help);
        parts.extend(help.map(|key| (Some(key), "Help")));
        plate(o, o.h * 0.3, &parts);
    } else if let Some(r) = s.controlled().rope {
        let progress = format!(
            "Hold against the pull   {}%",
            100 * r.age / bellward_effects::sim::mounts::HOLD
        );
        plate(o, 0., &[(p.keys.name(Act::Lasso), &progress)]);
        return;
    } else if let Some(j) = s.controlled().saddle.or_else(|| {
        s.play
            .as_ref()?
            .closest_mount(&s.actors, s.you(), bellward_effects::sim::mounts::REACH)
    }) && let Some(m) = s.play.as_ref().unwrap().fighters[j].mount.as_ref()
    {
        let play = s.play.as_ref().unwrap();
        let f = &play.fighters[j];
        let a = &s.actors[j];
        let kind = a.kind.beast().unwrap();
        let word = if s.controlled().saddle.is_some() {
            "Dismount"
        } else {
            "Mount"
        };
        let details = format!(
            "{}   Lv {}   {:.0} m   Health {:.0}/{:.0}   Stamina {:.0}/{:.0}   Pack {}/{}",
            kind.name(),
            m.level(),
            m.metres,
            a.hp,
            play.most_health(j),
            f.stamina,
            f.stamina_limit(&play.balance),
            m.pack.len(),
            m.capacity(kind)
        );
        plate(o, 0., &[(None, &details), (p.keys.name(Act::Mount), word)]);
        return;
    } else if s.you() != s.local {
        let who = format!("You lead {}", crate::grounds::title(s, s.you()));
        plate(
            o,
            0.,
            &[(None, &who), (p.keys.name(Act::Possess), "Return")],
        );
    } else if let Some(w) = s.controlled().wisp {
        let light = if w.dark { "Wisp, light hidden" } else { "Wisp" };
        plate(o, 0., &[(None, light), (p.keys.name(Act::Wisp), "Land")]);
    } else if s.actors[s.you()].hp <= 0. {
        let ghost = &s.controlled().ghost;
        let line = match ghost {
            Some(g) if g.bound => "You fell. Somebody can still revive you",
            Some(_) => "You are a ghost. Your grave is on the map",
            None => "You fell",
        };
        let mut parts = vec![(None, line)];
        // It says so once and then leaves the view. A saved world does not begin again.
        let left = match ghost {
            Some(g) => (BANNER - g.age as f32 / 60.).clamp(0., 1.),
            None => 1.,
        };
        if left <= 0. {
            parts.clear();
        } else if p.world.is_none()
            && p.remote.is_none()
            && let Some(key) = p.keys.name(Act::Again)
        {
            parts.push((Some(key), "Start again"));
        }
        let top = view.tip || p.drill != 0;
        if !parts.is_empty() {
            let first = o.dots.len();
            plate(o, if top { 32. } else { 0. }, &parts);
            o.fade(first, left);
        }
    }
    if view.tip {
        plate(o, 0., &tips(&p.keys));
    } else if p.drill != 0 && s.you() == s.local && s.controlled().wisp.is_none() {
        let drill = format!("Drill: {}", DRILLS[p.drill]);
        plate(o, 0., &[(p.keys.name(Act::Drill), &drill)]);
    }
}

/// Health of the others when hurt or under the cursor.
fn others(o: &mut Page, p: &Session, g: &Range) {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let size = Vec2::new(o.w, o.h);
    // A bound ghost is found at its body, a free one where it walks.
    let seen = |j: usize| match s.actors[j].kind {
        Body::Gone => s.self_of(j),
        _ => &s.actors[j],
    };
    let lift = s.self_of(s.you()).lift;
    let cursor = g.frame.cam.mouse(g.cursor, lift + 0.9);
    let visible = |j: usize| {
        let f = &play.fighters[j];
        j != s.you()
            && f.wisp.is_none()
            && !f.beast.as_ref().is_some_and(|b| b.buried())
            && g.frame.figures.selected(j)
    };
    let near = (0..play.fighters.len())
        .filter(|&j| visible(j))
        .filter(|j| (seen(*j).lift - lift).abs() < 1.5)
        .map(|j| (j, seen(j).at.distance(cursor)))
        .filter(|(_, d)| *d < 0.75 && p.hover.is_none())
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(j, _)| j);
    for (j, f) in play.fighters.iter().enumerate() {
        if !visible(j) {
            continue;
        }
        let a = &s.actors[j];
        let (hp, most) = (a.hp, play.most_health(j));
        // An animal has no name to show, and says nothing when it is dead.
        let aimed = near == Some(j) && f.beast.is_none();
        if g.frame.covered(a.at, a.lift) {
            continue;
        }
        // In a fight from the start screen one always sees who is on which side.
        let friend = p.launcher.as_ref().and_then(|l| l.friend(j));
        if hp >= most && !aimed && friend.is_none() || hp <= 0. && !aimed {
            continue;
        }
        let free = f.ghost.as_ref().filter(|g| !g.bound);
        let me = seen(j);
        let mut head = free.map_or(f, |g| &g.form).joints(me, s.tick)[4];
        if f.beast.is_some() {
            // Clear of ears and antlers.
            head.y = f.crown(me, s.tick) - 0.24;
        }
        let at = project(&g.frame.uniforms, size, head + Vec3::Y * (me.lift + 0.42));
        if at.min(size - at).min_element() < 12. {
            continue;
        }
        let name = called(p, f);
        if free.is_some() {
            o.rimmed(at.x, at.y, &format!("{name}, a ghost"), SMALL, CREAM);
            continue;
        }
        if hp <= 0. {
            o.icon(Icon::named("fallen"), at, 22., 1.);
            o.rimmed(at.x, at.y - 18., &format!("{name}, fallen"), SMALL, CREAM);
            continue;
        }
        let r = Rect::new(at.x - 28., at.y - 3., 56., 5.);
        o.fill(r.grow(1.), 0., INK, 0.9);
        let tone = if friend == Some(true) { PARTY } else { BLOOD };
        o.meter(r, hp / most, tone);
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
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let mut hits = play
        .cues
        .iter()
        .filter(|c| {
            matches!(c.kind, CueKind::Hit)
                && c.age < 48
                && c.amount > 0.
                && g.frame.figures.selected(c.owner)
                && !g.frame.covered(c.at, c.lift)
        })
        .peekable();
    if hits.peek().is_none() {
        return;
    }
    let size = Vec2::new(o.w, o.h);
    let heads: Vec<_> = play
        .fighters
        .iter()
        .enumerate()
        .filter(|(j, _)| g.frame.figures.selected(*j))
        .filter_map(|(j, fighter)| {
            let a = &s.actors[j];
            if a.kind == Body::Gone || g.frame.covered(a.at, a.lift) {
                return None;
            }
            let head = fighter.joints(a, s.tick)[4] + Vec3::Y * a.lift;
            Some((j, project(&g.frame.uniforms, size, head)))
        })
        .collect();
    for c in hits {
        splat(o, g, c, &heads);
    }
}
fn splat(o: &mut Page, g: &Range, c: &Cue, heads: &[(usize, Vec2)]) {
    let s = super::state(g);
    let size = Vec2::new(o.w, o.h);
    let onto = |p: Vec3| project(&g.frame.uniforms, size, p);
    let head = Vec3::new(c.at.x, c.lift + c.height, c.at.y);
    let since = |ticks: u32| (ticks as f32 - s.lag).max(0.);
    let t = since(c.age);
    let impact = (c.impact_age as f32 / 10.).min(1.);
    let seed = ((s.tick - c.elapsed) % 59 * 37 + c.owner as u32 * 13) % 59;
    // Start clear of the health bar over the same head.
    let mut center =
        onto(head) + damage_drift(since(c.elapsed), since(c.age), seed) - Vec2::Y * 14.;
    for &(j, other) in heads {
        if j == c.owner {
            continue;
        }
        let delta = center - other;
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
fn damage_drift(elapsed: f32, released: f32, seed: u32) -> Vec2 {
    let t = elapsed / 60.;
    let phase = seed as f32 * 0.83;
    let dir = if seed.is_multiple_of(2) { 1. } else { -1. };
    let lift = 1. - (-3.4 * t).exp();
    let drift = (1. - (-1.7 * t).exp()) * (22. + 7. * phase.cos());
    let away = released / 48.;
    Vec2::new(
        dir * (6. + drift + 9. * (t * 2.47 + phase).sin() * lift + away * 9.),
        -15. - (24. + 4. * phase.sin()) * lift - t.min(5.) * 3. - 19. * away * away,
    )
}
#[test]
fn crowd_damage_ignores_hidden_victims_and_their_heads() {
    let mut g = Range::default();
    g.server = bellward_effects::sim::Server::grounds(35);
    let (actors, play) = g.server.stage();
    actors[0].at = Vec2::ZERO;
    actors.truncate(1);
    actors.resize(102, actors[0]);
    play.fighters.resize(102, play.fighters[0].clone());
    for a in &mut actors[1..101] {
        a.at = Vec2::X * 2.;
    }
    actors[101].at = Vec2::X * 3.;
    play.cues.push(Cue {
        kind: CueKind::Hit,
        owner: 101,
        at: actors[101].at,
        end: Vec2::ZERO,
        hand: 0,
        amount: 10.,
        shown: 10.,
        age: 0,
        impact_age: 0,
        elapsed: 0,
        lift: 0.,
        height: 1.6,
    });
    g.frame.figures.select(g.server.snapshot(), 0, 0);
    g.frame.uniforms[0] = [0.2, 0., 0., 0.];
    let labels = |g: &Range| {
        let mut page = Page::sized(1280., 720.);
        damage(&mut page, g);
        page.dots.first().map(|d| d.position)
    };
    assert_eq!(labels(&g), None);
    g.server.stage().1.cues[0].owner = 1;
    let visible = labels(&g).unwrap();
    // Keep the tick fixed so the drift seed stays the same.
    g.shown = Some(g.server.snapshot().clone());
    g.shown.as_mut().unwrap().actors[101].at = Vec2::X * 20.;
    assert_eq!(labels(&g), Some(visible));
}
#[test]
fn damage_lifts_and_drifts_before_and_after_release() {
    for seed in 0..59 {
        let start = damage_drift(0., 0., seed);
        let held = damage_drift(36., 0., seed);
        let end = damage_drift(74., 38., seed);
        assert!(held.y < start.y - 12. && end.y < held.y - 10.);
        assert!(held.x.abs() > start.x.abs());
        assert!(end.x.abs() < 80.);
    }
}
/// What is drawn over the world keeps its distance to its target at any display rate.
#[test]
fn world_labels_stand_still_on_their_targets_while_walking() {
    use bellward_effects::sim::Pad;
    for rate in [60., 144., 165.] {
        let mut g = Range::default();
        let mut s = Session::default();
        s.reset(&mut g);
        g.playing = true;
        g.cursor = Vec2::new(0.7, 0.1);
        (s.queued, s.stack) = (Some(1), 2);
        let (actors, play) = g.server.stage();
        // Alone on open ground, with one hurt person and one item beside the way.
        actors.truncate(8);
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = Vec2::new(-18., i as f32 * 2. - 14.);
        }
        actors[0].at = Vec2::new(-2., 14.);
        actors[1].at = Vec2::new(1., 11.5);
        actors[1].hp = 50.;
        play.items.truncate(1);
        play.items[0].at = Vec2::new(0.6, 14.4);
        s.hold(Pad {
            movement: Vec2::X,
            ..Pad::default()
        });
        let size = Page::size(1.6);
        let mut m = Motion::default();
        let mut seen: [Vec<Vec2>; 3] = Default::default();
        for _ in 0..(2.2 * rate) as u32 {
            s.draw(&mut g, 1. / rate, 1.6);
            m.step(1. / rate, &s, &g);
            let v = g.view();
            let f = &v.play.as_ref().unwrap().fighters;
            let onto = |p: Vec2, h| project(&g.frame.uniforms, size, Vec3::new(p.x, h, p.y));
            let head = f[1].joints(&v.actors[1], v.tick)[4];
            let item = v.play.as_ref().unwrap().items[0].at;
            let targets = [
                onto(v.actors[0].at, 0.95),
                onto(item, 0.),
                onto(Vec2::new(head.x, head.z), head.y),
            ];
            for (k, to) in targets.into_iter().enumerate() {
                let mut o = Page {
                    w: size.x,
                    h: size.y,
                    scale: 2.,
                    dots: vec![],
                };
                match k {
                    0 => runes_by_the_player(&mut o, &s, &g, &m),
                    1 => prompt(&mut o, &s, &g, &f[0]),
                    _ => others(&mut o, &s, &g),
                }
                if let Some(d) = o.dots.first() {
                    let [x, y, _] = d.position;
                    let at = Vec2::new(x + 1., 1. - y) * 0.5 * size;
                    seen[k].push(at - to);
                }
            }
        }
        for (k, all) in seen.iter().enumerate() {
            // The stones settle in place first.
            let all = &all[if k == 0 { rate as usize } else { 0 }..];
            assert!(all.len() > 20, "{rate} {k}: {}", all.len());
            let far = all.iter().map(|p| p.distance(all[0])).fold(0., f32::max);
            // Half a pixel of the display each way.
            assert!(far < 0.75, "{rate} {k}: {far}");
        }
    }
}
/// A hurt animal has a bar over its head, and one in health has none.
#[test]
fn a_hurt_animal_has_its_bar_over_its_head() {
    use bellward_effects::sim::{Beast, Body, Numbers, beasts::Animal};
    for &kind in Beast::ALL {
        let mut g = Range::default();
        let mut s = Session::default();
        s.field = false;
        s.reset(&mut g);
        let (actors, play) = g.server.stage();
        let mut mobs = play.fighters.iter();
        let j = mobs.position(|f| f.beast.is_some()).unwrap();
        // Not every kind has a herd in this land.
        actors[j].kind = Body::Beast(kind);
        play.fighters[j].beast = Some(Box::new(Animal::new(kind, 1)));
        let me = actors[0];
        (actors[j].at, actors[j].lift) = (me.at + Vec2::new(-3., 1.), me.lift);
        let size = Page::size(1.6);
        for (share, buried) in [(1., false), (0.5, false), (0.5, true)] {
            if buried {
                if kind != Beast::Scorpion {
                    continue;
                }
                g.server.stage().1.fighters[j].beast.as_mut().unwrap().place =
                    bellward_effects::sim::beasts::Place::Sand;
            }
            g.server.stage().0[j].hp = Numbers::default().animal(kind).health * share;
            s.draw(&mut g, 1. / 60., 1.6);
            let mut o = Page {
                w: size.x,
                h: size.y,
                scale: 2.,
                dots: vec![],
            };
            others(&mut o, &s, &g);
            assert_eq!(o.dots.is_empty(), share == 1. || buried, "{}", kind.name());
            if let Some(d) = o.dots.first() {
                let v = g.view();
                let f = &v.play.as_ref().unwrap().fighters[j];
                let mut head = f.joints(&v.actors[j], v.tick)[4];
                head.y += v.actors[j].lift;
                let to = project(&g.frame.uniforms, size, head);
                let [x, y, _] = d.position;
                let off = Vec2::new(x + 1., 1. - y) * 0.5 * size - to;
                assert!(off.x.abs() < 40. && (-90. ..0.).contains(&off.y), "{off}");
            }
        }
    }
}
/// The stones stay in place on the screen, as the camera follows the player.
#[test]
fn queued_stones_do_not_shake_on_a_fast_display() {
    use bellward_effects::sim::Pad;
    let mut g = Range::default();
    let mut s = Session::default();
    s.reset(&mut g);
    g.playing = true;
    g.cursor = Vec2::new(0.7, 0.1);
    s.queued = Some(1);
    s.hold(Pad {
        movement: Vec2::NEG_Y * 0.5,
        ..Pad::default()
    });
    let size = Page::size(1.6);
    let mut m = Motion::default();
    let mut last = Vec2::ZERO;
    for i in 0..200 {
        s.draw(&mut g, 1. / 144., 1.6);
        m.step(1. / 144., &s, &g);
        let mut o = Page {
            w: size.x,
            h: size.y,
            scale: 2.,
            dots: vec![],
        };
        runes_by_the_player(&mut o, &s, &g, &m);
        let [x, y, _] = o.dots[0].position;
        let at = Vec2::new(x, y) * 0.5 * size;
        assert!(i < 120 || at.distance(last) < 0.1, "{}", at.distance(last));
        last = at;
    }
}
