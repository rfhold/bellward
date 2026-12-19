use super::*;

mod slasher;

fn run() -> Game {
    Game::new(1813, Calling::Veteran, Patron::Hearth)
}
fn wait(g: &mut Game, seconds: f32) {
    for _ in 0..(seconds * 60.) as usize {
        g.step(1. / 60., Control::default());
    }
}
fn foe(g: &mut Game, family: Family, p: Vec2) {
    let mut enemy = Enemy::spawn(
        g.id(),
        &g.valley,
        1,
        Arrival {
            family,
            road: 0,
            alt: false,
            boss: false,
            at: 0.,
        },
    );
    enemy.p = p;
    g.enemies.push(enemy);
}

#[test]
fn either_keeper_can_parry_or_dodge_on_the_frame_of_contact() {
    for guest_defends in [true, false] {
        for dodge in [true, false] {
            let mut g = run();
            g.add_partner(Calling::Veteran, Patron::Hearth);
            let p = g.hero.p;
            let q = g.partners[0].hero.p;
            let attack = Control {
                attack: true,
                aim: if guest_defends { q } else { p },
                ..default()
            };
            let defend = Control {
                dodge,
                guard: !dodge,
                aim: if guest_defends { p } else { q },
                ..default()
            };
            let (first, second) = if guest_defends {
                (attack, defend)
            } else {
                (defend, attack)
            };
            g.advance_pair(0.01, first, second);
            let a = &g.partners[0].hero;
            let (attacker, defender) = if guest_defends {
                (&g.hero, a)
            } else {
                (a, &g.hero)
            };
            assert_eq!(defender.hp, g.kit.max_hp());
            assert_eq!(attacker.hp < defender.hp, !dodge);
        }
    }
}

#[test]
fn third_keeper_can_hit_and_revive_a_teammate() {
    let mut g = run();
    g.add_partner(Calling::Scholar, Patron::Storm);
    g.add_partner(Calling::Veteran, Patron::Hearth);
    let target = g.partners[0].hero.p;
    g.partners[1].hero.p = target + Vec2::X * 1.6;
    g.partners[0].hero.hp = 1.;
    g.advance(
        0.12,
        [
            default(),
            default(),
            Control {
                beam: true,
                aim: target,
                ..default()
            },
        ],
    );
    assert!(g.partners[0].hero.down);
    assert_eq!(g.hero.hp, g.kit.max_hp());
    assert_eq!(g.partners[1].hero.hp, g.partners[1].kit.max_hp());
    assert!(g.partners[1].hero.beam > 0.);
    for _ in 0..84 {
        g.advance(
            1. / 60.,
            [
                default(),
                default(),
                Control {
                    assist: true,
                    ..default()
                },
            ],
        );
    }
    assert!(!g.partners[0].hero.down);
    assert!(g.partners[0].hero.invulnerable > 2.);
    assert_eq!(g.fort.saved, 1);

    // Clearing a wave revives both teammates and rewards every keeper.
    g.partners[0].hero.hp = 0.;
    g.partners[1].hero.hp = 0.;
    g.phase = Phase::Siege;
    g.incoming = g.roster.len();
    let mut gold = [0; MAX_PLAYERS];
    for (id, _, kit) in g.keepers() {
        gold[id] = kit.gold;
    }
    g.advance(1. / 60., [default(); MAX_PLAYERS]);
    assert_eq!(g.phase, Phase::Restore);
    for (id, hero, kit) in g.keepers() {
        assert!(!hero.down && hero.hp > 0.);
        assert_eq!(kit.gold, gold[id] + 13);
    }
}

#[test]
fn full_friendly_damage_guard_and_both_revives() {
    let mut g = run();
    g.add_partner(Calling::Scholar, Patron::Storm);
    let aim = g.partners[0].hero.p;
    let attack = Control {
        aim,
        attack: true,
        ..default()
    };
    let expected = g.damage(Item::Sword) * 60. / (60. + 2. * 2.6);
    g.advance_pair(0.01, attack, default());
    let a = &g.partners[0];
    assert!((a.kit.max_hp() - a.hero.hp - expected).abs() < 0.01);
    let hp = a.hero.hp;
    g.advance_pair(
        0.54,
        default(),
        Control {
            aim: START,
            guard: true,
            ..default()
        },
    );
    g.advance_pair(
        0.01,
        attack,
        Control {
            aim: START,
            guard: true,
            ..default()
        },
    );
    assert!((hp - g.partners[0].hero.hp - expected * 0.5).abs() < 0.01);
    g.advance_pair(
        1.5,
        Control {
            aim,
            power: true,
            ..default()
        },
        default(),
    );
    g.advance_pair(0.05, Control { aim, ..default() }, default());
    assert!(g.partners[0].hero.down);
    let assist = Control {
        assist: true,
        ..default()
    };
    g.advance_pair(0.83, assist, default());
    assert!(g.hero.revive > 0.);
    g.advance_pair(0.02, default(), default());
    assert_eq!(g.hero.revive, 0.);
    g.advance_pair(1.4, assist, default());
    assert_eq!(g.fort.saved, 1);
    assert!(g.partners[0].hero.invulnerable > 2.);
    g.hero.hp = 0.;
    g.advance_pair(0.05, default(), default());
    assert!(g.hero.down);
    g.other(|g| {
        for _ in 0..2 {
            g.order(Order::Learn(Skill::Devotion)).unwrap();
        }
        assert_eq!(g.kit.slots[4], Some(Action::second(Skill::Devotion)));
    });
    g.advance_pair(
        0.05,
        default(),
        Control {
            aim: START,
            spells: [false, false, false, false, true],
            ..default()
        },
    );
    assert_eq!(g.fort.saved, 2);
    assert!(!g.hero.down && g.hero.hp > 0.);
    g.hero.hp = 0.;
    g.partners[0].hero.hp = 0.;
    g.advance_pair(0.05, default(), default());
    assert_eq!(g.phase, Phase::Fallen);
}

#[test]
fn both_players_risk_chains_projectiles_and_lingering_seals() {
    for guest in [true, false] {
        let mut g = run();
        g.add_partner(Calling::Apothecary, Patron::Hearth);
        let q = START + Vec2::Y * 4.8;
        foe(&mut g, Family::Goblin, q);
        if guest {
            g.swap_view();
        }
        let p = g.partners[0].hero.p;
        g.lightning(q, 2);
        let ally = &g.partners[0];
        assert!(ally.hero.hp < ally.kit.max_hp());
        assert_eq!(g.hero.hp, g.kit.max_hp());
        assert!(
            g.fx.iter()
                .any(|f| matches!(f.effect, Effect::Chain) && f.end == p)
        );
        g.partners[0].hero.invulnerable = 0.;
        g.field(Zone::Rune, START, 4., 2.);
        g.launch(g.hero.p, p, Shot::Glass(32.), 2.);
        if guest {
            g.swap_view();
        }
        g.environment(0.01);
        let values = |g: &Game| {
            let a = &g.partners[0].hero;
            if guest {
                (a.hp, g.hero.hp, g.hero.slowed)
            } else {
                (g.hero.hp, a.hp, a.slowed)
            }
        };
        let (own, other, slow) = values(&g);
        assert!(slow);
        wait(&mut g, 1.07);
        let (hp, hurt, _) = values(&g);
        assert_eq!(hp, own);
        assert!(hurt < other - 20.);
    }
}

#[test]
fn walls_house_and_crater_survive_until_repaired() {
    let mut g = run();
    g.strike_site(Site::Wall(2), wall(2), 135., Strike::Smash);
    assert_eq!(g.fort.walls, [WALL_HP, WALL_HP, 0., WALL_HP]);
    assert_eq!(g.gate, MAX_GATE - 30.);
    g.hero.p = wall(2);
    let work = Control {
        assist: true,
        ..default()
    };
    g.advance_frame(0.8, work, false);
    assert_eq!(g.fort.walls[2], 36.);
    assert_eq!(g.kit.gold, 20);
    let plot = g.valley.plots[3];
    assert!(!g.valley.walkable(plot.p));
    let q = plot.p - Vec2::X * 3.8;
    g.valley.pots.clear();
    g.launch(q, q, Shot::Bomb(112.), 1.);
    wait(&mut g, 0.3);
    assert_eq!(g.fort.houses[3], 0.);
    assert!(g.valley.walkable(plot.p));
    assert!(g.valley.depression(q) > 0.3);
    g.hero.p = plot.p;
    g.advance_frame(0.9, work, false);
    assert_eq!(g.kit.gold, 20);
    g.hero.p = q;
    g.advance_frame(0.9, work, false);
    assert!(!g.valley.walkable(plot.p));
    assert_eq!(g.kit.gold, 16);
    assert_eq!(g.fort.houses[3], 36.);
}

#[test]
fn spider_pounce_crosses_the_roof_and_hits_only_on_landing() {
    let mut g = run();
    let house = g.valley.plots[3];
    let p = house.p;
    let q = p + Vec2::X * 4.;
    g.hero.p = q;
    foe(&mut g, Family::Spider, p);
    let e = &mut g.enemies[0];
    e.hits = 1;
    e.cooldown = 0.;
    e.climb = roof(&g.valley, p);
    let hp = g.hero.hp;
    for _ in 0..43 {
        g.invaders(1. / 60.);
    }
    let e = &g.enemies[0];
    assert!(e.leap > 0. && e.p.x > p.x && e.p.x < q.x);
    assert_eq!(g.hero.hp, hp);
    for _ in 0..12 {
        g.invaders(1. / 60.);
    }
    assert!(g.hero.hp < hp);
    assert_eq!(g.enemies[0].p, q);
    assert_eq!(g.enemies[0].leap, 0.);
}

#[test]
fn spiders_climb_and_keepers_blink_or_vault() {
    let mut g = Game::new(10, Calling::Scholar, Patron::Ferry);
    let plot = g.valley.plots[3];
    g.hero.p = plot.p - Vec2::X * 4.;
    let q = plot.p + Vec2::X * 4.;
    assert!(!g.valley.clear(g.hero.p, q));
    g.advance_frame(
        0.03,
        Control {
            aim: q,
            spells: [false, false, true, false, false],
            ..default()
        },
        false,
    );
    assert!(g.hero.p.distance(q) < 0.1);
    let p = plot.p - Vec2::X * 4.;
    foe(&mut g, Family::Spider, p);
    let mut height = 0f32;
    for _ in 0..180 {
        g.invaders(1. / 60.);
        height = height.max(g.enemies[0].climb);
    }
    assert!(height > 4.);
    let tree = g
        .valley
        .trees
        .iter()
        .find(|t| {
            let q = t.p;
            g.valley.walkable(q - 3. * Vec2::X) && g.valley.walkable(q + 3.4 * Vec2::X)
        })
        .unwrap()
        .p;
    g.hero.p = tree - 3. * Vec2::X;
    g.advance_frame(
        0.52,
        Control {
            aim: tree,
            vault: true,
            ..default()
        },
        false,
    );
    assert!(g.hero.p.x > tree.x + 3.);
    assert!(g.valley.walkable(g.hero.p));
}
#[test]
fn ghost_closes_the_last_gap_after_its_first_swing() {
    let mut g = run();
    g.hero.p = Vec2::splat(30.);
    foe(&mut g, Family::Ghost, GATE + Vec2::Y * 2.18);
    g.enemies[0].hits = 1;
    for _ in 0..120 {
        g.invaders(1. / 60.);
    }
    assert!(g.enemies[0].hits > 1);
    assert!(g.fort.walls[0] < WALL_HP);
}

#[test]
fn fighting_keeps_all_three_backgrounds_viable() {
    for c in Calling::ALL {
        let mut g = Game::new(5, c, Patron::Storm);
        for wave in 1..=10 {
            assert_eq!(g.phase, Phase::Prepare);
            g.ring();
            assert_eq!(g.phase, Phase::Omen);
            for _ in 0..100 * 60 {
                let mut control = Control::default();
                if let Some(e) = g
                    .enemies
                    .iter()
                    .filter(|e| g.valley.walkable(e.p))
                    .min_by(|a, b| a.p.distance(g.hero.p).total_cmp(&b.p.distance(g.hero.p)))
                {
                    let d = e.p.distance(g.hero.p);
                    control.aim = e.p;
                    let direct = g.valley.clear(g.hero.p, e.p);
                    control.attack = direct && d < g.kit.weapon.attack().2 + 0.1;
                    control.spells[0] = d < if c == Calling::Veteran { 4.1 } else { 11. };
                    control.spells[1] = d < 3.5;
                    control.sustain[2] = c == Calling::Apothecary && d < 7.;
                    control.spells[3] = d < 5. && g.kit.slots[3].is_some();
                    control.spells[4] = d < 5. && g.kit.slots[4].is_some();
                    control.use_item[0] = g.hero.hp < g.kit.max_hp() * 0.52;
                    if !direct || d > if c == Calling::Veteran { 2.3 } else { 7. } {
                        let path = g.valley.path(g.hero.p, e.p);
                        if let Some(&q) = path.iter().rev().find(|&&q| g.valley.clear(g.hero.p, q))
                        {
                            control.movement = q - g.hero.p;
                        }
                        control.sprint = d > 9.;
                    }
                } else {
                    control.movement = Vec2::ZERO;
                }
                g.step(1. / 60., control);
                g.sounds.clear();
                if matches!(g.phase, Phase::Prepare | Phase::Fallen) {
                    break;
                }
            }
            assert_eq!(
                g.cleared,
                wave,
                "{:?} at {:?} hp={} gate={} remaining={:?} wave={wave}",
                c,
                g.hero.p,
                g.hero.hp,
                g.gate,
                g.enemies
                    .iter()
                    .map(|e| (e.family, e.p, e.hp))
                    .collect::<Vec<_>>()
            );
            g.recall();
            while g.gate < MAX_GATE - 35. && g.kit.buy(Item::Repair, &mut g.gate, MAX_GATE).is_ok()
            {
            }
            for skill in [
                g.kit.slots[0].unwrap().skill,
                Skill::Devotion,
                Skill::Defence,
                Skill::Enchanting,
            ] {
                while g.kit.learn(skill) {}
            }
            for item in [
                Item::Steel,
                Item::Shield,
                Item::Greatsword,
                Item::Ember,
                Item::Health,
            ] {
                if !g.kit.equip(item)
                    && (g.kit.stock(g.wave).contains(&item) || item == Item::Ember)
                {
                    let _ = g.kit.buy(item, &mut g.gate, MAX_GATE);
                }
            }
        }
        assert!(g.kills >= 95);
    }
}
#[test]
fn mixed_packs_can_cross_the_valley() {
    for seed in 0..64 {
        let mut g = Game::new(seed, Calling::Veteran, Patron::Hearth);
        g.hero.p = Vec2::splat(200.);
        for (index, family) in Family::ALL.into_iter().enumerate() {
            for alt in [false, true] {
                let road = (index + 2 * alt as usize + seed as usize) % 4;
                let a = Arrival {
                    road,
                    family,
                    alt,
                    boss: family == Family::Troll,
                    at: 0.,
                };
                let e = Enemy::spawn(g.id(), &g.valley, 10, a);
                g.enemies.push(e);
            }
        }
        for _ in 0..80 * 30 {
            g.invaders(1. / 30.);
            g.enemies.retain(|e| e.hits == 0);
            if g.enemies.is_empty() {
                break;
            }
        }
        assert!(
            g.enemies.is_empty(),
            "seed {seed}: {:?}",
            g.enemies
                .iter()
                .map(|e| (e.family, e.p))
                .collect::<Vec<_>>()
        );
    }
}
#[test]
fn projectile_keeps_its_rune_across_gear_changes() {
    let mut g = run();
    let p = START + Vec2::Y * 6.;
    foe(&mut g, Family::Troll, p);
    g.kit.pieces[0].rune = Some(Item::Ember);
    g.launch(START, p, Shot::Glass(20.), 24.);
    g.kit.grant(Item::Greatsword);
    g.kit.ranks[Skill::Melee as usize] = 3;
    assert!(g.kit.equip(Item::Greatsword));
    assert_eq!(g.kit.rune(), None);
    g.projectiles(0.3);
    assert_eq!(g.enemies[0].hp, g.enemies[0].max_hp);
    g.projectiles(0.2);
    let e = &g.enemies[0];
    assert_eq!(e.max_hp - e.hp, 30.);
}
#[test]
fn lethal_environment_precedes_the_belt() {
    let mut g = run();
    g.hero.hp = 1.;
    g.field(Zone::Poison, START, 2., 1.);
    g.step(
        1. / 60.,
        Control {
            use_item: [true, false, false, false, false],
            ..default()
        },
    );
    assert_eq!(g.phase, Phase::Fallen);
    assert_eq!(g.kit.supplies[0], 3);
}
#[test]
fn defenders_can_fall_or_lose_the_gate() {
    let mut g = run();
    g.hero.p = Vec2::new(18., 18.);
    g.ring();
    wait(&mut g, 96.);
    assert_eq!(g.phase, Phase::Fallen);
    assert_eq!(g.gate, 0.);
    assert!(g.hero.hp > 0.);
    let mut g = run();
    g.hero.hp = 1.;
    foe(&mut g, Family::Vampire, START + Vec2::Y);
    wait(&mut g, 2.);
    assert_eq!(g.phase, Phase::Fallen);
    assert_eq!(g.hero.hp, 0.);
    assert_eq!(g.cleared, 0);
}

#[test]
fn both_must_wait_and_both_must_be_safe_to_accelerate() {
    let mut g = run();
    g.add_partner(Calling::Scholar, Patron::Hearth);
    g.ring();
    wait(&mut g, 6.);
    let waiting = Control {
        hasten: true,
        ..default()
    };
    g.advance_pair(0.1, waiting, default());
    assert!(!g.hastening);
    let t = g.time;
    g.advance_pair(0.1, waiting, waiting);
    assert!(g.hastening && (g.time - t - 0.5).abs() < 0.001);
    g.partners[0].hero.p = g.enemies[0].p + Vec2::X * 20.;
    g.advance_pair(0.1, waiting, waiting);
    assert!(!g.hastening);
}

#[test]
fn shared_loot_reports_duplicates_per_keeper() {
    let mut g = run();
    g.add_partner(Calling::Scholar, Patron::Hearth);
    let drop = Drop {
        p: START,
        age: 0.,
        gold: 1,
        salvage: 0,
        item: Some(Item::Sword),
        id: 77,
    };
    g.collect(drop);
    assert!(g.notice.contains("scrapped"));
    assert!(g.partners[0].notice.contains(Item::Sword.name()));
    g.loot.push(Drop {
        item: Some(Item::Wand),
        ..drop
    });
    g.restore();
    assert!(g.notice.contains(Item::Wand.name()));
    assert!(g.partners[0].notice.contains("salvage"));
}

#[test]
fn waiting_accelerates_only_the_distant_march() {
    let mut g = run();
    g.ring();
    assert!(!g.advance_frame(0.1, default(), true));
    wait(&mut g, 6.);
    assert!(g.advance_frame(0.1, default(), true));
    assert!(!g.advance_frame(
        0.1,
        Control {
            attack: true,
            ..default()
        },
        true
    ));
    assert!(!g.advance_frame(
        0.1,
        Control {
            movement: Vec2::X,
            ..default()
        },
        true
    ));
    for _ in 0..100 {
        if !g.advance_frame(0.1, default(), true) {
            break;
        }
    }
    let d = g.enemies[0].p.distance(g.hero.p);
    assert!((21. ..=23.).contains(&d), "{d}");
    assert!(!g.advance_frame(0.1, default(), true));
}

#[test]
fn worship_changes_the_prayer_and_gate_repairs_need_a_siege() {
    for patron in Patron::ALL {
        let mut g = Game::new(5, Calling::Apothecary, patron);
        let p = START + Vec2::X * 4.;
        foe(&mut g, Family::Troll, p);
        g.kit.points = 2;
        assert!(g.kit.learn(Skill::Devotion));
        assert!(g.kit.learn(Skill::Devotion));
        g.gate -= 17.;
        g.hero.hp -= 45.;
        let pray = Control {
            spells: [false, true, false, false, false],
            ..default()
        };
        g.step(0.01, pray);
        assert_eq!(g.gate, MAX_GATE - 17.);
        assert!((g.hero.hp - (g.kit.max_hp() - 17.)).abs() < 0.1);
        match patron {
            Patron::Hearth => assert!(g.in_zone(Zone::Shelter, START)),
            Patron::Ferry => assert!(g.enemies[0].p.distance(START) < 1.),
            Patron::Storm => assert!(g.enemies[0].p.distance(START) > 6.),
        }
        g.hero.spells = [0.; 12];
        g.phase(Phase::Siege);
        g.step(0.01, pray);
        assert_eq!(g.gate, MAX_GATE - 5.);
    }
}

#[test]
fn boss_loot_and_broods_stay_on_the_correct_wave() {
    let mut g = run();
    g.phase(Phase::Siege);
    g.incoming = g.roster.len();
    foe(&mut g, Family::Spider, START);
    g.enemies[0].hp = 0.;
    g.enemies[0].alt = true;
    g.enemies[0].road = 3;
    g.step(0.01, default());
    assert_eq!(g.phase, Phase::Siege);
    assert_eq!(g.on_road(3), 2);
    assert_eq!(g.on_road(0), 0);
    for e in &mut g.enemies {
        e.hp = 0.;
    }
    foe(&mut g, Family::Dragon, START);
    let dragon = g.enemies.last_mut().unwrap();
    dragon.hp = 0.;
    dragon.boss = true;
    g.step(0.01, default());
    assert_eq!(g.phase, Phase::Restore);
    assert_eq!(g.kills, 4);
    assert!(
        Item::SPECIALS
            .iter()
            .any(|&item| g.kit.owns(item) && g.notice.contains(item.name()))
    );
}

#[test]
fn flying_siege_attacks_leave_a_melee_window() {
    for family in [Family::Ghost, Family::Wyvern, Family::Dragon] {
        let mut g = run();
        g.hero.p = Vec2::splat(66.);
        foe(&mut g, family, Vec2::new(1., -10.));
        g.enemies[0].alt = true;
        let mut punishable = false;
        for _ in 0..60 * 12 {
            g.invaders(1. / 60.);
            let e = &g.enemies[0];
            if e.windup.is_some() {
                assert!(g.valley.walkable(e.p));
                assert!(g.valley.clear(e.p, GATE));
            }
            if e.hits > 0 && e.p.distance(GATE) < 3. && g.valley.clear(GATE, e.p) {
                punishable = true;
                break;
            }
        }
        assert!(punishable, "{family:?} at {:?}", g.enemies[0].p);
    }
}

#[test]
fn all_lanes_reach_the_gate_without_a_keeper() {
    for seed in 0..48 {
        let mut g = Game::new(seed, Calling::Veteran, Patron::Hearth);
        g.hero.p = Vec2::splat(200.);
        for road in 0..4 {
            let arrival = Arrival {
                road,
                family: Family::Goblin,
                alt: false,
                boss: false,
                at: 0.,
            };
            let enemy = Enemy::spawn(g.id(), &g.valley, 1, arrival);
            g.enemies.push(enemy);
        }
        for _ in 0..60 * 30 {
            g.invaders(1. / 30.);
            if g.enemies.iter().all(|e| e.hits > 0) {
                break;
            }
        }
        for e in g.enemies {
            assert!(
                e.hits > 0,
                "seed {seed} @ {:?}, route {:?} to {:?}, stuck {}",
                e.p,
                e.path,
                wall_target(e.road, e.id),
                e.stuck
            );
        }
    }
}

#[test]
fn recovery_only_refreshes_empty_chests_and_collects_loot_once() {
    let mut g = run();
    g.kit.gold = 0;
    g.interact(Interaction::Chest(0));
    let coins = g.kit.gold;
    let full = g.valley.chests[1];
    assert!(coins > 0);
    g.interact(Interaction::Chest(0));
    assert_eq!(g.kit.gold, coins);
    g.interact(Interaction::Pot(0));
    g.gate = MAX_GATE - 77.;
    g.ring();
    let step = g.voice().2;
    wait(&mut g, step + 0.5);
    assert_eq!(g.phase, Phase::Siege);
    g.incoming = g.roster.len();
    g.enemies[0].hp = 0.;
    wait(&mut g, 0.25);
    assert_eq!(g.phase, Phase::Restore);
    assert!(g.valley.chests[0].full);
    assert_eq!(g.valley.chests[1].roll, full.roll);
    assert!(!g.valley.pots[0].full);
    assert_eq!(g.kit.points, 3);
    assert_eq!(g.loot.len(), 0);
    assert!(g.kit.gold > coins + 13);
    let gold = g.kit.gold;
    wait(&mut g, 3.);
    assert_eq!(g.kit.gold, gold);
    assert_eq!(g.phase, Phase::Prepare);
    assert_eq!(g.gate, MAX_GATE - 77.);
}

#[test]
fn field_hazards_affect_both_sides_and_spare_the_bridge() {
    let mut g = run();
    let z = g.valley.bridges[2];
    let deck = Vec2::new(g.valley.river(z), z);
    let wet = deck + 3. * Vec2::Y;
    let hp = g.hero.hp;
    g.hero.p = deck;
    foe(&mut g, Family::Troll, wet);
    g.enemies[0].root = 3.;
    g.conduct(wet);
    wait(&mut g, 0.42);
    assert_eq!(g.enemies[0].hp, g.enemies[0].max_hp);
    wait(&mut g, 0.22);
    assert_eq!(g.hero.hp, hp);
    assert!(g.enemies[0].hp < g.enemies[0].max_hp);
    g.hero.p = wet;
    wait(&mut g, 0.48);
    assert!(g.hero.hp < hp);
    let tree = g
        .valley
        .trees
        .iter()
        .find(|a| {
            g.valley
                .trees
                .iter()
                .any(|b| (2. ..3.2).contains(&a.p.distance(b.p)))
        })
        .unwrap()
        .p;
    g.ignite(tree, 1., 3.);
    assert_eq!(g.valley.trees.iter().filter(|t| t.fire > 0.).count(), 1);
    wait(&mut g, 2.35);
    assert!(g.valley.trees.iter().filter(|t| t.fire > 0.).count() >= 2);
    wait(&mut g, 4.);
    assert!(g.valley.trees.iter().any(|t| t.fire < 0.));
}
#[test]
fn fixed_equipment_transactions_validate_before_charging() {
    let mut g = run();
    let k = &mut g.kit;
    k.gold = 99;
    assert!(k.buy(Item::Tidefork, &mut g.gate, MAX_GATE).is_err());
    assert!(k.buy(Item::Repair, &mut g.gate, MAX_GATE).is_err());
    assert_eq!(k.gold, 99);
    k.buy(Item::Mail, &mut g.gate, MAX_GATE).unwrap();
    assert_eq!(k.armour, Item::Mail);
    assert!(!k.sell(Item::Mail));
    assert!(k.sell(Item::Jack));
    assert!(k.undo());
    assert_eq!(k.gold, 57);
    k.points = 5;
    for _ in 0..3 {
        assert!(k.learn(Skill::Enchanting));
    }
    assert!(!k.learn(Skill::Enchanting));
    k.bind(Action::first(Skill::Enchanting), 0);
    assert_eq!(
        k.slots,
        [
            Some(Action::first(Skill::Enchanting)),
            Some(Action::first(Skill::Defence)),
            Some(Action::second(Skill::Melee)),
            Some(Action::first(Skill::Melee)),
            Some(Action::second(Skill::Enchanting))
        ]
    );
    k.salvage = 12;
    k.buy(Item::Ember, &mut g.gate, MAX_GATE).unwrap();
    assert_eq!(k.rune(), Some(Item::Ember));
    assert!(k.sell(Item::Salvage));
    assert!(k.undo());
    assert_eq!(k.salvage, 6);
    k.buy(Item::Hammer, &mut g.gate, MAX_GATE).unwrap();
    assert_eq!(k.rune(), None);
    assert!(k.sell(Item::Sword));
    assert!(k.undo());
    assert!(k.equip(Item::Sword));
    assert_eq!(k.rune(), Some(Item::Ember));
}

#[test]
fn named_items_change_combat() {
    let mut g = run();
    g.kit.weapon = Item::Cinderheart;
    let attack = Control {
        attack: true,
        aim: START + Vec2::Y * 6.,
        ..default()
    };
    g.step(0.01, attack);
    wait(&mut g, 0.82);
    assert!(g.fields.is_empty());
    g.step(0.01, attack);
    assert!(g.in_zone(Zone::Fire, START + Vec2::Y * 5.));
    g.kit.shield = Some(Item::Pilgrim);
    foe(&mut g, Family::Troll, START + Vec2::X * 4.);
    g.step(
        0.01,
        Control {
            guard: true,
            aim: START + Vec2::X,
            ..default()
        },
    );
    g.hurt(28., Some(START + Vec2::X));
    assert_eq!(g.hero.hp, g.kit.max_hp());
    assert!(g.enemies[0].stun > 0.);
    let mut g = run();
    g.kit.weapon = Item::Moonspool;
    g.hero.combo = 2;
    foe(&mut g, Family::Troll, START + Vec2::Y * 5.);
    g.step(0.01, attack);
    wait(&mut g, 0.2);
    assert!(g.enemies[0].root > 1.);
    let mut g = run();
    g.kit.weapon = Item::Tidefork;
    let wet = Vec2::new(g.valley.river(0.), 0.);
    g.hero.p = wet - Vec2::X * 6.;
    foe(&mut g, Family::Troll, wet);
    g.step(0.01, Control { aim: wet, ..attack });
    assert!(g.enemies[0].p.x >= wet.x - 0.1);
    wait(&mut g, 0.18);
    assert!(!g.tethers.is_empty());
    wait(&mut g, 0.28);
    assert!(g.enemies[0].p.x < wet.x - 3.);
    assert!(g.fields.iter().any(|f| f.zone == Zone::Shock));
    wait(&mut g, 0.48);
    assert!(g.tethers.is_empty());
}

#[test]
fn arrows_hit_once_and_bolts_splash_near_the_first_contact() {
    let mut g = run();
    g.valley.pots.clear();
    let end = START + Vec2::Y * 10.;
    for d in [6., 2., 3.55] {
        foe(&mut g, Family::Goblin, START + Vec2::Y * d);
        g.enemies.last_mut().unwrap().hp = 100.;
    }
    g.launch(START, end, Shot::Arrow(11., true), 38.);
    assert_eq!(g.missiles[0].stop, 1.);
    g.projectiles(0.34);
    assert_eq!(
        g.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
        [100., 89., 100.]
    );
    assert_eq!(g.enemies[1].root, 2.);
    assert!(g.shafts.is_empty());
    g.launch(START, end, Shot::Bolt(Item::Wand, 5.), 30.);
    for _ in 0..60 {
        g.projectiles(0.01);
    }
    assert_eq!(
        g.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
        [100., 84., 96.8]
    );
    assert!(g.missiles.is_empty());
}

#[test]
fn siege_arrows_damage_the_site_without_floating_at_the_approach() {
    let mut g = run();
    for side in 0..4 {
        let p = wall(side);
        let start = p + (p - vec2(0., -7.)).normalize() * 5.;
        g.hero.p = START + vec2(6., 5.);
        for intact in [true, false] {
            g.fort.walls[side] = if intact { WALL_HP } else { 0. };
            let keep = g.gate;
            g.launch(
                start,
                p,
                Shot::Enemy(Strike::Arrow, 8., Some(Site::Wall(side))),
                32.,
            );
            g.projectiles(1.);
            if intact {
                assert_eq!(g.fort.walls[side], WALL_HP - 8.);
            } else {
                assert!(g.gate < keep);
            }
            assert!(g.shafts.is_empty(), "arrow floats at {p:?}");
        }
    }
}

#[test]
fn retort_warning_predicts_the_intercepted_landing() {
    for aim in [START - Vec2::Y * 12., START + Vec2::Y * 7.] {
        let mut g = Game::new(1813, Calling::Apothecary, Patron::Hearth);
        let mut c = Control {
            aim,
            power: true,
            ..default()
        };
        for _ in 0..60 {
            g.step(1. / 60., c);
        }
        let mark = g.hero.charge_end;
        c.power = false;
        g.step(1. / 60., c);
        let flask = g.missiles[0];
        assert_eq!(flask.stop < 1., aim.y < 0.);
        assert!(
            mark.distance(flask.at(flask.stop).xz()) < 0.001,
            "mark {mark:?}, landing {:?}",
            flask.at(flask.stop)
        );
    }
}

#[test]
fn missiles_obey_cover_and_arrows_expire_where_they_landed() {
    let mut g = run();
    g.valley.pots.clear();
    let target = START - Vec2::Y * 13.;
    g.launch(START, target, Shot::Arrow(41., false), 38.);
    let arrow = g.missiles[0];
    assert!((0.2..0.8).contains(&arrow.stop));
    let contact = arrow.at(arrow.stop);
    assert!(!g.valley.walkable(contact.xz()));
    foe(&mut g, Family::Goblin, target);
    let before = g.enemies[0].hp;
    g.projectiles(1.);
    assert_eq!(g.enemies[0].hp, before);
    assert_eq!(g.shafts[0].tip, contact);
    assert!(g.shafts[0].axis.is_normalized());
    g.projectiles(6.);
    assert!(g.shafts.is_empty());
    g.launch(START, START + Vec2::Y * 7., Shot::Glass(30.), 16.);
    let flask = g.missiles[0];
    assert_eq!(flask.stop, 1.);
    assert!(flask.at(0.5).y > flask.y0 + 0.5);
    assert!(flask.at(1.).y < flask.y0);
    g.projectiles(flask.duration * 0.6);
    assert_eq!(g.missiles.len(), 1);
    g.projectiles(flask.duration * 0.41);
    assert!(g.missiles.is_empty());
}

#[test]
fn a_moving_keeper_can_intercept_or_vault_an_arrow() {
    for vault in [false, true] {
        let mut g = run();
        g.add_partner(Calling::Scholar, Patron::Hearth);
        g.hero.p = START - Vec2::X * 2.;
        let p = START + Vec2::Y * 2.;
        let ally = &mut g.partners[0];
        let hp = ally.hero.hp;
        ally.hero.p = p + Vec2::X * 1.6;
        g.launch(
            START,
            p + Vec2::Y * 5.,
            Shot::Enemy(Strike::Arrow, 41., None),
            16.,
        );
        g.projectiles(0.025);
        assert_eq!(g.missiles.len(), 1);
        let ally = &mut g.partners[0];
        ally.hero.p = p;
        if vault {
            ally.hero.vault = VAULT_TIME / 2.;
        }
        g.projectiles(0.21);
        assert_eq!(!g.missiles.is_empty(), vault);
        assert_eq!(g.partners[0].hero.hp == hp, vault);
    }
}
