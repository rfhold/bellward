//! `bellward.stirred` over the wire.

mod common;
use bellward_gate::*;
use common::*;
use serde_json::{Value, json};
use std::time::Instant;
use tokio::time::timeout;

fn kinds(e: &Value) -> Vec<&str> {
    let all = e["data"]["kinds"].as_array().unwrap();
    all.iter().map(|k| k.as_str().unwrap()).collect()
}

/// The entry a cursor stands behind.
fn at(cursor: &Value) -> u64 {
    let text = cursor.as_str().unwrap();
    text.split('.').next().unwrap().parse().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn shapes_of_the_stream() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let (_, v) = req(p, t, "events/list", json!({})).send(p).await;
    assert_eq!(v["result"]["events"][0]["name"], EVENT);
    assert_eq!(v["result"]["events"][0]["delivery"], json!(["push"]));
    let mut s = stream(p, t, json!({ "heartbeatMs": 1 })).await;
    assert!(s.head.contains("text/event-stream") && s.head.contains("x-accel-buffering: no"));
    let active = s.next().await.unwrap();
    assert_eq!(active["method"], "notifications/events/active");
    let sub = "io.modelcontextprotocol/subscriptionId";
    assert_eq!(active["params"]["_meta"][sub], 7);
    assert_eq!(active["params"]["heartbeatMs"], 1000);
    assert_eq!(active["params"]["truncated"], false);
    let beat = s.next().await.unwrap();
    assert_eq!(beat["method"], "notifications/events/heartbeat");
    assert_eq!(beat["params"]["cursor"], "0");
    y.record("Ash", Happening::new(Kind::Hurt, "a bite").by("wolf"));
    y.record("Ash", Happening::new(Kind::Asked, "what now?"));
    y.record("Ash", Happening::new(Kind::Printed, "not for waking"));
    y.record("Wren", Happening::new(Kind::Died, "not Ash"));
    let e = s.next_event().await.unwrap();
    assert_eq!((&e["name"], at(&e["cursor"])), (&json!(EVENT), 2));
    assert_eq!(e["_meta"][sub], 7);
    assert_eq!(kinds(&e), ["asked", "hurt"]);
    assert_eq!(
        (&e["data"]["count"], &e["data"]["since"]),
        (&json!(2), &json!(0))
    );
    assert_eq!(e["data"]["counts"], json!({ "asked": 1, "hurt": 1 }));
    let (_, list) = req(p, t, "events/list", json!({})).send(p).await;
    let schema = &list["result"]["events"][0]["payloadSchema"];
    assert!(jsonschema::is_valid(schema, &e["data"]));
    y.tokens.revoke("Ash");
    let end = s.next().await.unwrap();
    assert_eq!(end["method"], "notifications/events/terminated");
    assert_eq!(end["params"]["error"]["code"], -32024);
    assert_eq!(s.next().await.unwrap()["result"]["resultType"], "complete");
    assert!(s.next().await.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn refused_streams() {
    let y = Yard::open(quick());
    let p = y.port();
    let cases = [
        (json!({ "name": "x" }), -32023),
        (
            json!({ "name": EVENT, "arguments": { "kinds": ["x"] } }),
            -32602,
        ),
        (
            json!({ "name": EVENT, "arguments": { "kinds": ["printed"] } }),
            -32602,
        ),
        (
            json!({ "name": EVENT, "arguments": { "who": "Wren" } }),
            -32602,
        ),
    ];
    for (params, code) in cases {
        let mut open = req(p, &y.ash, "events/stream", params).open(p).await;
        let body = open.rest().await;
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["error"]["code"], code, "{v}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn filter_and_lost_cursors() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.as_str());
    let only = json!({ "arguments": { "kinds": ["won"] }, "heartbeatMs": 1000 });
    let mut s = stream(p, t, only).await;
    s.next().await.unwrap();
    y.record("Ash", Happening::new(Kind::Hurt, "a bite"));
    let beat = s.next().await.unwrap();
    // Passed over, and the heartbeat says so.
    assert_eq!(at(&beat["params"]["cursor"]), 1, "{beat}");
    y.record("Ash", Happening::new(Kind::Won, "against a wolf"));
    assert_eq!(kinds(&s.next_event().await.unwrap()), ["won"]);
    for (cursor, truncated) in [("2", false), ("99", true), ("junk", true), ("2.5", true)] {
        let mut s = stream(p, t, json!({ "cursor": cursor })).await;
        let v = s.next().await.unwrap();
        assert_eq!(v["params"]["truncated"], truncated);
        assert_eq!(at(&v["params"]["cursor"]), 2);
    }
    tokio::time::sleep(ms(50)).await;
    let mut s = stream(p, t, json!({ "cursor": "0", "maxAgeMs": 1 })).await;
    let v = s.next().await.unwrap();
    assert_eq!(
        (&v["params"]["truncated"], at(&v["params"]["cursor"])),
        (&json!(true), 2)
    );
    for _ in 0..1100 {
        y.record("Ash", Happening::new(Kind::Hurt, "x"));
    }
    let mut s = stream(p, t, json!({ "cursor": "2" })).await;
    let v = s.next().await.unwrap();
    assert_eq!(
        (&v["params"]["truncated"], at(&v["params"]["cursor"])),
        (&json!(true), 102)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn cut_and_taken_up_without_loss_or_doubles() {
    const ALL: u64 = 400;
    let mut y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.clone());
    let (mut cursor, mut counted, mut cuts, mut sent) = ("0".to_string(), 0, 0, 0);
    let mut wall = 0;
    while counted < ALL {
        let mut s = stream(p, &t, json!({ "cursor": cursor })).await;
        assert_eq!(s.next().await.unwrap()["params"]["truncated"], false);
        for _ in 0..=(cuts % 3) {
            for _ in 0..(7 + cuts % 5) {
                if sent < ALL {
                    y.record("Ash", Happening::new(Kind::Hurt, format!("{sent}")));
                    sent += 1;
                }
            }
            if counted == ALL {
                break;
            }
            let e = timeout(ms(5000), s.next_event()).await.unwrap().unwrap();
            let since = e["data"]["since"].as_u64().unwrap();
            assert_eq!(since, wall, "a gap or a double");
            counted += e["data"]["count"].as_u64().unwrap();
            cursor = e["cursor"].as_str().unwrap().into();
            wall = at(&e["cursor"]);
        }
        drop(s);
        cuts += 1;
        if cuts % 4 == 0 {
            // Recorded but not yet sent when the world closes.
            if sent < ALL {
                y.record("Ash", Happening::new(Kind::Hurt, "late"));
                sent += 1;
            }
            y.stop();
            y.start();
        }
    }
    println!("{cuts} cuts, {} restarts", cuts / 4);
    assert_eq!((counted, wall), (ALL, ALL));
    let mut s = stream(p, &t, json!({ "cursor": cursor })).await;
    assert!(timeout(ms(300), s.next_event()).await.is_err());
}

/// As an OpenCode automation does it: a filter, a saved cursor, an hour of
/// replay at most, and the game closed in between.
#[tokio::test(flavor = "multi_thread")]
async fn a_paused_automation_gets_all_it_missed_once() {
    let mut y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.clone());
    let watch = |cursor: &Value| {
        json!({
            "arguments": { "kinds": ["asked", "failed"] }, "cursor": cursor, "maxAgeMs": 3_600_000
        })
    };
    let mut s = stream(
        p,
        &t,
        json!({ "arguments": { "kinds": ["asked", "failed"] } }),
    )
    .await;
    s.next().await.unwrap();
    y.record("Ash", Happening::new(Kind::Asked, "one"));
    let first = s.next_event().await.unwrap();
    let saved = first["cursor"].clone();
    drop(s);

    y.record("Ash", Happening::new(Kind::Hurt, "not wanted"));
    y.record("Ash", Happening::new(Kind::Asked, "two"));
    y.stop();
    y.start();
    y.record("Ash", Happening::new(Kind::Printed, "wakes nobody"));
    y.record("Ash", Happening::new(Kind::Asked, "three"));
    tokio::time::sleep(ms(200)).await;
    let mut ids = Vec::new();
    // Asked again with the same cursor it is the same event.
    for _ in 0..2 {
        let mut s = stream(p, &t, watch(&saved)).await;
        let active = s.next().await.unwrap();
        assert_eq!(active["params"]["truncated"], false);
        assert_eq!(active["params"]["cursor"], saved);
        let e = s.next_event().await.unwrap();
        assert_eq!(e["data"]["counts"], json!({ "asked": 2 }));
        assert_eq!((&e["data"]["since"], at(&e["cursor"])), (&json!(1), 5));
        ids.push((e["eventId"].clone(), e["cursor"].clone()));
    }
    assert_eq!(ids[0], ids[1]);
    assert_ne!(ids[0].0, first["eventId"]);
    let mut s = stream(p, &t, watch(&ids[0].1)).await;
    assert!(timeout(ms(300), s.next_event()).await.is_err());

    // Too old to replay, but nothing wanted is among it: no gap.
    y.record("Ash", Happening::new(Kind::Hurt, "not wanted"));
    tokio::time::sleep(ms(60)).await;
    let mut late = watch(&ids[0].1);
    late["maxAgeMs"] = json!(1);
    let active = stream(p, &t, late).await.next().await.unwrap();
    assert_eq!(active["params"]["truncated"], false, "{active}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_older_save_is_noticed() {
    let mut y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.clone());
    y.record("Ash", Happening::new(Kind::Asked, "kept"));
    tokio::time::sleep(ms(100)).await;
    let save = y.history.export("Ash").unwrap();
    let mut s = stream(p, &t, json!({ "cursor": "1" })).await;
    y.record("Ash", Happening::new(Kind::Asked, "forgotten"));
    let old = s.next_event().await.unwrap();
    y.stop();
    y.history.import("Ash", save);
    y.start();
    let mut s = stream(p, &t, json!({ "cursor": "1" })).await;
    y.record("Ash", Happening::new(Kind::Asked, "other"));
    let new = s.next_event().await.unwrap();
    // The same place in another history.
    assert_eq!(at(&new["cursor"]), at(&old["cursor"]));
    assert_ne!(new["eventId"], old["eventId"]);
    let mut s = stream(p, &t, json!({ "cursor": old["cursor"] })).await;
    let active = s.next().await.unwrap();
    assert_eq!(active["params"]["truncated"], true);
    assert_eq!(active["params"]["cursor"], new["cursor"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn limits_per_minute_and_hour() {
    // A minute is 200 ms here and an hour 4 s: 6 an hour, 2 kept for urgent ones.
    let mut settings = quick();
    settings.limits = Limits {
        settle: ms(20),
        settle_urgent: ms(5),
        settle_party: ms(20),
        gap: ms(200),
        per_hour: 6,
        kept_for_urgent: 2,
        hour: ms(4000),
        minute: ms(60_000),
    };
    let y = Yard::open(settings);
    let (p, start) = (y.port(), Instant::now());
    let mut s = stream(p, &y.ash, json!({})).await;
    let reader = tokio::spawn(async move {
        let mut got = Vec::new();
        while let Ok(Some(e)) =
            timeout(ms(3500).saturating_sub(start.elapsed()), s.next_event()).await
        {
            got.push((
                start.elapsed(),
                kinds(&e).contains(&"asked"),
                e["data"]["count"].as_u64().unwrap(),
            ));
        }
        got
    });
    let mut hurts = 0;
    while start.elapsed() < ms(3000) {
        y.record("Ash", Happening::new(Kind::Hurt, "again"));
        hurts += 1;
        if hurts % 100 == 0 {
            y.record("Ash", Happening::new(Kind::Asked, "help"));
        }
        tokio::time::sleep(ms(10)).await;
    }
    let got = reader.await.unwrap();
    println!("{got:?}");
    assert_eq!(got.len(), 6);
    for pair in got.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= ms(190), "{pair:?}");
    }
    assert!(got[4..].iter().all(|(_, asked, _)| *asked));
}

#[tokio::test(flavor = "multi_thread")]
async fn fifty_streams_and_a_clean_end() {
    let mut y = Yard::open(quick());
    let p = y.port();
    let mut streams = Vec::new();
    for _ in 0..50 {
        let mut s = stream(p, &y.ash, json!({})).await;
        s.next().await.unwrap();
        streams.push(s);
    }
    let start = Instant::now();
    for _ in 0..50 {
        good(p, &y.ash, "look", json!({})).await;
        good(p, &y.wren, "look", json!({})).await;
    }
    println!("100 looks beside 50 streams: {:?}", start.elapsed());
    assert!(start.elapsed() < ms(5000));
    y.record("Ash", Happening::new(Kind::Asked, "all of you"));
    for s in &mut streams {
        let e = timeout(ms(2000), s.next_event()).await.unwrap().unwrap();
        assert_eq!(kinds(&e), ["asked"]);
    }
    let start = Instant::now();
    y.stop();
    println!("closed in {:?}", start.elapsed());
    assert!(start.elapsed() < ms(1000));
    // The same port again, at once.
    y.start();
    for s in &mut streams {
        assert_eq!(s.next().await.unwrap()["result"]["resultType"], "complete");
        assert!(s.next().await.is_none());
    }
    good(p, &y.ash, "look", json!({})).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn closed_streams_free_their_place() {
    let y = Yard::open(quick());
    let p = y.port();
    for _ in 0..3 {
        let mut all = Vec::new();
        for _ in 0..64 {
            all.push(stream(p, &y.ash, json!({})).await);
        }
        let params = json!({ "name": EVENT });
        let (_, v) = req(p, &y.ash, "events/stream", params).send(p).await;
        assert_eq!(v["error"]["code"], -32025, "{v}");
        drop(all);
        tokio::time::sleep(ms(300)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn wait_wakes_and_times_out() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), y.ash.clone());
    let v = good(p, &t, "wait", json!({ "seconds": 1 })).await;
    assert_eq!((&v["woke"], &v["cursor"]), (&json!(false), &json!(0)));
    let r = tool(p, &t, "wait", json!({ "seconds": 30, "since": 0 }));
    let waiting = tokio::spawn(async move { r.send(p).await.1 });
    tokio::time::sleep(ms(100)).await;
    y.record("Ash", Happening::new(Kind::Risen, "back again"));
    let v = timeout(ms(2000), waiting).await.unwrap().unwrap();
    let v = &v["result"]["structuredContent"];
    assert_eq!((&v["woke"], &v["cursor"]), (&json!(true), &json!(1)));
    assert_eq!(v["counts"], json!({ "risen": 1 }));
    let v = good(p, &t, "wait", json!({ "seconds": 1, "since": 1 })).await;
    assert_eq!(v["woke"], false);
}

#[tokio::test(flavor = "multi_thread")]
async fn wait_preserves_acknowledgement_across_expired_quiet_entries() {
    let y = Yard::open(quick());
    y.record("Ash", Happening::new(Kind::Printed, "old"));
    tokio::time::sleep(ms(500)).await;
    y.record("Ash", Happening::new(Kind::Risen, "fresh"));
    let event = good(
        y.port(),
        &y.ash,
        "wait",
        json!({"seconds":1,"resume":"0","max_age_ms":400}),
    )
    .await;
    assert_eq!(event["since"], 0);
    assert_eq!(event["cursor"], 2);
    assert_eq!(event["lost"], false);
    assert_eq!(event["woke"], true);
}

#[tokio::test(flavor = "multi_thread")]
async fn wait_and_push_share_replay_and_isolate_forks() {
    let mut settings = quick();
    settings.branch = Some("island".into());
    let mut y = Yard::open(settings);
    let (p, token) = (y.port(), y.ash.clone());
    let mut push = stream(p, &token, json!({"cursor":"0"})).await;
    let start = push.next().await.unwrap()["params"]["cursor"].clone();
    for _ in 0..11 {
        y.record("Ash", Happening::new(Kind::Printed, "deposited"));
    }
    for _ in 0..2 {
        y.record(
            "Ash",
            Happening::new(Kind::SpokenTo, "Ash?")
                .by("Wren")
                .to_party(true),
        );
    }
    let e = push.next_event().await.unwrap();
    assert_eq!(e["data"]["said"][0]["id"], 12);
    assert_eq!(e["data"]["said"][1]["id"], 13);
    let replay = good(p, &token, "wait", json!({"resume":start,"seconds":1})).await;
    assert_eq!(replay["event_id"], e["eventId"]);
    assert_eq!(replay["resume"], e["cursor"]);
    assert_eq!(replay["said"], e["data"]["said"]);
    assert_eq!(replay["count"], 2);
    let history = good(p, &token, "history", json!({"since":0})).await;
    assert_eq!(history["scope"], replay["scope"]);
    assert_eq!(history["entries"][0]["wakes"], false);
    assert_eq!(history["entries"][11]["wakes"], true);
    let resume = json!({"resume":replay["resume"],"seconds":1});
    let other = good(p, &y.wren, "wait", resume.clone()).await;
    assert_eq!(other["lost"], true);
    assert_ne!(other["scope"], replay["scope"]);
    drop(push);
    y.stop();
    y.settings.branch = Some("copy".into());
    y.start();
    let fork = good(p, &token, "wait", resume).await;
    assert_eq!(fork["lost"], true);
    assert_eq!(fork["woke"], false);
    assert_eq!(fork["cursor"], 0);
    assert_ne!(fork["scope"], replay["scope"]);
    let mut stream = stream(p, &token, json!({"cursor":replay["resume"]})).await;
    assert_eq!(stream.next().await.unwrap()["params"]["truncated"], true);
}

#[tokio::test(flavor = "multi_thread")]
async fn gaps_are_explicit_and_recovery_replays_retained_wakes() {
    let y = Yard::open(quick());
    let (p, t) = (y.port(), &y.ash);
    for _ in 0..501 {
        y.record("Ash", Happening::new(Kind::Printed, "x"));
    }
    let h = good(p, t, "history", json!({"since":0})).await;
    assert_eq!(h["lost"], true);
    for _ in 0..1001 {
        y.record("Ash", Happening::new(Kind::Asked, "help"));
    }
    let gap = good(p, t, "wait", json!({"since":0,"seconds":1})).await;
    assert_eq!(gap["lost"], true);
    assert_eq!(gap["cursor"], 502);
    let retained = good(p, t, "wait", json!({"resume":gap["resume"],"seconds":1})).await;
    assert_eq!(retained["lost"], false);
    assert_eq!(retained["woke"], true);
    tokio::time::sleep(ms(40)).await;
    let expired = good(
        p,
        t,
        "wait",
        json!({"resume":gap["resume"],"max_age_ms":1,"seconds":1}),
    )
    .await;
    assert_eq!(expired["lost"], true);
    assert_eq!(expired["cursor"], 1502);
    no(p, t, "wait", "not_allowed", json!({"since":0,"resume":"0"})).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn revocation_cancels_a_wait() {
    let y = Yard::open(quick());
    let p = y.port();
    let request = tool(p, &y.ash, "wait", json!({"seconds":30}));
    let waiting = tokio::spawn(async move { request.send(p).await.1 });
    tokio::time::sleep(ms(100)).await;
    y.tokens.revoke("Ash");
    let v = timeout(ms(2000), waiting).await.unwrap().unwrap();
    assert_eq!(v["result"]["isError"], true, "{v}");
}
