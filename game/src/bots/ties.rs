//! Who somebody is to one character. This is the only place that decides it: the view, the events
//! and `look` all ask here. No rule of the simulation reads it.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tie {
    Ally,
    Foe,
    /// Neither chosen nor of my team.
    #[default]
    Stranger,
}
/// Whether two share a team. 0 is no team.
pub fn same_team(mine: u8, theirs: u8) -> bool {
    mine != 0 && mine == theirs
}
/// What a character has chosen for one name. Without `kind` the choice is taken back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Tie>,
}
/// The choices of one character by name, because ids change from start to start.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ties(Vec<Choice>);
/// The oldest choice is forgotten after this many.
const MOST: usize = 200;
/// Bytes of a name.
const NAME: usize = 40;

impl Ties {
    pub fn choose(&mut self, new: Choice) {
        self.0.retain(|c| c.name != new.name);
        if new.kind.is_some() && (1..=NAME).contains(&new.name.len()) {
            self.0.push(new);
        }
        let old = self.0.len().saturating_sub(MOST);
        self.0.drain(..old);
    }
    pub fn oppose(&mut self, name: &str) {
        self.choose(Choice {
            name: name.into(),
            kind: Some(Tie::Foe),
        });
    }
    /// A choice goes before the team.
    pub fn kind(&self, name: &str, same_team: bool) -> Tie {
        let chosen = self.0.iter().find(|c| c.name == name && !name.is_empty());
        (chosen.and_then(|c| c.kind)).unwrap_or(match same_team {
            true => Tie::Ally,
            false => Tie::Stranger,
        })
    }
    pub fn all(&self) -> impl Iterator<Item = (&str, Tie)> {
        (self.0.iter()).filter_map(|c| Some((c.name.as_str(), c.kind?)))
    }
}
