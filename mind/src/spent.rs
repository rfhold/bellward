//! Where a script spends its time: the lines at which it waits, and what ran just before.
use crate::watch::Trail;
use std::collections::{BTreeMap, VecDeque};

/// Older time is forgotten.
const MINUTES: u64 = 10;
/// More places do not help the author.
const PLACES: usize = 4;
/// Lines shown for one place.
const LINES: usize = 3;

/// A line at which the script waited. One line is here twice if two branches lead to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Spent {
    pub line: u32,
    pub seconds: f64,
    /// The last lines that ran, each with its number. The last one is the line that waited.
    pub code: String,
}
#[derive(Default)]
pub(crate) struct Clock {
    /// What ran before it waited, and since when that is not counted yet.
    at: Option<(Trail, f64)>,
    minutes: VecDeque<(u64, BTreeMap<Trail, f64>)>,
}
impl Clock {
    pub fn waits(&mut self, trail: Option<Trail>, now: f64) {
        let minute = (now / 60.) as u64;
        if let Some((trail, since)) = self.at {
            if self.minutes.back().is_none_or(|m| m.0 != minute) {
                self.minutes.push_back((minute, BTreeMap::new()));
            }
            if let Some((_, trails)) = self.minutes.back_mut() {
                *trails.entry(trail).or_default() += now - since;
            }
        }
        while (self.minutes.front()).is_some_and(|m| m.0 + MINUTES <= minute) {
            self.minutes.pop_front();
        }
        self.at = trail.map(|trail| (trail, now));
    }
    /// The longest first, none under a second.
    pub fn most(&self, text: &str) -> Vec<Spent> {
        let acts: Vec<_> = text.lines().map(acts).collect();
        let mut sum = BTreeMap::<Vec<u32>, f64>::new();
        for (trail, seconds) in self.minutes.iter().flat_map(|m| &m.1) {
            *sum.entry(shown(trail, &acts)).or_default() += seconds;
        }
        let mut all: Vec<_> = sum.into_iter().filter(|s| s.1 >= 1.).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all.truncate(PLACES);
        (all.into_iter())
            .map(|(lines, seconds)| Spent {
                line: lines.last().copied().unwrap_or(0),
                seconds,
                code: (lines.into_iter())
                    .filter_map(|n| Some(format!("{n}: {}", crate::help::code(text, n)?)))
                    .collect::<Vec<_>>()
                    .join("\n"),
            })
            .collect()
    }
}
/// The waiting line and those before it that did something, in the order in which they ran.
fn shown(trail: &Trail, acts: &[bool]) -> Vec<u32> {
    let mut lines = vec![];
    for &line in trail.iter().take_while(|line| **line > 0) {
        let act = acts.get(line as usize - 1).copied().unwrap_or(false);
        if lines.is_empty() || (act && lines.len() < LINES && !lines.contains(&line)) {
            lines.push(line);
        }
    }
    lines.reverse();
    lines
}
/// Not a line that only opens or closes a branch or a loop. It runs whichever way it goes, and
/// `if near then` above the lines of the `else` would tell the author the opposite.
fn acts(line: &str) -> bool {
    let line = line.split("--").next().unwrap_or("").trim();
    let word = (line
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next())
    .unwrap_or("");
    let closes = matches!(word, "else" | "elseif" | "end" | "until");
    let opens = matches!(word, "if" | "while" | "for" | "repeat")
        && ["then", "do", "repeat"].iter().any(|w| line.ends_with(w));
    !closes && !opens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trail(lines: &[u32]) -> Trail {
        let mut trail = Trail::default();
        trail[..lines.len()].copy_from_slice(lines);
        trail
    }
    #[test]
    fn only_the_last_minutes_count() {
        let mut clock = Clock::default();
        for t in 0..=1200 {
            clock.waits(Some(trail(if t < 900 { &[2] } else { &[4, 2] })), t as f64);
        }
        clock.waits(None, 1201.);
        clock.waits(Some(trail(&[1])), 1500.);
        let most = clock.most("one\ntwo\n\nfour");
        assert_eq!(most.len(), 1, "{most:?}");
        assert_eq!(
            (most[0].line, most[0].code.as_str()),
            (4, "2: two\n4: four")
        );
        assert!((200. ..=301.).contains(&most[0].seconds), "{most:?}");
    }
    #[test]
    fn lines_that_only_decide_are_left_out() {
        for line in [
            "  if who then -- near",
            "else",
            "end)",
            "while true do",
            "elseif a then",
        ] {
            assert!(!acts(line), "{line}");
        }
        for line in [
            "if a then go_to(b) end",
            "  wait(1)",
            "format(a)",
            "ending = 1",
        ] {
            assert!(acts(line), "{line}");
        }
        let acts = [true, false, true, true, true, false, true];
        assert_eq!(shown(&trail(&[7, 6, 5, 7, 4, 3, 2, 1]), &acts), [4, 5, 7]);
        assert_eq!(shown(&trail(&[6, 2]), &acts), [6]);
    }
}
