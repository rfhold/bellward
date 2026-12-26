#![cfg(feature = "minds")]
use bellward_effects::{
    bots::{Bots, Buttons, Temper},
    link::script::{Script, Shared},
    sim::{Beast, Button, Part, Server, items::Pick},
};
use bellward_mind::{Draft, Mind};
use glam::{Vec2, vec2};

fn field(kind: Beast) -> Server {
    let part = |name: &str, at| Part {
        name: name.into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    };
    let at = match kind {
        Beast::Crocodile => vec2(1., -6.),
        _ => vec2(-1., 1.2),
    };
    let mut server = Server::crowd(5, &[part("One", at), part("Two", at - Vec2::X * 8.)]);
    server.become_beast(kind);
    server
}

fn script(bots: &mut Bots, id: usize, text: &str) -> Shared {
    let mut mind = Mind::new(42);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    bots.add(
        id,
        Temper::default(),
        1,
        Box::new(Script::new(lead.clone())),
    );
    lead
}

fn lines(lead: &Shared) -> Vec<String> {
    let l = lead.lock();
    assert!(l.failures.is_empty(), "{:?}", l.failures);
    l.mind.lines().map(|l| l.text.clone()).collect()
}

#[test]
fn a_script_sees_the_same_animal_before_during_and_after_a_move() {
    let mut server = field(Beast::Wolf);
    let mut bots = Bots::default();
    let wolf = script(&mut bots, 0, "wait(1) assert(press('left')) wait(99)");
    let watcher = script(
        &mut bots,
        1,
        r#"
        local a = nearest("animal")
        assert(a.move == nil and a.progress == nil)
        print("idle")
        repeat wait(0) until a.move
        local fields = {}
        for key, value in a do fields[key] = value end
        assert(fields.move == a.move and fields.progress == a.progress)
        assert(a.progress >= 0 and a.progress <= 1)
        print(a.move)
        repeat wait(0) until not a.move
        assert(a.seen and a.progress == nil)
        print("idle again")
        wait(99)
    "#,
    );
    for _ in 0..240 {
        server.play_step(bots.pads(server.snapshot()));
    }
    lines(&wolf);
    assert_eq!(lines(&watcher), ["idle", "bite", "idle again"]);
}

#[test]
fn scripts_start_moves_with_each_key() {
    use Button::*;
    for (kind, key, button, name) in [
        (Beast::Camel, "left", Left, "kick"),
        (Beast::Camel, "right", Right, "spit"),
        (Beast::Scorpion, "left", Left, "pincers"),
        (Beast::Scorpion, "right", Right, "sting"),
        (Beast::Scorpion, "space", Space, "dig"),
        (Beast::Dragon, "left", Left, "bite"),
        (Beast::Dragon, "right", Right, "breath"),
        (Beast::Dragon, "space", Space, "take off"),
        (Beast::Dragon, "1", One, "sweep"),
        (Beast::Dragon, "2", Two, "gust"),
        (Beast::Dragon, "3", Three, "dive"),
        (Beast::Crocodile, "1", One, "dive"),
    ] {
        let mut server = field(kind);
        let mut bots = Bots::default();
        let fly = if button == Three {
            "assert(press('space')) wait(5)"
        } else {
            ""
        };
        let text = format!("wait(0.5) {fly} assert(press('{key}', place(5, 2))) wait(99)");
        let lead = script(&mut bots, 0, &text);
        let mut taps = 0;
        let mut began = false;
        for _ in 0..480 {
            let pads = bots.pads(server.snapshot());
            if pads[0].press == Some(button) {
                assert_eq!(pads[0].aim, vec2(5., 2.));
                taps += 1;
            }
            server.play_step(pads);
            let f = &server.snapshot().play.as_ref().unwrap().fighters[0];
            began |= f
                .beast
                .as_ref()
                .unwrap()
                .current()
                .is_some_and(|m| m.name == name);
        }
        lines(&lead);
        assert_eq!(taps, 1, "{kind:?} {key}");
        assert!(began, "{kind:?} {name}");
        let raw: Buttons = serde_json::from_value(serde_json::json!({"press":key})).unwrap();
        assert_eq!(raw.press, Some(button));
        assert_eq!(serde_json::to_value(raw).unwrap()["press"], key);
    }
}

#[test]
fn invalid_keys_fail_and_people_keep_their_orders() {
    for key in [r#""4""#, r#""Left""#, "1", "true", "{}"] {
        assert!(serde_json::from_str::<Buttons>(&format!(r#"{{"press":{key}}}"#)).is_err());
    }
    let mut server = field(Beast::Wolf);
    let mut bots = Bots::default();
    let wolf = script(
        &mut bots,
        0,
        r#"
        for _, key in {"4", "Left", 1, true, {}} do
            assert(not pcall(press, key))
        end
        print("checked")
        wait(99)
    "#,
    );
    let person = script(&mut bots, 1, "walk(place(1, 0)) print(press('1')) wait(99)");
    let mut walked = false;
    for _ in 0..60 {
        let pads = bots.pads(server.snapshot());
        assert!(pads.iter().all(|p| p.press.is_none()));
        walked |= pads[1].movement.x > 0.;
        server.play_step(pads);
    }
    assert!(walked);
    assert_eq!(lines(&wolf), ["checked"]);
    assert_eq!(lines(&person), ["false not an animal"]);
}

#[test]
fn possession_pauses_the_script_and_its_keys() {
    let mut server = field(Beast::Wolf);
    assert!(server.stage().1.mark(1, true));
    let mut bots = Bots::default();
    let lead = script(
        &mut bots,
        0,
        "while true do print('tap') press('left') wait(0.2) end",
    );
    for _ in 0..30 {
        server.play_step(bots.pads(server.snapshot()));
    }
    let mut pads = bots.pads(server.snapshot());
    pads[1].pick = Some(Pick::Possess(Some(0)));
    server.play_step(pads);
    let before = lines(&lead);
    assert!(!before.is_empty());
    for _ in 0..90 {
        assert_eq!(server.snapshot().leads(1), 0);
        let pads = bots.pads(server.snapshot());
        assert_eq!(pads[0].press, None);
        server.play_step(pads);
    }
    assert_eq!(lines(&lead), before);
    let mut pads = bots.pads(server.snapshot());
    pads[1].pick = Some(Pick::Possess(None));
    server.play_step(pads);
    assert_eq!(server.snapshot().leads(1), 1);
    assert!((0..60).any(|_| {
        let pads = bots.pads(server.snapshot());
        let tap = pads[0].press == Some(Button::Left);
        server.play_step(pads);
        tap
    }));
    assert!(lines(&lead).len() > before.len());
}
