use super::*;
use Item::*;

const ROWS: usize = 8;

fn panel(c: &Canvas, title: &str) -> (f32, f32) {
    let x = 51.;
    let y = c.h * 0.5 - 341.;
    c.rect([20., y - 32., 466., 746.], 9., PANEL);
    c.serif(x, y + 16., L, 29., PAPER, title);
    (x, y)
}
fn heading(c: &Canvas, x: f32, y: f32, g: &Game) {
    c.bold(
        x + 404.,
        y + 9.,
        R,
        17.,
        BRASS,
        format!("{} gold", g.kit.gold),
    );
    c.text(
        x + 404.,
        y + 31.,
        R,
        15.,
        PALE,
        format!("{} salvage", g.kit.salvage),
    );
}

fn stock(g: &Game, shop: bool, tab: usize) -> Vec<Item> {
    let k = &g.kit;
    match (shop, tab) {
        (true, 0) => k.stock(g.wave),
        (true, 1) => std::iter::once(Salvage)
            .filter(|_| k.salvage > 0)
            .chain(k.pieces.iter().map(|p| p.item).filter(|i| !k.equipped(*i)))
            .collect(),
        (true, _) => vec![Silk, Ember],
        _ => k.pieces.iter().map(|p| p.item).collect(),
    }
}
fn compare(g: &Game, i: Item) -> String {
    let k = &g.kit;
    match i.slot() {
        Some(Slot::Suit) => {
            let diff = i.armour() as i16 - k.armour.armour() as i16;
            if k.equipped(i) {
                format!("Armour  {}    ·    Equipped", i.armour())
            } else {
                format!(
                    "Armour  {}    ·    {diff:+} vs {}",
                    i.armour(),
                    k.armour.name()
                )
            }
        }
        Some(Slot::Weapon) => {
            let with_rune = |item| {
                let has_ember = k
                    .pieces
                    .iter()
                    .any(|p| p.item == item && p.rune == Some(Ember));
                (g.damage(item) + if has_ember { 10. } else { 0. }).round()
            };
            let dmg = with_rune(i);
            let diff = dmg - with_rune(k.weapon);
            let tempo = i.attack().1 * (0.89 - 0.02 * k.calling.stats()[1] as f32);
            let change = if k.equipped(i) {
                "".to_string()
            } else {
                format!("  ({diff:+.0})")
            };
            format!(
                "{dmg:.0} damage{change}    ·    {tempo:.2} s    ·    {} m reach",
                i.attack().2
            )
        }
        Some(Slot::Guard) => "Block 82% of frontal damage".to_string(),
        None => match i {
            Repair if g.gate >= MAX_GATE => {
                let i = g.fort.weakest();
                format!("{}   {:.0} / {WALL_HP}", WALLS[i], g.fort.walls[i].ceil())
            }
            Repair => format!("Keep   {:.0} / {MAX_GATE}", g.gate.ceil()),
            Salvage => format!("{} salvage   ·   {} gold each", k.salvage, i.price()),
            Silk | Ember => format!(
                "{}   ·   {}",
                k.weapon.name(),
                k.rune().map(Item::name).unwrap_or("No rune")
            ),
            _ => format!("{} in your belt", k.supplies[i as usize]),
        },
    }
}
fn transact(g: &mut Game, s: &mut Session, i: Item, shop: bool) {
    s.order(
        g,
        if !shop {
            Order::Equip(i)
        } else if s.tab == 1 {
            Order::Sell(i)
        } else {
            Order::Buy(i)
        },
    );
}

fn step_index(c: &Canvas, n: usize, index: &mut usize) {
    if n == 0 {
        *index = 0;
        return;
    }
    *index = (*index).min(n - 1);
    if c.hit(ArrowDown) || c.hit(KeyS) || c.hit(PageDown) {
        *index = (*index + 1) % n;
    }
    if c.hit(ArrowUp) || c.hit(KeyW) || c.hit(PageUp) {
        *index = (*index + n - 1) % n;
    }
    if c.hit(Home) {
        *index = 0;
    }
    if c.hit(End) {
        *index = n - 1;
    }
    if c.wheel != 0. {
        *index = index
            .saturating_add_signed(if c.wheel < 0. { 1 } else { -1 })
            .min(n - 1);
    }
}
fn tabs(c: &Canvas, s: &mut Session, x: f32, y: f32) {
    let mut tab = s.tab;
    if c.hit(ArrowRight) || c.hit(KeyD) {
        tab = (tab + 1) % 3;
    }
    if c.hit(ArrowLeft) || c.hit(KeyA) {
        tab = (tab + 2) % 3;
    }
    for (j, name) in ["Buy", "Sell", "Runes"].iter().enumerate() {
        let u = x + j as f32 * 78.;
        let r = [u - 8., y - 17., 70., 38.];
        if c.clicked(r) {
            tab = j;
        }
        c.bold(
            u,
            y,
            L,
            18.,
            if j == tab {
                BRASS
            } else if c.hover(r) {
                PAPER
            } else {
                GREY
            },
            name,
        );
    }
    if tab != s.tab {
        s.tab = tab;
        s.scroll = 0;
        s.index = 0;
        s.purchase = None;
        s.feedback.clear();
    }
}

pub(super) fn inventory(c: &Canvas, s: &mut Session, g: &mut Game) {
    let shop = s.screen == Screen::Shop;
    let middle = c.w * 0.5 + c.h * 0.345;
    c.rect([middle - 90., c.h - 66., 180., 32.], 16., fade(BLACK, 158));
    c.text(middle, c.h - 50., C, 15., PAPER, "Drag to turn keeper");
    let (x, y) = panel(c, if shop { "Bell & Brass" } else { "Equipment" });
    heading(c, x, y, g);
    if shop {
        tabs(c, s, x, y + 76.);
    } else {
        c.bold(x, y + 76., L, 17., BRASS, g.kit.calling.name());
        if c.hit(Tab) {
            s.close();
            return;
        }
    }
    if c.hit(KeyK) {
        s.show(Screen::Skills);
        return;
    }
    let mut list = stock(g, shop, s.tab);
    if let Some((index, item)) = s.purchase {
        list.insert(index.min(list.len()), item);
    }
    let n = list.len();
    step_index(c, n, &mut s.index);
    s.scroll = s
        .scroll
        .min(n.saturating_sub(ROWS))
        .min(s.index)
        .max((s.index + 1).saturating_sub(ROWS));
    if n > ROWS {
        c.text(
            x + 308.,
            y + 76.,
            R,
            15.,
            GREY,
            format!("{} / {n}", s.index + 1),
        );
        for (j, name) in ["‹", "›"].iter().enumerate() {
            if c.button([x + 322. + j as f32 * 43., y + 60., 37., 32.], name, false) {
                s.index = if j == 0 {
                    s.index.saturating_sub(ROWS)
                } else {
                    (s.index + ROWS).min(n - 1)
                };
                s.scroll = s.index.min(n - ROWS);
            }
        }
    }
    let selling = shop && s.tab == 1;
    let runes = shop && s.tab == 2;
    let undo = selling && g.kit.last_sale.is_some();
    if n == 0 {
        c.prose(
            x,
            y + 155.,
            380.,
            18.,
            PALE,
            "You have no spare gear or salvage. The merchant leaves equipped gear alone.",
        );
    }
    for (j, &item) in list.iter().enumerate().skip(s.scroll).take(ROWS) {
        let v = y + 132. + (j - s.scroll) as f32 * 43.;
        let row = [x - 9., v - 21., 422., 42.];
        if c.clicked(row) {
            s.index = j;
        }
        let active = j == s.index;
        if active || c.hover(row) {
            c.rect(
                row,
                5.,
                if active {
                    fade(MINT, 30)
                } else {
                    fade(GREY, 20)
                },
            );
        }
        if active {
            c.rect([x - 8., v - 14., 3., 28.], 1., MINT);
        }
        c.item(x + 17., v, 13.7, item);
        c.text(
            x + 46.,
            v,
            L,
            18.,
            if active { PAPER } else { PALE },
            item.name(),
        );
        if g.kit.equipped(item) {
            c.text(x + 399., v, R, 16., MINT, "Equipped");
        } else if shop {
            let cost = if item == Salvage {
                item.price() * g.kit.salvage
            } else if selling {
                item.price() / 2
            } else {
                item.price()
            };
            let col = if selling {
                MINT
            } else if runes {
                PALE
            } else {
                BRASS
            };
            let amount = if runes {
                format!("{cost} salvage")
            } else if selling {
                format!("+{cost}")
            } else {
                cost.to_string()
            };
            c.bold(x + 399., v, R, 17., col, amount);
        }
    }
    if undo && (c.button([x + 264., y + 560., 141., 35.], "Undo sale   U", false) || c.hit(KeyU)) {
        s.order(g, Order::Undo);
    }
    c.line(x, y + 467., x + 404., y + 467., 1., fade(GREY, 70));
    s.preview = list.get(s.index).copied().filter(|i| i.slot().is_some());
    if let Some(&i) = list.get(s.index) {
        let need = g.kit.unmet(i).filter(|_| !selling);
        c.bold(x, y + 491., L, 17., PAPER, compare(g, i));
        let rune = g
            .kit
            .pieces
            .iter()
            .find(|p| p.item == i)
            .and_then(|p| p.rune);
        if let Some(rune) = rune {
            c.prose(
                x,
                y + 511.,
                402.,
                16.,
                PALE,
                format!("{}   ·   {}", rune.name(), i.description()),
            );
        } else {
            c.prose(x, y + 511., 402., 17., PALE, i.description());
        }
        if let Some((skill, rank)) = need {
            c.bold(
                x,
                y + 583.,
                L,
                16.,
                ROSE,
                format!("Requires {} {rank}     ·     K   Skills", skill.name()),
            );
        } else if s.message_time > s.clock && !s.feedback.is_empty() {
            c.bold(x, y + 583., L, 16., BRASS, &s.feedback);
        } else if !shop {
            c.text(
                x,
                y + 583.,
                L,
                16.,
                GREY,
                format!(
                    "{}   ·   {} health   ·   {} mana",
                    g.kit.patron.name(),
                    g.kit.max_hp(),
                    g.kit.max_mana()
                ),
            );
        }
        let equipped = g.kit.equipped(i);
        let action = if !shop {
            "Equip"
        } else if selling {
            "Sell"
        } else if runes {
            "Inscribe"
        } else if i.slot().is_some() {
            "Buy & equip"
        } else {
            "Buy"
        };
        let key = s.opts.keys[12];
        let allow_shortcut = !matches!(
            key,
            KeyW | KeyS | KeyA | KeyD | ArrowUp | ArrowDown | ArrowLeft | ArrowRight | KeyU
        );
        let hint = if allow_shortcut {
            s.opts.key(12)
        } else {
            "Enter".into()
        };
        let confirm = c.hit(Enter) || allow_shortcut && c.hit(key);
        let label = if equipped {
            "Equipped".to_owned()
        } else {
            format!("{action}    ·    {hint}")
        };
        if (c.button([x, y + 623., 231., 47.], label, need.is_none() && !equipped) || confirm)
            && !equipped
        {
            transact(g, s, i, shop);
        }
    } else if s.clock < s.message_time {
        c.text(x, y + 583., L, 17., BRASS, &s.feedback);
    }
    if c.button([x + 249., y + 623., 155., 47.], "Back    Esc", false) || c.right {
        s.close();
    }
}

pub(super) fn skills(c: &Canvas, s: &mut Session, g: &mut Game) {
    let (x, y) = panel(c, "Skills");
    let points = g.kit.points;
    let n = if points == 1 { "point" } else { "points" };
    c.bold(x + 403., y + 19., R, 18., BRASS, format!("{points} {n}"));
    if c.hit(KeyK) {
        s.close();
        return;
    }
    if c.hit(Tab) {
        s.show(Screen::Gear);
        return;
    }
    let before = s.index;
    let shortcut = SKILL_KEYS
        .iter()
        .position(|&i| c.active && s.opts.hit(c.keys, i));
    if shortcut.is_none() {
        step_index(c, 6, &mut s.index);
    }
    for (j, skill) in Skill::ALL.iter().copied().enumerate() {
        let y = y + 86. + j as f32 * 46.;
        let area = [x - 9., y - 22., 422., 44.];
        if c.clicked(area) {
            s.index = j;
        }
        let active = j == s.index;
        if active || c.hover(area) {
            c.rect(area, 5., fade(MINT, if active { 30 } else { 13 }));
        }
        c.skill(x + 15., y, 14., skill);
        c.bold(
            x + 48.,
            y,
            L,
            18.,
            if active { PAPER } else { PALE },
            skill.name(),
        );
        let assigned = g
            .kit
            .slots
            .iter()
            .enumerate()
            .filter(|(_, a)| a.is_some_and(|a| a.skill == skill))
            .map(|(i, _)| s.opts.key(SKILL_KEYS[i]))
            .collect::<Vec<_>>()
            .join("   ");
        if !assigned.is_empty() {
            c.text(x + 268., y, R, 15., BRASS, assigned);
        }
        for i in 0..3 {
            let p = x + 323. + i as f32 * 33.;
            c.diamond(p, y, 7., if i < g.kit.rank(skill) { MINT } else { GREY });
            if i >= g.kit.rank(skill) {
                c.diamond(p, y, 5.6, BLACK);
            }
        }
    }
    if before != s.index {
        s.feedback.clear();
    }
    let skill = Skill::ALL[s.index];
    let rank = g.kit.rank(skill);
    c.line(x, y + 358., x + 404., y + 358., 1., fade(GREY, 70));
    for (i, a) in [Action::first(skill), Action::second(skill)]
        .into_iter()
        .enumerate()
    {
        if c.button(
            [x + 93. * i as f32, y + 368., 87., 33.],
            a.name(),
            s.tab == i,
        ) || (shortcut.is_none() && c.hit([ArrowLeft, ArrowRight][i]))
        {
            s.tab = i;
        }
    }
    let action = Action {
        skill,
        second: s.tab == 1,
    };
    c.text(
        x + 404.,
        y + 387.,
        R,
        16.,
        PALE,
        format!(
            "{} mana    ·    {:.1} s",
            action.cost().0,
            g.cooldown(action)
        ),
    );
    if action.second {
        c.bold(
            x,
            y + 434.,
            L,
            17.,
            if rank > 1 { MINT } else { BRASS },
            format!("{}   ·   Rank 2", skill.name()),
        );
        c.prose(x, y + 462., 400., 18., PAPER, action.detail());
    } else {
        for i in 1..=3 {
            let v = y + 411. + (i - 1) as f32 * 49.;
            let col = if i <= rank as usize {
                MINT
            } else if i == rank as usize + 1 {
                PAPER
            } else {
                GREY
            };
            c.bold(x, v + 12., L, 16., col, i);
            c.prose(x + 26., v, 376., 16., col, skill.benefit(i));
        }
    }
    if rank > action.second as u8 {
        c.text(x, y + 584., L, 16., PALE, "Assign to");
        for (i, key) in SKILL_KEYS.iter().enumerate() {
            let slot = g.kit.slots[i];
            let label = s.opts.key(*key);
            let u = x + 82. + i as f32 * 66.;
            c.text(
                u + 29.,
                y + 553.,
                C,
                14.,
                GREY,
                slot.map_or("Empty", Action::name),
            );
            if c.button([u, y + 567., 58., 35.], label, slot == Some(action)) || shortcut == Some(i)
            {
                s.order(g, Order::Bind(action, i));
            }
        }
    } else {
        c.text(
            x,
            y + 584.,
            L,
            16.,
            GREY,
            if action.second {
                "Learn rank 2 to equip this action."
            } else {
                "Learn rank 1 to equip this action."
            },
        );
    }
    let can = rank < 3 && points > 0;
    let label = if rank == 3 {
        "Mastered"
    } else if points == 0 {
        "No points"
    } else {
        "Learn    ·    Enter"
    };
    if (c.button([x, y + 623., 231., 47.], label, can) || c.hit(Enter)) && can {
        s.order(g, Order::Learn(skill));
    }
    if c.button([x + 249., y + 623., 155., 47.], "Back    Esc", false) || c.right {
        s.close();
    }
}
