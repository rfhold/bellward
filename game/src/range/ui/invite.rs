//! The line beside somebody who has invited the player.
use super::page::*;
use crate::{company, grounds::Session, keys::Act};
use bellward_effects::Range;
use bevy::math::{Vec2, Vec3};

pub fn paint(o: &mut Page, p: &Session, g: &Range) {
    if p.paused {
        return;
    }
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let size = Vec2::new(o.w, o.h);
    for i in company::waiting(p, g) {
        let who = s.actors[i].at;
        let at = project(&g.frame.uniforms, size, Vec3::new(who.x, 0.9, who.y));
        if at.min(size - at).min_element() < 12. {
            continue;
        }
        let name = super::hud::called(p, &play.fighters[i]);
        let text = format!("{name} invites you into their party");
        let key = p.keys.name(Act::Invite);
        let (w, h) = (Page::width(&text, SMALL) + Page::cap_width(&key) + 14., 27.);
        let x = at.x + 0.75 * o.w / g.frame.cam.width;
        let r = Rect {
            w,
            h,
            ..o.crisp(Rect::new(x.min(o.w - w - 4.), at.y - h * 0.5, w, h))
        };
        o.sheet(r);
        let x = o.cap(r.x + 6., r.y + 13.5, &key);
        o.text(x, r.y + 18., &text, SMALL, CREAM);
    }
}
