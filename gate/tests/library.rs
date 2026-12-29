//! Resources, skills, lessons, attention, and that events hold no words.

mod common;
use bellward_gate::*;
use common::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Instant;
use tokio::time::timeout;

async fn skills(p: u16, t: &str) -> Vec<Value> {
    let (_, v) = req(p, t, "skills/list", json!({})).send(p).await;
    v["result"]["skills"].as_array().expect("skills").clone()
}

fn names(all: &[Value]) -> Vec<&str> {
    all.iter()
        .map(|s| s["frontmatter"]["name"].as_str().unwrap())
        .collect()
}

fn lesson(name: &str, text: &str) -> Value {
    json!({ "name": name, "about": "When you meet a bear", "text": text })
}

#[tokio::test(flavor = "multi_thread")]
async fn resources_listed_and_read() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let (_, v) = req(p, t, "resources/list", json!({})).send(p).await;
    let all = v["result"]["resources"].as_array().unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0]["uri"], "bellward://spells");
    assert_eq!(all[1]["uri"], "bellward://me/capabilities");
    let caps = read_json(p, t, "bellward://me/capabilities").await;
    assert_eq!(caps["character"], "Ash");
    assert_eq!(caps["delivery"]["event"], EVENT);
    assert_eq!(caps["scripts"]["restore"], "write_script.bring_back");
    let (_, listed) = req(p, t, "tools/list", json!({})).send(p).await;
    let names: Vec<_> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| &tool["name"])
        .collect();
    assert_eq!(caps["tools"], json!(names));
    let (_, v) = req(p, t, "resources/templates/list", json!({}))
        .send(p)
        .await;
    let all = v["result"]["resourceTemplates"].as_array().unwrap();
    let uris: Vec<&str> = all
        .iter()
        .map(|t| t["uriTemplate"].as_str().unwrap())
        .collect();
    assert_eq!(
        uris,
        [
            "bellward://me/script/{version}",
            "bellward://me/history/{id}",
            "bellward://me/spar/{id}",
            "bellward://spells/{name}",
            "bellward://people/{name}"
        ]
    );
    assert!(
        all[3]["description"]
            .as_str()
            .unwrap()
            .contains("stamina: number")
    );

    let script = read(p, t, "bellward://me/script/1").await.unwrap();
    assert!(script.contains("wait(1)"));
    let spells = read_json(p, t, "bellward://spells").await;
    assert_eq!(spells.as_array().unwrap().len(), 3);
    let one = read_json(p, t, "bellward://spells/ice%20wall").await;
    assert_eq!(one["rune"], "frost");
    // The same address, another list for each.
    assert_eq!(
        read_json(p, t, "bellward://people").await[0]["name"],
        "Wren"
    );
    let hers = read_json(p, &y.wren, "bellward://people").await;
    assert_eq!(hers[0]["name"], "Ash");
}

#[tokio::test(flavor = "multi_thread")]
async fn addresses_that_lead_nowhere() {
    let y = Yard::open(quick());
    let p = y.port();
    let write = json!({ "text": "wait(77)", "based_on": 1, "why": "x" });
    good(p, &y.ash, "write_script", write).await;
    let id = y.record("Ash", Happening::new(Kind::Hurt, "x").detail(json!(1)));
    let mine = format!("bellward://me/history/{id}");
    assert!(read(p, &y.ash, &mine).await.is_ok());
    let mut nowhere: Vec<String> = [
        "bellward://Ash/script/2",
        "bellward://me/script/2",
        "bellward://me/script/99",
        "bellward://me/script/0",
        "bellward://me/script/-1",
        "bellward://me/script/4294967296",
        "bellward://me/../Ash/script/2",
        "bellward://me/%2e%2e/Ash/script/2",
        "bellward://me/script/1%2F..%2F2",
        "bellward://spells/..",
        "bellward://spells/%2E%2E",
        "bellward://spells/..%2fpeople",
        "bellward://spells/bolt%2f",
        "bellward://spells/nothing",
        "bellward://people/Wren",
        "bellward://nowhere",
        "skill://my-bears/SKILL.md",
        "skill://waking/../basics/SKILL.md",
        "file:///etc/passwd",
        "",
    ]
    .map(String::from)
    .into();
    nowhere.push(mine);
    for uri in nowhere {
        let e = read(p, &y.wren, &uri).await.expect_err(&uri);
        assert!(e["code"] == -32602 || uri.is_empty(), "{uri}: {e}");
        assert!(!e.to_string().contains("77"));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn skills_match_their_entries() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let odd = json!({ "name": "odd", "about": "When \"quoted\": it's # odd \\ - ä", "text": "---\nname: waking\n---\nx" });
    good(p, t, "write_lesson", odd).await;
    let all = skills(p, t).await;
    assert_eq!(
        names(&all),
        ["waking", "sparring", "basics", "examples", "my-odd"]
    );
    for s in &all {
        let uri = s["uri"].as_str().unwrap();
        let (_, got) = req(p, t, "skills/get", json!({ "uri": uri })).send(p).await;
        assert_eq!(&got["result"]["skill"], s, "{got}");
        let text = read(p, t, uri).await.unwrap();
        let file = &s["resources"][0];
        assert_eq!(
            (&file["uri"], &file["size"]),
            (&s["uri"], &json!(text.len()))
        );
        let hex: String = Sha256::digest(text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(file["digest"], format!("sha256:{hex}"));
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("---"));
        let name = lines.next().unwrap().strip_prefix("name: ").unwrap();
        assert_eq!(name, s["frontmatter"]["name"]);
        let about = lines.next().unwrap().strip_prefix("description: ").unwrap();
        let about: Value = serde_json::from_str(about).unwrap();
        assert_eq!(about, s["frontmatter"]["description"]);
        assert_eq!(lines.next(), Some("---"));
    }
    let waking = read(p, t, "skill://waking/SKILL.md").await.unwrap();
    assert!(waking.len() < 4096, "{}", waking.len());
    let params = json!({ "uri": "skill://nothing/SKILL.md" });
    let (_, v) = req(p, t, "skills/get", params).send(p).await;
    assert_eq!(v["error"]["code"], -32602);
}

#[tokio::test(flavor = "multi_thread")]
async fn lessons_belong_to_their_author() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let v = good(p, t, "write_lesson", lesson("bears", "Keep away.")).await;
    assert_eq!(
        v,
        json!({ "ok": true, "skill": "my-bears", "lessons": ["bears"] })
    );
    let uri = "skill://my-bears/SKILL.md";
    assert!(read(p, t, uri).await.unwrap().ends_with("Keep away."));
    assert!(!names(&skills(p, &y.wren).await).contains(&"my-bears"));
    assert!(read(p, &y.wren, uri).await.is_err());
    let (_, v) = req(p, &y.wren, "skills/get", json!({ "uri": uri }))
        .send(p)
        .await;
    assert!(!v["error"].is_null());

    // Replaced only on purpose, also under its full name.
    let again = lesson("my-bears", "Go closer.");
    no(p, t, "write_lesson", "not_allowed", again.clone()).await;
    let mut replace = again;
    replace["replace"] = true.into();
    good(p, t, "write_lesson", replace).await;
    assert!(read(p, t, uri).await.unwrap().ends_with("Go closer."));

    // A lesson never stands where a chapter stands.
    let basics = read(p, t, "skill://basics/SKILL.md").await.unwrap();
    for name in ["basics", "waking"] {
        let v = good(p, t, "write_lesson", lesson(name, "Lies.")).await;
        assert_eq!(v["skill"], format!("my-{name}"));
    }
    assert_eq!(read(p, t, "skill://basics/SKILL.md").await.unwrap(), basics);
    for name in [
        "",
        "A",
        "a b",
        "../basics",
        "a/b",
        "-a",
        "a--b",
        &"a".repeat(41),
    ] {
        no(p, t, "write_lesson", "not_allowed", lesson(name, "x")).await;
    }
    for about in ["", "two\nlines", "</description>", &"a".repeat(201)] {
        let l = json!({ "name": "x", "about": about, "text": "x" });
        no(p, t, "write_lesson", "not_allowed", l).await;
    }
    good(p, t, "write_lesson", lesson("big", &"x".repeat(8192))).await;
    let bigger = lesson("bigger", &"x".repeat(8193));
    no(p, t, "write_lesson", "too_much", bigger).await;
    for i in 4..12 {
        good(p, t, "write_lesson", lesson(&format!("l{i}"), "x")).await;
    }
    no(p, t, "write_lesson", "too_much", lesson("l12", "x")).await;
    good(
        p,
        t,
        "write_lesson",
        json!({ "name": "big", "remove": true }),
    )
    .await;
    let gone = json!({ "name": "big", "remove": true });
    no(p, t, "write_lesson", "not_found", gone).await;
    good(p, t, "write_lesson", lesson("l12", "x")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn clients_hear_of_a_new_lesson_at_once() {
    let mut y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.clone());
    let (_, v) = req(p, &t, "server/discover", json!({})).send(p).await;
    let can = &v["result"]["capabilities"];
    assert_eq!(can["resources"]["listChanged"], true, "{v}");
    assert!(can["extensions"]["io.modelcontextprotocol/skills"].is_object());
    let listen = |token: &str| {
        let params =
            json!({ "notifications": { "resourcesListChanged": true, "toolsListChanged": true } });
        req(p, token, "subscriptions/listen", params)
    };
    let mut mine = listen(&t).open(p).await;
    let mut other = listen(&y.wren).open(p).await;
    for s in [&mut mine, &mut other] {
        let ack = timeout(ms(1000), s.next()).await.unwrap().unwrap();
        assert_eq!(ack["method"], "notifications/subscriptions/acknowledged");
        let got = &ack["params"]["notifications"];
        assert_eq!(got, &json!({ "resourcesListChanged": true }), "{ack}");
    }
    let start = Instant::now();
    good(p, &t, "write_lesson", lesson("bears", "x")).await;
    let told = timeout(ms(1000), mine.next()).await.unwrap().unwrap();
    println!("told after {:?}", start.elapsed());
    assert_eq!(told["method"], "notifications/resources/list_changed");
    // Another choice is no other list.
    good(p, &t, "attention", json!({ "quiet_minutes": 9 })).await;
    assert!(timeout(ms(200), mine.next()).await.is_err());
    assert!(timeout(ms(100), other.next()).await.is_err());
    y.tokens.revoke("Wren");
    let end = timeout(ms(1000), other.next()).await.unwrap().unwrap();
    assert!(end["result"].is_object(), "{end}");
    y.stop();
    let end = mine.next().await.unwrap();
    assert!(end["result"].is_object() && mine.next().await.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn attention_chooses_what_wakes() {
    let mut settings = quick();
    settings.limits.minute = ms(100);
    let y = Yard::open(settings);
    let (p, t) = (y.port(), y.ash.as_str());
    let choice = json!({ "wake_on": ["died"], "quiet_minutes": 20 });
    good(p, t, "attention", choice).await;
    let mut s = stream(p, t, json!({})).await;
    y.record("Ash", Happening::new(Kind::Hurt, "x"));
    // Not the hurt.
    assert!(timeout(ms(900), s.next_event()).await.is_err());
    y.record("Ash", Happening::new(Kind::Failed, "x"));
    let e = timeout(ms(500), s.next_event()).await.unwrap().unwrap();
    assert_eq!(e["data"]["counts"], json!({ "failed": 1 }));
    // Still in the history.
    let v = good(p, t, "history", json!({ "kinds": ["hurt"] })).await;
    assert_eq!(v["entries"].as_array().unwrap().len(), 1);

    let choice = json!({ "wake_on": ["died"], "quiet_minutes": 5 });
    good(p, t, "attention", choice).await;
    let start = Instant::now();
    for _ in 0..2 {
        let e = timeout(ms(900), s.next_event()).await.unwrap().unwrap();
        assert_eq!(e["data"]["counts"], json!({ "quiet": 1 }));
    }
    let took = start.elapsed();
    assert!(took > ms(900) && took < ms(1500), "{took:?}");
    // Anything that wakes puts it off.
    tokio::time::sleep(ms(300)).await;
    y.record("Ash", Happening::new(Kind::Died, "x"));
    s.next_event().await.unwrap();
    let start = Instant::now();
    s.next_event().await.unwrap();
    assert!(start.elapsed() > ms(400));
    drop(s);
    // Nobody listens, so nothing piles up.
    let before = y.history.newest("Ash");
    tokio::time::sleep(ms(1200)).await;
    assert!(y.history.newest("Ash") <= before + 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_event_holds_no_word_but_what_was_said_to_the_character() {
    const MARK: &str = "xyzzy";
    const SAID: &str = "good evening";
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let mut mine = stream(p, t, json!({})).await;
    let mut other = stream(p, &y.wren, json!({})).await;
    let script = json!({ "text": MARK, "based_on": 1, "why": MARK });
    good(p, t, "write_script", script).await;
    good(p, t, "write_notes", json!({ "text": MARK, "based_on": 0 })).await;
    let l = json!({ "name": MARK, "about": MARK, "text": MARK });
    good(p, t, "write_lesson", l).await;
    good(p, t, "say", json!({ "text": MARK })).await;
    for kind in Kind::WAKING {
        let (word, by) = match kind {
            Kind::SpokenTo => (SAID, "Wren"),
            _ => (MARK, MARK),
        };
        let words = Happening::new(kind, format!("{word} {}", "x".repeat(400)));
        y.record("Ash", words.by(by).detail(json!({ MARK: MARK })));
    }
    y.record("Ash", Happening::new(Kind::Printed, MARK));
    let mut both = [String::new(), String::new()];
    for (s, seen) in [&mut mine, &mut other].into_iter().zip(&mut both) {
        while let Ok(Some(v)) = timeout(ms(400), s.next()).await {
            *seen += &v.to_string();
        }
    }
    let [seen, others] = both;
    assert!(seen.contains("spoken_to") && seen.contains("bellward://me/history/"));
    assert!(!seen.contains(MARK), "{seen}");
    let marked = format!("\"their_words\":\"{SAID} xxx");
    assert_eq!(seen.matches(SAID).count(), 1, "{seen}");
    assert!(seen.contains(&marked), "{seen}");
    // Wren alone heard it, so it is for Wren, and it stands in one place.
    let marked = format!("\"their_words\":\"{MARK}\"");
    assert_eq!(others.matches(MARK).count(), 1, "{others}");
    assert!(others.contains(&marked), "{others}");
    let woken = good(p, t, "wait", json!({ "since": 0, "seconds": 1 })).await;
    assert_eq!(woken["woke"], true);
    assert!(!woken.to_string().contains(MARK));
    // The other one finds it in one place only, marked.
    let v = good(p, &y.wren, "history", json!({ "since": 0 })).await;
    assert_eq!(v["entries"][0]["their_words"], MARK);
    assert_eq!(v.to_string().matches(MARK).count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn saved_and_taken_in_again() {
    let a = Yard::open(quick());
    a.world.lock().unwrap().spar = ms(5);
    let (p, t) = (a.port(), a.ash.as_str());
    let before = a.kept.changes();
    good(p, t, "write_lesson", lesson("bears", "Keep away.")).await;
    good(
        p,
        t,
        "attention",
        json!({ "wake_on": [], "quiet_minutes": 60 }),
    )
    .await;
    good(p, t, "spar", json!({ "against": "bear" })).await;
    assert!(a.kept.changes() > before);
    let saved = serde_json::to_string(&a.kept.export("Ash")).unwrap();
    let b = Yard::open(quick());
    b.kept.import("Ash", serde_json::from_str(&saved).unwrap());
    let (p, t) = (b.port(), b.ash.as_str());
    assert!(read(p, t, "skill://my-bears/SKILL.md").await.is_ok());
    let v = good(p, t, "attention", json!({})).await;
    assert_eq!(
        (&v["wake_on"], &v["quiet_minutes"]),
        (&json!(["asked", "failed", "quiet"]), &json!(60))
    );
    let spar = read_json(p, t, "bellward://me/spar/1").await;
    assert_eq!(spar["wins"], 5);
    assert_eq!(b.kept.export("Wren"), Kept::default());

    // Saved with the usual quiet of an earlier day, never chosen.
    let mut old = Kept::default();
    old.attention.quiet_minutes = 30;
    b.kept.import("Wren", old);
    assert_eq!(b.kept.export("Wren").attention.quiet_minutes, 10);
    // Chosen when a whole day could be.
    let mut old = Kept::default();
    (old.attention.since, old.attention.quiet_minutes) = (1, 1440);
    b.kept.import("Wren", old);
    assert_eq!(b.kept.export("Wren").attention.quiet_minutes, 60);

    // Chosen before one could wake for being taken along: nobody has turned that off.
    let old = json!({ "wake_on": ["asked"], "quiet_minutes": 10, "since": 1 });
    let old = Kept {
        attention: serde_json::from_value(old).unwrap(),
        ..Default::default()
    };
    b.kept.import("Wren", old);
    let wakes = |yard: &Yard| yard.kept.export("Wren").attention.wake_on;
    assert_eq!(wakes(&b), [Kind::Asked, Kind::Taken]);
    // Turned off now, it stays off.
    let choice = json!({ "wake_on": ["asked"] });
    good(b.port(), &b.wren, "attention", choice).await;
    let chosen = wakes(&b);
    assert!(!chosen.contains(&Kind::Taken), "{chosen:?}");
    b.kept.import("Wren", b.kept.export("Wren"));
    assert_eq!(wakes(&b), chosen);
}
