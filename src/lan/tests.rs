use super::*;
use crate::{
    gear::{Item, Skill},
    valley::{SHOP, START},
};
use bevy::prelude::{Vec2, default};
use std::net::TcpStream;

fn ports() -> (Link, Link) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    (Link::new(server).unwrap(), Link::new(client).unwrap())
}

fn pair() -> ((Lan, Game), (Lan, Game)) {
    let (host, client) = ports();
    let mut a = Lan {
        link: Some(host),
        status: Status::Playing,
        ..default()
    };
    let mut b = Lan {
        link: Some(client),
        status: Status::Joining,
        guest: true,
        ..default()
    };
    let mut first = Game::new(991, Calling::Veteran, Patron::Hearth);
    first.add_partner(Calling::Scholar, Patron::Storm);
    let mut second = Game::new(887, Calling::Scholar, Patron::Storm);
    step(&mut a, &mut first, &mut b, &mut second, false);
    assert!(b.status == Status::Playing);
    assert_eq!(second.kit.calling, Calling::Scholar);
    assert_eq!(second.ally.as_ref().unwrap().kit.calling, Calling::Veteran);
    assert!(second.guest && !first.guest);
    assert_eq!(second.valley.seed, 991);
    ((a, first), (b, second))
}
fn step(a: &mut Lan, host: &mut Game, b: &mut Lan, guest: &mut Game, paused: bool) {
    for _ in 0..6 {
        a.tick(host, false, 1. / 60.).unwrap();
        b.tick(guest, paused, 1. / 60.).unwrap();
    }
}

#[test]
fn disconnect_after_first_snapshot_leaves_solo_playable() {
    use bevy::prelude::{App, Update};
    let (mut server, client) = ports();
    let mut host = Game::new(991, Calling::Veteran, Patron::Hearth);
    host.add_partner(Calling::Scholar, Patron::Storm);
    let snapshot = World::capture(&mut host, false, None, None, 0);
    server.send(&(snapshot, &host)).unwrap();
    drop(server);
    let mut session = Session::default();
    session.show(Screen::Lan);
    session.lan = Lan {
        link: Some(client),
        status: Status::Joining,
        guest: true,
        ..default()
    };
    let mut app = App::new();
    app.insert_resource(session)
        .insert_resource(Game::new(887, Calling::Scholar, Patron::Storm))
        .init_resource::<Time>()
        .add_systems(Update, update);
    app.update();
    let world = app.world_mut();
    let mut session = world.remove_resource::<Session>().unwrap();
    assert_eq!(session.screen, Screen::Lan);
    assert!(session.lan.status == Status::Setup);
    session.close();
    let mut g = world.resource_mut::<Game>();
    session.start(&mut g);
    assert!(g.ally.is_none() && !g.guest);
    assert_eq!(g.kit.calling, Calling::Scholar);
    assert_eq!(
        g.roster.len(),
        Game::new(g.valley.seed, g.kit.calling, g.kit.patron)
            .roster
            .len()
    );
}

#[test]
fn host_pause_preserves_guest_charge_and_revive() {
    for rescue in [false, true] {
        let ((mut a, mut host), (mut b, mut guest)) = pair();
        if rescue {
            host.hero.hp = 0.;
            b.local.assist = true;
        } else {
            b.local.power = true;
        }
        b.local.aim = START + 10. * Vec2::Y;
        step(&mut a, &mut host, &mut b, &mut guest, false);
        let progress = |g: &Game| {
            let h = &g.ally.as_ref().unwrap().hero;
            if rescue { h.revive } else { h.charge }
        };
        let before = progress(&host);
        assert!(before > 0.);
        for _ in 0..5 {
            a.tick(&mut host, true, 0.02).unwrap();
            b.local.vault = true;
            b.tick(&mut guest, false, 0.02).unwrap();
        }
        b.local.vault = false;
        assert_eq!(progress(&host), before);
        a.tick(&mut host, true, 0.02).unwrap();
        // The host resumes before the next guest frame arrives.
        a.tick(&mut host, false, 0.02).unwrap();
        assert!(
            progress(&host) >= before,
            "lost held control, rescue={rescue}"
        );
        assert_eq!(host.ally.as_ref().unwrap().hero.weapon_cd, 0.);
        assert_eq!(host.ally.as_ref().unwrap().hero.vault, 0.);
        step(&mut a, &mut host, &mut b, &mut guest, false);
        assert!(progress(&host) > before);
        assert_eq!(a.remote.aim, b.local.aim);
        if !rescue {
            b.local.power = false;
            step(&mut a, &mut host, &mut b, &mut guest, false);
            let mut bolts = host
                .missiles
                .iter()
                .filter(|m| matches!(m.shot, Shot::Bolt(..)));
            assert!(bolts.next().unwrap().target.y > START.y);
            assert!(bolts.next().is_none());
        }
    }
}

#[test]
fn quick_click_survives_batch_and_stalls_freeze_the_watch() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    b.local.aim = START + 12. * Vec2::Y;
    b.local.attack = true;
    b.tick(&mut guest, false, 0.02).unwrap();
    b.local.attack = false;
    b.tick(&mut guest, false, 0.02).unwrap();
    a.tick(&mut host, false, 0.02).unwrap();
    assert!(host.ally.as_ref().unwrap().hero.weapon_cd > 0.);
    assert!(a.remote.attack);
    a.tick(&mut host, false, 0.02).unwrap();
    assert!(!a.remote.attack);

    b.local.movement = Vec2::Y;
    b.tick(&mut guest, false, 0.02).unwrap();
    a.tick(&mut host, false, 0.02).unwrap();
    let before = host.time;
    a.link.as_mut().unwrap().delay(Duration::from_millis(500));
    a.tick(&mut host, false, 0.02).unwrap();
    assert!(a.stalled);
    assert_eq!(before, host.time);
    assert_eq!(a.remote.movement, Vec2::ZERO);
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert!(!a.stalled);
    assert!(host.time > before);
    a.link.as_mut().unwrap().delay(Duration::from_secs(10));
    assert_eq!(a.tick(&mut host, false, 0.02), Err("Partner timed out"));
}

#[test]
fn guest_orders_pause_restart_and_disconnect() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    b.queue.push_back(Order::Learn(Skill::Defence));
    b.queue.push_back(Order::Buy(Item::Oil));
    step(&mut a, &mut host, &mut b, &mut guest, true);
    assert!(a.peer_paused);
    assert_eq!(guest.kit.rank(Skill::Defence), 1);
    assert_eq!(host.kit.points, 2);
    assert_eq!(guest.kit.gold, 24);
    assert!(b.reply.take().unwrap().1.is_some());
    let t = host.time;
    host.ally.as_mut().unwrap().hero.p = SHOP;
    b.queue.push_back(Order::Buy(Item::Oil));
    step(&mut a, &mut host, &mut b, &mut guest, true);
    assert_eq!(host.time, t);
    assert_eq!(guest.kit.gold, 24 - Item::Oil.price());
    assert_eq!(host.kit.gold, 24);
    a.toggle(&host);
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert!(b.partner_ready());
    assert_eq!(host.phase, Phase::Prepare);
    b.toggle(&guest);
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert_eq!(host.phase, Phase::Omen);
    assert_eq!(guest.phase, host.phase);
    assert!(!a.voting() && !b.voting());
    host.hero.hp = 0.;
    host.ally.as_mut().unwrap().hero.hp = 0.;
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert_eq!(guest.phase, Phase::Fallen);
    a.toggle(&host);
    b.toggle(&guest);
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert_eq!(host.phase, Phase::Prepare);
    assert_eq!(guest.phase, Phase::Prepare);
    assert_eq!(guest.kit.gold, 24);
    assert_eq!(host.hero.p, START);
    assert_eq!(guest.kit.calling, Calling::Scholar);
    assert_eq!((a.round, b.round), (1, 1));
    drop(a);
    assert!(b.tick(&mut guest, false, 1. / 60.).is_err());
}

#[test]
fn world_tracks_demolition_terrain_reconstruction_and_audio() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    let i = host.valley.plots.iter().position(|p| p.house()).unwrap();
    let p = host.valley.plots[i].p;
    host.fort.houses[i] = 0.;
    host.fort.scars.push((p, 4.));
    host.valley.sculpt_impacts(&host.fort.scars);
    host.valley.chests[0].full = false;
    host.valley.trees[0].fire = -1.;
    host.fort.bridges_down[0] = true;
    host.fort.broken[1] = true;
    host.fort.walls[2] = 0.;
    host.fort
        .cuts
        .push(host.valley.cells.iter().position(|c| c.cliff).unwrap() as u16);
    host.sync_damage();
    host.valley.pots[0].full = false;
    host.sound("collapse");
    host.ally.as_mut().unwrap().hero.p = START + Vec2::X * 2.;
    b.local.power = true;
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert!(guest.valley.wrecked[i]);
    assert_eq!(guest.valley.height(p), host.valley.height(p));
    assert!(!guest.valley.pots[0].full && !guest.valley.chests[0].full);
    assert_eq!(guest.valley.trees[0].fire, -1.);
    assert!(guest.valley.bridges_down[0] && guest.fort.broken[1] && guest.valley.openings[2]);
    assert_eq!(guest.valley.cuts, host.valley.cuts);
    assert!(guest.valley.walkable(guest.valley.trees[0].p));
    assert!(guest.sounds.contains(&("collapse", 1.)));
    assert!(guest.sounds.contains(&("charge", 0.8)));
    host.mend(Site::House(i), 32.);
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert!(!guest.valley.wrecked[i]);
    assert!(!guest.valley.walkable(p));
    assert_eq!(host.routes, guest.routes);
}

#[test]
fn guest_sees_the_fatal_blow_on_the_same_frame_as_the_host() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    let hp = guest.hero.hp;
    host.hero.charge = 1.;
    a.local.aim = guest.hero.p;
    step(&mut a, &mut host, &mut b, &mut guest, false);
    for h in [&guest.hero, &host.ally.as_ref().unwrap().hero] {
        assert!(h.down && !h.collapsed());
        assert_eq!(h.visible_hp(), hp);
    }
    assert!(!guest.sounds.iter().any(|s| s.0 == "down"));
    step(&mut a, &mut host, &mut b, &mut guest, false);
    for h in [&guest.hero, &host.ally.as_ref().unwrap().hero] {
        assert!(h.collapsed());
        assert_eq!(h.visible_hp(), 0.);
    }
    assert_eq!(guest.sounds.iter().filter(|s| s.0 == "down").count(), 1);
}

#[test]
fn guest_jump_and_dive_survive_the_same_host_input_batch() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    let dt = 1. / 60.;
    b.local.movement = Vec2::Y;
    b.local.vault = true;
    b.tick(&mut guest, false, dt).unwrap();
    b.local.vault = false;
    step(&mut a, &mut host, &mut b, &mut guest, false);
    let aim = guest.hero.p + Vec2::Y * 2.;
    b.local.aim = aim;
    b.local.vault = true;
    b.tick(&mut guest, false, dt).unwrap();
    b.local.vault = false;
    b.local.attack = true;
    b.tick(&mut guest, false, dt).unwrap();
    b.local.attack = false;
    step(&mut a, &mut host, &mut b, &mut guest, false);
    for h in [&guest.hero, &host.ally.as_ref().unwrap().hero] {
        assert!(h.second_jump && h.diving);
        assert!(h.landing.distance(aim) < 0.01);
    }
}

#[test]
fn a_quick_guest_click_does_not_stay_held_when_the_next_packet_is_late() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    let dt = 1. / 60.;
    b.interval = dt * 1.5;
    b.local.attack = true;
    b.tick(&mut guest, false, dt).unwrap();
    b.local.attack = false;
    b.tick(&mut guest, false, dt).unwrap();
    a.tick(&mut host, false, dt).unwrap();
    assert!(a.remote.attack && a.remote.attack_pressed);
    a.tick(&mut host, false, dt).unwrap();
    assert!(!a.remote.attack && !a.remote.attack_pressed);
}

#[test]
fn a_guest_can_release_and_click_again_between_jump_updates() {
    for batch_on_guest in [false, true] {
        for click_again in [false, true] {
            let ((mut a, mut host), (mut b, mut guest)) = pair();
            let dt = 1. / 60.;
            b.local.movement = Vec2::Y;
            b.local.attack = true;
            b.local.vault = true;
            b.tick(&mut guest, false, dt).unwrap();
            b.local.vault = false;
            step(&mut a, &mut host, &mut b, &mut guest, false);
            assert!(guest.hero.vault > 0. && !guest.hero.diving);

            if batch_on_guest {
                b.interval = 1.5 * dt;
            }
            b.local.attack = !click_again;
            b.tick(&mut guest, false, dt).unwrap();
            let aim = guest.hero.p + Vec2::X * 2.;
            b.local.aim = aim;
            b.local.attack = true;
            b.local.vault = true;
            b.tick(&mut guest, false, dt).unwrap();
            b.local.vault = false;
            step(&mut a, &mut host, &mut b, &mut guest, false);
            for h in [&guest.hero, &host.ally.as_ref().unwrap().hero] {
                assert!(h.second_jump);
                assert_eq!(h.diving, click_again, "batch on guest: {batch_on_guest}");
                if click_again {
                    assert!(h.landing.distance(aim) < 0.01);
                }
            }
        }
    }
}

#[test]
fn guest_can_double_jump_cast_and_plunge_on_the_host() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    let dt = 1. / 60.;
    let source = guest.hero.p;
    b.local.movement = Vec2::Y;
    b.local.aim = source + Vec2::Y * 12.;
    for second in [false, true] {
        b.local.vault = true;
        b.tick(&mut guest, false, dt).unwrap();
        b.local.vault = false;
        step(&mut a, &mut host, &mut b, &mut guest, false);
        assert!(guest.hero.vault > 0.);
        assert_eq!(guest.hero.second_jump, second);
        let h = &host.ally.as_ref().unwrap().hero;
        assert_eq!(guest.hero.p, h.p);
        assert_eq!(guest.hero.foot_y(&guest.valley), h.foot_y(&host.valley));
    }
    b.local.beam = true;
    b.local.fireball = true;
    step(&mut a, &mut host, &mut b, &mut guest, false);
    let h = &host.ally.as_ref().unwrap().hero;
    assert!(h.beam_heat > 0. && h.fire_cd > 0.);
    assert_eq!(h.beam_end, guest.hero.beam_end);
    assert_eq!(guest.hero.mana, h.mana);
    assert!(
        guest
            .missiles
            .iter()
            .any(|m| m.guest && matches!(m.shot, Shot::Fireball(_)))
    );
    b.local = Control {
        aim: guest.hero.p + Vec2::X * 2.,
        attack: true,
        ..default()
    };
    step(&mut a, &mut host, &mut b, &mut guest, false);
    assert!(guest.hero.diving);
    b.local = default();
    for _ in 0..3 {
        step(&mut a, &mut host, &mut b, &mut guest, false);
    }
    assert_eq!(guest.hero.vault, 0.);
    assert!(guest.hero.slam > 0.);
    assert_eq!(guest.hero.p, host.ally.as_ref().unwrap().hero.p);
    assert_eq!(guest.fort.scars, host.fort.scars);
    assert!(guest.sounds.iter().any(|s| s.0 == "dive"));
}

#[test]
fn network_limits_and_orders() {
    assert!(private(Ipv4Addr::LOCALHOST));
    assert!(private(Ipv4Addr::new(192, 168, 1, 20)));
    assert!(link::dial(Ipv4Addr::new(203, 0, 113, 4)).is_err());
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    b.local.aim = Vec2::NAN;
    b.tick(&mut guest, false, 1. / 30.).unwrap();
    assert_eq!(
        a.tick(&mut host, false, 1. / 30.),
        Err("Invalid partner controls")
    );
    let world = World::capture(&mut host, false, None, None, 0);
    host.lanes.push(usize::MAX);
    assert!(world.apply(&mut guest, host, false).is_err());
    assert_eq!(guest.valley.seed, 991);
}

#[test]
fn invalid_render_state_cannot_replace_the_guests_valley() {
    let ((_, mut host), (_, mut guest)) = pair();
    let world = World::capture(&mut host, false, None, None, 0);
    host.fort.alarm = Some((Vec2::NAN, 1.));
    let seed = guest.valley.seed;
    assert!(world.apply(&mut guest, host, false).is_err());
    assert_eq!(guest.valley.seed, seed);
    assert!(guest.fort.alarm.is_none());
}

#[test]
fn a_late_siege_streams_through_to_defeat() {
    let ((mut a, mut host), (mut b, mut guest)) = pair();
    host.wave = 40;
    host.add_partner(Calling::Scholar, Patron::Storm);
    host.hero.p = Vec2::splat(70.);
    host.ally.as_mut().unwrap().hero.p = Vec2::splat(-70.);
    host.ring();
    let mut peak = 0;
    for _ in 0..1200 {
        a.tick(&mut host, false, 0.05).unwrap();
        b.tick(&mut guest, false, 0.05).unwrap();
        host.sounds.clear();
        guest.sounds.clear();
        peak = peak.max(guest.enemies.len());
        if guest.phase == Phase::Fallen {
            break;
        }
    }
    assert!(peak > 20, "Only {peak} enemies made it to the guest");
    assert_eq!(guest.phase, Phase::Fallen);
    assert_eq!(guest.gate, 0.);
    assert_eq!(host.fort.walls, guest.fort.walls);
    assert_eq!(host.fort.houses, guest.fort.houses);
    assert_eq!(host.fort.scars, guest.fort.scars);
}
