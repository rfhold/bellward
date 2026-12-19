use super::*;

const DT: f32 = 1. / 60.;

#[test]
fn a_charge_crosses_the_road_before_the_shield_catches_it() {
    for (guard, vault) in [(false, false), (false, true), (true, false)] {
        let mut g = run();
        let from = START + Vec2::Y * 6.;
        foe(&mut g, Family::Demon, from);
        g.enemies[0].cooldown = 0.;
        g.invaders(DT);
        assert_eq!(g.enemies[0].windup.unwrap().strike, Strike::Rush);
        g.invaders(Strike::Rush.windup() - 0.12);
        assert!((2. ..5.5).contains(&g.enemies[0].p.distance(START)));
        assert_eq!(g.hero.hp, g.kit.max_hp());
        g.hero.guard = guard;
        g.hero.face = Vec2::Y;
        g.hero.perfect = if guard { 0.15 } else { 0. };
        if vault {
            g.hero.arc_base = g.valley.floor(START);
            g.hero.vault = VAULT_TIME * 0.5;
        }
        for _ in 0..8 {
            g.invaders(DT);
        }
        let e = &g.enemies[0];
        assert!((e.p.distance(START) - e.rush_reach()).abs() < 0.01);
        assert_eq!(g.hero.hp == g.kit.max_hp(), guard || vault);
        assert_eq!(e.stun > 0., guard);
        assert_eq!(
            g.effects()
                .any(|fx| matches!(fx.effect, Effect::Contact(Stroke::Bash))
                    && fx.p.y > START.y
                    && fx.height > 1.),
            guard
        );
    }
}

#[test]
fn river_impacts_throw_spray_and_follow_the_channel() {
    let mut g = run();
    let p = vec2(g.valley.river(0.), 0.);
    g.hero.p = p;
    g.plunge();
    assert!(g.fort.scars.is_empty());
    assert!(g.effects().any(|f| matches!(f.effect, Effect::Spray)));
    assert!(!g.effects().any(|f| matches!(f.effect, Effect::Splinters)));
    for side in [-4., 0., 4.] {
        let q = p + Vec2::X * side;
        let drift = g.valley.downstream(q, 5.);
        assert!(drift.y > 1. && g.valley.water(drift));
    }
}

#[test]
fn sprint_accelerates_plants_and_recovers_without_drifting() {
    let mut g = run();
    let forward = Control {
        movement: Vec2::Y,
        sprint: true,
        ..default()
    };
    g.step(DT, forward);
    let launch = g.hero.velocity.y;
    g.advance_pair(0.35, forward, default());
    let speed = g.hero.velocity.y;
    assert!(launch > 0. && launch < speed && speed > g.kit.speed());
    let start = g.hero.p;
    g.step(DT, default());
    assert!((0.1..speed).contains(&g.hero.velocity.y));
    assert!(g.hero.brake > 0. && g.hero.brake_dir.distance(Vec2::Y) < 0.0001);
    wait(&mut g, 0.2);
    assert_eq!(g.hero.velocity, Vec2::ZERO);
    let stop = g.hero.p;
    assert!((0.1..1.4).contains(&stop.distance(start)));
    assert_eq!(
        g.fx.iter()
            .filter(|f| matches!(f.effect, Effect::Skid))
            .count(),
        1
    );
    wait(&mut g, 0.3);
    assert_eq!(g.hero.p, stop);
    assert_eq!(g.hero.brake, 0.);
    assert_eq!(g.hero.walk, Vec2::ZERO);
}

#[test]
fn double_jump_redirects_into_one_mana_free_plunge() {
    let mut g = run();
    let leap = Control {
        vault: true,
        movement: Vec2::Y,
        ..default()
    };
    g.advance_pair(0.21, leap, default());
    let y = g.hero.foot_y(&g.valley);
    assert!(!g.hero.second_jump && y > 2.);
    let turn = Control {
        movement: Vec2::X,
        ..leap
    };
    g.step(DT, turn);
    assert!(g.hero.second_jump);
    assert_eq!(g.hero.foot_y(&g.valley), y);
    assert_eq!(g.hero.stamina, 76.);
    g.advance_pair(0.13, default(), default());
    g.step(DT, leap);
    assert!(g.hero.vault < 0.36 && g.hero.velocity.x > 0.);
    let aim = g.hero.p + Vec2::Y * 3.;
    g.add_partner(Calling::Scholar, Patron::Storm);
    g.ally.as_mut().unwrap().hero.p = aim + Vec2::X * 3.;
    let hp = g.ally.as_ref().unwrap().hero.hp;
    g.hero.mana = 0.;
    g.step(
        DT,
        Control {
            attack: true,
            aim,
            ..default()
        },
    );
    assert!(g.hero.diving && g.hero.landing.distance(aim) < 0.01);
    g.step(DT, leap);
    assert!(g.hero.diving);
    wait(&mut g, 0.27);
    assert_eq!(g.hero.vault, 0.);
    assert!(g.hero.p.distance(aim) < 0.01);
    assert!(g.hero.slam > 0. && g.hero.touchdown > 0.);
    assert_eq!(g.hero.foot_y(&g.valley), g.valley.floor(aim));
    assert!(g.ally.as_ref().unwrap().hero.hp < hp - 60.);
    assert_eq!(
        g.fx.iter()
            .filter(|f| matches!(f.effect, Effect::Crater))
            .count(),
        1
    );
    wait(&mut g, 0.2);
    g.step(DT, leap);
    assert!(!g.hero.second_jump && g.hero.vault > 0.);
}

#[test]
fn a_fresh_click_on_the_second_jump_redirects_into_a_dive() {
    let mut g = run();
    let leap = Control {
        vault: true,
        movement: Vec2::Y,
        ..default()
    };
    g.advance_pair(0.15, leap, default());
    let aim = g.hero.p + Vec2::X * 2.;
    let height = g.hero.foot_y(&g.valley);
    g.step(
        DT,
        Control {
            aim,
            attack: true,
            ..leap
        },
    );
    assert!(g.hero.second_jump && g.hero.diving);
    assert_eq!(g.hero.foot_y(&g.valley), height);
    assert!(g.hero.landing.distance(aim) < 0.01);
    wait(&mut g, 0.42);
    assert!(g.hero.slam > 0. && g.hero.p.distance(aim) < 0.01);
}

#[test]
fn a_new_mouse_press_counts_even_if_release_and_press_share_a_frame() {
    let mut g = run();
    let click = Control {
        aim: START + Vec2::Y * 4.,
        attack: true,
        attack_pressed: true,
        vault: true,
        ..default()
    };
    g.advance_pair(0.15, click, default());
    assert!(!g.hero.diving);
    g.advance_pair(0.1, click, default());
    assert!(g.hero.second_jump && g.hero.diving);
}

#[test]
fn a_held_attack_allows_a_double_jump_then_a_new_click_dives() {
    let mut g = run();
    let mut input = Control {
        aim: START + Vec2::Y * 8.,
        movement: Vec2::Y,
        attack: true,
        ..default()
    };
    g.step(DT, input);
    input.vault = true;
    for _ in 0..2 {
        g.advance_pair(0.15, input, default());
        assert!(!g.hero.diving);
        assert!(g.hero.vault > 0.);
    }
    assert!(g.hero.second_jump);
    g.step(DT, default());
    input.vault = false;
    g.step(DT, input);
    assert!(g.hero.diving);
}

#[test]
fn charged_sweeps_resolve_damage_then_show_pot_and_partner_impacts_together() {
    for lethal in [false, true] {
        let mut g = run();
        g.add_partner(Calling::Veteran, Patron::Storm);
        let aim = START + Vec2::Y * 2.;
        g.valley.pots[0].p = aim + Vec2::X;
        let other = &mut g.ally.as_mut().unwrap().hero;
        other.p = aim;
        if lethal {
            other.hp = 1.;
        }
        let hp = other.hp;
        g.hero.charge = 1.;
        g.step(DT, Control { aim, ..default() });
        assert!(g.ally.as_ref().unwrap().hero.hp < hp);
        assert_eq!(g.ally.as_ref().unwrap().hero.down, lethal);
        let reaction = |g: &Game| {
            g.sounds
                .iter()
                .filter(|s| matches!(s.0, "hurt" | "pot" | "down"))
                .count()
        };
        for _ in 0..6 {
            assert!(g.valley.pots[0].full);
            assert_eq!(reaction(&g), 0);
            assert_eq!(g.shake, 0.);
            let h = &g.ally.as_ref().unwrap().hero;
            assert_eq!(h.visible_hp(), hp);
            assert_eq!(h.recoil(), 0.);
            assert!(!h.collapsed());
            assert!(
                !g.effects()
                    .any(|f| matches!(f.effect, Effect::Gore | Effect::Damage(_) | Effect::Break))
            );
            g.step(DT, default());
        }
        assert!(!g.valley.pots[0].full);
        let h = &g.ally.as_ref().unwrap().hero;
        assert_eq!(h.visible_hp(), h.hp);
        assert!(h.recoil() > 0.);
        assert_eq!(h.collapsed(), lethal);
        assert!(g.shake > 0.);
        assert!(g.effects().any(|f| matches!(f.effect, Effect::Gore)));
        assert!(g.effects().any(|f| matches!(f.effect, Effect::Break)));
        assert_eq!(reaction(&g), 2 + usize::from(lethal));
        assert_eq!(g.remote_sounds.iter().filter(|s| s.0 == "hurt").count(), 1);
    }
}

#[test]
fn a_parried_swing_resolves_now_and_rings_at_contact() {
    let mut g = run();
    g.add_partner(Calling::Veteran, Patron::Hearth);
    let a = &mut g.ally.as_mut().unwrap().hero;
    a.charge = 1.;
    let aim = a.p;
    g.advance_pair(
        DT,
        Control {
            aim,
            guard: true,
            ..default()
        },
        Control {
            aim: START,
            ..default()
        },
    );
    assert_eq!(g.hero.hp, g.kit.max_hp());
    assert!(g.hero.riposte > 0.);
    let a = g.ally.as_ref().unwrap();
    assert!(a.hero.hp < a.kit.max_hp());
    assert_eq!(a.hero.recoil(), 0.);
    assert!(!g.sounds.iter().any(|s| s.0 == "block"));
    wait(&mut g, 0.1);
    assert!(g.effects().any(|f| matches!(f.effect, Effect::Parry)));
    assert!(g.ally.as_ref().unwrap().hero.recoil() > 0.);
    assert_eq!(g.sounds.iter().filter(|s| s.0 == "block").count(), 1);
}

#[test]
fn charged_blow_lands_with_the_kill_sound_debris_and_shake() {
    let mut g = run();
    g.valley.pots.clear();
    let aim = START + Vec2::Y * 2.;
    foe(&mut g, Family::Goblin, aim);
    g.enemies[0].hp = 1.;
    g.hero.charge = 1.;
    g.step(DT, Control { aim, ..default() });
    assert!(g.enemies.is_empty());
    assert_eq!(g.hero.stroke, Stroke::Slam);
    let heard = |g: &Game, name: &str| g.sounds.iter().filter(|s| s.0 == name).count();
    for _ in 0..6 {
        assert!(g.fallen[0].age < 0. && g.loot[0].age < 0.);
        assert!(
            !g.effects()
                .any(|f| matches!(f.effect, Effect::Contact(_) | Effect::Crater | Effect::Gore))
        );
        assert!(g.fort.scars.is_empty());
        assert_eq!(g.shake, 0.);
        assert_eq!(heard(&g, "kill") + heard(&g, "split"), 0);
        g.step(DT, default());
    }
    assert!(g.fallen[0].age >= 0. && g.loot[0].age >= 0.);
    assert!(
        g.effects()
            .any(|f| matches!(f.effect, Effect::Contact(Stroke::Slam)))
    );
    assert!(g.effects().any(|f| matches!(f.effect, Effect::Crater)));
    assert!(g.effects().any(|f| matches!(f.effect, Effect::Gore)));
    assert_eq!(g.fort.scars.len(), 1);
    assert!(g.shake > 0.);
    for sound in ["kill", "split", "heavy"] {
        assert_eq!(heard(&g, sound), 1);
    }
}

#[test]
fn fireball_detonates_once_on_the_nearest_body_and_hits_both_sides() {
    let mut g = run();
    g.valley.pots.clear();
    g.add_partner(Calling::Veteran, Patron::Hearth);
    let near = START + Vec2::Y * 4.;
    let far = START + Vec2::Y * 12.;
    g.ally.as_mut().unwrap().hero.p = near + Vec2::X * 2.;
    let hp = g.ally.as_ref().unwrap().hero.hp;
    for p in [far, near, near - Vec2::X * 2.] {
        foe(&mut g, Family::Troll, p);
        g.enemies.last_mut().unwrap().hp = 200.;
    }
    let cast = Control {
        fireball: true,
        aim: far,
        ..default()
    };
    let mana = g.hero.mana;
    g.sorcery(DT, cast);
    g.sorcery(DT, cast);
    assert_eq!(g.missiles.len(), 1);
    assert_eq!(g.hero.mana, mana - FIRE_COST);
    let impact = g.predicted(g.missiles[0]);
    assert!(impact.z > START.y && impact.z < near.y);
    g.projectiles(0.6);
    assert!(g.missiles.is_empty());
    assert_eq!(
        g.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
        [200., 123., 123.]
    );
    let blast: Vec<_> =
        g.fx.iter()
            .filter(|f| matches!(f.effect, Effect::Explosion))
            .collect();
    assert_eq!(blast.len(), 1);
    assert_eq!(blast[0].p, impact.xz());
    assert_eq!(g.enemies[2].p, near - Vec2::X * 2.);
    g.invaders(DT);
    assert!(g.enemies[2].p.x < -2. && g.ally.as_ref().unwrap().hero.hp < hp - 50.);
    assert!(g.enemies[2].p.x > -2.6 && g.enemies[2].lift() > 0.);
    g.invaders(Enemy::THROW_TIME);
    assert!(g.enemies[2].p.x < -4. && g.enemies[2].lift() == 0.);
    assert!(g.in_zone(Zone::Fire, impact.xz()));
}

#[test]
fn shots_aim_at_the_creature_in_front_of_the_hill() {
    let mut g = run();
    g.valley.pots.clear();
    g.hero.face = Vec2::Y;
    let target = START + Vec2::Y * 6.;
    foe(&mut g, Family::Goblin, target);
    // High ground beyond the target must not draw a shot up over its head.
    for (i, cell) in g.valley.cells.iter_mut().enumerate() {
        if position(i).y > target.y + 5. {
            cell.y = 4.5;
        }
    }
    let cast = Control {
        aim: target,
        beam: true,
        ..default()
    };
    g.sorcery(DT, cast);
    let e = &g.enemies[0];
    assert!(e.hp < e.max_hp && g.hero.beam_end.z < target.y);
    g.hero.beam = 0.;
    g.kit.weapon = Item::Wand;
    g.actions(
        DT,
        Control {
            attack: true,
            aim: target,
            ..default()
        },
    );
    let tip = g.predicted(g.missiles[0]);
    assert!(tip.z < target.y && tip.y < 1.9);
    g.projectiles(0.6);
    assert!(g.effects().any(|f| matches!(f.effect, Effect::Splash)
        && f.tint == Tint::Magic
        && f.p.distance(tip.xz()) < 0.01));
}

#[test]
fn an_aimed_shot_can_be_intercepted_or_miss_a_leaping_spider() {
    let mut g = run();
    g.valley.pots.clear();
    let spider = START + Vec2::Y * 7.;
    foe(&mut g, Family::Spider, spider);
    let e = &mut g.enemies[0];
    e.jump_from = spider + Vec2::X;
    e.windup = Some(Windup {
        left: 0.16,
        target: spider - Vec2::X,
        strike: Strike::Pounce,
        site: None,
    });
    e.leap = 0.5;
    let bolt = g.aimed(spider, 17., Shot::Bolt(Item::Wand, 10.), 47.);
    let impact = g.predicted(bolt);
    assert!(impact.y > g.valley.floor(spider) + 2. && impact.z < spider.y);
    foe(&mut g, Family::Troll, START + Vec2::Y * 3.);
    let front = g.predicted(bolt);
    assert!(front.z < g.enemies[1].p.y);
    g.enemies.clear();
    let arrow = Missile {
        shot: Shot::Arrow(12., false),
        ..bolt
    };
    g.missiles.extend([bolt, arrow]);
    g.projectiles(1.);
    assert!(g.shafts.is_empty() && g.missiles.is_empty());
    assert!(
        g.effects()
            .any(|f| matches!(f.effect, Effect::Splash) && f.height > 2.)
    );
    assert!(g.fort.broken.iter().all(|&broken| !broken));
}

#[test]
fn scenery_catches_the_first_pulse_and_clears_the_next_shot() {
    let mut g = run();
    let lamp = g
        .valley
        .props
        .iter()
        .position(|p| p.p == vec2(7.65, 6.48))
        .unwrap();
    let p = g.valley.props[lamp].p;
    g.hero.p = vec2(p.x, 4.);
    let aim = p + Vec2::Y * 3.;
    foe(&mut g, Family::Goblin, aim);
    let hp = g.enemies[0].hp;
    let cast = Control {
        aim,
        beam: true,
        ..default()
    };
    g.sorcery(DT, cast);
    assert!(g.fort.broken[lamp] && g.hero.beam_end.xz().distance(p) < 0.65);
    assert_eq!(g.enemies[0].hp, hp);
    let contact = g.hero.beam_end;
    g.sorcery(DT, cast);
    assert_eq!(g.hero.beam_end, contact);
    g.hero.beam_cd = 0.;
    g.sorcery(DT, cast);
    assert!(g.enemies[0].hp < hp);
    assert!(g.hero.beam_end.z > p.y);
}

#[test]
fn a_lethal_pulse_stops_at_the_body_until_the_next_pulse_or_a_turn() {
    let mut g = run();
    let near = START + Vec2::Y * 3.;
    let far = START + Vec2::Y * 7.;
    foe(&mut g, Family::Goblin, near);
    foe(&mut g, Family::Troll, far);
    g.enemies[0].hp = 1.;
    let hp = g.enemies[1].hp;
    let cast = Control {
        aim: far,
        beam: true,
        ..default()
    };
    g.sorcery(DT, cast);
    let hit = g.hero.beam_end;
    assert!(g.enemies[0].hp <= 0. && hit.z < near.y);
    g.reap();
    g.sorcery(DT, cast);
    assert_eq!(g.hero.beam_end, hit);
    assert_eq!(g.enemies[0].hp, hp);
    g.sorcery(
        DT,
        Control {
            aim: START - Vec2::X * 5.,
            ..cast
        },
    );
    assert!(g.hero.beam_end.x < START.x - 1.);
}

#[test]
fn a_chest_intercepts_magic_even_after_its_reward_was_claimed() {
    let mut g = run();
    let p = g.valley.chests[0].p;
    g.interact(Interaction::Chest(0));
    let gold = g.kit.gold;
    let aim = p + (p - START).normalize() * 4.;
    let bolt = g.aimed(aim, 16., Shot::Bolt(Item::Wand, 23.), 47.);
    let tip = g.predicted(bolt);
    assert!(tip.xz().distance(p) < 1.);
    g.missiles.push(bolt);
    g.projectiles(1.);
    assert!(g.fort.smashed[0]);
    assert_eq!(g.kit.gold, gold);
    assert!(
        g.effects()
            .any(|f| matches!(f.effect, Effect::Splash) && f.p == tip.xz())
    );
    assert!(g.predicted(bolt).xz().distance(p) > 1.);
}

#[test]
fn aim_at_the_deck_to_break_it_or_over_the_bridge_to_shoot_across() {
    let mut g = run();
    let z = g.valley.bridges[1];
    let p = vec2(g.valley.river(z), z);
    g.hero.p = p - 6. * Vec2::X;
    let cast = Control {
        aim: p + 9. * Vec2::X,
        beam: true,
        ..default()
    };
    g.sorcery(DT, cast);
    assert!(g.valley.bridge(p));
    g.hero.beam_cd = 0.;
    g.sorcery(DT, Control { aim: p, ..cast });
    assert!(g.hero.beam_end.xz().distance(p) < 0.15);
    assert!(g.valley.water(p));
}

#[test]
fn beam_tracks_first_contact_spends_per_pulse_and_respects_silence() {
    let mut g = run();
    g.valley.pots.clear();
    let cast = Control {
        aim: START + Vec2::Y * 15.,
        beam: true,
        ..default()
    };
    let near = START + Vec2::Y * 4.;
    foe(&mut g, Family::Troll, near);
    foe(&mut g, Family::Troll, near + Vec2::Y * 5.);
    let hp = g.enemies[0].hp;
    g.hero.mana = 2. * BEAM_COST;
    g.hero.silenced = true;
    g.sorcery(
        DT,
        Control {
            fireball: true,
            ..cast
        },
    );
    assert_eq!(g.hero.mana, 2. * BEAM_COST);
    assert!(g.missiles.is_empty() && g.hero.beam == 0.);
    g.hero.silenced = false;
    g.hero.face = Vec2::Y;
    g.sorcery(DT, cast);
    assert!(g.hero.beam_end.z < near.y && g.enemies[0].hp < hp);
    assert_eq!(g.enemies[1].hp, hp);
    g.enemies[0].p.x += 3.;
    g.sorcery(DT, cast);
    assert!(g.hero.beam_end.z > near.y);
    assert_eq!(g.enemies[1].hp, hp);
    assert_eq!(g.hero.mana, BEAM_COST);
    g.hero.beam_cd = 0.;
    g.sorcery(DT, cast);
    assert!(g.enemies[1].hp < hp);
    assert_eq!(g.hero.mana, 0.);
    wait(&mut g, 0.18);
    assert_eq!((g.hero.beam, g.hero.beam_heat), (0., 0.));
}

#[test]
fn high_vault_clears_a_flask_but_a_grounded_target_intercepts_it() {
    let mut g = run();
    g.valley.pots.clear();
    g.add_partner(Calling::Veteran, Patron::Storm);
    let p = START + Vec2::Y * 1.3;
    g.ally.as_mut().unwrap().hero.p = p;
    let aim = START + Vec2::Y * 9.;
    let hit = g.retort_impact(aim, 12.);
    assert!(hit.y < p.y);
    let h = &mut g.ally.as_mut().unwrap().hero;
    h.vault = VAULT_TIME * 0.5;
    h.arc_base = g.valley.floor(p);
    assert!(g.retort_impact(aim, 12.).distance(aim) < 0.001);
    g.launch(START, aim, Shot::Glass(33.), 27.);
    g.other(|g| assert!(g.predicted(g.missiles[0]).xz().distance(aim) < 0.001));
    g.ally.as_mut().unwrap().hero.vault = 0.;
    g.projectiles(0.125);
    assert!(g.missiles.is_empty());
    assert!(
        g.fx.iter()
            .any(|f| matches!(f.effect, Effect::Splash) && f.p.distance(hit) < 0.001)
    );
}

#[test]
fn a_shot_rechecks_cover_if_a_wall_falls_or_is_rebuilt_midflight() {
    for breached in [false, true] {
        let mut g = run();
        g.valley.pots.clear();
        let face = vec2(0., -2.);
        if breached {
            g.break_cover(face, 1., 150.);
        }
        let end = vec2(0., -4.);
        g.launch(START, end, Shot::Arrow(12., false), 18.);
        let m = g.missiles[0];
        assert_eq!(m.stop == 1., breached);
        g.projectiles(0.1);
        let pos = g.missiles[0].p();
        if breached {
            g.mend(Site::Wall(0), WALL_HP);
        } else {
            g.break_cover(face, 1., 150.);
        }
        assert_eq!(g.missiles[0].p(), pos);
        assert_eq!(g.missiles[0].stop == 1., !breached);
        g.projectiles(0.5);
        assert_eq!(g.shafts[0].tip.xz() == end, !breached);
        if breached {
            g.break_cover(face, 1., 150.);
            assert!(g.shafts.is_empty());
        }
        assert_eq!(g.gate, MAX_GATE);
    }
}

#[test]
fn breached_walls_check_occupants_and_landing_sites_before_taking_payment() {
    let mut g = run();
    g.add_partner(Calling::Veteran, Patron::Storm);
    for side in 0..4 {
        let approach = wall(side);
        let q = approach + (KEEP - approach).normalize() * 1.2;
        assert!(!g.valley.walkable(q));
        g.break_cover(q, 1.2, 130.);
        assert!(g.valley.clear(approach, q) && g.valley.openings[side]);
        g.hero.p = approach;
        let money = g.kit.gold;
        let h = &mut g.ally.as_mut().unwrap().hero;
        h.p = START;
        h.vault = 0.23;
        h.landing = q;
        let site = Site::Wall(side);
        g.work(1., site);
        assert_eq!(g.kit.gold, money);
        let h = &mut g.ally.as_mut().unwrap().hero;
        h.vault = 0.;
        h.p = q;
        assert!(!g.can_rebuild(site));
        g.ally.as_mut().unwrap().hero.p = START;
        foe(&mut g, Family::Goblin, q);
        assert!(!g.can_rebuild(site));
        g.enemies.clear();
        g.work(1., site);
        assert!(!g.valley.walkable(q) && !g.valley.openings[side]);
        assert_eq!(g.kit.gold, money - COST);
    }
}

#[test]
fn blasting_through_a_tree_bridge_and_ledge_opens_real_paths() {
    let mut g = run();
    let tree = g
        .valley
        .trees
        .iter()
        .find(|t| g.valley.walkable(t.p - Vec2::X))
        .unwrap()
        .p;
    assert!(!g.valley.walkable(tree));
    g.break_cover(tree, 2., 90.);
    assert!(g.valley.clear(tree - Vec2::X, tree));
    assert!(
        g.fx.iter()
            .any(|f| matches!(f.effect, Effect::Timber) && f.p == tree)
    );
    let z = g.valley.bridges[1];
    let bridge = vec2(g.valley.river(z), z);
    assert!(!g.valley.water(bridge));
    g.break_cover(bridge, 2., 90.);
    assert!(g.valley.water(bridge) && g.valley.walkable(bridge));
    let ledge = g
        .valley
        .cells
        .iter()
        .enumerate()
        .find_map(|(i, c)| {
            let p = position(i);
            (c.cliff && p.abs().max_element() < EDGE - 5. && g.valley.walkable(p - Vec2::X))
                .then_some(p)
        })
        .unwrap();
    let y = g.valley.height(ledge);
    g.break_cover(ledge, 3.5, 97.);
    assert!(g.valley.walkable(ledge));
    assert_ne!(g.valley.height(ledge), y);
    assert!(g.fort.cuts.windows(2).all(|pair| pair[0] < pair[1]));
    let revision = g.valley.topology;
    g.break_cover(ledge, 3.5, 97.);
    assert_eq!(g.valley.topology, revision);
    assert!(!g.valley.walkable(Vec2::splat(EDGE + 1.)));
}

#[test]
fn rubble_keeps_services_available_and_chests_pay_out_once_per_wave() {
    let mut g = run();
    for (p, action) in [(SHOP, Interaction::Shop), (BELL, Interaction::Bell)] {
        g.break_cover(p, 1., 100.);
        assert!(g.valley.walkable(p));
        g.hero.p = p;
        assert_eq!(g.closest(), Some(action));
    }
    g.hero.p = START;
    g.add_partner(Calling::Scholar, Patron::Hearth);
    let chest = g.valley.chests[0].p;
    let gold = g.kit.gold;
    g.break_cover(chest, 1., 25.);
    assert!(!g.valley.chests[0].full && g.fort.smashed[0]);
    let paid = g.kit.gold;
    assert!(paid > gold);
    g.break_cover(chest, 1., 25.);
    assert_eq!(g.kit.gold, paid);
    assert_eq!(g.ally.as_ref().unwrap().kit.gold, paid);
    g.restore();
    assert!(g.valley.chests[0].full && !g.fort.smashed[0]);
    assert!(g.valley.walkable(SHOP));
}
