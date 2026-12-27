//! A race of teams to the top level of all skills. Teams are independent of parties and change no
//! rule. A team has the points of its best member in each skill.
use super::sheet::good_name;
use crate::{
    bots::spots,
    sim::{Balance, Skill, Skills},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// As the world file keeps it. Times are seconds that the world has run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Race {
    pub began: f64,
    pub teams: Vec<Team>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won: Option<Won>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Team {
    pub name: String,
    pub members: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Won {
    pub team: String,
    pub at: f64,
}
/// The points at one time, the leading team first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    /// All points there are.
    pub top: u32,
    pub began: f64,
    pub won: Option<Won>,
    pub teams: Vec<Score>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub team: Team,
    pub points: u32,
    /// Teams with the same points share a place.
    pub place: usize,
    /// The best level in each skill and who has it, in the order of `Skill::RACE`.
    pub best: [(u8, String); Skill::RACE.len()],
}

impl Race {
    /// Add a team, or give it other members.
    pub fn set(&mut self, name: &str, members: &[&str]) -> Result<(), String> {
        if let Some(won) = &self.won {
            return Err(format!("The race is over: {} has won it", won.team));
        }
        if !good_name(name) {
            return Err("A team is a letter, then letters, digits or -, at most 24".into());
        }
        if members.is_empty() {
            return Err("A team has one member or more".into());
        }
        let same = |t: &Team| t.name.eq_ignore_ascii_case(name);
        for (i, who) in members.iter().enumerate() {
            if members[..i].contains(who) {
                return Err(format!("{who} is named twice"));
            }
            let has = |t: &&Team| !same(t) && t.members.iter().any(|m| m == who);
            if let Some(other) = self.teams.iter().find(has) {
                return Err(format!("{who} is in team {} already", other.name));
            }
        }
        let members = members.iter().map(|m| m.to_string()).collect();
        match self.teams.iter_mut().find(|t| same(t)) {
            Some(team) => team.members = members,
            None => self.teams.push(Team {
                name: name.into(),
                members,
            }),
        }
        Ok(())
    }
    /// Count the points. `skills` knows everybody who lives there.
    pub fn standing(&self, b: &Balance, skills: impl Fn(&str) -> Option<Skills>) -> Standing {
        let mut teams: Vec<_> = (self.teams.iter())
            .map(|team| {
                let all: Vec<_> = (team.members.iter())
                    .filter_map(|m| Some((m, skills(m)?)))
                    .collect();
                let best = Skill::RACE.map(|skill| {
                    let mut best = (1, String::new());
                    for (who, skills) in &all {
                        let level = skills.level(skill, b);
                        if level > best.0 {
                            best = (level, who.to_string());
                        }
                    }
                    best
                });
                Score {
                    team: team.clone(),
                    points: best.iter().map(|b| u32::from(b.0)).sum(),
                    place: 1,
                    best,
                }
            })
            .collect();
        teams.sort_by_key(|t| std::cmp::Reverse(t.points));
        let points: Vec<_> = teams.iter().map(|t| t.points).collect();
        for t in &mut teams {
            t.place += points.iter().filter(|p| **p > t.points).count();
        }
        Standing {
            top: u32::from(b.levels.top) * Skill::RACE.len() as u32,
            began: self.began,
            won: self.won.clone(),
            teams,
        }
    }
    /// The first team that has all points wins, one time. Gives its name if that is now.
    pub(super) fn finish(&mut self, standing: &mut Standing, now: f64) -> Option<String> {
        if self.won.is_some() {
            return None;
        }
        let team = &standing
            .teams
            .first()
            .filter(|t| t.points >= standing.top)?
            .team;
        self.won = Some(Won {
            team: team.name.clone(),
            at: now,
        });
        standing.won = self.won.clone();
        Some(team.name.clone())
    }
}
impl Standing {
    pub fn score(&self, team: &str) -> Option<&Score> {
        (self.teams.iter()).find(|t| t.team.name.eq_ignore_ascii_case(team))
    }
    pub fn of(&self, who: &str) -> Option<&Score> {
        (self.teams.iter()).find(|t| t.team.members.iter().any(|m| m == who))
    }
    /// One team for the shelf.
    pub(super) fn tell(&self, score: &Score) -> Value {
        let best: Map<_, _> = (Skill::RACE.iter().zip(&score.best))
            .map(|(skill, (level, by))| {
                let by = Some(by).filter(|b| !b.is_empty());
                let word = spots::word(*skill).to_string();
                (word, json!({ "level": level, "by": by }))
            })
            .collect();
        let won = self.won.as_ref().filter(|w| w.team == score.team.name);
        json!({
            "name": score.team.name,
            "members": score.team.members,
            "points": score.points,
            "top": self.top,
            "place": score.place,
            "best": best,
            "won_at": won.map(|w| w.at.round()),
        })
    }
    /// For a look: my team, and the points of the others.
    pub(super) fn brief(&self, who: &str) -> Value {
        let mine = self.of(who);
        let others: Vec<_> = (self.teams.iter())
            .filter(|t| mine.is_none_or(|m| m.team.name != t.team.name))
            .map(|t| json!({ "team": t.team.name, "points": t.points }))
            .collect();
        json!({
            "team": mine.map(|m| &m.team.name),
            "points": mine.map(|m| m.points),
            "place": mine.map(|m| m.place),
            "top": self.top,
            "others": others,
            "won_by": self.won.as_ref().map(|w| &w.team),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn balance() -> Balance {
        Balance::read(include_str!("../../tests/data/balance.txt")).unwrap()
    }
    #[test]
    fn a_team_has_the_best_level_of_its_members_in_each_skill() {
        let b = balance();
        let mut race = Race::default();
        race.set("Red", &["Ash", "Birk"]).unwrap();
        race.set("Blue", &["Cole", "Nobody"]).unwrap();
        let skills = |who: &str| {
            let mut s = Skills::default();
            let mut set = |skill, level| s.set(skill, b.levels.start(level));
            match who {
                "Ash" => set(Skill::Mining, 10),
                "Birk" => (set(Skill::Mining, 4), set(Skill::Arcana, 7)).0,
                "Cole" => {}
                _ => return None,
            }
            Some(s)
        };
        let s = race.standing(&b, skills);
        assert_eq!(s.top, 15 * u32::from(b.levels.top));
        let (red, blue) = (s.score("red").unwrap(), s.of("Cole").unwrap());
        assert_eq!((red.points, red.place), (15 + 9 + 6, 1));
        assert_eq!((blue.points, blue.place), (15, 2));
        assert_eq!(red.best[Skill::Mining as usize], (10, "Ash".into()));
        assert_eq!(red.best[Skill::Arcana as usize], (7, "Birk".into()));
        assert_eq!(
            s.brief("Cole")["others"],
            json!([{ "team": "Red", "points": 30 }])
        );
        assert_eq!(s.brief("player")["team"], Value::Null);
    }
    #[test]
    fn island_skills_do_not_change_an_existing_race() {
        let b = balance();
        let mut race = Race::default();
        race.set("Blue", &["Cole"]).unwrap();
        let mut skills = Skills::default();
        for skill in [Skill::Taming, Skill::Fishing, Skill::Cooking] {
            skills.set(skill, b.levels.start(b.levels.top));
        }
        let s = race.standing(&b, |_| Some(skills));
        assert_eq!(s.of("Cole").unwrap().points, 15);
        assert_eq!(skills.total(&b), 3 * u32::from(b.levels.top) + 15);
    }
    #[test]
    fn the_first_with_all_points_wins_one_time() {
        let b = balance();
        let mut race = Race::default();
        race.set("Red", &["Ash"]).unwrap();
        race.set("Blue", &["Cole"]).unwrap();
        let top = |all: bool| {
            let mut s = Skills::default();
            for skill in Skill::RACE {
                s.set(skill, b.levels.start(b.levels.top));
            }
            if !all {
                s.set(Skill::Alchemy, b.levels.start(b.levels.top) - 1.);
            }
            Some(s)
        };
        let mut s = race.standing(&b, |_| top(false));
        assert_eq!(race.finish(&mut s, 5.), None);
        let mut s = race.standing(&b, |who| top(who == "Cole"));
        assert_eq!(race.finish(&mut s, 7.).as_deref(), Some("Blue"));
        let mut s = race.standing(&b, |_| top(true));
        assert_eq!(race.finish(&mut s, 9.), None);
        assert_eq!(
            s.won,
            Some(Won {
                team: "Blue".into(),
                at: 7.
            })
        );
        assert!(race.set("Green", &["Tarn"]).is_err());
    }
    #[test]
    fn nobody_is_in_two_teams() {
        let mut race = Race::default();
        race.set("Red", &["Ash", "Birk"]).unwrap();
        assert!(race.set("Blue", &["Cole", "Ash"]).is_err());
        assert!(race.set("Blue", &["Cole", "Cole"]).is_err());
        assert!(race.set("Blue", &[]).is_err());
        race.set("red", &["Ash"]).unwrap();
        race.set("Blue", &["Birk"]).unwrap();
        assert_eq!(race.teams.len(), 2);
    }
}
