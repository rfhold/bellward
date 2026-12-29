mod common;
use common::*;
use serde_json::{Value, json};

fn view() -> Value {
    let mut v = World::new().view();
    v["others"][0]["life"] = json!(12);
    v["me"]["trade"] = json!({
        "revision":7, "note":"", "at_chest":true,
        "chest":[{"id":"Y01","slot":9,"count":4}],
        "pack":[{"id":"V04","slot":0,"count":1}]
    });
    v
}

fn command(play: &mut Play, v: &Value, now: f64) -> Value {
    let t = play.mind.think::<_, (), Value>(now, v, &[]);
    assert!(t.failures.is_empty(), "{:?}", t.failures);
    t.orders.unwrap_or_default()["trade"].take()
}

#[test]
fn trade_commands_match_the_wire() {
    for (call, op) in [
        (
            r#""invite", person("p1")"#,
            json!({"invite":{"who":1,"life":12}}),
        ),
        (r#""accept""#, json!("accept")),
        (r#""cancel""#, json!("cancel")),
        (r#""confirm""#, json!("confirm")),
        (r#""reveal""#, json!("reveal")),
        (r#""offer", 0, 1"#, json!({"offer":{"slot":0,"count":1}})),
        (r#""offer", 0, 0"#, json!({"offer":{"slot":0,"count":0}})),
        (
            r#""request", "Y01", 0"#,
            json!({"request":{"item":"Y01","count":0}}),
        ),
        (
            r#""request", "Y01", 2"#,
            json!({"request":{"item":"Y01","count":2}}),
        ),
        (
            r#""withdraw", 9, 3"#,
            json!({"withdraw":{"slot":9,"count":3}}),
        ),
        (
            r#""deposit", 0, 1"#,
            json!({"deposit":{"slot":0,"count":1}}),
        ),
        (r#""duel""#, json!("duel")),
        (r#""terms", false"#, json!({"terms":{}})),
        (
            r#""terms", {}"#,
            json!({"terms":{"rules":{"weapons":true,"magic":true,"food":false,"minutes":3}}}),
        ),
        (
            r#""terms", { magic = false, minutes = 10 }"#,
            json!({"terms":{"rules":{"weapons":true,"magic":false,"food":false,"minutes":10}}}),
        ),
    ] {
        let mut play = Play::new(&format!(
            r#"assert(trade(me.trade.revision, {call}))
            assert(not trade(7, "cancel"))
            wait(999)"#
        ));
        assert_eq!(
            command(&mut play, &view(), 0.),
            json!({"revision":7, "op":op})
        );
    }
}

#[test]
fn invalid_requests_emit_nothing_even_when_a_slot_is_reused() {
    let mut play = Play::new(
        r#"
        local p = person("p1")
        assert(not trade(6, "confirm"))
        assert(not trade(7, "confirm", 2))
        assert(not trade(7, "other"))
        assert(not trade(7, "withdraw", 0, 1))
        assert(not trade(7, "offer", 0, 2))
        assert(not trade(7, "offer", .5, 1))
        assert(not trade(7, "request", "Iron ore", 1))
        assert(not trade(7, "request", "Y01", 65536))
        assert(not trade(7, "request", "Y01", -1))
        assert(not trade(7, "deposit", 0, 0))
        assert(not trade(7, "duel", 1))
        assert(not trade(7, "terms"))
        assert(not trade(7, "terms", 3))
        assert(not trade(7, "terms", { minutes = 11 }))
        assert(not trade(7, "terms", { minutes = 1.5 }))
        assert(not trade(7, "terms", { magic = 1 }))
        assert(not trade(7, "terms", { armor = true }))
        assert(not trade(7, "request", "Y01", 1.5))
        assert(not trade(7, "invite", person("p2")))
        wait()
        assert(not trade(7, "invite", p))
        assert(not p.seen and person("p1").life == 13)
        wait(999)
        "#,
    );
    let mut v = view();
    assert_eq!(command(&mut play, &v, 0.), Value::Null);
    v["others"][0]["life"] = json!(13);
    assert_eq!(command(&mut play, &v, 0.1), Value::Null);
}

#[test]
fn shop_confirms_only_its_exact_price_once_per_revision() {
    let source = bellward_mind::guide("examples").unwrap();
    let script = source
        .split("## Sell one iron bar for two ores")
        .nth(1)
        .unwrap()
        .split("```lua")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let mut play = Play::new(script);
    let mut v = view();
    let t = &mut v["me"]["trade"];
    let side = json!({"offer":[],"wants":[],"confirmed":false});
    t["deal"] = json!({"incoming":true, "active":false, "mine":side, "theirs":side});
    assert_eq!(command(&mut play, &v, 0.)["op"], "accept");
    let t = &mut v["me"]["trade"];
    t["revision"] = json!(8);
    t["deal"]["active"] = json!(true);
    assert_eq!(
        command(&mut play, &v, 1.)["op"],
        json!({"offer":{"slot":0,"count":1}})
    );
    let t = &mut v["me"]["trade"];
    t["revision"] = json!(9);
    t["deal"]["mine"]["offer"] = t["pack"].clone();
    assert_eq!(
        command(&mut play, &v, 2.)["op"],
        json!({"request":{"item":"Y01","count":2}})
    );
    let t = &mut v["me"]["trade"];
    t["revision"] = json!(10);
    t["deal"]["mine"]["wants"] = json!([{"id":"Y01","count":2}]);
    t["deal"]["theirs"]["offer"] = json!([{"id":"Y01","slot":1,"count":1}]);
    assert_eq!(command(&mut play, &v, 3.), Value::Null);
    let t = &mut v["me"]["trade"];
    t["revision"] = json!(11);
    t["deal"]["theirs"]["offer"] = json!([
        {"id":"Y01","slot":1,"count":1},
        {"id":"Y01","slot":4,"count":1}
    ]);
    assert_eq!(
        command(&mut play, &v, 4.),
        json!({"revision":11,"op":"confirm"})
    );
    assert_eq!(command(&mut play, &v, 5.), Value::Null);
}

#[test]
fn a_duel_is_there_or_it_is_not() {
    let mut play = Play::new(
        "while true do trade(7, view.duel and view.duel.names[1] == \"Ash\" and \"confirm\" or \"cancel\") wait(0.5) end",
    );
    let mut v = view();
    assert_eq!(command(&mut play, &v, 0.)["op"], "cancel");
    v["duel"] = json!({"names":["Ash", "Rowan"], "phase":"begun"});
    assert_eq!(command(&mut play, &v, 1.)["op"], "confirm");
}
