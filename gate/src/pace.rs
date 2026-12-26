use crate::{
    history::{Happening, History, PaceMark},
    server::Limits,
    text::now_ms,
};
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

/// Waking entries that are not yet part of an event.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Waiting {
    newest: u64,
    urgent_since: Option<u64>,
    other_since: Option<u64>,
    party_since: Option<u64>,
    /// When the last waking entry came, also when it is no longer waiting.
    last: u64,
}

impl Waiting {
    fn add(&mut self, id: u64, at: u64, what: &Happening) {
        self.newest = self.newest.max(id);
        self.last = self.last.max(at);
        let since = if what.kind.urgent() {
            &mut self.urgent_since
        } else if what.party == Some(true) {
            &mut self.party_since
        } else {
            &mut self.other_since
        };
        since.get_or_insert(at);
    }
}

/// Decides for each character when the next event is due. What it needs to
/// go on after a restart lies in the history, not here.
#[derive(Default)]
pub struct Pacer(Mutex<HashMap<String, Waiting>>);

impl Pacer {
    fn all(&self) -> MutexGuard<'_, HashMap<String, Waiting>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes up what was waiting when the world was last closed.
    pub fn resume(&self, who: &str, history: &dyn History) {
        self.all()
            .entry(who.into())
            .or_insert_with(|| left_over(who, history));
    }

    /// When the last waking entry came, 0 if none did since the start.
    pub fn last(&self, who: &str) -> u64 {
        self.all().get(who).map_or(0, |w| w.last)
    }

    pub fn record(&self, who: &str, history: &dyn History, what: Happening) -> u64 {
        let at = now_ms();
        let mut all = self.all();
        let waiting = all
            .entry(who.into())
            .or_insert_with(|| left_over(who, history));
        let id = history.append(who, at, what.clone());
        if what.wakes {
            waiting.add(id, at, &what);
        }
        id
    }

    /// Marks what is due and returns whether anything was, and how long
    /// until the next.
    pub fn turn(&self, history: &dyn History, limits: &Limits) -> (bool, Option<Duration>) {
        let now = now_ms();
        let (mut any, mut next) = (false, None::<u64>);
        for (who, waiting) in self.all().iter_mut() {
            if waiting.newest == 0 {
                continue;
            }
            let mut mark = history.pace(who);
            mark.times.retain(|t| *t <= now && now - t < hour(limits));
            let at = due(waiting, &mark, limits);
            if at <= now {
                mark.upto = waiting.newest;
                mark.times.push(now);
                history.set_pace(who, mark);
                *waiting = Waiting {
                    last: waiting.last,
                    ..Waiting::default()
                };
                any = true;
            } else {
                next = Some(next.map_or(at, |n| n.min(at)));
            }
        }
        (any, next.map(|n| Duration::from_millis(n - now)))
    }
}

fn hour(limits: &Limits) -> u64 {
    limits.hour.as_millis() as u64
}

fn left_over(who: &str, history: &dyn History) -> Waiting {
    let mut waiting = Waiting::default();
    for e in history.after(who, history.pace(who).upto, usize::MAX) {
        if e.what.wakes {
            waiting.add(e.id, e.at, &e.what);
        }
    }
    waiting
}

fn due(waiting: &Waiting, mark: &PaceMark, l: &Limits) -> u64 {
    let ms = |d: Duration| d.as_millis() as u64;
    let gap = mark.times.last().map_or(0, |t| t + ms(l.gap));
    let slot = |allowed: usize| match mark.times.len().checked_sub(allowed.max(1)) {
        Some(i) => mark.times[i] + ms(l.hour),
        None => 0,
    };
    let urgent = waiting
        .urgent_since
        .map(|t| (t + ms(l.settle_urgent)).max(slot(l.per_hour)));
    let slot = slot(l.per_hour.saturating_sub(l.kept_for_urgent));
    let other = waiting.other_since.map(|t| (t + ms(l.settle)).max(slot));
    let party = waiting
        .party_since
        .map(|t| (t + ms(l.settle_party)).max(slot));
    let all = [urgent, other, party];
    all.into_iter().flatten().min().unwrap_or(0).max(gap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Kind;

    const HOUR: u64 = 3_600_000;

    fn waiting(urgent: Option<u64>, other: Option<u64>) -> Waiting {
        Waiting {
            newest: 1,
            urgent_since: urgent,
            other_since: other,
            ..Waiting::default()
        }
    }

    #[test]
    fn a_second_apart_and_urgent_settles_sooner() {
        let l = Limits::default();
        let none = PaceMark::default();
        assert_eq!(due(&waiting(None, Some(1000)), &none, &l), 1400);
        assert_eq!(due(&waiting(Some(1100), Some(1000)), &none, &l), 1300);
        let mark = PaceMark {
            upto: 0,
            times: vec![1000],
        };
        assert_eq!(due(&waiting(Some(1100), None), &mark, &l), 2000);
    }

    #[test]
    fn texts_to_the_party_gather_until_something_else_wakes() {
        let l = Limits::default();
        let none = PaceMark::default();
        let mut w = Waiting::default();
        let text = |party| Happening::new(Kind::SpokenTo, "Wren, ore?").to_party(party);
        w.add(1, 1000, &text(true));
        w.add(2, 1300, &text(true));
        assert_eq!((w.newest, due(&w, &none, &l)), (2, 2500));
        // Whoever stands near gets an answer sooner, and it takes the others along.
        w.add(3, 1400, &text(false));
        assert_eq!((w.newest, due(&w, &none, &l)), (3, 1800));
    }

    #[test]
    fn an_hour_has_its_limit_and_the_last_are_for_urgent_ones() {
        let l = Limits::default();
        let mut now = 1_000_000;
        let (mut others, mut urgents) = (0, 0);
        let mut mark = PaceMark::default();
        let start = now;
        while now < start + HOUR {
            mark.times.retain(|t| now - t < HOUR);
            if due(&waiting(None, Some(now - 10_000)), &mark, &l) <= now {
                mark.times.push(now);
                others += 1;
            }
            now += 1000;
            if others == l.per_hour - l.kept_for_urgent {
                break;
            }
        }
        while now < start + HOUR {
            assert!(due(&waiting(None, Some(now - 10_000)), &mark, &l) > now);
            if due(&waiting(Some(now - 10_000), None), &mark, &l) <= now {
                mark.times.push(now);
                urgents += 1;
            }
            now += 1000;
        }
        assert_eq!((others, urgents), (200, 40));
    }
}
