use crate::{kept::Lesson, server::Shared};
use rmcp::model::{Skill, SkillFrontmatter, SkillResource, SkillResources};
use sha2::{Digest, Sha256};

/// A chapter of the handbook, served as one skill.
#[derive(Debug, Clone)]
pub struct Topic {
    /// Lowercase letters, digits and single hyphens, such as `basics`.
    pub name: String,
    /// When to load it, one line, up to 200 characters.
    pub about: String,
    pub text: String,
}

/// The game's own skills. `waking` and `sparring` are there already.
#[derive(Debug, Clone, Default)]
pub struct Handbook(pub Vec<Topic>);

const WAKING: &str = "waking";
const WAKING_ABOUT: &str =
    "How to do one round when you are woken, with ready programs. Load it first, every time.";
const SPARRING: &str = "sparring";
const SPARRING_ABOUT: &str = "How to try drafts in practice fights and keep the better one, with a ready program. Load it before you change how you fight.";
/// Every lesson's name begins with this and no chapter's does.
pub const MINE: &str = "my-";
pub const ABOUT: usize = 200;
const NAME: usize = 40;

/// A skill as the one file it consists of.
#[derive(Clone)]
pub struct SkillFile {
    name: String,
    about: String,
    pub uri: String,
    pub text: String,
}

impl SkillFile {
    fn new(name: &str, about: &str, body: &str) -> Self {
        // A JSON string is also a YAML string.
        let quoted = serde_json::Value::from(about);
        Self {
            name: name.into(),
            about: about.into(),
            uri: format!("skill://{name}/SKILL.md"),
            text: format!("---\nname: {name}\ndescription: {quoted}\n---\n\n{body}"),
        }
    }
    fn lesson(name: &str, l: &Lesson) -> Self {
        Self::new(&format!("{MINE}{name}"), &l.about, &l.text)
    }
    pub fn entry(&self) -> Skill {
        let digest: String = Sha256::digest(self.text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let file = SkillResource::new(
            &self.uri,
            format!("sha256:{digest}"),
            self.text.len() as u64,
        );
        Skill::new(
            &self.uri,
            SkillFrontmatter::new(&self.name, &self.about),
            SkillResources::Files(vec![file]),
        )
    }
}

pub fn good_name(name: &str) -> bool {
    name.len() <= NAME
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

pub fn good_about(about: &str) -> bool {
    !about.trim().is_empty()
        && about.chars().count() <= ABOUT
        && !about.contains(|c: char| c.is_control() || c == '<' || c == '>')
}

/// The skills that everybody sees, or what is wrong with the handbook.
pub fn common(book: &Handbook) -> Result<Vec<SkillFile>, String> {
    let mut all = vec![
        SkillFile::new(WAKING, WAKING_ABOUT, include_str!("waking.md")),
        SkillFile::new(SPARRING, SPARRING_ABOUT, include_str!("sparring.md")),
    ];
    for t in &book.0 {
        if !good_name(&t.name) || t.name.starts_with(MINE) {
            return Err(format!(
                "Bad name for a chapter of the handbook: {:?}",
                t.name
            ));
        }
        if all.iter().any(|s| s.name == t.name) {
            return Err(format!("Two skills are called {}", t.name));
        }
        if !good_about(&t.about) {
            return Err(format!(
                "Chapter {} needs one plain line on when to load it",
                t.name
            ));
        }
        all.push(SkillFile::new(&t.name, &t.about, &t.text));
    }
    Ok(all)
}

pub fn all(s: &Shared, who: &str) -> Vec<SkillFile> {
    let mut all = s.skills.clone();
    s.kept.read(who, |k| {
        all.extend(k.lessons.iter().map(|(n, l)| SkillFile::lesson(n, l)))
    });
    all
}

pub fn find(s: &Shared, who: &str, uri: &str) -> Option<SkillFile> {
    all(s, who).into_iter().find(|f| f.uri == uri)
}
