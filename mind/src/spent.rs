//! Where a script spends its time: the lines at which it waits.
use std::collections::{BTreeMap, VecDeque};

/// Older time is forgotten.
const MINUTES: u64 = 10;
/// More lines do not help the author.
const LINES: usize = 4;

/// A line at which the script waited.
#[derive(Clone, Debug, PartialEq)]
pub struct Spent {
    pub line: u32,
    pub seconds: f64,
    /// Ends with that line, with the two before it to know the branch by.
    pub code: String,
}
#[derive(Default)]
pub(crate) struct Clock {
    /// The line it waits at, and since when that is not counted yet.
    at: Option<(u32, f64)>,
    minutes: VecDeque<(u64, BTreeMap<u32, f64>)>,
}
impl Clock {
    pub fn waits(&mut self, line: Option<u32>, now: f64) {
        let minute = (now / 60.) as u64;
        if let Some((line, since)) = self.at {
            if self.minutes.back().is_none_or(|m| m.0 != minute) {
                self.minutes.push_back((minute, BTreeMap::new()));
            }
            if let Some((_, lines)) = self.minutes.back_mut() {
                *lines.entry(line).or_default() += now - since;
            }
        }
        while (self.minutes.front()).is_some_and(|m| m.0 + MINUTES <= minute) {
            self.minutes.pop_front();
        }
        self.at = line.map(|line| (line, now));
    }
    /// The longest first, none under a second.
    pub fn most(&self, text: &str) -> Vec<Spent> {
        let mut sum = BTreeMap::<u32, f64>::new();
        for (line, seconds) in self.minutes.iter().flat_map(|m| &m.1) {
            *sum.entry(*line).or_default() += seconds;
        }
        let mut all: Vec<_> = sum.into_iter().filter(|s| s.1 >= 1.).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all.truncate(LINES);
        (all.into_iter())
            .map(|(line, seconds)| Spent {
                line,
                seconds,
                code: (line.saturating_sub(2)..=line)
                    .filter_map(|n| crate::help::code(text, n))
                    .collect::<Vec<_>>()
                    .join("\n"),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_minutes_count() {
        let mut clock = Clock::default();
        for t in 0..=1200 {
            clock.waits(Some(if t < 900 { 2 } else { 4 }), t as f64);
        }
        clock.waits(None, 1201.);
        clock.waits(Some(1), 1500.);
        let most = clock.most("one\ntwo\n\nfour");
        assert_eq!(most.len(), 1, "{most:?}");
        assert_eq!((most[0].line, most[0].code.as_str()), (4, "two\nfour"));
        assert!((200. ..=301.).contains(&most[0].seconds), "{most:?}");
    }
}
