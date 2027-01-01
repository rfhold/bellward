use super::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyboardInput;

/// The window with the start screen open, as `--launcher` opens it, with its file here.
fn open(file: Option<PathBuf>) -> App {
    let mut app = App::new();
    let mut l = Launcher::default();
    if let Some(data) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
        if let Ok(all) = grounds::parse(&data) {
            l.read(&all);
        }
    }
    l.file = file;
    let mut session = Session::default();
    (session.launcher, session.field) = (Some(l), false);
    app.init_resource::<Game>()
        .insert_resource(session)
        .init_resource::<worlds::Over>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseScroll>()
        .init_resource::<Time>()
        .add_message::<KeyboardInput>()
        .add_message::<AppExit>()
        .add_systems(Startup, grounds::start)
        .add_systems(
            Update,
            (
                |mut time: ResMut<Time>| time.advance_by(Duration::from_secs_f32(DT)),
                grounds::input,
                doors,
                |mut session: ResMut<Session>, mut game: ResMut<Game>| {
                    session.draw(&mut game.0, DT, 1.6)
                },
            )
                .chain(),
        );
    let mut window = Window {
        focused: true,
        ..default()
    };
    window.set_cursor_position(Some(Vec2::new(1000., 20.)));
    app.world_mut().spawn(window);
    frame(&mut app, &[], &[]);
    app
}
fn frame(app: &mut App, keys: &[KeyCode], buttons: &[MouseButton]) {
    let world = app.world_mut();
    let mut kb = world.resource_mut::<ButtonInput<KeyCode>>();
    kb.clear();
    let up: Vec<_> = kb.get_pressed().copied().collect();
    up.into_iter()
        .filter(|k| !keys.contains(k))
        .for_each(|k| kb.release(k));
    keys.iter().for_each(|k| kb.press(*k));
    let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
    mouse.clear();
    for b in [MouseButton::Left, MouseButton::Right] {
        if buttons.contains(&b) {
            mouse.press(b)
        } else {
            mouse.release(b)
        }
    }
    app.update();
}
fn key(app: &mut App, key: KeyCode) {
    frame(app, &[key], &[]);
    frame(app, &[], &[]);
}
#[track_caller]
fn click(app: &mut App, spot: Spot) {
    let world = app.world_mut();
    let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
    let size = Page::size(window.width() / window.height());
    let all = {
        let p = world.resource::<Session>();
        spots(p.launcher.as_ref().unwrap(), p.paused, size)
    };
    let r = all.iter().find(|(s, _)| *s == spot);
    let r = r.unwrap_or_else(|| panic!("no {spot:?} in {all:?}")).1;
    window = world.query::<&mut Window>().single_mut(world).unwrap();
    let at = r.middle() / size * window.size();
    window.set_cursor_position(Some(at));
    frame(app, &[], &[MouseButton::Left]);
    frame(app, &[], &[]);
}
fn session(app: &App) -> &Session {
    app.world().resource::<Session>()
}
fn launcher(app: &App) -> &Launcher {
    session(app).launcher.as_ref().unwrap()
}
fn game(app: &mut App) -> &mut Range {
    &mut app.world_mut().resource_mut::<Game>().into_inner().0
}
fn people(app: &mut App) -> usize {
    let s = game(app).server.snapshot();
    s.play.as_ref().unwrap().fighters.len()
}
fn clock(app: &mut App) -> u32 {
    game(app).server.snapshot().tick
}
/// All of these fall.
fn fell(app: &mut App, who: std::ops::Range<usize>) {
    for i in who {
        game(app).server.stage().0[i].hp = 0.;
    }
}
fn wait(app: &mut App, seconds: f32) {
    (0..(seconds / DT) as u32).for_each(|_| frame(app, &[], &[]));
}

#[test]
fn two_clicks_begin_every_kind_of_fight() {
    for kind in 0..5 {
        let mut app = open(None);
        assert!(!game(&mut app).playing && launcher(&app).open);
        click(&mut app, Spot::Kind(kind));
        let shown = people(&mut app);
        assert_eq!(clock(&mut app), 0, "nothing moves behind the screen");
        click(&mut app, Spot::Start);
        assert!(game(&mut app).playing && !launcher(&app).open);
        assert_eq!(people(&mut app), shown);
        let tick = clock(&mut app);
        wait(&mut app, 0.5);
        assert!(clock(&mut app) > tick + 20);
        assert!(launcher(&app).line().is_some());
        // The click did not cast anything.
        assert!(session(&app).active.is_none());
    }
}
#[test]
fn keys_alone_choose_a_fight_pause_change_and_go_back() {
    use KeyCode::*;
    let mut app = open(None);
    key(&mut app, Digit5);
    assert_eq!(launcher(&app).kind, 4);
    // Down to the bosses, and right to the next one.
    key(&mut app, ArrowDown);
    key(&mut app, ArrowRight);
    assert_eq!(launcher(&app).rows()[0].chosen, Some(1));
    // A seat turns to the next role.
    for _ in 0..2 {
        key(&mut app, ArrowDown);
    }
    key(&mut app, ArrowRight);
    let before = launcher(&app).rows()[2].cells.clone();
    key(&mut app, Space);
    let after = launcher(&app).rows()[2].cells.clone();
    assert_ne!(before[1], after[1]);
    assert_eq!(before[0], after[0]);
    key(&mut app, Enter);
    assert!(game(&mut app).playing);
    assert_eq!(
        launcher(&app).setup().title(),
        "You and 4 companions against Dracula"
    );
    wait(&mut app, 0.3);

    key(&mut app, Escape);
    assert!(session(&app).paused && !game(&mut app).playing);
    key(&mut app, Escape);
    assert!(!session(&app).paused && game(&mut app).playing);
    // To the third line, and the same choice is open. The fight waits for Esc.
    key(&mut app, Escape);
    let (tick, count) = (clock(&mut app), people(&mut app));
    key(&mut app, ArrowDown);
    key(&mut app, ArrowDown);
    key(&mut app, Enter);
    assert!(launcher(&app).open && launcher(&app).waits());
    assert_eq!(launcher(&app).rows()[2].cells, after);
    key(&mut app, ArrowRight);
    assert_ne!(people(&mut app), 0);
    key(&mut app, Escape);
    assert!(!launcher(&app).open && session(&app).paused);
    assert_eq!((clock(&mut app), people(&mut app)), (tick, count));
    key(&mut app, Enter);
    assert!(game(&mut app).playing);
    wait(&mut app, 0.2);
    assert!(clock(&mut app) > tick);
    // The last line leads back, and then nothing waits.
    key(&mut app, Escape);
    key(&mut app, ArrowUp);
    key(&mut app, Enter);
    assert!(launcher(&app).open && !launcher(&app).waits() && launcher(&app).row == 0);
    key(&mut app, Escape);
    assert!(launcher(&app).open);
}
#[test]
fn the_end_is_noticed_and_leads_on() {
    for (kind, win, lose) in [
        (0, 1..2, 0..1),
        (1, 3..6, 0..3),
        (2, 1..4, 0..1),
        (3, 1..4, 0..1),
        (4, 4..5, 0..4),
    ] {
        let mut app = open(None);
        click(&mut app, Spot::Kind(kind));
        click(&mut app, Spot::Start);
        wait(&mut app, 0.2);
        assert!(launcher(&app).end().is_none());
        fell(&mut app, win);
        wait(&mut app, AFTER + DEAF + 0.1);
        assert_eq!(launcher(&app).end().unwrap().0, Result::Won, "{kind}");
        // R begins the same one again.
        key(&mut app, KeyCode::KeyR);
        assert!(launcher(&app).end().is_none() && clock(&mut app) < 9);
        fell(&mut app, lose);
        wait(&mut app, AFTER + DEAF + 0.1);
        assert_eq!(launcher(&app).end().unwrap().0, Result::Lost, "{kind}");
        click(&mut app, Spot::Deed(Deed::Again));
        assert!(launcher(&app).end().is_none() && clock(&mut app) < 9);
        let all = people(&mut app);
        fell(&mut app, 0..all);
        wait(&mut app, AFTER + DEAF + 0.1);
        let ended = launcher(&app).end().unwrap().0;
        let alone = kind == 2;
        assert!(ended == Result::Draw || alone, "{kind} {ended:?}");
        click(&mut app, Spot::Deed(Deed::Change));
        assert!(launcher(&app).open && launcher(&app).row == 1 && !launcher(&app).waits());
        click(&mut app, Spot::Start);
        fell(&mut app, 0..all);
        wait(&mut app, AFTER + DEAF + 0.1);
        click(&mut app, Spot::Deed(Deed::Back));
        assert!(launcher(&app).open && launcher(&app).row == 0);
    }
}
#[test]
fn a_team_fights_on_without_the_player() {
    let mut app = open(None);
    click(&mut app, Spot::Kind(1));
    click(&mut app, Spot::Start);
    fell(&mut app, 0..1);
    wait(&mut app, AFTER + 1.);
    assert!(launcher(&app).end().is_none() && game(&mut app).playing);
    key(&mut app, KeyCode::Escape);
    click(&mut app, Spot::Deed(Deed::Back));
    assert!(launcher(&app).open);
}
#[test]
fn r_works_in_the_middle_of_a_fight() {
    let mut app = open(None);
    click(&mut app, Spot::Start);
    wait(&mut app, 1.);
    let seed = launcher(&app).seed;
    key(&mut app, KeyCode::KeyR);
    assert!(clock(&mut app) < 9 && launcher(&app).seed != seed && game(&mut app).playing);
}
#[test]
fn the_last_choice_comes_back_and_a_broken_file_does_no_harm() {
    let file = PathBuf::from(format!(
        "/tmp/opencode/launcher-{}/launcher.json",
        std::process::id()
    ));
    let mut app = open(Some(file.clone()));
    click(&mut app, Spot::Kind(3));
    click(&mut app, Spot::Cell(0, 4));
    click(&mut app, Spot::Cell(1, 2));
    let chosen = launcher(&app).setup().clone();
    assert_ne!(chosen, Setup::usual(Kind::Mobs));
    click(&mut app, Spot::Start);
    let app = open(Some(file.clone()));
    assert_eq!((launcher(&app).kind, launcher(&app).setup()), (3, &chosen));
    for broken in [
        "",
        "{",
        "[1]",
        "{\"last\": 7, \"Mobs\": [], \"Bosses\": {\"against\": {}}}",
    ] {
        std::fs::write(&file, broken).unwrap();
        let mut app = open(Some(file.clone()));
        assert_eq!(launcher(&app).all, Kind::ALL.map(Setup::usual), "{broken}");
        click(&mut app, Spot::Start);
        assert!(game(&mut app).playing);
    }
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
}
/// A choice from another version, with places and names that are not offered any more.
#[test]
fn a_choice_that_is_gone_falls_back_to_one_that_is_offered() {
    let file = PathBuf::from(format!(
        "/tmp/opencode/launcher-gone-{}/launcher.json",
        std::process::id()
    ));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    for (last, kind, old) in [
        (
            "Bosses",
            4,
            r#"{"against": "Dragon", "place": "Oath Ring"}"#,
        ),
        (
            "Bosses",
            4,
            r#"{"against": "Spider queen", "place": "Oath Ring", "level": 99}"#,
        ),
        (
            "Bosses",
            4,
            r#"{"against": "Kraken", "place": "Her lair", "with": ["Bow"]}"#,
        ),
        (
            "Mobs",
            3,
            r#"{"against": "Crocodiles", "place": "Oath Ring", "count": 40}"#,
        ),
        (
            "Mobs",
            3,
            r#"{"against": "Sheep", "place": "Moon", "gear": "Guard"}"#,
        ),
        (
            "Teams",
            1,
            r#"{"place": "Harbour", "people": [], "bots": "Mad"}"#,
        ),
        ("Duels", 0, r#"{"place": "Harbour"}"#),
    ] {
        std::fs::write(&file, format!(r#"{{"last": "{last}", "{last}": {old}}}"#)).unwrap();
        let mut app = open(Some(file.clone()));
        let l = launcher(&app);
        assert_eq!(l.kind, kind, "{old}");
        for row in l.rows() {
            assert!(row.chosen.is_none_or(|c| c < row.cells.len()), "{old}");
        }
        let place = l.rows().into_iter().find(|r| r.label == "Place").unwrap();
        assert!(place.cells.iter().any(|c| c == l.setup().place()), "{old}");
        click(&mut app, Spot::Start);
        assert!(game(&mut app).playing, "{old}");
    }
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
}
#[test]
fn everything_lies_on_the_screen_and_nothing_on_anything_else() {
    let mut l = Launcher::default();
    l.island = Some("trial".into());
    for size in [
        (1280., 720.),
        (1280., 780.),
        (1920., 1080.),
        (2560., 1440.),
        (1024., 768.),
    ] {
        let size = Page::size(size.0 / size.1);
        for kind in 0..5 {
            l.kind = kind;
            for foe in 0..20 {
                l.take(0, foe);
                // As many seats as there can be.
                for (row, r) in l.rows().iter().enumerate().take(4) {
                    let most = r.cells.len() - 1;
                    if row > 0 && r.chosen.is_some() && r.label != "Place" {
                        l.take(row, most);
                    }
                }
                let all = spots(&l, false, size);
                for (i, (spot, r)) in all.iter().enumerate() {
                    let inside =
                        r.x >= 0. && r.y >= 0. && r.x + r.w <= size.x && r.y + r.h <= size.y;
                    assert!(inside, "{spot:?} {r:?} of {size}");
                    for (other, o) in &all[i + 1..] {
                        let apart = r.x + r.w <= o.x
                            || o.x + o.w <= r.x
                            || r.y + r.h <= o.y
                            || o.y + o.h <= r.y;
                        assert!(apart, "{spot:?} on {other:?}");
                    }
                }
            }
        }
    }
}
#[test]
fn quit_leaves_and_an_island_that_is_not_there_says_so() {
    let mut app = open(None);
    let mut p = app.world_mut().resource_mut::<Session>();
    p.launcher.as_mut().unwrap().island = Some("no/such world".into());
    click(&mut app, Spot::Island);
    assert!(launcher(&app).trouble.is_some() && launcher(&app).open);
    click(&mut app, Spot::Quit);
    let gone = |mut exits: MessageReader<AppExit>| exits.read().count() > 0;
    assert!(app.world_mut().run_system_once(gone).unwrap());
}
