/// The handbook for authors, by topic.
pub const TOPICS: [(&str, &str); 6] = [
    ("basics", include_str!("../guide/basics.md")),
    ("senses", include_str!("../guide/senses.md")),
    ("verbs", include_str!("../guide/verbs.md")),
    ("events", include_str!("../guide/events.md")),
    ("examples", include_str!("../guide/examples.md")),
    ("mistakes", include_str!("../guide/mistakes.md")),
];
pub fn guide(topic: &str) -> Option<&'static str> {
    TOPICS.iter().find(|t| t.0 == topic).map(|t| t.1)
}
