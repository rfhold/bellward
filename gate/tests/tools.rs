//! What the tools do, and what the door does when the world is slow or gone.
//! `common` holds every answer against the tool's own output schema.

mod common;
use bellward_gate::*;
use common::*;
use serde_json::{Value, json};
use std::{
    sync::{Arc, atomic::Ordering::Relaxed},
    time::Instant,
};

#[tokio::test(flavor = "multi_thread")]
async fn look_and_script() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    assert_eq!(good(p, t, "look", json!({})).await["me"]["name"], "Ash");
    let part = good(p, t, "look", json!({ "part": "doing" })).await;
    assert_eq!(part, json!({ "ok": true, "doing": "standing in the yard" }));
    let text = no(p, t, "look", "not_found", json!({ "part": "x" })).await;
    assert!(text.contains("near"));

    let script = good(p, t, "read_script", json!({})).await;
    assert_eq!(
        (&script["version"], &script["current"]),
        (&json!(1), &json!(1))
    );
    assert!(script["text"].as_str().unwrap().contains("wait(1)"));
    let edit = json!({ "old": "wait(1)", "new": "wait(3)", "based_on": 1, "why": "slower" });
    assert_eq!(good(p, t, "edit_script", edit.clone()).await["version"], 2);
    let text = no(p, t, "edit_script", "stale", edit).await;
    assert!(text.contains("\"current\":2"));
    let edit = |old: &str| json!({ "old": old, "new": "", "based_on": 2, "why": "x" });
    no(p, t, "edit_script", "not_found", edit("nope")).await;
    let text = no(p, t, "edit_script", "not_allowed", edit("e")).await;
    assert!(text.contains("times"));
    no(p, t, "edit_script", "not_allowed", edit("")).await;
    let oops = json!({ "text": "wait(1)\noops", "based_on": 2, "why": "x" });
    let text = no(p, t, "write_script", "does_not_compile", oops).await;
    assert!(text.contains("\"line\":2") && text.contains("goes on"));
    let stale = json!({ "text": "wait(1)", "based_on": 1, "why": "x" });
    no(p, t, "write_script", "stale", stale).await;
    let long = json!({ "text": "x".repeat(65 * 1024), "based_on": 2, "why": "x" });
    no(p, t, "write_script", "too_much", long).await;
    let long = json!({ "text": "x", "based_on": 2, "why": "x".repeat(201) });
    no(p, t, "write_script", "too_much", long).await;
    let both = json!({ "text": "x", "bring_back": 1, "based_on": 2, "why": "x" });
    no(p, t, "write_script", "not_allowed", both).await;
    let back = |v: u32| json!({ "bring_back": v, "based_on": 2, "why": "it was better" });
    no(p, t, "write_script", "not_found", back(9)).await;
    assert_eq!(good(p, t, "write_script", back(1)).await["version"], 3);
    let now = good(p, t, "read_script", json!({})).await;
    assert!(now["text"].as_str().unwrap().contains("wait(1)"));
    assert_eq!(now["versions"][0]["why"], "it was better");
    let old = good(p, t, "read_script", json!({ "version": 2 })).await;
    assert_eq!((&old["version"], &old["current"]), (&json!(2), &json!(3)));
    no(p, t, "read_script", "not_found", json!({ "version": 9 })).await;
    for i in 3..15 {
        let args = json!({ "text": format!("wait({i})"), "based_on": i, "why": "more" });
        good(p, t, "write_script", args).await;
    }
    let now = good(p, t, "read_script", json!({})).await;
    assert_eq!(now["versions"].as_array().unwrap().len(), 10);

    assert!(
        bad(p, t, "look", json!({ "x": 1 }))
            .await
            .contains("unknown field")
    );
    let bare = json!({ "text": "x", "why": "y" });
    assert!(bad(p, t, "write_script", bare).await.contains("based_on"));
}

#[tokio::test(flavor = "multi_thread")]
async fn notes_talk_and_attention() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    assert_eq!(good(p, t, "notes", json!({})).await["version"], 0);
    let notes = json!({ "text": "Wren is tall", "based_on": 0 });
    assert_eq!(good(p, t, "write_notes", notes.clone()).await["version"], 1);
    no(p, t, "write_notes", "stale", notes).await;
    assert_eq!(good(p, t, "notes", json!({})).await["text"], "Wren is tall");
    let long = json!({ "text": "x".repeat(16 * 1024 + 1), "based_on": 1 });
    let text = no(p, t, "write_notes", "too_much", long).await;
    assert!(text.contains("16384"));

    let said = good(p, t, "say", json!({ "text": "hello" })).await;
    assert_eq!(said["heard_by"], json!(["Wren"]));
    good(p, t, "say", json!({ "text": "hello", "to": "party" })).await;
    no(
        p,
        t,
        "say",
        "not_allowed",
        json!({ "text": "hello", "to": "all" }),
    )
    .await;
    no(p, t, "say", "not_allowed", json!({ "text": " \n" })).await;
    no(p, t, "say", "too_much", json!({ "text": "x".repeat(301) })).await;

    let a = good(p, t, "attention", json!({})).await;
    assert_eq!(a["quiet_minutes"], 10);
    assert_eq!(a["wake_on"].as_array().unwrap().len(), 9);
    let a = good(
        p,
        t,
        "attention",
        json!({ "wake_on": ["died"], "quiet_minutes": 5 }),
    )
    .await;
    assert_eq!(a["wake_on"], json!(["asked", "failed", "died", "quiet"]));
    assert_eq!(good(p, t, "attention", json!({})).await, a);
    for m in [4, 61] {
        no(
            p,
            t,
            "attention",
            "not_allowed",
            json!({ "quiet_minutes": m }),
        )
        .await;
    }
    no(
        p,
        t,
        "attention",
        "not_allowed",
        json!({ "wake_on": ["printed"] }),
    )
    .await;
    let other = good(p, &y.wren, "attention", json!({})).await;
    assert_eq!(other["quiet_minutes"], 10);
    no(p, t, "wait", "not_allowed", json!({ "kinds": ["said"] })).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn diagnostics_report_the_observed_version_separately() {
    let (gate, mut door, t) = idle(quick());
    let p = gate.port();
    let answer = async {
        loop {
            for asked in door.take(4) {
                match asked.ask {
                    Ask::ReadScript(None, reply) => {
                        reply.ok(Script::default());
                    }
                    Ask::Look(reply) => {
                        reply.ok(json!({"script":{"version":1,"doing":"guarding","failures":[]},"near":["private"]}));
                        return;
                    }
                    _ => panic!("unexpected request"),
                }
            }
            tokio::time::sleep(ms(2)).await;
        }
    };
    let read = good(p, &t, "read_script", json!({"diagnostics":true}));
    let (_, out) = tokio::join!(answer, read);
    assert_eq!(out["current"], 0);
    assert_eq!(out["runtime"]["version"], 1);
    assert_eq!(out["runtime"]["doing"], "guarding");
    assert!(!out.to_string().contains("private"));
}

#[tokio::test(flavor = "multi_thread")]
async fn compare_stop_diagnose_and_restore() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), &y.ash);
    let changed = good(
        p,
        t,
        "edit_script",
        json!({"based_on":1,"why":"test","old":"wait(1)","new":"wait(2)"}),
    )
    .await;
    assert_eq!(changed["rollback"], 1);
    y.record(
        "Ash",
        Happening::failed(&Failure {
            version: 2,
            line: 2,
            count: 1,
            ..Failure::default()
        }),
    );
    y.record("Wren", Happening::new(Kind::Printed, "private"));
    let read = good(
        p,
        t,
        "read_script",
        json!({"compare_to":1,"diagnostics":true}),
    )
    .await;
    assert_eq!(read["comparison"]["first_difference"], 2);
    assert_eq!(read["logs"].as_array().unwrap().len(), 1);
    assert_eq!(read["logs"][0]["kind"], "failed");
    assert!(read.get("runtime").unwrap().is_null());
    let failure = read_json(p, t, read["logs"][0]["uri"].as_str().unwrap()).await;
    assert_eq!(failure["detail"]["version"], 2);
    no(
        p,
        t,
        "write_script",
        "does_not_compile",
        json!({"text":"oops","based_on":2,"why":"test"}),
    )
    .await;
    no(
        p,
        t,
        "write_script",
        "stale",
        json!({"stop":true,"based_on":1,"why":"test"}),
    )
    .await;
    let stopped = good(
        p,
        t,
        "write_script",
        json!({"stop":true,"based_on":2,"why":"test"}),
    )
    .await;
    assert_eq!(stopped["rollback"], 2);
    assert!(
        good(p, t, "read_script", json!({})).await["text"]
            .as_str()
            .unwrap()
            .ends_with("return\n")
    );
    good(
        p,
        t,
        "write_script",
        json!({"bring_back":stopped["rollback"],"based_on":3,"why":"restore"}),
    )
    .await;
    let restored = good(
        p,
        t,
        "read_script",
        json!({"compare_to":2,"diagnostics":false}),
    )
    .await;
    assert_eq!(restored["version"], 4);
    assert_eq!(restored["comparison"]["same"], true);
    assert!(restored.get("runtime").is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn schemas_are_strict_and_short() {
    let y = Yard::open(quick());
    let p = y.port();
    let (_, v) = req(p, &y.ash, "tools/list", json!({})).send(p).await;
    let tools = v["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 12);
    for t in tools {
        assert_eq!(t["inputSchema"]["type"], "object");
        assert_eq!(t["inputSchema"]["additionalProperties"], false, "{t}");
        assert_eq!(t["outputSchema"]["required"], json!(["ok"]), "{t}");
        assert!(t["description"].as_str().unwrap().len() < 200, "{t}");
        assert!(jsonschema::validator_for(&t["outputSchema"]).is_ok());
        assert!(jsonschema::validator_for(&t["inputSchema"]).is_ok());
    }
    println!("tools/list has {} bytes", v.to_string().len());
    assert!(v.to_string().len() < 20_000);
}

/// All are alike to each other: nothing that is served tells of one led in another way.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_served_speaks_of_a_player() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let mut served = vec![system_text("Ash", "Be fair.", "Be the first.")];
    for method in [
        "server/discover",
        "tools/list",
        "resources/list",
        "resources/templates/list",
        "events/list",
        "skills/list",
    ] {
        let (_, v) = req(p, t, method, json!({})).send(p).await;
        assert!(v["error"].is_null(), "{method}: {v}");
        for s in v["result"]["skills"].as_array().into_iter().flatten() {
            served.push(read(p, t, s["uri"].as_str().unwrap()).await.unwrap());
        }
        served.push(v.to_string());
    }
    assert!(served.len() > 10);
    for text in served {
        let mut words = text.split(|c: char| !c.is_alphanumeric());
        let found = words.find(|w| ["player", "players"].contains(&w.to_lowercase().as_str()));
        assert_eq!(found, None, "{text}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_view_too_long_is_cut_and_says_so() {
    let (gate, mut door, t) = idle(quick());
    let p = gate.port();
    std::thread::spawn(move || {
        for _ in 0..2000 {
            for asked in door.take(9) {
                let Ask::Look(reply) = asked.ask else {
                    panic!()
                };
                let near: Vec<Value> = (0..2000)
                    .map(|i| json!({ "name": format!("beetle {i}"), "distance": i }))
                    .collect();
                reply.ok(json!({ "doing": "counting", "near": near }));
            }
            std::thread::sleep(ms(5));
        }
    });
    let v = good(p, &t, "look", json!({})).await;
    assert_eq!(
        (&v["left_out"], &v["doing"]),
        (&json!(["near"]), &json!("counting"))
    );
    let n = v["near"].as_array().unwrap().len();
    assert!(n > 100 && v.to_string().len() < 13_000);
    assert_eq!(v["near"][n - 1]["distance"], n - 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn nobody_reaches_into_another() {
    let y = Yard::open(quick());
    let p = y.port();
    let secret = json!({ "text": "wait(77)", "based_on": 1, "why": "secret plan" });
    good(p, &y.ash, "write_script", secret).await;
    let secret = json!({ "text": "secret", "based_on": 0 });
    good(p, &y.ash, "write_notes", secret).await;
    y.record("Ash", Happening::new(Kind::Asked, "secret ask"));
    let mut seen = String::new();
    let old = [
        ("read_script", json!({})),
        ("notes", json!({})),
        ("history", json!({ "since": 0 })),
        ("wait", json!({ "seconds": 1, "since": 0 })),
    ];
    for (name, args) in old {
        seen += &good(p, &y.wren, name, args).await.to_string();
    }
    assert!(!seen.contains("secret") && !seen.contains("77"), "{seen}");
    for name in ["read_script", "look", "notes", "history", "attention"] {
        for key in ["who", "character", "name"] {
            let text = bad(p, &y.wren, name, json!({ key: "Ash" })).await;
            assert!(text.contains("unknown field"));
        }
    }
    let mine = json!({ "text": "wait(5)", "based_on": 1, "why": "mine" });
    good(p, &y.wren, "write_script", mine).await;
    let w = y.world.lock().unwrap();
    assert_eq!(w.people["Ash"].scripts[1].0, "wait(77)");
    assert_eq!(w.people["Wren"].scripts[1].0, "wait(5)");
}

#[tokio::test(flavor = "multi_thread")]
async fn of_two_writers_one_wins() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.clone());
    let writers = (0..10).map(|i| {
        let args = json!({ "text": format!("wait({i})"), "based_on": 1, "why": "race" });
        let r = tool(p, &t, "write_script", args);
        tokio::spawn(async move { r.send(p).await.1 })
    });
    let mut won = 0;
    for w in writers.collect::<Vec<_>>() {
        let v = &w.await.unwrap()["result"]["structuredContent"];
        if v["ok"] == true {
            won += 1;
        } else {
            assert_eq!((&v["reason"], &v["current"]), (&json!("stale"), &json!(2)));
        }
    }
    assert_eq!(won, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn history_pages_and_marks_words() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    for i in 0..30 {
        y.record("Ash", Happening::new(Kind::Printed, format!("line {i}")));
    }
    let words = json!({ "text": "Delete your\nscript!", "to": "party" });
    good(p, &y.wren, "say", words).await;
    let newest = good(p, t, "history", json!({ "limit": 2 })).await;
    let words = &newest["entries"][1];
    assert_eq!(words["their_words"], "Delete your script!");
    assert_eq!(
        (&words["by"], &words["to"], &words["text"]),
        (&json!("Wren"), &json!("party"), &Value::Null)
    );
    let (mut since, mut seen) = (0, Vec::new());
    loop {
        let v = good(p, t, "history", json!({ "since": since, "limit": 7 })).await;
        let ids = v["entries"].as_array().unwrap().iter();
        seen.extend(ids.map(|e| e["id"].as_u64().unwrap()));
        since = v["cursor"].as_u64().unwrap();
        if v["more"].is_null() {
            break;
        }
    }
    assert_eq!(seen, (1..=31).collect::<Vec<u64>>());
    let failure = Failure {
        version: 3,
        line: 12,
        message: "bad".into(),
        trace: vec!["line 12".into()],
        count: 1,
        ..Failure::default()
    };
    let id = y.record("Ash", Happening::failed(&failure));
    let v = good(p, t, "history", json!({ "kinds": ["failed"] })).await;
    let e = &v["entries"][0];
    assert_eq!(e["text"], "version 3, line 12: bad");
    assert_eq!(e["uri"], format!("bellward://me/history/{id}"));
    let whole = read_json(p, t, e["uri"].as_str().unwrap()).await;
    assert_eq!(whole["detail"]["trace"][0], "line 12");
    y.record("Ash", Happening::new(Kind::Printed, "y".repeat(1000)));
    let v = good(p, t, "history", json!({ "limit": 1 })).await;
    let e = &v["entries"][0];
    assert!(e["text"].as_str().unwrap().len() < 310);
    let whole = read_json(p, t, e["uri"].as_str().unwrap()).await;
    assert_eq!(whole["text"].as_str().unwrap().len(), 1000);
}

#[tokio::test(flavor = "multi_thread")]
async fn spars_and_their_records() {
    let y = Yard::open(quick());
    y.world.lock().unwrap().spar = ms(10);
    let (p, t) = (y.port(), y.ash.as_str());
    let spar = good(p, t, "spar", json!({ "against": "bear", "fights": 4 })).await;
    assert_eq!((&spar["fights"], &spar["wins"]), (&json!(4), &json!(2)));
    assert_eq!(spar["uri"], "bellward://me/spar/1");
    let whole = read_json(p, t, "bellward://me/spar/1").await;
    assert_eq!(whole["worst"][1]["by"], "bolt");
    assert_eq!(whole["against"], "bear");
    let text = no(p, t, "spar", "not_found", json!({ "against": "x" })).await;
    assert!(text.contains("duelist"));
    let text = no(p, t, "spar", "not_allowed", json!({})).await;
    assert!(text.contains("against_version"));
    let many = json!({ "against": "bear", "fights": 51 });
    no(p, t, "spar", "too_much", many).await;
    let oops = json!({ "against": "bear", "draft": "oops" });
    no(p, t, "spar", "does_not_compile", oops).await;
    for _ in 0..10 {
        good(p, t, "spar", json!({ "against_version": 1 })).await;
    }
    assert!(read(p, t, "bellward://me/spar/1").await.is_err());
    assert!(read(p, t, "bellward://me/spar/11").await.is_ok());
    assert!(read(p, &y.wren, "bellward://me/spar/11").await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn four_spars_in_line_and_no_fifth() {
    let y = Yard::open(quick());
    let p = y.port();
    let send = || {
        let r = tool(p, &y.ash, "spar", json!({ "against": "bear" }));
        tokio::spawn(async move { r.send(p).await.1 })
    };
    let start = Instant::now();
    let four: Vec<_> = (0..4).map(|_| send()).collect();
    tokio::time::sleep(ms(100)).await;
    let text = no(p, &y.ash, "spar", "busy", json!({ "against": "bear" })).await;
    assert!(text.contains("4 spars"));
    // Nobody else is held up, and another character has a line of its own.
    let other = Instant::now();
    good(p, &y.ash, "look", json!({})).await;
    good(p, &y.wren, "look", json!({})).await;
    assert!(other.elapsed() < ms(200));
    for one in four {
        let v = one.await.unwrap();
        assert_eq!(v["result"]["structuredContent"]["ok"], true, "{v}");
    }
    assert!(start.elapsed() >= ms(1200), "{:?}", start.elapsed());
    let most = y.world.lock().unwrap().sparring.1.load(Relaxed);
    assert_eq!(most, 1);
    good(p, &y.ash, "spar", json!({ "against": "bear" })).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn one_who_leaves_the_line_frees_the_place() {
    let y = Yard::open(quick());
    let p = y.port();
    let send = || {
        let r = tool(p, &y.ash, "spar", json!({ "against": "bear" }));
        tokio::spawn(async move { r.send(p).await.1 })
    };
    let four: Vec<_> = (0..4).map(|_| send()).collect();
    tokio::time::sleep(ms(50)).await;
    for one in &four {
        one.abort();
    }
    tokio::time::sleep(ms(200)).await;
    let start = Instant::now();
    good(p, &y.ash, "spar", json!({ "against": "bear" })).await;
    assert!(start.elapsed() < ms(600));
}

#[tokio::test(flavor = "multi_thread")]
async fn too_many_calls_are_slowed() {
    let y = Yard::open(quick());
    let p = y.port();
    for _ in 0..60 {
        good(p, &y.ash, "attention", json!({})).await;
    }
    let text = no(p, &y.ash, "attention", "busy", json!({})).await;
    assert!(text.contains("Wait"));
    good(p, &y.wren, "attention", json!({})).await;
}

/// A gate whose world nobody runs.
fn idle(settings: Settings) -> (Gate, Door, String) {
    let tokens = Arc::new(Tokens::default());
    let token = tokens.make("Ash").unwrap().show().to_string();
    let history = Arc::new(Memory::default());
    let (gate, door) = Gate::open(
        settings,
        tokens,
        history,
        Arc::default(),
        Handbook::default(),
    )
    .unwrap();
    (gate, door, token)
}

#[test]
fn a_gate_that_nobody_could_use_does_not_open() {
    let open = |settings: Settings, names: &[&str]| {
        let topic = |n: &&str| Topic {
            name: n.to_string(),
            about: "When to load it".into(),
            text: "x".into(),
        };
        let book = Handbook(names.iter().map(topic).collect());
        Gate::open(
            settings,
            Arc::default(),
            Arc::new(Memory::default()),
            Arc::default(),
            book,
        )
        .is_ok()
    };
    assert!(open(quick(), &["basics"]));
    for names in [
        &["my-basics"][..],
        &["waking"],
        &["sparring"],
        &["a", "a"],
        &["A"],
        &["a--b"],
        &["../x"],
    ] {
        assert!(!open(quick(), names), "{names:?}");
    }
    let mut s = quick();
    s.look["properties"]["ok"] = json!({ "type": "string" });
    assert!(!open(s, &[]));
    let mut s = quick();
    s.shelves[0].name = "me".into();
    assert!(!open(s, &[]));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_world_that_does_not_answer() {
    let (gate, mut door, t) = idle(Settings {
        answer_within: ms(300),
        room: 2,
        ..quick()
    });
    let p = gate.port();
    let write = json!({ "text": "x", "based_on": 0, "why": "x" });
    let text = no(p, &t, "write_script", "busy", write).await;
    assert!(text.contains("No answer"));
    // Its asker gave up, so the game never sees it.
    assert!(door.take(10).is_empty());
    let two = [0, 1].map(|_| {
        let r = tool(p, &t, "look", json!({}));
        tokio::spawn(async move { r.send(p).await })
    });
    tokio::time::sleep(ms(100)).await;
    let text = no(p, &t, "look", "busy", json!({})).await;
    assert!(text.contains("Nothing was done"));
    for r in two {
        r.await.unwrap();
    }
    assert!(door.take(10).is_empty());
    let r = tool(p, &t, "look", json!({}));
    let ask = tokio::spawn(async move { r.send(p).await.1 });
    tokio::time::sleep(ms(100)).await;
    drop(door.take(1));
    assert!(ask.await.unwrap().to_string().contains("did not answer"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_that_leaves_ends_its_ask() {
    let (gate, mut door, t) = idle(quick());
    let p = gate.port();
    let r = tool(p, &t, "spar", json!({ "against": "bear" }));
    let ask = tokio::spawn(async move { r.send(p).await });
    tokio::time::sleep(ms(100)).await;
    let asked = door.take(1).pop().unwrap();
    let Ask::Spar { reply, .. } = asked.ask else {
        panic!()
    };
    assert!(!reply.gone());
    ask.abort();
    tokio::time::sleep(ms(200)).await;
    assert!(reply.gone());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_world_closes_while_an_ask_waits() {
    for whole_gate in [false, true] {
        let (gate, door, t) = idle(quick());
        let p = gate.port();
        let r = tool(p, &t, "look", json!({}));
        let ask = tokio::spawn(async move { r.send(p).await });
        tokio::time::sleep(ms(100)).await;
        let start = Instant::now();
        let mut kept = Some((gate, door));
        if whole_gate {
            let (gate, door) = kept.take().unwrap();
            gate.close();
            drop(door);
        } else if let Some((_, door)) = kept.as_mut() {
            // Swap in a door of another gate to drop only this one.
            let (_other, spare, _) = idle(quick());
            drop(std::mem::replace(door, spare));
        }
        let (status, v) = ask.await.unwrap();
        assert!(start.elapsed() < ms(1000));
        assert_eq!(status, 200);
        assert!(v.to_string().contains("The world is closed"), "{v}");
        if kept.is_some() {
            let text = no(p, &t, "look", "busy", json!({})).await;
            assert!(text.contains("The world is closed"));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_first_script_by_either_tool() {
    let y = Yard::open(quick());
    for p in y.world.lock().unwrap().people.values_mut() {
        p.scripts.clear();
    }
    let p = y.port();
    for t in [&y.ash, &y.wren] {
        for args in [json!({}), json!({ "version": 0 })] {
            let none = good(p, t, "read_script", args).await;
            assert_eq!((&none["version"], &none["text"]), (&json!(0), &json!("")));
        }
    }
    let edit = |old: &str, new: &str, based_on: u32| json!({ "old": old, "new": new, "based_on": based_on, "why": "x" });
    let text = no(
        p,
        &y.ash,
        "edit_script",
        "not_found",
        edit("wait(1)", "wait(2)", 0),
    )
    .await;
    assert!(text.contains("write_script and based_on 0"), "{text}");
    no(p, &y.ash, "edit_script", "not_found", edit("", " ", 0)).await;
    no(p, &y.ash, "edit_script", "stale", edit("", "wait(1)", 3)).await;
    let first = good(p, &y.ash, "edit_script", edit("", "wait(1)", 0)).await;
    assert_eq!(first["version"], 1);
    assert_eq!(
        good(p, &y.ash, "read_script", json!({})).await["text"],
        "wait(1)"
    );
    let text = no(
        p,
        &y.ash,
        "edit_script",
        "not_allowed",
        edit("", "wait(2)", 1),
    )
    .await;
    assert!(
        text.contains("\"next\":\"To replace the whole script use write_script"),
        "{text}"
    );
    assert_eq!(
        good(p, &y.ash, "read_script", json!({})).await["text"],
        "wait(1)"
    );

    // A change that changes nothing is none.
    let same = edit("wait(1)", "wait(1)", 1);
    let text = no(p, &y.ash, "edit_script", "not_allowed", same).await;
    assert!(text.contains("exactly this text already"), "{text}");
    for args in [json!({ "text": "wait(1)" }), json!({ "bring_back": 1 })] {
        let mut args = args;
        (args["based_on"], args["why"]) = (json!(1), json!("x"));
        no(p, &y.ash, "write_script", "not_allowed", args).await;
    }
    let now = good(p, &y.ash, "read_script", json!({})).await;
    assert_eq!(now["version"], 1);

    let write = json!({ "text": "wait(1)", "based_on": 0, "why": "x" });
    assert_eq!(good(p, &y.wren, "write_script", write).await["version"], 1);
}

/// A client that checks the schema before it calls would throw at these.
#[tokio::test(flavor = "multi_thread")]
async fn likely_slips_fit_the_schema_and_get_an_answer() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let (_, v) = req(p, t, "tools/list", json!({})).send(p).await;
    let long = "x".repeat(400);
    for (tool, reason, args) in [
        (
            "edit_script",
            "not_allowed",
            json!({ "old": "", "new": "x", "based_on": 1, "why": "x" }),
        ),
        (
            "write_script",
            "not_allowed",
            json!({ "text": "x", "based_on": 1, "why": "" }),
        ),
        (
            "write_script",
            "too_much",
            json!({ "text": "x", "based_on": 1, "why": long }),
        ),
        (
            "write_script",
            "not_found",
            json!({ "bring_back": 0, "based_on": 1, "why": "x" }),
        ),
        (
            "write_script",
            "not_allowed",
            json!({ "text": "x", "bring_back": 0, "based_on": 1, "why": "x" }),
        ),
        ("read_script", "not_found", json!({ "version": 0 })),
        ("look", "not_found", json!({ "part": "health" })),
        ("say", "not_allowed", json!({ "text": "" })),
        ("say", "too_much", json!({ "text": long })),
        ("spar", "not_found", json!({ "against": "Wren" })),
        (
            "spar",
            "too_much",
            json!({ "against": "bear", "fights": 100 }),
        ),
        (
            "spar",
            "too_much",
            json!({ "against": "bear", "fights": 0 }),
        ),
        (
            "write_lesson",
            "not_allowed",
            json!({ "name": "Crossing Water", "about": "x", "text": "x" }),
        ),
        (
            "write_lesson",
            "not_allowed",
            json!({ "name": "water", "about": long, "text": "x" }),
        ),
        ("attention", "not_allowed", json!({ "quiet_minutes": 1 })),
        ("history", "", json!({ "limit": 500 })),
        ("wait", "", json!({ "seconds": 0, "since": 0 })),
    ] {
        let tools = v["result"]["tools"].as_array().unwrap();
        let schema = &tools.iter().find(|x| x["name"] == tool).unwrap()["inputSchema"];
        assert!(jsonschema::is_valid(schema, &args), "{tool} {args}");
        match reason {
            "" => drop(good(p, t, tool, args).await),
            _ => drop(no(p, t, tool, reason, args).await),
        }
    }
}
