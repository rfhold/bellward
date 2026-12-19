use super::*;

fn picker(c: &Canvas, x: f32, y: f32, label: &str, what: &str, keys: [KeyCode; 2]) -> usize {
    c.bold(x, y, L, 13., BRASS, label);
    c.bold(x, y + 33., L, 26., PAPER, what);
    let mut offset = 0;
    for (i, dx) in [314., 357.].into_iter().enumerate() {
        let r = [x + dx, y + 14., 38., 38.];
        let d = if i == 0 { -1. } else { 1. };
        let color = if c.hover(r) { BRASS } else { PALE };
        let (u, v) = (x + dx + 19., y + 33.);
        c.rect(r, 5., fade(PALE, if c.hover(r) { 48 } else { 21 }));
        for k in [-1., 1.] {
            c.line(u + 3. * d, v, u - 3. * d, v + 6. * k, 2., color);
        }
        if c.clicked(r) || c.hit(keys[i]) {
            offset = 2 - i;
        }
    }
    offset
}

pub(super) fn title(c: &Canvas, s: &mut Session, g: &mut Game) -> bool {
    let (x, y) = ((c.w * 0.055).min(115.), (c.h - 752.) * 0.5);
    let black = ink(0x0c1a25);
    c.gradient([0., 0., x + 381., c.h], fade(black, 251), fade(black, 221));
    c.gradient([x + 381., 0., 220., c.h], fade(black, 221), fade(black, 0));
    c.crest(x + 25., y + 53., 25.);
    c.line(x + 71., y + 53., x + 196., y + 53., 1., fade(BRASS, 123));
    c.diamond(x + 203., y + 53., 3.8, BRASS);
    c.serif(x - 4., y + 120., L, 65., PAPER, "Bellward");
    c.text(
        x,
        y + 174.,
        L,
        18.,
        PALE,
        "Guard the castle. Hold the pass as long as you can.",
    );
    let who = g.kit.calling;
    let patron = g.kit.patron;
    let a = picker(
        c,
        x,
        y + 236.,
        "KEEPER",
        who.name(),
        [ArrowLeft, ArrowRight],
    );
    let [vig, dex, will] = who.stats();
    c.text(
        x,
        y + 306.,
        L,
        16.,
        BRASS,
        format!("Vigour   {vig}         Dexterity   {dex}         Will   {will}"),
    );
    c.prose(x, y + 331., 393., 18., PALE, who.description());
    let b = picker(
        c,
        x,
        y + 420.,
        "PATRON",
        patron.name(),
        [ArrowUp, ArrowDown],
    );
    c.prose(x, y + 485., 393., 18., PALE, patron.boon());
    if a != 0 || b != 0 {
        app::choose(
            g,
            Calling::ALL[(who as usize + a) % 3],
            Patron::ALL[(patron as usize + b) % 3],
        );
    }
    if c.button([x, y + 570., 211., 54.], "Play solo    ·    Enter", true) || c.hit(Enter) {
        s.start(g);
        return false;
    }
    if c.button([x + 222., y + 570., 173., 54.], "LAN co-op   ·   L", false) || c.hit(KeyL) {
        s.lan = crate::lan::Lan::setup();
        s.show(Screen::Lan);
        return false;
    }
    if c.link([x - 15., y + 640., 119., 38.], "How to play") || c.hit(F1) {
        s.show(Screen::Help);
    }
    if c.link([x + 123., y + 640., 139., 38.], "Key bindings") {
        s.show(Screen::Bindings);
    }
    let exit = c.link([x + 341., y + 640., 66., 38.], "Quit");
    c.line(x, y + 696., x + 395., y + 696., 1., fade(PALE, 50));
    c.text(
        x,
        y + 722.,
        L,
        15.,
        GREY,
        format!("Valley  {:06}", g.valley.seed),
    );
    if c.link([x + 269., y + 705., 137., 35.], "New valley  ·  N") || c.hit(KeyN) {
        s.restart(g, true);
    }
    if s.opts.best > 0 {
        c.tag(
            c.w - 105.,
            c.h - 40.,
            16.,
            BRASS,
            format!("Best watch   ·   {}", s.opts.best),
        );
    }
    exit
}

fn slider(c: &Canvas, x: f32, y: f32, name: &str, level: &mut f32) {
    let r = [x + 104., y - 15., 227., 30.];
    let hot = c.hover(r);
    let dragging = c.drag_start.is_some_and(|p| c.area(r).contains(p));
    if hot || dragging {
        c.p.ctx()
            .set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        if dragging && c.mouse.x >= 0. {
            *level = ((c.mouse.x - x - 111.) / 213.).clamp(0., 1.);
        }
    }
    c.text(x, y, L, 17., PAPER, name);
    c.bar([x + 111., y - 2., 213., 5.], *level, BRASS);
    c.dot(
        x + 111. + *level * 213.,
        y,
        if hot { 8. } else { 6. },
        PAPER,
    );
    c.text(x + 383., y, R, 15., PALE, format!("{:.0}%", *level * 100.));
}
fn toggle(c: &Canvas, x: f32, y: f32, w: f32, name: &str, on: &mut bool) {
    let r = [x, y, w, 32.];
    if c.clicked(r) {
        *on = !*on;
    }
    c.frame(
        [x, y + 7., 17., 17.],
        3.,
        1.3,
        if c.hover(r) { BRASS } else { GREY },
    );
    if *on {
        c.diamond(x + 8.5, y + 15.5, 5.6, MINT);
    }
    c.text(
        x + 24.,
        y + 16.,
        L,
        16.,
        if *on { PAPER } else { GREY },
        name,
    );
}
pub(super) fn pause(c: &Canvas, s: &mut Session, g: &mut Game) -> bool {
    let mid = c.w / 2.;
    if s.screen == Screen::Abandon {
        let (x, y) = c.dialog(469., 238.);
        c.serif(x, y + 18., L, 27., PAPER, "Leave the watch?");
        c.prose(
            x,
            y + 67.,
            401.,
            18.,
            PALE,
            if !g.partners.is_empty() {
                "Leaving ends this watch for everyone. Your records and this valley stay available."
            } else {
                "Your keeper loses all gear and skills. Your record and this valley stay available."
            },
        );
        if c.button([x, y + 138., 187., 43.], "Keep watch", true) {
            s.close();
        }
        if c.button([x + 200., y + 138., 201., 43.], "Leave for title", false) {
            s.restart(g, false);
        }
        return false;
    }
    if s.screen == Screen::Defeat {
        let (x, y) = c.dialog(490., 463.);
        c.crest(mid, y + 29., 28.);
        c.serif(
            mid,
            y + 98.,
            C,
            30.,
            PAPER,
            if g.gate <= 0. {
                "The keep falls"
            } else {
                "Your watch ends"
            },
        );
        c.text(
            mid,
            y + 146.,
            C,
            19.,
            PALE,
            format!("Wave {}    ·    {}", g.wave, wave_name(g.wave)),
        );
        for (i, (name, value)) in [
            ("Repelled", g.cleared),
            ("Slain", g.kills),
            if !g.partners.is_empty() {
                ("Revives", g.fort.saved)
            } else {
                ("Best watch", s.opts.best)
            },
        ]
        .into_iter()
        .enumerate()
        {
            let dx = mid + (i as f32 - 1.) * 136.;
            c.bold(dx, y + 205., C, 27., BRASS, value);
            c.text(dx, y + 234., C, 16., GREY, name);
        }
        if !g.partners.is_empty() {
            let vote = if s.lan.voting() {
                "Waiting for team   ·   Cancel with Enter"
            } else if s.lan.partner_ready() {
                "Team ready   ·   Retry with Enter"
            } else {
                "Vote to retry together    ·    Enter"
            };
            if c.button([x, y + 280., 422., 50.], vote, true) || c.hit(Enter) {
                s.lan.toggle(g);
            }
            if c.button([x, y + 343., 422., 42.], "Leave co-op    ·    Esc", false) || c.hit(Escape)
            {
                s.restart(g, false);
            }
            return false;
        }
        if c.button([x, y + 280., 422., 50.], "Retry valley    ·    Enter", true) || c.hit(Enter) {
            s.restart(g, false);
            s.start(g);
        }
        if c.button([x, y + 343., 205., 42.], "Change keeper", false) || c.hit(Escape) {
            s.restart(g, false);
        }
        if c.button([x + 217., y + 343., 205., 42.], "New valley", false) {
            s.restart(g, true);
        }
        return false;
    }
    let (x, y) = c.dialog(452., 600.);
    c.serif(x, y + 20., L, 32., PAPER, "Paused");
    c.text(
        x + 384.,
        y + 23.,
        R,
        15.,
        GREY,
        format!("Valley  {:06}", g.valley.seed),
    );
    if c.button([x, y + 75., 384., 51.], "Resume    ·    Esc", true) || c.hit(Enter) {
        s.close();
    }
    if c.button([x, y + 139., 186., 41.], "How to play", false) || c.hit(F1) {
        s.show(Screen::Help);
    }
    if c.button([x + 198., y + 139., 186., 41.], "Key bindings", false) {
        s.show(Screen::Bindings);
    }
    slider(c, x, y + 236., "Volume", &mut s.opts.volume);
    slider(c, x, y + 279., "Music", &mut s.opts.music);
    toggle(c, x, y + 313., 100., "Sound", &mut s.opts.sound_on);
    toggle(c, x + 112., y + 313., 99., "Shake", &mut s.opts.shake);
    toggle(
        c,
        x + 216.,
        y + 313.,
        165.,
        "Damage numbers",
        &mut s.opts.damage,
    );
    c.line(x, y + 376., x + 384., y + 376., 1., fade(PALE, 55));
    c.text(
        mid,
        y + 403.,
        C,
        16.,
        PALE,
        "F10   Mute       ·       F11   Fullscreen       ·       F3   Stats",
    );
    c.text(
        mid,
        y + 442.,
        C,
        16.,
        GREY,
        format!(
            "Wave {}     ·     {} slain     ·     Best watch {}",
            g.wave, g.kills, s.opts.best
        ),
    );
    if c.button([x, y + 492., 384., 45.], "End run", false) {
        s.show(Screen::Abandon);
    }
    false
}

pub(super) fn help(c: &Canvas, s: &mut Session) {
    let (x, y) = c.dialog(872., 670.);
    c.serif(x, y + 19., L, 32., PAPER, "Keep the gate");
    c.text(
        x,
        y + 66.,
        L,
        19.,
        PALE,
        "You lose if all keepers fall or the keep breaks. The ward returns after each wave.",
    );
    let key = |i| s.opts.key(i);
    for (i,(name,info)) in [
        ("Prepare",format!("Search the valley. Press {} at the stall to trade. K opens skills. Rank 2 unlocks a second action.",key(12))),
        ("Choose a road",format!("Check M for the red route. Press {} to recall before a wave. Press {} when ready.",key(14),key(13))),
        ("Intercept",format!("Meet raiders on the road. Hold {} and release for a heavy hit. Dodge red warnings or parry at impact.",key(20))),
        ("Friendly fire",format!("Fire spreads. Water conducts. Allies take full damage. Hold {} beside a fallen keeper to revive them.",key(12))),
        ("Rebuild",format!("Hold {} beside a damaged wall, house or keep. Repairs cost one salvage or four gold.",key(12)))
    ].into_iter().enumerate() {
        let v=y+116.+i as f32*95.;
        c.bold(x,v,L,18.,BRASS,name);
        c.prose(x,v+17.,412.,17.,PALE,info);
    }
    let group = |r: &[usize]| r.iter().map(|&i| key(i)).collect::<Vec<_>>().join("  ");
    for (i, (what, how)) in [
        ("Move", group(&[0, 1, 2, 3])),
        ("Sprint / dodge", format!("{}  /  {}", key(4), key(5))),
        ("Aim / zoom", "Mouse  /  wheel".into()),
        ("Weapon / guard", "Left  /  right click".into()),
        ("Jump twice / dive", format!("{}  /  Left click", key(19))),
        ("Charge", key(20)),
        (
            "Fireball / sun lance",
            format!("{}  /  {}", key(21), key(22)),
        ),
        ("Actions", group(&SKILL_KEYS)),
        ("Heal / oil / shock", group(&BELT_KEYS[..3])),
        ("Tonic / powder", group(&BELT_KEYS[3..])),
        ("Interact", key(12)),
        ("Ring / recall", format!("{}  /  {}", key(13), key(14))),
        ("Skills / gear", "K  /  Tab".into()),
        ("Valley map", "M".into()),
        ("Pause / help", "Esc  /  F1".into()),
    ]
    .into_iter()
    .enumerate()
    {
        let v = y + 111. + i as f32 * 31.;
        c.text(x + 459., v, L, 17., PALE, what);
        c.bold(x + 802., v, R, 17., PAPER, how);
    }
    if c.button([x + 593., y + 568., 210., 42.], "Back    ·    Esc", true)
        || c.hit(F1)
        || c.hit(Enter)
    {
        s.close();
    }
}

pub(super) fn bindings(c: &Canvas, s: &mut Session) {
    let (x, y) = c.dialog(760., 700.);
    c.serif(x, y + 16., L, 31., PAPER, "Key bindings");
    c.text(
        x,
        y + 67.,
        L,
        17.,
        PALE,
        "Select a key to replace it. If another action uses that key, the two actions swap.",
    );
    if let Some(i) = s.binding
        && let Some(&k) = c.keys.get_just_pressed().next()
    {
        if k == Escape || s.opts.bind(i, k) {
            s.binding = None;
            s.feedback.clear();
        } else {
            s.say("Reserved key. Choose another or press Esc.");
        }
    }
    for (i, name) in ACTIONS.iter().enumerate() {
        let u = x + (i / 12) as f32 * 365.;
        let v = y + 91. + (i % 12) as f32 * 39.;
        let waiting = s.binding == Some(i);
        c.bold(u, v + 19., L, 17., if waiting { BRASS } else { PALE }, name);
        if c.button(
            [u + 153., v, 174., 38.],
            if waiting {
                "Press a key".into()
            } else {
                s.opts.key(i)
            },
            waiting,
        ) {
            s.binding = Some(i);
        }
    }
    c.text(
        x,
        y + 572.,
        L,
        16.,
        if s.feedback.is_empty() { GREY } else { ROSE },
        if s.feedback.is_empty() {
            "K, M, Tab, Esc, Enter and function keys stay fixed."
        } else {
            &s.feedback
        },
    );
    if c.button([x, y + 604., 216., 40.], "Restore defaults", false) {
        s.opts.keys = Preferences::default().keys;
        s.binding = None;
        s.feedback.clear();
    }
    if c.button([x + 494., y + 604., 198., 40.], "Back    ·    Esc", true) {
        s.close();
    }
}
