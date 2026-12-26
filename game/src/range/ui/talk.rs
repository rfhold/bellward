//! What characters say, above their heads.
use super::page::*;
use crate::grounds::Session;
use bellward_effects::{Range, bots::Spoken, sim::DT};
use bevy::math::{Vec2, Vec3};

const WIDE: f32 = 210.;
/// Seconds that two lines stay, and more for each letter.
const STAY: f32 = 1.6;
const LETTER: f32 = 0.03;

/// The letters that the font has.
fn plain(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201c}' | '\u{201d}' => '"',
            '\u{2013}' | '\u{2014}' => '-',
            ' '..='~' => c,
            _ => '?',
        })
        .collect()
}
/// The two lines to show after so many seconds, and how strong. A long text goes on in turns.
fn part(text: &str, mut age: f32) -> Option<(Vec<String>, f32)> {
    let mut lines = vec![];
    for line in Page::lines(WIDE, &plain(text), SMALL) {
        // A word wider than the line is cut.
        let mut line = line;
        while Page::width(&line, SMALL) > WIDE * 1.2 {
            line.pop();
        }
        lines.push(line);
    }
    for two in lines.chunks(2) {
        let letters: usize = two.iter().map(String::len).sum();
        let stay = STAY + LETTER * letters as f32;
        if age < stay {
            let strong = (age / 0.12).min((stay - age) / 0.4).clamp(0., 1.);
            return Some((two.to_vec(), strong));
        }
        age -= stay;
    }
    None
}
pub fn paint(o: &mut Page, p: &Session, g: &Range) {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let size = Vec2::new(o.w, o.h);
    let bots = p.world.as_ref().map_or(&p.bots, |w| &w.bots);
    for (j, f) in play.fighters.iter().enumerate() {
        // What went to the party of others stays with them.
        let mine =
            |w: &&Spoken| w.by == j && !w.signal && (!w.party || j == 0 || w.heard.contains(&0));
        let Some(said) = bots.spoken.iter().rfind(mine) else {
            continue;
        };
        let age = s.tick.saturating_sub(said.tick) as f32 * DT;
        let Some((lines, strong)) = part(&said.text, age) else {
            continue;
        };
        // Only the dead hear the dead near them, and only they see where one stands.
        let dead = play.fighters[0].ghost.is_some();
        if f.ghost.is_some() && j != 0 && !(dead && said.heard.contains(&0)) {
            continue;
        }
        let head = f.ghost.as_ref().map_or_else(
            || f.joints(&s.actors[j], s.tick),
            |g| g.form.joints(&g.me, s.tick),
        )[4];
        let at = project(&g.frame.uniforms, size, head + Vec3::Y * 0.42);
        if at.min(size - at).min_element() < 12. {
            continue;
        }
        let first = o.dots.len();
        for (i, line) in lines.iter().rev().enumerate() {
            let half = Page::width(line, SMALL) * 0.5 + 8.;
            let x = at.x.clamp(half, (o.w - half).max(half));
            // Clear of the health and the name over the same head.
            o.rimmed(
                x,
                at.y - 28. - 16. * i as f32,
                line,
                SMALL,
                if said.party { PARTY } else { CREAM },
            );
        }
        o.fade(first, strong);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_shown_two_lines_at_a_time() {
        let text = (10..39).map(|n| format!("word{n} ")).collect::<String>();
        assert!(text.trim().len() > 195, "close to the longest text");
        let mut shown = vec![];
        for tick in 0..960 {
            if let Some((lines, _)) = part(text.trim(), tick as f32 * DT) {
                assert!(lines.len() <= 2);
                assert!(lines.iter().all(|l| Page::width(l, SMALL) <= WIDE));
                if shown.last() != Some(&lines) {
                    shown.push(lines);
                }
            }
        }
        assert_eq!(shown.concat().join(" "), text.trim());
        assert!(part("hi", 9.).is_none());
        assert_eq!(part("\u{201c}J\u{e4}\u{201d}", 1.).unwrap().0, ["\"J?\""]);
    }
}
