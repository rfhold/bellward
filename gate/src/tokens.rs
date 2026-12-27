use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fmt,
    hint::black_box,
    sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};
use tokio::sync::watch;

pub(crate) type Hash = [u8; 32];

/// A fresh token. It is shown once, by [`Token::show`], and never printed.
pub struct Token(String);

impl Token {
    pub fn show(&self) -> &str {
        &self.0
    }
    /// Takes in a token that was shown before, without its line end.
    pub fn read(text: &str) -> Option<Self> {
        let text = text.trim();
        let fits = (16..=200).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~+/=".contains(&b));
        fits.then(|| Self(text.into()))
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(hidden)")
    }
}

/// What to save: the character and the hash, never the token.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenRow {
    pub who: String,
    pub hash: Hash,
}

impl fmt::Debug for TokenRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TokenRow({}, hidden)", self.who)
    }
}

/// One token for each character, kept as hashes.
pub struct Tokens {
    rows: RwLock<Vec<TokenRow>>,
    changed: watch::Sender<()>,
}

impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tokens({} characters)", self.read().len())
    }
}

impl Default for Tokens {
    fn default() -> Self {
        Self::load(Vec::new())
    }
}

impl Tokens {
    pub fn load(rows: Vec<TokenRow>) -> Self {
        Self {
            rows: RwLock::new(rows),
            changed: watch::Sender::new(()),
        }
    }
    pub fn rows(&self) -> Vec<TokenRow> {
        self.read().clone()
    }
    pub fn characters(&self) -> Vec<String> {
        self.read().iter().map(|r| r.who.clone()).collect()
    }
    /// Makes a token for a character; an earlier one stops working.
    pub fn make(&self, who: &str) -> std::io::Result<Token> {
        let mut raw = [0u8; 32];
        getrandom::fill(&mut raw).map_err(|_| std::io::Error::other("No random bytes"))?;
        let mut text = String::from("bw_");
        for b in raw {
            text.push_str(&format!("{b:02x}"));
        }
        let row = TokenRow {
            who: who.into(),
            hash: hash(&text),
        };
        {
            let mut rows = self.write();
            rows.retain(|r| r.who != who);
            rows.push(row);
        }
        self.changed.send_replace(());
        Ok(Token(text))
    }
    /// Open streams of the character end at once.
    pub fn revoke(&self, who: &str) -> bool {
        let gone = {
            let mut rows = self.write();
            let before = rows.len();
            rows.retain(|r| r.who != who);
            rows.len() != before
        };
        self.changed.send_replace(());
        gone
    }

    /// The name that belongs to a presented token in this set.
    pub fn authenticate(&self, token: &Token) -> Option<String> {
        self.find(token.show()).map(|(name, _)| name)
    }
    pub(crate) fn find(&self, token: &str) -> Option<(String, Hash)> {
        let hash = hash(token);
        self.owner(&hash).map(|who| (who, hash))
    }
    /// Looks at every row in full, whichever matches.
    pub(crate) fn owner(&self, hash: &Hash) -> Option<String> {
        let rows = self.read();
        let mut found = None;
        for row in rows.iter() {
            if same(&row.hash, hash) {
                found = Some(row);
            }
        }
        found.map(|r| r.who.clone())
    }
    pub(crate) fn watch(&self) -> watch::Receiver<()> {
        self.changed.subscribe()
    }
    fn read(&self) -> RwLockReadGuard<'_, Vec<TokenRow>> {
        self.rows.read().unwrap_or_else(|e| e.into_inner())
    }
    fn write(&self) -> RwLockWriteGuard<'_, Vec<TokenRow>> {
        self.rows.write().unwrap_or_else(|e| e.into_inner())
    }
}

fn hash(token: &str) -> Hash {
    Sha256::digest(token.as_bytes()).into()
}

fn same(a: &Hash, b: &Hash) -> bool {
    let diff = a
        .iter()
        .zip(b)
        .fold(0u8, |d, (x, y)| black_box(d | (x ^ y)));
    black_box(diff) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_token_for_each_character() {
        let t = Tokens::default();
        let old = t.make("Ash").unwrap();
        let new = t.make("Ash").unwrap();
        let other = t.make("Wren").unwrap();
        assert!(t.find(old.show()).is_none());
        assert_eq!(t.find(new.show()).unwrap().0, "Ash");
        assert_eq!(t.find(other.show()).unwrap().0, "Wren");
        assert!(t.revoke("Ash"));
        assert!(!t.revoke("Ash"));
        assert!(t.find(new.show()).is_none());
        assert_eq!(t.rows().len(), 1);
    }

    #[test]
    fn a_shown_token_can_be_taken_in_again() {
        let made = Tokens::default().make("Ash").unwrap();
        let again = Token::read(&format!("{}\n", made.show())).unwrap();
        assert_eq!(again.show(), made.show());
        for bad in [
            "",
            "short",
            "two words that are long enough",
            "\u{e4}bcdefghijklmnopqrst",
        ] {
            assert!(Token::read(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn prints_hide_the_token() {
        let t = Tokens::default();
        let token = t.make("Ash").unwrap();
        let hash = format!("{:?}", t.rows()[0].hash);
        let shown = format!("{token:?} {t:?} {:?}", t.rows());
        assert!(!shown.contains(token.show()) && !shown.contains(&hash));
    }

    #[test]
    fn saved_rows_work_again_and_hold_no_token() {
        let t = Tokens::default();
        let token = t.make("Ash").unwrap();
        let saved = serde_json::to_string(&t.rows()).unwrap();
        assert!(!saved.contains(token.show()));
        let again = Tokens::load(serde_json::from_str(&saved).unwrap());
        assert_eq!(again.find(token.show()).unwrap().0, "Ash");
    }
}
