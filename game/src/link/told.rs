//! What happened to a character, told so that an author can learn from it: a fight is one line
//! when it begins and a short account when it is over.
use crate::sim::{Action, DT, Snapshot, rules::Event, teleport::CIRCLES};
use bellward_gate::{Happening, Kind};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Seconds without a blow after which a fight is over.
const CALM: f32 = 8.;

#[derive(Default)]
struct Fight {
    began: u32,
    last: u32,
    /// The first blow against me has been told.
    told: bool,
    /// Health taken from me and by me, by person and by what did it.
    taken: BTreeMap<(usize, Action), f32>,
    dealt: BTreeMap<(usize, Action), f32>,
    healed: f32,
    fallen: Vec<usize>,
}
/// Follows one character tick by tick.
#[derive(Default)]
pub struct Tale {
    fight: Option<Fight>,
    down: Vec<bool>,
    /// Since when somebody else leads this body.
    lost: Option<u32>,
}
/// The word a script uses for it.
pub fn word(what: Action) -> String {
    match serde_json::to_value(what) {
        Ok(Value::String(word)) => word,
        _ => "a blow".into(),
    }
}
/// A line that may begin with "a stag".
fn opening(text: String) -> String {
    match text.strip_prefix("a ") {
        Some(rest) => format!("A {rest}"),
        None => text,
    }
}
fn whole(n: f32) -> i64 {
    n.round() as i64
}
fn span(seconds: f32) -> String {
    let (n, unit) = if seconds < 90. {
        (whole(seconds).max(1), "second")
    } else {
        (whole(seconds / 60.), "minute")
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}
impl Fight {
    fn account(&self, s: &Snapshot, id: usize, name: &dyn Fn(usize) -> String) -> Value {
        let list = |all: &BTreeMap<(usize, Action), f32>| {
            let mut all: Vec<_> = all.iter().collect();
            all.sort_by(|a, b| b.1.total_cmp(a.1));
            (all.iter().take(8))
                .map(|((who, what), sum)| {
                    json!({ "who": name(*who), "with": word(*what), "health": whole(**sum) })
                })
                .collect::<Vec<_>>()
        };
        json!({
            "seconds": whole((s.tick - self.began) as f32 * DT),
            "taken": list(&self.taken),
            "dealt": list(&self.dealt),
            "healed": whole(self.healed),
            "health_left": whole(s.actors[id].hp.max(0.)),
            "fallen": self.fallen.iter().map(|i| name(*i)).collect::<Vec<_>>(),
        })
    }
    fn sums(&self) -> String {
        let sum = |all: &BTreeMap<_, f32>| whole(all.values().sum());
        format!(
            "you took {} and dealt {}",
            sum(&self.taken),
            sum(&self.dealt)
        )
    }
}
impl Tale {
    /// Somebody left the world. That is no victory.
    pub fn gone(&mut self, id: usize) {
        if let Some(down) = self.down.get_mut(id) {
            *down = true;
        }
    }
    /// The number belongs to somebody else from now on.
    pub fn forget(&mut self, id: usize) {
        if let Some(fight) = &mut self.fight {
            fight.taken.retain(|k, _| k.0 != id);
            fight.dealt.retain(|k, _| k.0 != id);
            fight.fallen.retain(|i| *i != id);
        }
    }
    /// Look at a tick that has just passed.
    pub fn tick(
        &mut self,
        s: &Snapshot,
        id: usize,
        name: &dyn Fn(usize) -> String,
    ) -> Vec<Happening> {
        let mut news = vec![];
        let Some(play) = &s.play else {
            return news;
        };
        let people = play.fighters.len();
        let all = s.actors.iter().zip(&play.fighters);
        let now: Vec<_> = all.map(|(p, f)| p.hp <= 0. && f.wisp.is_none()).collect();
        if self.down.len() != people {
            self.down = now.clone();
        }
        // Whoever is led knows nothing of it, only that the time is gone.
        if play.fighters[id].unaware() {
            self.lost.get_or_insert(s.tick);
            (self.fight, self.down) = (None, now);
            return news;
        }
        if let Some(since) = self.lost.take() {
            let long = span((s.tick - since) as f32 * DT);
            let text = format!("You remember nothing of the last {long}");
            news.push(Happening::new(Kind::Taken, text));
        }
        for told in &play.fighters[id].events {
            match *told {
                Event::Level(skill, level) => {
                    let text = format!("Your {} is level {level} now", skill.name());
                    let skill = crate::bots::spots::word(skill);
                    let detail = json!({ "skill": skill, "level": level });
                    news.push(Happening::new(Kind::Learned, text).detail(detail));
                }
                Event::NewCircle(circle) => {
                    let circle = CIRCLES[circle].name;
                    let text = format!("You know the {circle} circle now");
                    let detail = json!({ "circle": circle });
                    news.push(Happening::new(Kind::Learned, text).detail(detail));
                }
                Event::Lesson(step) => {
                    let text = format!("Learned on the island: {}", step.text().to_lowercase());
                    let detail = json!({ "lesson": step.word() });
                    news.push(Happening::new(Kind::Learned, text).detail(detail));
                }
                Event::Duel(turn) => {
                    let detail = json!({ "duel": turn.word() });
                    news.push(Happening::new(Kind::Learned, turn.text()).detail(detail));
                }
                Event::Rang { souls } => {
                    let gift = match souls {
                        0 => String::new(),
                        n => format!(", and {n} soul runes are yours"),
                    };
                    let text =
                        format!("You rang the bell. It brings you down to the village{gift}");
                    let detail = json!({ "souls": souls });
                    news.push(Happening::new(Kind::Learned, text).detail(detail));
                }
                Event::Teleported { to, by: Some(by) } => {
                    let (who, circle) = (name(by), CIRCLES[to].name);
                    let text = format!("{who} took you along to the {circle} circle");
                    let taken = Happening::new(Kind::Taken, text).by(who);
                    news.push(taken.detail(json!({ "circle": circle })));
                }
                _ => {}
            }
        }
        let mine = |t: &&crate::sim::Touch| (t.id == id) != (t.by == id) && t.amount > 0.;
        for t in play.touches.iter().filter(mine) {
            let fight = self.fight.get_or_insert_with(|| Fight {
                began: s.tick,
                ..Fight::default()
            });
            fight.last = s.tick;
            if t.by == id {
                *fight.dealt.entry((t.id, t.with)).or_default() += t.amount;
                continue;
            }
            *fight.taken.entry((t.by, t.with)).or_default() += t.amount;
            if !std::mem::replace(&mut fight.told, true) {
                let who = name(t.by);
                let text = opening(format!(
                    "{who} hit you with {}: a fight begins",
                    word(t.with)
                ));
                let health = whole(s.actors[id].hp.max(0.));
                news.push(
                    Happening::new(Kind::Hurt, text)
                        .by(who)
                        .detail(json!({ "health": health })),
                );
            }
        }
        if let Some(fight) = &mut self.fight {
            let healed = play.touches.iter().filter(|t| t.id == id && t.amount < 0.);
            fight.healed -= healed.map(|t| t.amount).sum::<f32>();
            for i in (0..people).filter(|&i| i != id && now[i] && !self.down[i]) {
                if fight
                    .dealt
                    .keys()
                    .chain(fight.taken.keys())
                    .any(|k| k.0 == i)
                {
                    fight.fallen.push(i);
                }
            }
        }
        if now[id] && !self.down[id] {
            let fight = self.fight.take().unwrap_or_default();
            let blow = play.touches.iter().rfind(|t| t.id == id && t.amount > 0.);
            let news_of = |text| Happening::new(Kind::Died, text);
            let mut died = match blow.filter(|t| t.by != id) {
                Some(t) => {
                    let who = name(t.by);
                    news_of(opening(format!(
                        "{who} felled you with {}: {}",
                        word(t.with),
                        fight.sums()
                    )))
                    .by(who)
                }
                None => news_of(format!("You fell: {}", fight.sums())),
            };
            if fight.began > 0 {
                died = died.detail(fight.account(s, id, name));
            }
            news.push(died);
        } else if !now[id] && self.down[id] {
            let by = play.touches.iter().find(|t| t.id == id && t.amount < 0.);
            news.push(match by.map(|t| name(t.by)) {
                Some(who) => Happening::new(Kind::Risen, format!("{who} raised you")).by(who),
                None => Happening::new(Kind::Risen, "You are on your feet again"),
            });
        }
        let over = self.fight.as_ref().is_some_and(|f| {
            let all = (f.dealt.keys().chain(f.taken.keys())).all(|k| now[k.0]);
            all || (s.tick - f.last) as f32 * DT > CALM
        });
        if over && let Some(fight) = self.fight.take() {
            let account = fight.account(s, id, name);
            news.push(
                if fight.fallen.is_empty() || fight.dealt.is_empty() {
                    let text = format!("The fight is over and nobody fell: {}", fight.sums());
                    Happening::new(Kind::Hurt, text).without_waking()
                } else {
                    let names: Vec<_> = fight.fallen.iter().map(|i| name(*i)).collect();
                    let text = format!("You won against {}: {}", names.join(", "), fight.sums());
                    let won = Happening::new(Kind::Won, text);
                    // An animal that did nothing is no news worth waking for.
                    let harmless = |i: &usize| play.fighters[*i].beast.is_some();
                    if fight.taken.is_empty() && fight.fallen.iter().all(harmless) {
                        won.without_waking()
                    } else {
                        won
                    }
                }
                .detail(account),
            );
        }
        self.down = now;
        news
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Server, Skill};

    #[test]
    fn a_new_circle_is_noted_and_who_is_taken_along_wakes() {
        let mut s = Server::world();
        s.stage().1.fighters[0].events = vec![
            Event::NewCircle(0),
            Event::Teleported { to: 1, by: None },
            Event::Teleported { to: 1, by: Some(2) },
        ];
        let news = Tale::default().tick(s.snapshot(), 0, &|_| "Ash".into());
        // Whoever cast it knows where it stands.
        let [new, taken] = &news[..] else {
            panic!("{news:?}");
        };
        assert_eq!(new.text, "You know the Castle circle now");
        assert_eq!((new.kind, new.wakes), (Kind::Learned, false));
        assert_eq!(new.detail, Some(json!({ "circle": "Castle" })));
        assert_eq!(taken.text, "Ash took you along to the Bridge circle");
        assert_eq!((taken.kind, taken.wakes), (Kind::Taken, true));
        assert_eq!(taken.by.as_deref(), Some("Ash"));
        assert_eq!(taken.detail, Some(json!({ "circle": "Bridge" })));
    }
    /// Neither what it learned meanwhile nor who hurt it.
    #[test]
    fn whoever_was_led_knows_only_that_the_time_is_gone() {
        let mut s = Server::world();
        let (mut tale, name) = (Tale::default(), |_: usize| "Ash".to_string());
        assert!(tale.tick(s.snapshot(), 0, &name).is_empty());
        let f = &mut s.stage().1.fighters[0];
        (f.ridden, f.events) = (Some(1), vec![Event::Level(Skill::Mining, 10)]);
        s.stage().1.touches.push(crate::sim::Touch {
            id: 0,
            by: 2,
            with: Action::Sword,
            amount: 5.,
        });
        for _ in 0..60 * 60 * 3 {
            assert!(tale.tick(s.snapshot(), 0, &name).is_empty());
            s.stage();
        }
        let (_, play) = s.stage();
        play.touches.clear();
        (play.fighters[0].ridden, play.fighters[0].events) = (None, vec![]);
        let news = tale.tick(s.snapshot(), 0, &name);
        assert_eq!(news.len(), 1, "{news:?}");
        assert_eq!(news[0].text, "You remember nothing of the last 3 minutes");
        assert!(tale.tick(s.snapshot(), 0, &name).is_empty());
        assert_eq!(
            [0., 1., 60., 100.].map(span),
            ["1 second", "1 second", "60 seconds", "2 minutes"]
        );
    }
    #[test]
    fn a_new_level_is_noted_and_wakes_nobody() {
        let mut s = Server::world();
        s.stage().1.fighters[0].events = vec![Event::Level(Skill::Mining, 10)];
        let news = Tale::default().tick(s.snapshot(), 0, &|_| "Ash".into());
        assert_eq!(news.len(), 1);
        assert_eq!(news[0].text, "Your Mining is level 10 now");
        assert_eq!((news[0].kind, news[0].wakes), (Kind::Learned, false));
        assert_eq!(
            news[0].detail,
            Some(json!({ "skill": "mining", "level": 10 }))
        );
    }
}
