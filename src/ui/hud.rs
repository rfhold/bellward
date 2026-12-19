use super::*;
use crate::siege::Family;

const HP: Ink = ink(0xe46052);
const MP: Ink = ink(0x6dbef2);
const STAMINA: Ink = ink(0x96d485);

pub(super) fn play(c: &Canvas, s: &Session, g: &Game, view: &View, map: &mut atlas::Atlas) {
    actors(c, s, g, view);
    vitals(c, s, g);
    watch(c, s, g);
    let mid = Vec2::new(c.w - 96., 96.);
    map.display(c, s, g, mid, 148.);
    if g.phase == Phase::Prepare {
        c.tag(mid.x, mid.y + 97., 14., PAPER, "M    Valley map");
    }
    let x = c.w * 0.5;
    let obscures = |p: Vec2| (p.x - x).abs() < 420. && p.y > c.h - 90. && p.y < c.h + 14.;
    let mut tray = c.clone();
    if g.phase == Phase::Siege
        && (obscures(c.mouse)
            || g.enemies
                .iter()
                .any(|e| obscures(c.project(view, g.valley.at(e.p) + Vec3::Y))))
    {
        tray.p.set_opacity(0.38);
    }
    belt(&tray, s, g);
    if g.phase == Phase::Prepare && g.hero.p.distance(START) > 15. {
        c.tag(
            mid.x,
            mid.y + 141.,
            15.,
            MINT,
            format!("{}    Recall", s.opts.key(14)),
        );
    }
    if g.hero.velocity.length() < 5. {
        let tap = g.closest().map(|action| match action {
            Interaction::Shop => "Trade",
            Interaction::Bell if !g.partners.is_empty() => "Toggle readiness",
            Interaction::Bell => "Ring bell",
            Interaction::Chest(_) => "Open chest",
            Interaction::Pot(_) => "Break pot",
        });
        let hold = g.assistance().filter(|action| match action {
            Assistance::Revive(id) => g.keeper(*id).is_some_and(Hero::collapsed),
            Assistance::Repair(_) => true,
        });
        if tap.is_some() || hold.is_some() {
            let mut name = s.opts.key(12);
            if let Some(action) = tap {
                name += "    ";
                name += action;
                if hold.is_some() {
                    name += "    /";
                }
            }
            match hold {
                Some(Assistance::Revive(_)) => name += "    Hold to revive",
                Some(Assistance::Repair(site)) => {
                    let cost = if g.kit.salvage > 0 {
                        "1 salvage"
                    } else {
                        "4 gold"
                    };
                    name += &format!("    Hold to mend {}   ·   {cost}", site.name(&g.valley));
                }
                None => (),
            }
            let p = if g.phase == Phase::Prepare || matches!(hold, Some(Assistance::Revive(_))) {
                let p = c.project(view, g.valley.at(g.hero.p)) + Vec2::Y * 48.;
                c.tag(p.x, p.y, 17., BRASS, name);
                p
            } else {
                let y = 186. + 34. * g.partners.len() as f32;
                let text = c.p.layout_no_wrap(name, c.font(15., "bold"), BRASS);
                let width = text.size().x / c.scale + 44.;
                c.gradient([0., y - 14., width, 28.], BACK, fade(BLACK, 151));
                c.p.galley(
                    c.pos(22., y) - egui::vec2(0., text.size().y * 0.5),
                    text,
                    BRASS,
                );
                Vec2::new(width * 0.5, y)
            };
            let progress = (g.hero.revive / REVIVE_TIME).max(g.hero.work / MEND_TIME);
            if progress > 0. {
                c.bar([p.x - 65., p.y + 17., 130., 6.], progress, MINT);
            }
        }
    }
    if g.phase == Phase::Omen {
        let text = g.voice().1;
        let v = c.h - 171.;
        c.rect([x - 234., v - 36., 468., 72.], 6., BACK);
        for (i, line) in text.lines().enumerate() {
            c.text(x, v - 13. + i as f32 * 26., C, 20., PAPER, line);
        }
    } else if g.notice_left > 0. {
        c.tag(x, c.h - 141., 17., BRASS, &g.notice);
    }
    if g.phase == Phase::Restore {
        let r = c.h * 0.28;
        c.rect([x - 178., r - 41., 356., 82.], 7., BACK);
        c.serif(x, r - 12., C, 26., PAPER, "Ward restored");
        c.text(
            x,
            r + 17.,
            C,
            16.,
            MINT,
            format!("Wave {} clear    ·    Chests refilled", g.wave),
        );
    }
    if s.lan.stalled {
        c.tag(x, c.h * 0.37, 19., BRASS, "Waiting for connection…");
    } else if s.lan.peer_paused {
        c.tag(x, c.h * 0.37, 19., PAPER, "A teammate paused the watch");
    } else if g.hero.collapsed() && !g.partners.is_empty() {
        let progress = g
            .partners
            .iter()
            .filter(|a| a.hero.reviving == Some(g.player))
            .map(|a| a.hero.revive)
            .fold(0., f32::max);
        c.tag(
            x,
            c.h * 0.42,
            19.,
            ROSE,
            if progress > 0. {
                "Being revived"
            } else {
                "Down   ·   Waiting for a teammate"
            },
        );
        if progress > 0. {
            c.bar(
                [x - 100., c.h * 0.42 + 21., 200., 6.],
                progress / REVIVE_TIME,
                MINT,
            );
        }
    }
    if g.phase == Phase::Prepare && g.wave == 1 && c.w > 1300. {
        let p = c.project(view, g.valley.at(SHOP) + Vec3::Y * 4.1);
        if p.y > 165.
            && p.y < c.h - 140.
            && p.x > 57.
            && p.x < c.w - 215.
            && g.hero.p.distance(SHOP) > 3.75
        {
            c.tag(p.x, p.y, 15., BRASS, "Shop");
        }
        c.gradient([0., c.h - 118., 235., 104.], PANEL, fade(BLACK, 112));
        let keys = (0..4).map(|i| s.opts.key(i)).collect::<Vec<_>>().join(" ");
        c.bold(
            22.,
            c.h - 99.,
            L,
            15.,
            PAPER,
            if keys.len() < 15 {
                format!("{keys}    Move")
            } else {
                "Movement   ·   See F1".into()
            },
        );
        c.text(
            22.,
            c.h - 76.,
            L,
            15.,
            PALE,
            format!("{}   Jump twice", s.opts.key(19)),
        );
        c.text(
            22.,
            c.h - 53.,
            L,
            15.,
            PALE,
            "Left click in the air to dive",
        );
        c.text(
            22.,
            c.h - 30.,
            L,
            15.,
            PALE,
            format!("{}   Interact      ·      F1   Help", s.opts.key(12)),
        );
    }
    if let Some(cursor) = view.cursor {
        let p = c.center() + cursor * c.h;
        if g.kit.weapon == Item::Retort && g.hero.vault == 0. && g.hero.beam == 0. {
            let end = g.retort_impact(view.aim, g.kit.weapon.reach(g.hero.charge));
            let q = c.project(view, g.valley.at(end));
            if q.distance(p) > 15. {
                c.diamond(q.x, q.y, 5.4, BACK);
                c.diamond(q.x, q.y, 3.5, MINT);
            }
        }
        c.diamond(p.x, p.y, 5.3, fade(BLACK, 218));
        c.diamond(p.x, p.y, 3.1, PAPER);
        for side in [-1., 1.] {
            let a = p.x + side * 6.;
            let b = a + side * 4.5;
            c.line(a, p.y, b, p.y, 3., fade(BLACK, 171));
            c.line(a, p.y, b, p.y, 1.35, BRASS);
        }
    }
}

fn vitals(c: &Canvas, s: &Session, g: &Game) {
    let h = &g.hero;
    let k = &g.kit;
    c.gradient([0., 16., 296., 80.], PANEL, fade(BLACK, 132));
    c.line(0., 16., 263., 16., 1., fade(BRASS, 145));
    c.diamond(264., 16., 3., BRASS);
    c.crest(36., 55., 20.);
    for (i, (label, stat, max, color)) in [
        ("HP", h.visible_hp(), k.max_hp(), HP),
        ("MP", h.mana, k.max_mana(), MP),
        ("STA", h.stamina, 100., STAMINA),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 35. + i as f32 * 21.;
        c.bold(72., y, L, 12., PALE, label);
        c.bar([100., y - 4., 134., 9.], stat / max, color);
        c.line(
            100.,
            y - 3.5,
            100. + 134. * (stat / max).clamp(0., 1.),
            y - 3.5,
            1.5,
            fade(PAPER, 95),
        );
        c.bold(274., y, R, 15., PAPER, stat.ceil() as u32);
    }
    let points = k.points;
    let v = 114.;
    c.gradient([0., 99., 278., 30.], BACK, fade(BLACK, 141));
    let gold = if k.gold >= 10000 {
        format!("{}k g", k.gold / 1000)
    } else {
        format!("{} g", k.gold)
    };
    c.bold(32., v, L, 15., BRASS, gold);
    c.text(90., v, L, 15., PALE, "Tab  Gear");
    if points > 0 {
        c.bold(245., v, R, 15., BRASS, format!("K   Skills +{points}"));
    } else {
        c.text(245., v, R, 15., PALE, "K   Skills");
    }
    for (i, a) in g.partners.iter().enumerate() {
        let y = 148. + i as f32 * 34.;
        let color = keeper_color(a.id);
        c.gradient([0., y - 16., 278., 32.], BACK, fade(BLACK, 141));
        c.bold(24., y, L, 15., color, a.kit.calling.name());
        if a.hero.collapsed() {
            c.bold(244., y, R, 15., ROSE, "Down");
        } else {
            c.bar(
                [132., y - 4., 112., 8.],
                a.hero.visible_hp() / a.kit.max_hp(),
                color,
            );
        }
    }
    let row = 150. + 34. * g.partners.len() as f32;
    if h.recoil() > 0.1 {
        c.frame(
            [0., 0., c.w, c.h],
            0.,
            7.,
            fade(HP, (h.recoil() * 640.) as u8),
        );
    }
    if !s.opts.sound_on {
        c.tag(57., row, 14., GREY, "Muted");
    }
    let status = if h.brace > 0. {
        Some(("Braced", MINT))
    } else if h.silenced {
        Some(("Silenced", ROSE))
    } else if h.slowed {
        Some(("Slowed", ROSE))
    } else if h.riposte > 0. {
        Some(("Riposte", BRASS))
    } else if g.valley.water(h.p) {
        Some(("Wet", MP))
    } else {
        None
    };
    if let Some((text, color)) = status {
        c.tag(147., row, 15., color, text);
    }
}

fn watch(c: &Canvas, s: &Session, g: &Game) {
    let x = c.w * 0.5;
    let flash = g.gate_flash > 0.;
    let title = match g.phase {
        Phase::Prepare => format!("Wave {}    ·    {}", g.wave, wave_name(g.wave)),
        Phase::Omen => format!("The ward breaks in {:.0}", (g.voice().2 - g.elapsed).ceil()),
        Phase::Siege => format!(
            "Wave {}    ·    {} left",
            g.wave,
            g.enemies.len() + g.roster.len() - g.incoming
        ),
        Phase::Restore | Phase::Fallen => format!("Wave {}", g.wave),
    };
    c.poly(
        &[
            (x - 170., 0.),
            (x + 170., 0.),
            (x + 152., 84.),
            (x - 152., 84.),
        ],
        if flash {
            fade(ink(0x651a1a), 232)
        } else {
            BACK
        },
    );
    c.serif(x, 22., C, 18., PAPER, title);
    c.line(x - 151., 84., x + 151., 84., 1., fade(BRASS, 203));
    c.diamond(x, 84., 4., BRASS);
    c.towers(x - 126., 50., 10., BRASS);
    c.bar(
        [x - 105., 46., 159., 8.],
        g.gate / MAX_GATE,
        if g.gate < MAX_GATE * 0.33 { HP } else { BRASS },
    );
    c.text(
        x + 134.,
        50.,
        R,
        15.,
        PAPER,
        format!("{:.0} / {:.0}", g.gate.ceil(), MAX_GATE),
    );
    for (j, i) in [2, 3, 1, 0].into_iter().enumerate() {
        let frac = g.fort.walls[i] / WALL_HP;
        let u = x - 135. + 69. * j as f32;
        c.bar([u, 68., 63., 4.], frac, if frac < 0.35 { HP } else { PALE });
        if frac == 0. {
            c.line(u, 70., u + 63., 70., 1.6, HP);
        }
    }
    if g.phase == Phase::Prepare && !g.partners.is_empty() {
        let key = s.opts.key(13);
        let text = if g.hero.collapsed() {
            "Awaiting revival".into()
        } else if g.partners.iter().any(|p| p.hero.collapsed()) {
            "Revive your teammates first".into()
        } else if s.lan.voting() {
            format!("Ready   ·   Waiting for teammates   ·   {key} to cancel")
        } else if s.lan.partner_ready() {
            format!("Team ready   ·   {key} to begin")
        } else {
            format!("{key}    Ready up together")
        };
        c.tag(x, 109., 16., MINT, text);
        if let Some((ip, code)) = s.lan.invite() {
            c.tag(
                x,
                135.,
                15.,
                BRASS,
                format!(
                    "{}/{} keepers   ·   Invite: {ip}   ·   {code}",
                    g.partners.len() + 1,
                    crate::game::MAX_PLAYERS
                ),
            );
        } else if g.wave == 1 && !s.lan.message.is_empty() {
            c.tag(x, 135., 15., ROSE, &s.lan.message);
        }
    } else if g.phase == Phase::Prepare {
        c.tag(
            x,
            109.,
            16.,
            BRASS,
            format!("{}    Ring bell when ready", s.opts.key(13)),
        );
    } else if g.quiet_approach() && g.hero.walk == Vec2::ZERO {
        if g.hastening {
            c.tag(x, 109., 16., MINT, "Approach    ×5");
        } else {
            c.tag(
                x,
                109.,
                16.,
                BRASS,
                if !g.partners.is_empty() {
                    format!("Everyone hold {} to speed up the approach", s.opts.key(13))
                } else {
                    format!("Hold {} to speed up the approach", s.opts.key(13))
                },
            );
        }
    } else if flash {
        c.tag(x, 109., 17., ROSE, &g.last_raider);
    } else if g.phase == Phase::Siege
        && let Some(boss) = g.enemies.iter().find(|e| e.boss)
    {
        c.tag(x, 109., 16., ROSE, boss.name());
        c.bar([x - 91., 125., 182., 5.], boss.hp / boss.max_hp, HP);
    }
}

fn belt(c: &Canvas, s: &Session, g: &Game) {
    let x = c.w / 2.;
    let show_names = g.phase == Phase::Prepare;
    let y = c.h - if show_names { 62. } else { 42. };
    let h = &g.hero;
    let k = &g.kit;
    for (start, end) in [(-405., -80.), (-64., 64.), (80., 405.)] {
        let top = y - 37.;
        c.poly(
            &[
                (x + start - 6., top),
                (x + end + 6., top),
                (x + end - 4., c.h),
                (x + start + 4., c.h),
            ],
            BACK,
        );
        c.line(x + start - 6., top, x + end + 6., top, 1., fade(BRASS, 155));
    }
    for (i, binding) in SKILL_KEYS
        .into_iter()
        .chain(BELT_KEYS)
        .chain([21, 22])
        .enumerate()
    {
        let u = x + match i {
            0..5 => -368. + i as f32 * 64.,
            5..10 => 112. + (i - 5) as f32 * 64.,
            _ => (i as f32 - 10.5) * 63.,
        };
        let key = s.opts.key(binding);
        let key_width = (key.len() as f32 * 7.4 + 9.).max(22.);
        let (name, time, max, ok) = if i < 5 {
            if let Some(skill) = k.slots[i] {
                c.action(u, y - 11., 16., skill);
                (
                    skill.name(),
                    h.spells[skill.index()],
                    g.cooldown(skill),
                    h.mana >= skill.cost().0 && !h.silenced,
                )
            } else {
                c.diamond(u, y - 11., 9., GREY);
                c.diamond(u, y - 11., 7., BLACK);
                ("Empty", 0., 1., false)
            }
        } else if i >= 10 {
            c.sorcery(u, y - 11., 18., i == 10);
            if i == 10 {
                (
                    "Fireball",
                    h.fire_cd,
                    FIRE_COOLDOWN,
                    !h.silenced && h.mana >= FIRE_COST,
                )
            } else {
                if h.beam_heat > 0. {
                    c.bar([u - 23., y + 7., 46., 3.], h.beam_heat, MINT);
                }
                ("Lance", 0., 1., !h.silenced && h.mana >= BEAM_COST)
            }
        } else {
            let j = i - 5;
            let qty = k.supplies[j];
            c.item(u - 4., y - 11., 16., Item::SUPPLIES[j]);
            c.bold(
                u + 20.,
                y - 5.,
                C,
                15.,
                if qty == 0 { ROSE } else { PAPER },
                qty,
            );
            (
                ["Heal", "Oil", "Shock", "Tonic", "Keg"][j],
                h.belt[j],
                [5., 1.6, 1.6, 4., 1.6][j],
                qty > 0,
            )
        };
        if time > 0. || !ok {
            c.rect([u - 19., y - 29., 38., 36.], 5., fade(BLACK, 174));
            if time > 0. {
                c.bold(u, y - 11., C, 17., PAPER, format!("{time:.1}"));
                c.bar([u - 22., y + 7., 44., 3.], 1. - time / max, BRASS);
            }
        }
        if show_names {
            c.text(u, y + 43., C, 14., if ok { PALE } else { GREY }, name);
        }
        c.rect(
            [u - key_width / 2., y + 12., key_width, 19.],
            4.,
            if i >= 10 {
                ink(0x74532d)
            } else {
                ink(0x334753)
            },
        );
        c.bold(u, y + 21., C, 14., PAPER, key);
    }
}

fn actors(c: &Canvas, s: &Session, g: &Game, view: &View) {
    let project = |p: Vec2, h: f32| c.project(view, g.valley.at(p) + Vec3::Y * h);
    for i in 0..4 {
        if g.fort.walls[i] < WALL_HP {
            let p = project(wall(i), if g.fort.walls[i] > 0. { 3.3 } else { 1.55 });
            let hp = g.fort.walls[i];
            if hp > 0. {
                c.bar([p.x - 38., p.y, 76., 6.], hp / WALL_HP, BRASS);
            } else {
                c.tag(p.x, p.y, 14., ROSE, "Breach");
            }
        }
    }
    for (plot, &hp) in g.valley.plots.iter().zip(&g.fort.houses) {
        if hp < HOUSE_HP && view.visible(plot.p) {
            let p = project(plot.p, if hp > 0. { 6.5 } else { 1.1 });
            if hp > 0. {
                c.bar([p.x - 36., p.y, 72., 6.], hp / HOUSE_HP, BRASS);
            } else if plot.distance(g.hero.p) < 5. && !matches!(plot.model, "stall" | "shrine") {
                c.tag(p.x, p.y, 14., BRASS, "Ruins");
            }
        }
    }
    let target = g.enemy_at(view.aim);
    let mut label = None;
    let mut covered = false;
    let mut occupied = Vec::new();
    for e in &g.enemies {
        if !view.visible(e.p) {
            continue;
        }
        let height = match e.family {
            Family::Spider | Family::Serpent => 1.3,
            Family::Troll | Family::Demon => 3.2,
            Family::Wyvern | Family::Dragon => 4.1,
            _ => 2.36,
        } * e.scale();
        let p = project(e.p, height + e.elevation(&g.valley));
        let w = (e.radius() * 53. + 22.).min(135.);
        let y = p.y - 7.;
        let aimed = target.is_some_and(|aim| aim.id == e.id);
        if aimed || e.boss || e.hp < e.max_hp {
            c.rect([p.x - w / 2. - 1., y - 1., w + 2., 6.], 2., BACK);
            c.bar(
                [p.x - w / 2., y, w, 4.],
                e.hp / e.max_hp,
                if e.boss { ink(0xff9839) } else { HP },
            );
        }
        if !e.boss && aimed && g.hero.beam == 0. && g.hero.swing == 0. {
            label = Some((p.x, y - 19., e.name()));
            occupied.push((Vec2::new(p.x, y - 19.), Vec2::new(75., 12.)));
        }
        let d = e.p - g.hero.p;
        let width = e.radius() * if e.family.flies() { 2.6 } else { 1. };
        covered |= d.x.abs() < width + 0.35
            && d.y > -e.radius()
            && d.y < e.radius() + height / view.angle.tan();
    }
    if let Some((x, y, name)) = label {
        c.tag(x, y, 14., PAPER, name);
    }
    for fx in g.effects().rev() {
        let t = fx.age / fx.life;
        let text = match fx.effect {
            Effect::Damage(n) if fx.tint == Tint::Gold => format!("+{n}"),
            Effect::Damage(n) if s.opts.damage => n.to_string(),
            Effect::Parry => "Parry".into(),
            _ => continue,
        };
        let color = match fx.tint {
            Tint::Gold => BRASS,
            Tint::Blood => ROSE,
            _ => PAPER,
        };
        let p = project(fx.p, 2.05);
        let y = p.y - 10. - t * 49.;
        let alpha = ((1. - t) * 620.).min(255.) as u8;
        let size = 17. * fx.radius;
        let at = Vec2::new(p.x, y);
        let half = Vec2::new(size * 0.31 * text.len() as f32, size * 0.52);
        if occupied
            .iter()
            .any(|&(center, extent)| (at - center).abs().cmplt(extent + half).all())
        {
            continue;
        }
        occupied.push((at, half));
        for (dx, dy) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.5)] {
            c.bold(p.x + dx, y + dy, C, size, fade(BLACK, alpha), &text);
        }
        c.bold(p.x, y, C, size, fade(color, alpha), text);
    }
    let hero = c.project(view, ground(g.hero.p, g.hero.foot_y(&g.valley)));
    if covered && !g.hero.collapsed() {
        let d = Vec2::new(g.hero.face.x, g.hero.face.y * view.angle.sin()).normalize_or_zero();
        let tip = hero + d * 24.;
        for (w, col) in [(6., BLACK), (3., BRASS)] {
            for side in [-1., 1.] {
                let end = hero + d * 16. + d.perp() * side * 6.;
                c.line(tip.x, tip.y, end.x, end.y, w, col);
            }
        }
    }
    if g.hero.charge > 0. {
        c.bar([hero.x - 31., hero.y - 89., 62., 6.], g.hero.charge, BRASS);
    }
    if g.hero.dash_cd > 0. {
        c.bar(
            [hero.x - 18., hero.y + 11., 36., 3.],
            1. - g.hero.dash_cd / 0.88,
            STAMINA,
        );
    }
    let tip_space = if g.phase == Phase::Omen {
        251.
    } else if g.notice_left > 0. {
        201.
    } else {
        168.
    };
    if let Some(p) = s.marker {
        pointer(c, project(p, 0.), p.distance(g.hero.p), MINT, "", tip_space);
    }
    for a in &g.partners {
        let color = keeper_color(a.id);
        let down = a.hero.collapsed();
        let p = c.project(
            view,
            ground(
                a.hero.p,
                a.hero.foot_y(&g.valley) + if down { 0.8 } else { 2.4 },
            ),
        );
        let d = g.hero.p.distance(a.hero.p);
        if (p - c.center())
            .abs()
            .cmpgt(c.center() - Vec2::new(42., 115.))
            .any()
        {
            pointer(
                c,
                p,
                d,
                if down { BRASS } else { color },
                if down { "Revive  " } else { "Ally  " },
                tip_space + 40.,
            );
        } else if down {
            c.tag(p.x, p.y, 15., ROSE, "Down");
        } else {
            c.bar(
                [p.x - 24., p.y, 48., 5.],
                a.hero.visible_hp() / a.kit.max_hp(),
                color,
            );
            c.diamond(p.x, p.y - 11., 6., BLACK);
            c.diamond(p.x, p.y - 11., 4., color);
        }
    }
    if let Some(enemy) = g.enemies.iter().min_by(|a, b| {
        a.p.distance(wall(a.road))
            .total_cmp(&b.p.distance(wall(b.road)))
    }) {
        let d = enemy.p.distance(g.hero.p);
        let pos = project(enemy.p, 1.);
        if (pos - c.center())
            .abs()
            .cmpgt(c.center() - Vec2::new(32., 99.))
            .any()
        {
            pointer(
                c,
                pos,
                d,
                ROSE,
                if enemy.p.distance(wall(enemy.road)) < 9. {
                    "Wall  "
                } else {
                    ""
                },
                tip_space,
            );
        }
    } else if matches!(g.phase, Phase::Omen | Phase::Siege)
        && let Some(next) = g.roster.get(g.incoming)
    {
        let p = g.valley.breaches[next.road];
        pointer(c, project(p, 0.), p.distance(g.hero.p), ROSE, "", tip_space);
    }
}

fn pointer(c: &Canvas, p: Vec2, d: f32, color: Ink, label: &str, bottom: f32) {
    let delta = p - c.center();
    let bound = c.center() - Vec2::new(81., if delta.y > 0. { bottom } else { 185. });
    let off = (delta.abs() / bound).max_element();
    if off <= 1. {
        if color == MINT {
            c.diamond(p.x, p.y, 11., BLACK);
            c.diamond(p.x, p.y, 8., color);
        }
        return;
    }
    let dir = delta.normalize_or_zero();
    let center = c.center() + delta / off;
    let tip = center + dir * 25.;
    let mut a = tip + dir * 11.;
    let b = tip + dir.perp() * 9.;
    let e = tip - dir.perp() * 9.;
    c.poly(&[a.into(), b.into(), e.into()], BLACK);
    a -= dir * 3.;
    c.poly(
        &[
            a.into(),
            (tip + dir.perp() * 6.).into(),
            (tip - dir.perp() * 6.).into(),
        ],
        color,
    );
    c.tag(center.x, center.y, 14., color, format!("{label}{d:.0} m"));
}
