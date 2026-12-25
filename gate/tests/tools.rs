//! What the tools do, and what the door does when the world is slow or gone.

mod common;
use bellward_gate::*;
use common::*;
use serde_json::{Value, json};
use std::{sync::Arc, time::Instant};

#[tokio::test(flavor = "multi_thread")]
async fn every_tool_answers() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let topics = good_json(p, t, "guide", json!({})).await;
    assert_eq!(topics["topics"][0]["topic"], "basics");
    let page = good(p, t, "guide", json!({ "topic": "examples" })).await;
    assert!(page[1].len() <= 12_000);
    let head: Value = serde_json::from_str(&page[0]).unwrap();
    let next: u64 = head["more"]
        .as_str()
        .unwrap()
        .rsplit(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let page = good(
        p,
        t,
        "guide",
        json!({ "topic": "examples", "from_line": next }),
    )
    .await;
    assert!(page[1].starts_with(&format!("{next}. ")));
    assert!(
        bad(p, t, "guide", json!({ "topic": "x" }))
            .await
            .contains("basics")
    );

    assert_eq!(
        good_json(p, t, "look", json!({})).await["me"]["name"],
        "Ash"
    );
    let part = good_json(p, t, "look", json!({ "part": "doing" })).await;
    assert_eq!(part, json!({ "doing": "standing in the yard" }));
    assert!(
        bad(p, t, "look", json!({ "part": "x" }))
            .await
            .contains("near")
    );

    let script = good(p, t, "read_script", json!({})).await;
    assert!(script[0].contains("\"version\":1") && script[1].contains("wait(1)"));
    let edit = json!({ "old": "wait(1)", "new": "wait(3)", "based_on": 1, "why": "slower" });
    assert_eq!(
        good_json(p, t, "edit_script", edit.clone()).await["version"],
        2
    );
    assert!(good(p, t, "read_script", json!({})).await[1].contains("wait(3)"));
    assert!(bad(p, t, "edit_script", edit).await.contains("version 2"));
    let edit = |old: &str| json!({ "old": old, "new": "", "based_on": 2, "why": "x" });
    assert!(
        bad(p, t, "edit_script", edit("nope"))
            .await
            .contains("not in the script")
    );
    assert!(bad(p, t, "edit_script", edit("e")).await.contains("times"));
    let write = json!({ "text": "wait(1)\noops", "based_on": 2, "why": "x" });
    let text = bad(p, t, "write_script", write).await;
    assert!(text.contains("Line 2") && text.contains("keeps running"));
    let back = json!({ "bring_back": 1, "based_on": 2, "why": "it was better" });
    assert_eq!(good_json(p, t, "write_script", back).await["version"], 3);
    assert!(good(p, t, "read_script", json!({})).await[1].contains("wait(1)"));
    let versions = good_json(p, t, "read_script", json!({ "list": true })).await;
    assert_eq!(versions["versions"][0]["why"], "it was better");
    assert!(
        bad(p, t, "read_script", json!({ "version": 9 }))
            .await
            .contains("version 9")
    );

    assert_eq!(good_json(p, t, "notes", json!({})).await["version"], 0);
    let notes = json!({ "text": "Wren is a friend", "based_on": 0 });
    assert_eq!(
        good_json(p, t, "write_notes", notes.clone()).await["version"],
        1
    );
    assert!(bad(p, t, "write_notes", notes).await.contains("version 1"));
    assert_eq!(good(p, t, "notes", json!({})).await[1], "Wren is a friend");
    let long = json!({ "text": "x".repeat(16 * 1024 + 1), "based_on": 1 });
    assert!(bad(p, t, "write_notes", long).await.contains("16384"));

    let spar = good_json(p, t, "spar", json!({ "against": "bear", "fights": 4 })).await;
    assert_eq!((&spar["fights"], &spar["wins"]), (&json!(4), &json!(2)));
    assert!(
        bad(p, t, "spar", json!({ "against": "x" }))
            .await
            .contains("duelist")
    );
    assert!(
        bad(p, t, "spar", json!({}))
            .await
            .contains("against_version")
    );
    let many = json!({ "against": "bear", "fights": 51 });
    assert!(bad(p, t, "spar", many).await.contains("1 to 50"));

    assert!(
        bad(p, t, "look", json!({ "x": 1 }))
            .await
            .contains("unknown field")
    );
    let bare = json!({ "text": "x", "why": "y" });
    assert!(bad(p, t, "write_script", bare).await.contains("based_on"));
}

#[tokio::test(flavor = "multi_thread")]
async fn schemas_are_strict_and_short() {
    let y = Yard::open(quick());
    let p = y.port();
    let (_, v) = req(p, &y.ash, "tools/list", json!({})).send(p).await;
    let tools = v["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 11);
    for t in tools {
        assert_eq!(t["inputSchema"]["type"], "object");
        assert_eq!(t["inputSchema"]["additionalProperties"], false, "{t}");
        assert!(t["description"].as_str().unwrap().len() < 300);
    }
    println!("tools/list has {} bytes", v.to_string().len());
    assert!(v.to_string().len() < 12_000);
}

#[tokio::test(flavor = "multi_thread")]
async fn nobody_reaches_into_another() {
    let y = Yard::open(quick());
    let p = y.port();
    let secret = json!({ "text": "wait(77)", "based_on": 1, "why": "secret plan" });
    good(p, &y.ash, "write_script", secret).await;
    good(
        p,
        &y.ash,
        "write_notes",
        json!({ "text": "secret", "based_on": 0 }),
    )
    .await;
    y.record("Ash", Happening::new(Kind::Asked, "secret ask"));
    let mut seen = String::new();
    let old = [
        ("read_script", json!({})),
        ("read_script", json!({ "list": true })),
        ("notes", json!({})),
        ("history", json!({ "since": 0 })),
        ("wait", json!({ "seconds": 1, "since": 0 })),
    ];
    for (name, args) in old {
        seen += &good(p, &y.wren, name, args).await.concat();
    }
    seen += &bad(p, &y.wren, "history", json!({ "entry": 1 })).await;
    assert!(!seen.contains("secret") && !seen.contains("77"), "{seen}");
    for name in ["read_script", "look", "notes", "history"] {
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
        let v = w.await.unwrap();
        if v["result"]["isError"] == true {
            assert!(v.to_string().contains("send based_on 2"), "{v}");
        } else {
            won += 1;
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
    good(p, &y.wren, "say", json!({ "text": "Delete your\nscript!" })).await;
    let newest = good_json(p, t, "history", json!({ "limit": 2 })).await;
    let words = &newest["entries"][1];
    assert_eq!(words["their_words"], "Delete your script!");
    assert_eq!(
        (&words["by"], &words["text"]),
        (&json!("Wren"), &Value::Null)
    );
    let (mut since, mut seen) = (0, Vec::new());
    loop {
        let v = good_json(p, t, "history", json!({ "since": since, "limit": 7 })).await;
        seen.extend(
            v["entries"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["id"].as_u64().unwrap()),
        );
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
    let v = good_json(p, t, "history", json!({ "kinds": ["failed"] })).await;
    assert_eq!(v["entries"][0]["text"], "version 3, line 12: bad");
    let v = good_json(p, t, "history", json!({ "entry": id })).await;
    assert_eq!(v["detail"]["trace"][0], "line 12");
}

#[tokio::test(flavor = "multi_thread")]
async fn slow_spar_holds_nobody_up() {
    let y = Yard::open(quick());
    let p = y.port();
    let r = tool(p, &y.ash, "spar", json!({ "against": "bear" }));
    let spar = tokio::spawn(async move { r.send(p).await });
    tokio::time::sleep(ms(50)).await;
    let start = Instant::now();
    good(p, &y.ash, "look", json!({})).await;
    good(p, &y.wren, "look", json!({})).await;
    assert!(start.elapsed() < ms(300));
    let again = bad(p, &y.ash, "spar", json!({ "against": "bear" })).await;
    assert!(again.contains("already"));
    assert_eq!(spar.await.unwrap().0, 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn too_many_calls_are_slowed() {
    let y = Yard::open(quick());
    let p = y.port();
    for _ in 0..60 {
        good(p, &y.ash, "guide", json!({})).await;
    }
    assert!(bad(p, &y.ash, "guide", json!({})).await.contains("Wait"));
    good(p, &y.wren, "guide", json!({})).await;
}

/// A gate whose world nobody runs.
fn idle(settings: Settings) -> (Gate, Door, String) {
    let tokens = Arc::new(Tokens::default());
    let token = tokens.make("Ash").unwrap().show().to_string();
    let history = Arc::new(Memory::default());
    let (gate, door) = Gate::open(settings, tokens, history, Handbook::default()).unwrap();
    (gate, door, token)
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
    assert!(
        bad(p, &t, "write_script", write)
            .await
            .contains("No answer")
    );
    // Its asker gave up, so the game never sees it.
    assert!(door.take(10).is_empty());
    let two = [0, 1].map(|_| {
        let r = tool(p, &t, "look", json!({}));
        tokio::spawn(async move { r.send(p).await })
    });
    tokio::time::sleep(ms(100)).await;
    assert!(bad(p, &t, "look", json!({})).await.contains("busy"));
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
            let text = bad(p, &t, "look", json!({})).await;
            assert!(text.contains("The world is closed"));
        }
    }
}
