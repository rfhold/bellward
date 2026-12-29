mod common;
use bellward_mind::Draft;
use common::*;
use serde_json::json;

#[test]
fn existing_script_globals_can_still_shadow_the_new_helpers() {
    let mut play = Play::new("trade = 1 tactics = 2 print(trade + tactics) wait(999)");
    play.run(0.2).fine();
    assert_eq!(play.lines(), ["3"]);
}

#[test]
fn approach_completes_then_truce_releases_spacing_only() {
    let mut play = Play::new(
        r#"
        on("outcome", function(e) print(e.result.id, e.result.status, e.result.reason) end)
        local p = person("p1")
        local a = tactics.approach(p, 2, {owner="scout", within=5, run=true})
        local before = a.result()
        local r = a.wait()
        assert(before.ok == nil and before.status == "pending")
        assert(r.ok and r.owner == "scout" and r.deadline == 5 and r.distance <= 2.3)
        local s = tactics.space(p, 1, 3)
        block(p)
        wait(.2)
        assert(s.result().status == "holding")
        assert(s.cancel("truce") and not s.cancel("later"))
        assert(s.wait().ok == false and not a.cancel("later"))
        wait(999)
        "#,
    );
    play.run(3.).fine();
    assert_eq!(play.lines(), ["1 completed nil", "2 cancelled truce"]);
    assert_eq!(play.world.orders.walk, Walk::Stay);
    assert!(!play.world.orders.run);
    assert!(matches!(play.world.orders.hands, Hands::Block { .. }));
}

#[test]
fn replacement_and_rejection_cannot_stop_newer_orders() {
    let mut play = Play::new(
        r#"
        local p = person("p1")
        local s = tactics.space(p, 2, 3)
        local bad = tactics.approach(nil)
        assert(bad.wait().status == "rejected" and not s.result().ended)
        walk(place(0, 1))
        assert(s.wait().reason == "interrupted" and not s.cancel("late"))
        wait(999)
        "#,
    );
    play.run(1.).fine();
    assert_eq!(play.world.orders.walk, Walk::Way(p(0., 1.)));
}

#[test]
fn sight_loss_and_id_reuse_end_pursuit() {
    for reuse in [false, true] {
        let mut play = Play::new(
            r#"
            local p = person("p1")
            local a = tactics.approach(p)
            local r = a.wait()
            local last = tactics.observe(p)
            assert(not last.seen and last.age > 0 and last.down == false and last.at.x == 9)
            print(r.status, r.reason, tactics.space(p, 1, 2).result().status)
            wait(999)
            "#,
        );
        play.run(0.1);
        if reuse {
            play.world.renamed = Some((FOE, "new"));
        } else {
            play.world.bodies[FOE].at = p(30., 0.);
        }
        play.run(0.3).fine();
        assert_eq!(play.lines(), ["failed out of sight rejected"]);
        assert_eq!(play.world.orders.walk, Walk::Stay);
    }
}

#[test]
fn deadlines_include_talk_and_report_observed_blockers() {
    let mut play = Play::new(
        r#"
        local h = tactics.approach(person("p1"), 2, {within=.3})
        local r = h.wait()
        print(r.status, r.blocker, r.reason)
        wait(999)
        "#,
    );
    play.world.talking = Some("p2".into());
    play.run(0.1);
    play.world
        .events
        .push(json!({"kind":"blocked","by":FRIEND}));
    play.run(0.5).fine();
    assert_eq!(play.lines(), ["expired p2 took too long"]);
    assert_eq!(play.world.orders.walk, Walk::Stay);
}

#[test]
fn contact_times_already_account_for_lag_and_absence_is_explicit() {
    let mut play = Play::new(
        r#"
        local t = tactics.threat(.3)
        assert(t.count == 2 and t.seconds == .1 and t.can_roll == false)
        assert(tactics.threat(.05) == nil)
        local seen = tactics.observe(person("p1"))
        assert(seen.seen and seen.age == .2)
        local unknown = tactics.observe(person(42))
        assert(unknown.seen == false and unknown.age == nil and unknown.down == nil)
        print("checked")
        wait(999)
        "#,
    );
    let mut view = play.world.view();
    view["lag"] = json!(0.2);
    view["me"]["can_roll"] = json!(false);
    view["known"] = json!([{"id":42,"name":"heard"}]);
    view["spells"] = [Some(0.3), Some(0.1), Some(0.01), None]
        .into_iter()
        .enumerate()
        .map(|(i, meets)| json!({"owner":if i == 2 { ME } else { FOE }, "meets":meets, "at":p(2.,0.)}))
        .collect();
    let t = play.mind.think::<_, (), Change>(0., &view, &[]);
    assert!(t.failures.is_empty(), "{:?}", t.failures);
    assert_eq!(play.lines(), ["checked"]);
}

#[test]
fn swing_reports_confirmation_separately_from_damage() {
    for confirm in [true, false] {
        let mut play = Play::new(
            r#"
            local p = person("p1")
            assert(tactics.strike(p, 1).result().reason == "out of reach")
            local h = tactics.strike(p, 2)
            assert(tactics.strike(p, 2).result().reason == "busy")
            wait(.2)
            assert(h.result().status == "started")
            local r = h.wait()
            print(r.status, r.damage_seen)
            wait(999)
            "#,
        );
        play.world.bodies[FOE].at = p(1.5, 0.);
        play.run(0.3);
        if confirm {
            play.world.bodies[FOE].at = p(4., 0.);
            play.run(0.1);
            play.world
                .events
                .push(json!({"kind":"done","what":"sword"}));
        }
        play.run(0.6).fine();
        assert_eq!(
            play.lines(),
            [if confirm {
                "completed nil"
            } else {
                "unknown true"
            }]
        );
        assert_eq!(play.world.casts, ["sword"]);
    }
}

#[test]
fn saved_script_can_be_edited_and_replayed_from_the_same_start() {
    let text = r#"
        state.runs = (state.runs or 0) + 1
        tactics.approach(person("p1"), 2).wait()
        wait(999)
    "#;
    let mut play = Play::new(text);
    let initial = play.mind.save(0.);
    play.run(1.).fine();
    assert!(Draft::new("if then").is_err());
    assert_eq!(play.mind.version(), 1);
    let log = play.log.clone();
    play.change("print(state.runs) wait(999)");
    play.run(0.2).fine();
    assert_eq!(play.lines(), ["1"]);
    assert_eq!(play.world.orders.walk, Walk::Stay);
    let old = play.mind.versions()[0].text.clone();
    play.change(&old);
    play.run(0.2).fine();
    assert_eq!(play.mind.version(), 3);
    assert_eq!(play.mind.save(play.world.now()).state["runs"], 2);
    play.mind = bellward_mind::Mind::restore(initial, 0.);
    play.world = World::new();
    play.log.clear();
    play.run(1.).fine();
    assert_eq!(play.log, log);
}
