use super::*;

#[test]
fn everybody_can_stand_there_and_has_a_script_that_compiles() {
    let mut wrong = vec![];
    for f in ALL.iter() {
        f.mind(1);
        assert!(!f.hello.is_empty() && f.hello.len() <= 200, "{}", f.name);
        assert_eq!(f.role == Role::Shop, !f.sell.is_empty(), "{}", f.name);
        // On the island a post is the bowl that a teacher aims at.
        let posts = f.posts.iter().filter(|_| !f.schools());
        for p in [f.at].iter().chain(posts) {
            let (at, _) = foot::nearest(*p, |_| true).unwrap();
            if at.distance(*p) >= 0.6 {
                wrong.push(format!("{} at {p}: {at} is free", f.name));
            }
        }
        let mut names: Vec<_> = ALL.iter().map(|o| &o.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), ALL.len());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
#[test]
fn no_shop_sells_for_less_than_it_or_another_pays() {
    // Outlaws take goods too, but never give a coin for them.
    let shops = || ALL.iter().filter(|f| f.role == Role::Shop);
    // Marit trades once with each pupil.
    let buys = || shops().filter(|f| !f.schools()).flat_map(|f| &f.buy);
    for (f, s) in ALL.iter().flat_map(|f| f.sell.iter().map(move |s| (f, s))) {
        for b in buys().filter(|b| b.item == s.item) {
            let (sold, paid) = (s.coins * b.pieces, b.coins * s.pieces);
            assert!(
                sold > paid,
                "{} sells {} too cheap",
                f.name,
                ITEMS[usize::from(s.item)].name
            );
        }
    }
}
#[test]
fn a_shop_begins_full_without_a_coin_and_deliveries_come_into_the_chest() {
    let coin = items::index(COIN).unwrap();
    for folk in ALL.iter().filter(|f| f.role == Role::Shop) {
        let mut f = Fighter::default();
        folk.stock(&mut f);
        assert!(f.gear.pack.len() <= PACK_SLOTS - SPARE);
        for p in &folk.sell {
            assert_eq!(
                count(&f.gear.pack, p.item) + count(&f.trade.chest, p.item),
                p.stock
            );
        }
        assert_eq!(count(&f.gear.pack, coin), 0);
        let (pack, chest) = (f.gear.pack.clone(), f.trade.chest.clone());
        folk.deliver(&mut f);
        assert_eq!((&f.gear.pack, &f.trade.chest), (&pack, &chest));

        let sold = folk.sell.iter().max_by_key(|p| p.coins).unwrap();
        f.gear.pack.retain(|t| t.item != sold.item);
        f.trade.chest.retain(|t| t.item != sold.item);
        f.gear.pack.push(Thing {
            count: 9,
            ..Thing::new(coin)
        });
        folk.deliver(&mut f);
        if folk.schools() {
            // Pupils wait for nothing, and it costs nothing.
            assert_eq!(count(&f.gear.pack, sold.item), sold.stock);
            assert_eq!(count(&f.gear.pack, coin), 9);
            continue;
        }
        assert_eq!(
            count(&f.trade.chest, sold.item),
            sold.pieces.min(sold.stock)
        );
        assert_eq!(count(&f.gear.pack, coin), 9 - sold.coins / 2);
    }
}

#[test]
fn planted_people_heal_when_nobody_has_hurt_them_for_a_while() {
    let (mut calm, mut hp) = (Calm::default(), 40.);
    for _ in 0..CALM - 1 {
        calm.heal(&mut hp, 100.);
    }
    assert_eq!(hp, 40.);
    calm.heal(&mut hp, 100.);
    assert_eq!(hp, 40. + HEAL);
    hp -= 10.;
    calm.heal(&mut hp, 100.);
    assert_eq!(hp, 30. + HEAL);
    for _ in 0..100 {
        calm.heal(&mut hp, 100.);
    }
    assert_eq!(hp, 100.);
    hp = 0.;
    for _ in 0..100 {
        calm.heal(&mut hp, 100.);
    }
    assert_eq!(hp, 0.);
}
