use super::*;

fn duel(distance: f32, worn: &[&str]) -> Server {
    let mut server = Server::sandbox(35);
    let (actors, play) = server.stage();
    for (i, a) in actors.iter_mut().enumerate().skip(1) {
        a.at = vec2(-18., 19. - i as f32 * 0.7);
    }
    actors[1].at = Vec2::X * distance;
    actors[1].dir = Vec2::NEG_X;
    play.fighters[1].gear = Gear::default();
    play.items.clear();
    for id in worn {
        server.equip(0, id);
    }
    server
}

fn play(s: &Server) -> &Play {
    s.state.play.as_ref().unwrap()
}
fn f(s: &Server, id: usize) -> &Fighter {
    &play(s).fighters[id]
}
fn hp(s: &Server, id: usize) -> f32 {
    s.state.actors[id].hp
}
fn go(s: &mut Server, pad: Pad, ticks: usize) {
    for _ in 0..ticks {
        s.play_step([pad, Pad::default()]);
    }
}
fn aim() -> Pad {
    Pad {
        aim: Vec2::X * 6.,
        ground: Vec2::X * 6.,
        ..Default::default()
    }
}
fn attack(a: Action) -> Pad {
    Pad {
        action: Some(a),
        ..aim()
    }
}
fn swing(s: &mut Server, a: Action) {
    go(s, attack(a), 1);
    go(s, aim(), 47);
}
fn poison(s: &mut Server, id: usize) {
    s.stage().1.fighters[id]
        .ails
        .give(Ail::Poison, Bout::new(300, 1 - id, Action::Knife, 2.));
}
fn dash(s: &mut Server) {
    go(
        s,
        Pad {
            sprint: true,
            ..aim()
        },
        1,
    );
    go(s, aim(), DASH_TICKS as usize);
}

#[test]
fn the_brood_staff_sends_just_two_helpers_after_a_foe() {
    for staff in ["E04", "E05"] {
        let mut s = duel(5., &[staff]);
        s.state.actors[2].at = Vec2::Y * 2.7;
        let friend = hp(&s, 2);
        let (me, ally) = (0, 2);
        for who in [me, ally] {
            s.stage().1.fighters[who].party = 1;
        }
        for _ in 0..3 {
            swing(&mut s, Action::Staff);
            assert_eq!(play(&s).summons.len(), if staff == "E05" { 2 } else { 0 });
        }
        go(&mut s, aim(), 120);
        assert_eq!(hp(&s, 2), friend);
        assert_eq!(hp(&s, 1) < 100., staff == "E05");
        s.state.actors[0].hp = 0.;
        go(&mut s, aim(), 1);
        assert!(play(&s).summons.is_empty());
    }
}

#[test]
fn thirst_heals_only_for_health_actually_lost() {
    for blade in ["A05", "A06"] {
        let mut s = duel(1.3, &[blade]);
        s.state.actors[0].hp = 40.;
        s.state.actors[1].hp = 8.;
        swing(&mut s, Action::Sword);
        assert_eq!(hp(&s, 1), 0.);
        assert_eq!(hp(&s, 0), if blade == "A06" { 42. } else { 40. });
    }
}

#[test]
fn ogres_slam_reaches_behind_and_in_front() {
    for maul in ["A07", "A08"] {
        let mut s = duel(1.2, &[maul]);
        s.state.actors[2].at = Vec2::NEG_X * 2.;
        swing(&mut s, Action::Axe);
        assert!(hp(&s, 1) < 100.);
        assert_eq!(hp(&s, 2) < 48., maul == "A07");
    }
}

#[test]
fn frost_counts_contacts_only_and_resets() {
    for maul in ["A07", "A08"] {
        let mut s = duel(7., &[maul]);
        swing(&mut s, Action::Axe);
        for i in 1..=4 {
            s.state.actors[1] = Actor::new(Vec2::X * 1.25, Vec2::NEG_X, Body::Person);
            swing(&mut s, Action::Axe);
            assert!(hp(&s, 1) < 100.);
            assert_eq!(f(&s, 1).frozen > 0., i == 3 && maul == "A08");
            go(&mut s, aim(), 80);
        }
    }
}

#[test]
fn packfang_requires_a_near_living_party_member() {
    for knife in ["B05", "B06"] {
        let hit = |party, far, health| {
            let mut s = duel(1., &[knife]);
            s.stage().1.fighters[0].party = 2;
            s.stage().1.fighters[2].party = party;
            s.state.actors[2].at = Vec2::Y * far;
            s.state.actors[2].hp = health;
            swing(&mut s, Action::Knife);
            100. - hp(&s, 1)
        };
        let base = hit(0, 4., 100.);
        assert!(base > 0.);
        assert_eq!(hit(2, 4., 100.) > base, knife == "B06");
        assert_eq!(base, hit(2, 12., 100.));
        assert_eq!(base, hit(2, 4., 0.));
    }
}

#[test]
fn stinger_poisons_with_the_actual_hand_and_owner() {
    for knife in ["B05", "B07"] {
        let mut s = duel(1., &["B01", knife]);
        go(
            &mut s,
            Pad {
                off: true,
                ..attack(Action::Knife)
            },
            1,
        );
        go(&mut s, aim(), 22);
        let bite = f(&s, 1).ails.get(Ail::Poison);
        assert_eq!(
            bite.map(|b| (b.by, b.with)),
            (knife == "B07").then_some((0, Action::Knife))
        );
        let before = hp(&s, 1);
        go(&mut s, aim(), 30);
        assert_eq!(hp(&s, 1) < before, knife == "B07");
    }
}

#[test]
fn marrow_passes_exactly_one_body() {
    for bow in ["C03", "C04"] {
        let mut s = duel(3., &[bow, "D01"]);
        for j in 2..=3 {
            s.state.actors[j].at = Vec2::X * (j as f32 * 2. + 1.);
            s.state.actors[j].hp = 100.;
        }
        go(&mut s, attack(Action::Bow), 60);
        go(&mut s, aim(), 60);
        assert!(hp(&s, 1) < 100.);
        assert_eq!(hp(&s, 2) < 100., bow == "C04");
        assert_eq!(hp(&s, 3), 100.);
    }
}

#[test]
fn unicorn_strengthens_both_kinds_of_heal_and_cures() {
    for own in [true, false] {
        let heal = |wand| {
            let mut s = duel(4., &[wand]);
            let id = usize::from(!own);
            s.state.actors[id].hp = 25.;
            poison(&mut s, id);
            if own {
                go(
                    &mut s,
                    Pad {
                        own: Some(4),
                        ..aim()
                    },
                    1,
                );
            } else {
                go(&mut s, attack(Action::Cast(Link)), 25);
            }
            assert_eq!(f(&s, id).ails.has(Ail::Poison), wand == "F03");
            hp(&s, id)
        };
        let normal = heal("F03");
        assert!(normal > 25. && heal("F04") > normal);
    }
}

#[test]
fn reflection_requires_a_block_and_does_not_recurse() {
    for shield in ["H02", "H06"] {
        for a in [Action::Sword, Action::Bow, Action::Cast(Orb)] {
            let mut s = if a == Action::Bow {
                duel(5., &["C01", "D01"])
            } else {
                duel(1.4, &["A01"])
            };
            s.equip(1, shield);
            let guard = Pad {
                aim: Vec2::NEG_X,
                ..attack(Action::Block)
            };
            for t in 0..90 {
                let strikes = (7..if a == Action::Bow { 50 } else { 10 }).contains(&t);
                s.play_step([if strikes { attack(a) } else { aim() }, guard]);
            }
            assert_eq!(hp(&s, 0) < 100., shield == "H06", "{a:?}");
            if a != Action::Cast(Orb) {
                assert_eq!(hp(&s, 1), 100.)
            }
        }
    }
}

#[test]
fn bearskin_stops_push_but_not_damage() {
    for cape in ["O01", "O05"] {
        let mut s = duel(1.3, &["A01"]);
        s.equip(1, cape);
        swing(&mut s, Action::Sword);
        assert!(hp(&s, 1) < 100.);
        assert_eq!(s.state.actors[1].at.x > 1.3, cape == "O01");
    }
}

fn roll() -> Pad {
    Pad {
        roll: true,
        movement: Vec2::X,
        ..aim()
    }
}

#[test]
fn shroud_roll_and_bats_pass_people_but_not_trees() {
    for cape in ["O01", "O06", "O07"] {
        for tree in [false, true] {
            let mut s = duel(1.5, &[cape]);
            if tree {
                s.state.actors[1].kind = Body::Post;
            }
            go(&mut s, roll(), 1);
            go(&mut s, aim(), 24);
            assert_eq!(s.state.actors[0].at.x > 2., cape != "O01" && !tree);
        }
    }
}

#[cfg(feature = "native")]
#[test]
fn counts_cape_replaces_every_roll_frame_with_flying_bats() {
    use crate::dress::Shape;
    assert!(!Beast::bat_look().mesh.indices.is_empty());
    for cape in ["O06", "O07"] {
        let mut s = duel(9., &[cape]);
        let mut frame = crate::Frame::default();
        for tick in 1..=ROLL_TICKS + 1 {
            go(&mut s, if tick == 1 { roll() } else { aim() }, 1);
            frame.cam.update(LIVE, &s.state);
            frame.paint(&s.state);
            let figs = &frame.figures;
            let mine = figs
                .draws
                .iter()
                .filter(|d| figs.owners.get(d.owner as usize) == Some(&0));
            let bats = tick <= ROLL_TICKS && cape == "O07";
            assert_eq!(
                mine.clone().filter(|d| d.shape == Shape::Bat).count(),
                if bats { 7 } else { 0 }
            );
            assert_eq!(mine.filter(|d| d.shape != Shape::Bat).count() > 0, !bats);
        }
    }
}

#[test]
fn owl_eye_reveals_sand_only_nearby_on_this_floor() {
    let mut marks = Vec::new();
    for hood in ["J01", "J08"] {
        let mut s = duel(3., &[hood]);
        let check = |x, h| f(&s, 0).reveals(&s.state.actors[0], Vec2::X * x, h, None);
        assert_eq!(check(4., 0.), hood == "J08");
        assert!(!check(8., 0.) && !check(3., 4.));
        s.loose(Beast::Scorpion, &[1]);
        s.stage().1.fighters[1].beast.as_mut().unwrap().place = beasts::Place::Sand;
        let mut frame = crate::Frame::default();
        frame.cam.update(LIVE, &s.state);
        frame.paint(&s.state);
        marks.push(frame.fx.len());
    }
    assert!(marks[1] > marks[0]);
}

#[test]
fn bull_requires_an_actual_sprint() {
    for helm in ["J01", "J09"] {
        for sprint in [true, false] {
            let mut s = duel(3., &[helm]);
            go(
                &mut s,
                Pad {
                    sprint,
                    movement: Vec2::X,
                    ..aim()
                },
                55,
            );
            assert_eq!(hp(&s, 1) < 100., sprint && helm == "J09");
        }
    }
}

#[test]
fn croc_hide_keeps_walking_speed_in_the_pond() {
    for chest in ["K01", "K08"] {
        let mut s = duel(8., &[chest]);
        s.state.actors[0].at = land::POND;
        s.stage().1.fighters[0].depth = 2.;
        go(
            &mut s,
            Pad {
                movement: Vec2::X,
                ..aim()
            },
            18,
        );
        assert_eq!(s.state.actors[0].speed > 0.99, chest == "K08");
    }
}

#[test]
fn scales_halve_fire_not_other_spells() {
    for spell in [Spark, Orb, Fire, Breath] {
        let damage = |chest| {
            let mut s = duel(4., &[]);
            s.equip(1, chest);
            go(&mut s, attack(Action::Cast(spell)), 45);
            100. - hp(&s, 1)
        };
        let plain = damage("K01");
        assert!(plain > 0.);
        assert!((damage("K09") - plain * if spell == Orb { 1. } else { 0.5 }).abs() < 0.01);
    }
}

#[test]
fn silk_stops_web_and_poison_but_not_a_grip() {
    for chest in ["K01", "K10"] {
        let mut s = duel(3., &["P09"]);
        s.equip(1, chest);
        poison(&mut s, 1);
        go(
            &mut s,
            Pad {
                ring: Some(0),
                ..aim()
            },
            35,
        );
        assert_eq!(f(&s, 1).ails.has(Ail::Hold), chest == "K01");
        assert_eq!(hp(&s, 1) < 100., chest == "K01");
        s.stage().1.fighters[1].ails.give(
            Ail::Hold,
            Bout::new(300, 0, Action::Natural(Natural::Bite), 0.),
        );
        go(&mut s, aim(), 1);
        assert!(f(&s, 1).ails.has(Ail::Hold));
    }
}

#[test]
fn gravedigger_rises_once_even_after_reequipping() {
    for gloves in ["N01", "N04"] {
        let mut s = duel(4., &[gloves]);
        s.stage().1.fighters[0].led = true;
        for attempt in 0..2 {
            s.state.actors[0].hp = 0.;
            go(&mut s, aim(), 64);
            let rose = gloves == "N04" && attempt == 0;
            assert_eq!(hp(&s, 0) > 0., rose);
            assert_eq!(f(&s, 0).ghost.is_none(), rose);
            s.equip(0, "N01");
            s.equip(0, gloves);
        }
    }
}

#[test]
fn burglar_shortens_a_wild_wolfs_notice_distance() {
    for boots in ["M01", "M06"] {
        let mut s = duel(10., &[boots]);
        s.loose(Beast::Wolf, &[1]);
        go(&mut s, aim(), 36);
        assert_eq!(
            f(&s, 1).beast.as_ref().unwrap().doing == beasts::Doing::Fighting,
            boots == "M01"
        );
    }
}

#[test]
fn a_ledge_needs_the_boots_and_a_live_rock_at_the_right_height() {
    let mut s = duel(0.55, &["M07"]);
    let [p, rock, ..] = s.state.actors.as_mut_slice() else {
        unreachable!()
    };
    rock.kind = Body::Rock;
    let f = &s.state.play.as_ref().unwrap().fighters[0];
    for base in [0., -3.] {
        rock.lift = base;
        p.lift = base + LEDGE;
        assert!(f.on_ledge(p, &[*rock], None));
        assert!(!f.on_ledge(p, &[], None));
        assert!(!f.on_ledge(p, &[Actor { hp: 0., ..*rock }], None));
        assert!(!f.on_ledge(
            p,
            &[Actor {
                at: p.at + Vec2::Y * 3.,
                ..*rock
            }],
            None
        ));
        assert!(!Fighter::default().on_ledge(p, &[*rock], None));
        p.lift += 0.01;
        assert!(!f.on_ledge(p, &[*rock], None));
    }
}

#[test]
fn ibex_climbs_rock_but_not_a_post() {
    for boots in ["M01", "M07"] {
        for kind in [Body::Rock, Body::Post] {
            let mut s = duel(2., &[boots]);
            s.state.actors[1].kind = kind;
            go(
                &mut s,
                Pad {
                    movement: Vec2::X,
                    ..aim()
                },
                30,
            );
            assert_eq!(
                s.state.actors[0].lift > 1.,
                boots == "M07" && kind == Body::Rock
            );
        }
    }
}

#[test]
fn widow_uses_only_its_button_and_obeys_rest() {
    for ring in ["P01", "P09"] {
        let mut s = duel(3., &["P02", ring]);
        go(
            &mut s,
            Pad {
                ring: Some(0),
                ..aim()
            },
            1,
        );
        assert!(play(&s).webs.is_empty());
        go(
            &mut s,
            Pad {
                ring: Some(1),
                ..aim()
            },
            30,
        );
        assert_eq!(
            f(&s, 1).ails.get(Ail::Hold).map(|b| b.by),
            (ring == "P09").then_some(0)
        );
        assert!(play(&s).webs.is_empty());
        assert_eq!(f(&s, 0).ring_cooldown(1).is_some(), ring == "P09");
    }
}

#[test]
fn moonclaw_lands_on_the_last_dash_tick() {
    for ring in ["P01", "P10"] {
        let mut s = duel(2.5, &[ring]);
        go(
            &mut s,
            Pad {
                sprint: true,
                ..aim()
            },
            1,
        );
        go(&mut s, aim(), DASH_TICKS as usize - 1);
        assert_eq!(hp(&s, 1), 100.);
        go(&mut s, aim(), 1);
        assert_eq!(hp(&s, 1) < 100., ring == "P10");
    }
}

#[test]
fn cinder_burns_a_follower_only_while_the_fire_lasts() {
    for ring in ["P01", "P11"] {
        let mut s = duel(8., &[ring]);
        dash(&mut s);
        s.state.actors[1].at = Vec2::ZERO;
        go(&mut s, aim(), 20);
        assert_eq!(hp(&s, 1) < 100., ring == "P11");
        assert_eq!(hp(&s, 0), 100.);
        go(&mut s, aim(), 100);
        assert!(play(&s).embers.is_empty());
    }
}

#[test]
fn blood_returns_stamina_only_on_damage_and_never_above_cap() {
    for ring in ["P01", "P12"] {
        let mut s = duel(1.2, &["A01", ring]);
        let cap = play(&s).balance.stamina.all;
        s.stage().1.fighters[0].winded = 5.;
        s.stage().1.fighters[0].stamina = cap - 1.;
        swing(&mut s, Action::Sword);
        assert_eq!(f(&s, 0).stamina, if ring == "P12" { cap } else { cap - 1. });
    }
}

#[test]
fn magpie_marks_distant_loose_items_only_on_the_same_floor() {
    for charm in ["Q01", "Q09"] {
        let mut s = duel(4., &[charm]);
        for (x, lift) in [(1., 0.), (24., 0.), (15., 4.), (60., 0.)] {
            s.stage().1.items.push(Loose {
                at: Vec2::X * x,
                lift,
                thing: items::Thing::new(0),
            });
        }
        assert_eq!(
            s.state.item_marks(0, 44.).count(),
            if charm == "Q09" { 2 } else { 1 }
        );
    }
}

#[test]
fn troll_heart_restores_only_living_unburned_health() {
    for charm in ["Q01", "Q10"] {
        let mut s = duel(4., &[charm]);
        s.state.actors[0].hp = 99.;
        s.state.actors[0].heat = 1.5;
        go(&mut s, aim(), 60);
        assert_eq!(hp(&s, 0), 99.);
        go(&mut s, aim(), 60);
        assert_eq!(hp(&s, 0), if charm == "Q10" { 100. } else { 99. });
        s.state.actors[0].hp = 0.;
        go(&mut s, aim(), 60);
        assert_eq!(hp(&s, 0), 0.);
    }
}

#[test]
fn a_meal_halves_own_healing_and_a_link_from_another_character() {
    for own in [true, false] {
        let heal = |fed| {
            let mut s = duel(4., &["F03"]);
            let id = usize::from(!own);
            s.state.actors[id].hp = 25.;
            if fed {
                s.stage().1.fighters[id].meal = crate::sim::food::Meal {
                    peak: 10,
                    left: 1000,
                };
            }
            if own {
                go(
                    &mut s,
                    Pad {
                        own: Some(4),
                        ..aim()
                    },
                    1,
                );
            } else {
                go(&mut s, attack(Action::Cast(Link)), 25);
            }
            hp(&s, id) - 25.
        };
        let normal = heal(false);
        assert!(normal > 0. && (heal(true) * 2. - normal).abs() < 0.001);
    }
}

#[test]
fn a_meal_halves_thirst_leech_and_troll_heart_regeneration() {
    let mut s = duel(1.3, &["A06"]);
    s.state.actors[0].hp = 40.;
    s.state.actors[1].hp = 8.;
    s.stage().1.fighters[0].meal = crate::sim::food::Meal {
        peak: 10,
        left: 1000,
    };
    swing(&mut s, Action::Sword);
    assert_eq!(hp(&s, 0), 41.);
    let mut s = duel(4., &["Q10"]);
    s.state.actors[0].hp = 40.;
    s.stage().1.fighters[0].meal = crate::sim::food::Meal {
        peak: 10,
        left: 1000,
    };
    go(&mut s, aim(), 60);
    assert_eq!(hp(&s, 0), 41.);
}
