use super::*;

const SIZE: usize = SIDE * 2;
const RED: Ink = ink(0xff513b);
const PIN: Ink = ink(0x50fffa);

#[derive(Default)]
pub(super) struct Atlas(Option<((u64, u32), egui::TextureHandle)>);

fn terrain(v: &Valley) -> egui::ColorImage {
    let mut map = egui::ColorImage::filled([SIZE; 2], BLACK);
    for (i, pixel) in map.pixels.iter_mut().enumerate() {
        let p = Vec2::new((i % SIZE) as f32, (i / SIZE) as f32) * 0.5 - Vec2::splat(EDGE + 0.25);
        let cell = v.cell(p);
        *pixel = if v.bridge(p) {
            ink(0xd49658)
        } else if v.water(p) {
            ink(0x429da7)
        } else if cell.cliff {
            ink(0x414646)
        } else if cell.road < 2. {
            ink(0xd4ba87)
        } else if cell.y > 5. {
            ink(0x99a56d)
        } else if cell.y > 1.5 {
            ink(0x7b905d)
        } else {
            ink(0x607c54)
        };
    }
    let mut paint = |p: Vec2, half: Vec2, color: Ink| {
        let center = (p + Vec2::splat(EDGE)) * 2.;
        let a = (center - half * 2.).max(Vec2::ZERO).as_uvec2();
        let b = (center + half * 2.)
            .min(Vec2::splat(SIZE as f32 - 1.))
            .as_uvec2();
        for y in a.y..=b.y {
            for x in a.x..=b.x {
                map[(x as usize, y as usize)] = color;
            }
        }
    };
    for t in v.trees.iter().filter(|t| t.fire >= 0.) {
        paint(t.p, Vec2::splat(0.64 * t.size), ink(0x3c6349));
    }
    for (i, plot) in v.plots.iter().enumerate() {
        if v.wrecked[i] {
            continue;
        }
        if i == 0 && v.openings.contains(&true) {
            for x in -9..=9 {
                for z in -5..=5 {
                    let p = KEEP + vec2(x as f32, z as f32);
                    if !v.walkable(p) {
                        paint(p, Vec2::splat(0.45), ink(0x738499));
                    }
                }
            }
            continue;
        }
        paint(plot.p, plot.half, ink(0x37434a));
        paint(
            plot.p,
            (plot.half - Vec2::splat(0.6)).max(Vec2::ZERO),
            ink(0x738499),
        );
    }
    map
}

impl Atlas {
    pub(super) fn display(&mut self, c: &Canvas, s: &Session, g: &Game, center: Vec2, size: f32) {
        let v = &g.valley;
        let key = (v.seed, v.topology);
        let (stored, handle) = self.0.get_or_insert_with(|| {
            (
                key,
                c.p.ctx()
                    .load_texture("valley", terrain(v), egui::TextureOptions::LINEAR),
            )
        });
        if *stored != key {
            handle.set_partial([0, 0], terrain(v), egui::TextureOptions::LINEAR);
            *stored = key;
        }
        let id = handle.id();
        let large = size > 300.;
        let scale = size / (EDGE * 2.);
        let to = |p: Vec2| center + p * scale;
        let x = center.x - size / 2.;
        let y = center.y - size / 2.;
        let stroke = if large { 3. } else { 1.6 };
        c.rect([x - 5., y - 5., size + 10., size + 10.], 5., BACK);
        c.p.image(
            id,
            c.area([x, y, size, size]),
            egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
            Ink::WHITE,
        );
        c.frame([x, y, size, size], 0., 1., fade(BRASS, 108));
        if g.phase != Phase::Restore {
            for &lane in &g.lanes {
                if g.on_road(lane) == 0 {
                    continue;
                }
                let path = &g.routes[lane];
                let color = if g.phase == Phase::Siege {
                    fade(RED, 138)
                } else {
                    ink(0xff7749)
                };
                let mut step = 0;
                for pair in path.windows(2) {
                    let from = to(pair[0]);
                    let end = to(pair[1]);
                    let n = (from.distance(end) / (scale * 1.4)).ceil().max(1.) as usize;
                    for j in 0..n {
                        let a = from.lerp(end, j as f32 / n as f32);
                        let b = from.lerp(end, (j + 1) as f32 / n as f32);
                        let stripe = (step - (s.clock * 11.) as i32).rem_euclid(10);
                        step += 1;
                        if stripe < 6 {
                            c.line(a.x, a.y, b.x, b.y, stroke + 1.8, fade(BLACK, 206));
                            c.line(
                                a.x,
                                a.y,
                                b.x,
                                b.y,
                                stroke,
                                if stripe == 0 { PAPER } else { color },
                            );
                        }
                    }
                }
                let p = to(v.breaches[lane]);
                let r = if large { 10. } else { 6. };
                c.dot(p.x, p.y, r + 1.5, BLACK);
                c.ring(p.x, p.y, r, 2., RED);
                c.diamond(p.x, p.y, r * 0.57, ROSE);
            }
        }
        for (i, chest) in v.chests.iter().enumerate() {
            if g.fort.smashed[i] || (!large && chest.p.length() < 12.) {
                continue;
            }
            let p = to(chest.p);
            chest_icon(c, p, if large { 6. } else { 3.2 }, chest.full);
        }
        if large {
            for (plot, &hp) in v.plots.iter().zip(&g.fort.houses) {
                if hp < HOUSE_HP {
                    let p = to(plot.p);
                    c.diamond(p.x, p.y, 7., BLACK);
                    c.diamond(p.x, p.y, 5., if hp <= 0. { RED } else { BRASS });
                }
            }
            for &p in &v.bells {
                let pt = to(p);
                c.dot(pt.x, pt.y, 8.5, BLACK);
                c.bell(pt.x, pt.y, 7.4, PAPER);
            }
            let shop = to(SHOP);
            c.dot(shop.x, shop.y, 10., BLACK);
            c.scales(shop.x, shop.y, 8.5, MINT);
        }
        let gate = to(Vec2::new(0., if large { -8. } else { -12. }));
        let r = if large { 10. } else { 6.4 };
        c.dot(gate.x, gate.y, r + 2., BLACK);
        c.towers(
            gate.x,
            gate.y,
            r,
            if g.gate_flash > 0. { RED } else { BRASS },
        );
        for e in &g.enemies {
            let p = to(e.p);
            let r = if large { 5.6 } else { 3.5 };
            if e.boss {
                c.diamond(p.x, p.y, r * 2., BLACK);
                c.diamond(p.x, p.y, r * 1.53, RED);
                c.dot(p.x, p.y, r * 0.6, PAPER);
            } else {
                c.dot(p.x, p.y, r + 1., BLACK);
                c.dot(p.x, p.y, r, RED);
            }
        }
        if let Some((hit, remaining)) = g.fort.alarm {
            let p = to(hit);
            let radius = r * (1.6 + (remaining * 1.6).fract());
            c.ring(p.x, p.y, radius, 4., BLACK);
            c.ring(p.x, p.y, radius, 2., BRASS);
        }
        let player = to(g.hero.p);
        for a in &g.partners {
            let p = to(a.hero.p);
            let down = a.hero.collapsed();
            let size = if down { r * 1.42 } else { r };
            c.diamond(p.x, p.y, size + 2., BLACK);
            c.diamond(p.x, p.y, size, keeper_color(a.id));
            if down {
                c.line(p.x - size * 0.51, p.y, p.x + size * 0.51, p.y, 2., BLACK);
                c.line(p.x, p.y - size * 0.51, p.x, p.y + size * 0.51, 2., BLACK);
            }
        }
        if let Some(marker) = s.marker {
            let m = to(marker);
            c.diamond(m.x, m.y, r + 1., BLACK);
            c.diamond(m.x, m.y, r - 1., PIN);
            c.diamond(m.x, m.y, r * 0.4, BLACK);
        }
        let f = g.hero.face;
        for (r, col) in [(r + 2.4, BLACK), (r, PAPER)] {
            let a = player + f * r * 1.45;
            let b = player - f * r * 0.72 + f.perp() * r * 0.74;
            let d = player - f * r * 0.72 - f.perp() * r * 0.74;
            c.poly(&[a.into(), b.into(), d.into()], col);
        }
        c.rect([x + 5., y + 5., 21., 22.], 4., BACK);
        c.bold(x + 15.5, y + 16., C, 14., PAPER, "N");
    }
}

fn chest_icon(c: &Canvas, p: Vec2, r: f32, full: bool) {
    c.rect(
        [
            p.x - r - 1.,
            p.y - r * 0.73 - 1.,
            r * 2. + 2.,
            r * 1.46 + 2.,
        ],
        1.,
        BLACK,
    );
    let a = [p.x - r, p.y - r * 0.73, r * 2., r * 1.46];
    if full {
        c.rect(a, 1., BRASS);
        c.line(p.x - r, p.y, p.x + r, p.y, 1., BLACK);
    } else {
        c.frame(a, 1., 1., GREY);
    }
}
pub(super) fn full(c: &Canvas, s: &mut Session, g: &Game, map: &mut Atlas) {
    let (x, y) = c.dialog(991., 700.);
    let mid = Vec2::new(x + 318., y + 320.);
    let size = 628.;
    let a = [mid.x - size * 0.5, mid.y - size * 0.5, size, size];
    if c.hover(a) {
        c.p.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        if c.click {
            s.marker = Some((c.mouse - mid) * (EDGE * 2. / size));
        }
    }
    if c.right || c.hit(Backspace) {
        s.marker = None;
    }
    map.display(c, s, g, mid, size);
    let left = x + 669.;
    c.serif(left, y + 20., L, 29., PAPER, "The valley");
    c.text(
        left,
        y + 59.,
        L,
        16.,
        GREY,
        format!("Seed  {:06}", g.valley.seed),
    );
    c.bold(
        left,
        y + 113.,
        L,
        15.,
        BRASS,
        format!(
            "WAVE  {}    /    {} FOES",
            g.wave,
            g.roster.len() - g.incoming + g.enemies.len()
        ),
    );
    c.bold(left, y + 145., L, 22., PAPER, wave_name(g.wave));
    for (j, &lane) in g.lanes.iter().enumerate() {
        let v = y + 182. + j as f32 * 26.;
        c.diamond(left + 6., v, 5., ROSE);
        c.text(
            left + 23.,
            v,
            L,
            16.,
            PALE,
            format!("{} · {}", ROADS[lane], WALLS[lane]),
        );
        let n = g.on_road(lane);
        c.text(left + 240., v, R, 16., GREY, format!("× {n}"));
    }
    c.line(left, y + 280., left + 246., y + 280., 1., fade(GREY, 85));
    for (i, name) in [
        "Keep",
        "Bell & Brass",
        "Bell shrine",
        "Full chest",
        "Empty chest",
        "Waypoint",
    ]
    .iter()
    .enumerate()
    {
        let v = y + 306. + i as f32 * 26.;
        let u = left + 10.;
        match i {
            0 => c.towers(u, v, 10., BRASS),
            1 => c.scales(u, v, 10., MINT),
            2 => c.bell(u, v, 10., PAPER),
            3 | 4 => chest_icon(c, Vec2::new(u, v), 8., i == 3),
            _ => {
                c.diamond(u, v, 8., PIN);
                c.diamond(u, v, 4., BLACK);
            }
        }
        c.text(left + 34., v, L, 17., PALE, name);
    }
    if let Some(p) = s.marker {
        c.bold(
            left + 241.,
            y + 436.,
            R,
            16.,
            MINT,
            format!("{:.0} m", p.distance(g.hero.p)),
        );
    }
    if !g.partners.is_empty() {
        for (i, a) in g.partners.iter().enumerate() {
            c.diamond(
                left + 10. + i as f32 * 18.,
                y + 462.,
                7.,
                keeper_color(a.id),
            );
        }
        c.text(left + 52., y + 462., L, 17., PALE, "Teammates");
    }
    for (i, &hp) in g.fort.walls.iter().enumerate() {
        let u = left + (i % 2) as f32 * 131.;
        let v = y + 490. + (i / 2) as f32 * 32.;
        c.text(u, v, L, 14., PAPER, WALLS[i]);
        c.bar(
            [u, v + 12., 110., 4.],
            hp / WALL_HP,
            if hp < 35. { ROSE } else { BRASS },
        );
    }
    c.prose(
        left,
        y + 550.,
        248.,
        15.,
        GREY,
        "Click to mark. Right-click to clear.",
    );
    if c.button([left, y + 587., 248., 45.], "Back    ·    M", true) || c.hit(KeyM) {
        s.close();
    }
}
