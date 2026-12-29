//! The real humans and items: loading, placement on the body, and what the game asks for.
mod fixed;
use bellward_effects::{
    Frame,
    dress::{NOBODY, Shape, back_state, hold, regions, worn_state},
    loose,
    models::{BONES, Region, Stance, Wear, models, skin},
    sim::{
        Action, Fighter, LIVE, Pad, Server, Spell,
        items::{self, Gear, ITEMS, Kind, Slot},
    },
};
use glam::{Mat4, Vec3};
use serde_json::Value;
use std::collections::BTreeSet;

fn number(v: &Value) -> f32 {
    v.as_f64().unwrap() as f32
}
fn index(id: &str) -> usize {
    usize::from(items::index(id).unwrap())
}

#[test]
fn every_model_loads_whole() {
    let all = models();
    // Six for players and the goblin smith.
    assert_eq!((all.humans.len(), all.items.len()), (7, ITEMS.len()));
    let mut triangles = 0;
    for (item, model) in ITEMS.iter().zip(&all.items) {
        for mesh in model.meshes.iter().chain([&model.under]) {
            triangles += mesh.indices.len() / 3;
            let count = mesh.corners.len();
            assert!(mesh.indices.iter().all(|&i| (i as usize) < count));
            for c in &mesh.corners {
                assert!(
                    (c.weights.iter().sum::<f32>() - 1.).abs() < 1e-3,
                    "{}",
                    item.id
                );
                let used = (0..4).filter(|&k| c.weights[k] > 0.);
                for k in used {
                    assert!(usize::from(c.slots[k]) < model.width, "{}", item.id);
                }
                assert!(
                    (Vec3::from(c.normal).length() - 1.).abs() < 0.01,
                    "{}",
                    item.id
                );
            }
        }
        assert!(!model.meshes[0].indices.is_empty(), "{}", item.id);
        assert_eq!(model.string.is_some(), item.kind == Kind::Bow);
        let flexes = if item.kind == Kind::Boots { 7 } else { 1 };
        assert_eq!(model.meshes.len(), flexes, "{}", item.id);
    }
    assert!(triangles > 147_594);
    for human in &all.humans {
        for (region, wear) in [
            (Region::Base, Wear::Loose),
            (Region::Torso, Wear::Fitted),
            (Region::Skirt, Wear::Tucked),
        ] {
            assert!(!human.regions[&(region, wear)].indices.is_empty());
        }
    }
    // Plate ends under gloves and boots are apart, so that they can be hidden.
    for id in ["K03", "K09", "L03"] {
        assert!(!all.items[index(id)].under.indices.is_empty());
    }
}

#[test]
fn rare_attachments_follow_their_joints_on_all_six_humans() {
    let all = models();
    for id in ["A07", "A08"] {
        assert!(all.aim(index(id), "").unwrap().reach.is_some());
        assert!(all.aim(index(id), "strike").unwrap().bit);
        for states in &all.items[index(id)].fits {
            for state in ["", "strike"] {
                assert!(states[state].grip.is_some());
            }
        }
    }
    for h in 0..6 {
        let bones = |id: &str| {
            all.items[index(id)].fits[h][""].copies[0]
                .iter()
                .map(|f| f.bone)
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(bones("J08"), bones("J07"));
        assert_eq!(bones("J09"), bones("J02"));
        assert_eq!(bones("K08"), bones("K07"));
        assert_eq!(bones("K09"), bones("K04"));
        assert_eq!(bones("K10").difference(&bones("K06")).count(), 2);
        for id in ["O05", "O06", "O07"] {
            assert_eq!(bones(id), bones("O01"));
        }
    }
}

/// Everything in the catalog that a character can put on or hold, and a gear set for each worn combination.
fn outfits() -> Vec<Gear> {
    (0..64)
        .map(|bits: u32| {
            let mut g = Gear::default();
            for (n, id) in ["J03", "K03", "L03", "M04", "N02", "O03"]
                .into_iter()
                .enumerate()
            {
                if bits >> n & 1 == 1 {
                    g.equip(items::index(id).unwrap());
                }
            }
            g
        })
        .collect()
}

#[test]
fn every_item_has_a_place_for_every_state_the_game_asks_for() {
    let all = models();
    let actions = [
        None,
        Some(Action::Sword),
        Some(Action::Knife),
        Some(Action::Axe),
        Some(Action::Pick),
        Some(Action::Punch),
        Some(Action::Staff),
        Some(Action::Wand),
        Some(Action::Bow),
        Some(Action::Block),
        Some(Action::Cast(Spell::Beam)),
        Some(Action::Cast(Spell::Spark)),
    ];
    let mut asked = 0;
    for (i, item) in ITEMS.iter().enumerate() {
        let mut states = BTreeSet::new();
        for g in outfits() {
            let slots: &[usize] = match item.slot {
                Slot::Head => &[items::HEAD],
                Slot::Chest => &[items::CHEST],
                Slot::Legs => &[items::LEGS],
                Slot::Feet => &[items::FEET],
                Slot::Hands => &[items::HANDS],
                Slot::Cape => &[items::CAPE],
                Slot::Necklace => &[items::NECKLACE],
                Slot::Ring => &items::RINGS,
                Slot::Ammo => &[items::AMMO],
                _ => &[],
            };
            states.extend(slots.iter().map(|&s| worn_state(s, &g).unwrap()));
            if item.kind == Kind::Arrow {
                states.insert("nocked");
            }
            let sides: &[usize] = match item.slot {
                Slot::Main => &[1],
                Slot::Off => &[0],
                Slot::Either => &[0, 1],
                Slot::Both if item.kind == Kind::Bow => &[0],
                Slot::Both => &[1],
                _ => &[],
            };
            for &side in sides {
                states.extend(back_state(item.kind, side == 0, &g));
                for action in actions {
                    for (age, off, depth) in [
                        (5, false, 0.),
                        (5, true, 0.),
                        (18, false, 0.),
                        (5, false, 1.4),
                    ] {
                        let mut f = Fighter::default();
                        f.gear = g.clone();
                        f.depth = depth;
                        f.gesture.action = action;
                        f.gesture.age = age;
                        f.gesture.off = off;
                        let Some(how) = hold(item.kind, side, &f) else {
                            let cast = matches!(action, Some(Action::Cast(_)));
                            let hides = item.kind.small_tool() && (cast || depth > 1.);
                            let small = matches!(item.kind, Kind::Wand | Kind::Book);
                            assert!(hides || small && depth > 1., "{}", item.id);
                            continue;
                        };
                        states.insert(how.from);
                        // A block turns the plain carry.
                        states.extend(how.to.map(|(s, _)| s).filter(|s| *s != "block"));
                    }
                }
            }
        }
        assert_eq!(states.is_empty(), item.slot == Slot::Pack, "{}", item.id);
        for human in 0..6 {
            for state in &states {
                let pose = all.items[i].fits[human].get(*state);
                let pose = pose.unwrap_or_else(|| panic!("{} {human} {state:?}", item.id));
                assert!(!pose.copies.is_empty());
                let slots = all.items[i].slots.len();
                assert!(pose.copies.iter().all(|c| c.len() == slots));
                asked += 1;
            }
        }
    }
    assert!(asked > 1500, "{asked}");
}

#[test]
fn regions_follow_what_is_worn() {
    use Region::*;
    use Wear::*;
    for g in outfits() {
        let has = |slot: usize| g.worn[slot].is_some();
        let state = |r: Region| regions(&g).into_iter().find(|(q, _)| *q == r).unwrap().1;
        let fit = |on: bool| if on { Fitted } else { Loose };
        assert_eq!(state(Base), Loose);
        assert_eq!(state(Torso), fit(has(items::CHEST)));
        let skirt = match (has(items::LEGS), has(items::CHEST)) {
            (true, _) => Tucked,
            (_, chest) => fit(chest),
        };
        assert_eq!(state(Skirt), skirt);
        assert_eq!(state(Hands), fit(has(items::HANDS)));
        assert_eq!(state(Legs), fit(has(items::LEGS) || has(items::FEET)));
        assert_eq!(state(Feet), fit(has(items::FEET)));
        assert_eq!(state(Hair), fit(has(items::HEAD)));
        for human in &models().humans {
            assert!(regions(&g).iter().all(|r| human.regions.contains_key(r)));
        }
    }
    for (id, wear) in [
        ("J01", Loose),
        ("J06", Loose),
        ("J07", Fitted),
        ("J08", Fitted),
        ("J09", Fitted),
        ("J05", Fitted),
    ] {
        let mut g = Gear::default();
        g.equip(items::index(id).unwrap());
        assert_eq!(regions(&g)[6], (Hair, wear), "{id}");
    }
}

/// `tools/sample_placements.py` writes the samples with the fitting stage's own formula.
#[test]
fn placement_matches_the_python_formula() {
    let all = models();
    let data: Value = serde_json::from_str(include_str!("placement-samples.json")).unwrap();
    let bones = |human: usize, clip: &str| -> [Mat4; BONES] {
        let v = &data["bones"][format!("{human} {clip}")];
        let joint = |i: usize| Mat4::from_cols_array(&std::array::from_fn(|k| number(&v[i][k])));
        std::array::from_fn(|i| {
            if i < 30 {
                return joint(i);
            }
            let arm = [8, 14][i - 30];
            let rest = all.humans[human].rest[arm];
            let mut m = joint(2);
            let at = joint(arm).transform_point3(rest);
            m.w_axis = (at - m.transform_vector3(rest)).extend(1.);
            m
        })
    };
    let mut poses = BTreeSet::new();
    let mut worst = [0f32; 2];
    for (n, set) in ["samples", "aimed"].into_iter().enumerate() {
        let samples = data[set].as_array().unwrap();
        assert!(samples.len() > 500);
        for s in samples {
            let (id, state) = (s[0].as_str().unwrap(), s[2].as_str().unwrap());
            let human = s[1].as_u64().unwrap() as usize;
            let clip = s[3].as_str().unwrap();
            poses.insert(clip);
            let model = &all.items[index(id)];
            let bones = bones(human, clip);
            let fit = if model.fits[human].contains_key(state) {
                state
            } else {
                ""
            };
            let mut mats = model.place(human, fit, 0, &bones);
            if set == "aimed" {
                let pose = &model.fits[human][fit];
                let bone = pose.copies[0][0].bone;
                let palms = all.humans[human].palms;
                let stance = Stance {
                    forward: Vec3::Z,
                    out: if bone == 16 { Vec3::X } else { Vec3::NEG_X },
                    palms: [
                        bones[16].transform_point3(palms[0]),
                        bones[10].transform_point3(palms[1]),
                    ],
                    floor: 0.,
                };
                let grip = pose.grip.as_ref().unwrap();
                let turn = all
                    .aim(index(id), state)
                    .unwrap()
                    .turn(bones[bone], grip, &stance);
                mats.iter_mut().for_each(|m| m[0] = turn * m[0]);
            }
            let corner = &model.mesh(human).corners[s[4].as_u64().unwrap() as usize];
            let goal = Vec3::new(number(&s[5]), number(&s[6]), number(&s[7]));
            let off = skin(corner, &mats).distance(goal);
            assert!(
                off < 1e-4,
                "{id} {human} {state:?} {clip}: {} mm",
                off * 1000.
            );
            worst[n] = worst[n].max(off);
        }
    }
    assert_eq!(poses.len(), 2);
    println!(
        "largest difference: placed {:.4} mm, aimed {:.4} mm",
        worst[0] * 1e3,
        worst[1] * 1e3
    );
}

#[test]
fn ground_items_rest_on_the_grass_and_stay_apart() {
    for (i, item) in ITEMS.iter().enumerate() {
        let model = &models().items[i];
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for mats in loose::lying(i) {
            for c in &model.mesh(0).corners {
                let p = skin(c, mats);
                (low, high) = (low.min(p), high.max(p));
            }
        }
        assert!((-0.001..0.02).contains(&low.y), "{} {low}", item.id);
        // Everything lies around its own spot, so that the take prompt points at it.
        let middle = (low + high) * 0.5;
        assert!(
            middle.x.abs() < 0.06 && middle.z.abs() < 0.06,
            "{} {middle}",
            item.id
        );
        assert!(loose::ground_scale(item) <= 1.6);
    }
}

fn drawn(server: &Server, owner: u8) -> BTreeSet<Shape> {
    let mut frame = Frame::default();
    frame.cam.update(LIVE, server.snapshot());
    frame.paint(server.snapshot());
    let draws = frame.figures.draws.iter();
    draws
        .filter(|d| d.owner == owner)
        .map(|d| d.shape)
        .collect()
}
fn shows(set: &BTreeSet<Shape>, id: &str) -> bool {
    set.iter()
        .any(|s| matches!(s, Shape::Item { item, .. } if usize::from(*item) == index(id)))
}
#[test]
fn pickup_drop_and_swap_change_what_is_drawn() {
    let mut s = fixed::sandbox(35);
    let body = |wear| Shape::Body {
        human: 0,
        region: Region::Torso,
        wear,
    };
    let pad = Pad::default();
    assert!(drawn(&s, 0).contains(&body(Wear::Loose)));
    s.stand_on(items::index("K03").unwrap());
    assert!(shows(&drawn(&s, NOBODY), "K03"));
    s.play_step([
        Pad {
            pickup: true,
            ..pad
        },
        pad,
    ]);
    let me = drawn(&s, 0);
    assert!(shows(&me, "K03") && me.contains(&body(Wear::Fitted)));
    assert!(!me.contains(&body(Wear::Loose)) && !shows(&drawn(&s, NOBODY), "K03"));
    // Bare wrists show the ends of the plate. Gloves hide them.
    let under = Shape::Under {
        item: items::index("K03").unwrap(),
    };
    assert!(me.contains(&under));
    s.equip(0, "N02");
    assert!(!drawn(&s, 0).contains(&under));
    // Another cuirass takes its place, and the first one lies on the ground again.
    for _ in 0..40 {
        s.play_step([pad, pad]);
    }
    s.stand_on(items::index("K05").unwrap());
    s.play_step([
        Pad {
            pickup: true,
            ..pad
        },
        pad,
    ]);
    let me = drawn(&s, 0);
    assert!(shows(&me, "K05") && !shows(&me, "K03"));
    assert!(shows(&drawn(&s, NOBODY), "K03"));
    // Every slot shows at once.
    let kit = [
        "J03", "L03", "M04", "N02", "O03", "Q05", "P01", "P02", "A03", "H03", "D02",
    ];
    for id in kit {
        s.equip(0, id);
    }
    let me = drawn(&s, 0);
    assert!(kit.iter().all(|id| shows(&me, id)));
    s.play_step([Pad { drop: true, ..pad }, pad]);
    assert!(!shows(&drawn(&s, 0), "A03") && shows(&drawn(&s, NOBODY), "A03"));
}

#[test]
fn a_drawn_string_meets_the_hand_and_the_arrow_rests_on_it() {
    let mut s = fixed::sandbox(35);
    for id in ["C01", "D03"] {
        s.equip(0, id);
    }
    let aim = s.snapshot().actors[1].at;
    let pad = Pad {
        aim,
        ground: aim,
        action: Some(Action::Bow),
        ..Pad::default()
    };
    for _ in 0..45 {
        s.play_step([pad, Pad::default()]);
    }
    let mut frame = Frame::default();
    frame.cam.update(LIVE, s.snapshot());
    frame.paint(s.snapshot());
    let first = |id: &str| {
        let shape =
            |d: &Shape| matches!(d, Shape::Item { item, .. } if usize::from(*item) == index(id));
        let last = frame
            .figures
            .draws
            .iter()
            .rfind(|d| d.owner == 0 && shape(&d.shape));
        last.unwrap().first as usize
    };
    let mats = &frame.figures.mats;
    let bow = &models().items[index("C01")];
    let [end, middle] = bow.string.unwrap();
    let at = |slot: usize, y: f32| mats[first("C01") + slot][0].transform_point3(Vec3::Y * y);
    let nock = at(middle, 0.);
    assert!(nock.distance(at(end, 0.)) > 0.2, "the string is bent");
    // The tail of the arrow lies on the string and its head past the grip.
    let arrow = mats[first("D03")][0];
    assert!(arrow.transform_point3(Vec3::ZERO).distance(nock) < 0.1);
    let grip = mats[first("C01")][0].w_axis.truncate();
    let tip = arrow.transform_point3(Vec3::Y * 0.88);
    assert!(
        tip.distance(nock) > grip.distance(nock),
        "{tip} {grip} {nock}"
    );
}

#[test]
fn a_flying_arrow_points_where_it_goes() {
    let (tip, dir) = (Vec3::new(1., 2., 3.), Vec3::new(1., -0.3, 0.4).normalize());
    let m = loose::arrow_place(tip, dir);
    assert!(m.transform_point3(Vec3::Y * 0.88).distance(tip) < 1e-5);
    assert!(m.transform_vector3(Vec3::Y).distance(dir) < 1e-5);
    assert!((m.determinant() - 1.).abs() < 1e-4);
}
