//! Friends and parties. Scripts can read them, and the player sees a circle on the ground around
//! their own. For the rules a party is only who can travel together with one teleport tablet.
//! Everybody goes by name, because ids change from start to start.
use crate::sim::{DT, Snapshot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What somebody wants to change about them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    Befriend(String),
    Unfriend(String),
    Invite(String),
    /// Accept the invitation of this one.
    Join(String),
    Leave,
}
/// The oldest friend goes after this many.
const FRIENDS: usize = 200;
/// Bytes of a name.
const NAME: usize = 40;
/// Seconds that an invitation stays open.
pub const OPEN: f32 = 60.;

/// Whom one character calls a friend. Nobody is told.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Friends(Vec<String>);
impl Friends {
    pub fn add(&mut self, name: &str) {
        self.drop(name);
        if (1..=NAME).contains(&name.len()) {
            self.0.push(name.into());
        }
        let old = self.0.len().saturating_sub(FRIENDS);
        self.0.drain(..old);
    }
    pub fn drop(&mut self, name: &str) {
        self.0.retain(|n| n != name);
    }
    pub fn has(&self, name: &str) -> bool {
        self.0.iter().any(|n| n == name)
    }
    pub fn all(&self) -> &[String] {
        &self.0
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Invitation {
    by: String,
    to: String,
    /// The tick in which it lapses.
    until: u32,
}
/// Nobody is in two of them, and none has fewer than two.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Parties {
    groups: Vec<Vec<String>>,
    #[serde(skip)]
    open: Vec<Invitation>,
}
impl Parties {
    pub(super) fn groups(&self) -> &[Vec<String>] {
        &self.groups
    }
    /// The others in the party of `name`.
    pub fn with<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a String> {
        let mine = self.groups.iter().find(|g| g.iter().any(|n| n == name));
        mine.into_iter().flatten().filter(move |n| *n != name)
    }
    pub fn together(&self, a: &str, b: &str) -> bool {
        self.with(a).any(|n| n == b)
    }
    /// Make one party of these, except of those who are in one.
    pub fn gather(&mut self, names: Vec<String>) {
        let free = |n: &String| self.with(n).next().is_none();
        let group: Vec<_> = names.into_iter().filter(free).collect();
        self.groups.push(group);
        self.tidy();
    }
    pub fn invite(&mut self, by: &str, to: &str, now: u32) -> Result<(), &'static str> {
        self.lapse(now);
        if by == to {
            return Err("that is you");
        }
        if self.together(by, to) {
            return Err("already in your party");
        }
        if self.invited_by(to).any(|n| n == by) {
            return Err("already invited");
        }
        self.open.push(Invitation {
            by: by.into(),
            to: to.into(),
            until: now + (OPEN / DT) as u32,
        });
        Ok(())
    }
    /// `who` comes into the party that `by` is in now, or both begin one.
    pub fn join(&mut self, who: &str, by: &str, now: u32) -> Result<(), &'static str> {
        self.lapse(now);
        if !self.invited_by(who).any(|n| n == by) {
            return Err("no invitation");
        }
        self.open.retain(|i| (&*i.by, &*i.to) != (by, who));
        if self.together(who, by) {
            return Ok(());
        }
        self.leave(who);
        match self.groups.iter_mut().find(|g| g.iter().any(|n| n == by)) {
            Some(group) => group.push(who.into()),
            None => self.groups.push(vec![by.into(), who.into()]),
        }
        Ok(())
    }
    pub fn leave(&mut self, who: &str) {
        self.groups.iter_mut().for_each(|g| g.retain(|n| n != who));
        self.tidy();
    }
    /// Who has invited `who`, oldest first, as far as it has not lapsed.
    pub fn invited_by<'a>(&'a self, who: &'a str) -> impl DoubleEndedIterator<Item = &'a str> {
        let open = self.open.iter().filter(move |i| i.to == who);
        open.map(|i| i.by.as_str())
    }
    /// Whom `who` has invited.
    pub fn invited<'a>(&'a self, who: &'a str) -> impl Iterator<Item = &'a str> {
        let open = self.open.iter().filter(move |i| i.by == who);
        open.map(|i| i.to.as_str())
    }
    pub(super) fn lapse(&mut self, now: u32) {
        self.open.retain(|i| i.until > now);
    }
    fn tidy(&mut self) {
        self.groups.retain(|g| g.len() > 1);
    }
}

/// The friends and parties of a world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bonds {
    pub friends: BTreeMap<String, Friends>,
    pub parties: Parties,
}
impl Bonds {
    pub fn friend(&self, of: &str, name: &str) -> bool {
        self.friends.get(of).is_some_and(|f| f.has(name))
    }
}
/// By what name a character goes here. Those of the training grounds have none.
pub fn name(s: &Snapshot, id: usize) -> String {
    let f = s.play.as_ref().and_then(|p| p.fighters.get(id));
    match f.map(|f| f.name.as_str()) {
        None | Some("") => format!("#{id}"),
        Some(name) => name.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATER: u32 = (OPEN / DT) as u32;
    fn all<'a>(names: impl Iterator<Item = &'a String>) -> Vec<&'a str> {
        names.map(String::as_str).collect()
    }
    #[test]
    fn a_party_needs_two_who_agree() {
        let mut p = Parties::default();
        assert_eq!(p.join("Wren", "Ash", 0), Err("no invitation"));
        assert_eq!(p.invite("Ash", "Ash", 0), Err("that is you"));
        p.invite("Ash", "Wren", 0).unwrap();
        assert_eq!(p.invite("Ash", "Wren", 9), Err("already invited"));
        assert!(!p.together("Ash", "Wren"));
        assert_eq!(p.join("Ash", "Wren", 9), Err("no invitation"));
        p.join("Wren", "Ash", 9).unwrap();
        assert!(p.together("Ash", "Wren") && p.together("Wren", "Ash"));
        assert_eq!(p.invite("Wren", "Ash", 9), Err("already in your party"));
        // Everybody in it may invite.
        p.invite("Wren", "Yew", 9).unwrap();
        p.join("Yew", "Wren", 9).unwrap();
        assert_eq!(all(p.with("Yew")), ["Ash", "Wren"]);
        p.leave("Ash");
        assert_eq!(all(p.with("Yew")), ["Wren"]);
        p.leave("Yew");
        assert_eq!(p, Parties::default(), "one alone is no party");
    }
    #[test]
    fn an_invitation_lapses() {
        let mut p = Parties::default();
        p.invite("Ash", "Wren", 5).unwrap();
        p.lapse(4 + LATER);
        assert_eq!(p.invited_by("Wren").count(), 1);
        assert_eq!(p.join("Wren", "Ash", 5 + LATER), Err("no invitation"));
        p.invite("Ash", "Wren", 5 + LATER).unwrap();
    }
    #[test]
    fn joining_another_leaves_the_first() {
        let mut p = Parties::default();
        for (by, to) in [("Ash", "Wren"), ("Yew", "Tarn"), ("Yew", "Wren")] {
            p.invite(by, to, 0).unwrap();
            p.join(to, by, 0).unwrap();
        }
        assert_eq!(all(p.with("Wren")), ["Yew", "Tarn"]);
        assert_eq!(p.with("Ash").count(), 0);
        // The one who invited has gone elsewhere since: it is the present party that counts.
        p.invite("Tarn", "Ash", 0).unwrap();
        p.leave("Tarn");
        p.join("Ash", "Tarn", 1).unwrap();
        assert_eq!(all(p.with("Ash")), ["Tarn"]);
        assert_eq!(all(p.with("Yew")), ["Wren"]);
    }
    #[test]
    fn friends_are_kept_up_to_a_number() {
        let mut f = Friends::default();
        for i in 0..FRIENDS + 1 {
            f.add(&i.to_string());
        }
        f.add("1");
        f.add("");
        f.add(&"x".repeat(NAME + 1));
        assert_eq!(f.all().len(), FRIENDS);
        assert!(!f.has("0") && f.has("1"));
        f.drop("1");
        assert!(!f.has("1"));
    }
}
