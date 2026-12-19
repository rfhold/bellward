use crate::{
    app::{self, Screen, Session, View},
    game::*,
    gear::*,
    preferences::{ACTIONS, BELT_KEYS, Preferences, SKILL_KEYS},
    siege::wave_name,
    valley::*,
};
use KeyCode::*;
use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPostUpdateSet, EguiPrimaryContextPass,
    egui::{self, Align2, Color32 as Ink, FontFamily, FontId, Painter, Pos2, Stroke},
};

mod atlas;
mod hud;
mod icons;
mod lobby;
mod menus;
mod shop;

pub struct Interface;
impl Plugin for Interface {
    fn build(&self, app: &mut App) {
        // Upload new glyphs and minimap edits before this frame's asset extraction.
        app.configure_sets(
            PostUpdate,
            EguiPostUpdateSet::PostProcessOutput.before(bevy::asset::AssetEventSystems),
        )
        .add_systems(EguiPrimaryContextPass, draw);
    }
}

const PAPER: Ink = ink(0xfff5dc);
const PALE: Ink = ink(0xc2d1d2);
const GREY: Ink = ink(0x9cb1b9);
const BRASS: Ink = ink(0xffd280);
const MINT: Ink = ink(0x8ee9d3);
fn keeper_color(id: crate::game::KeeperId) -> Ink {
    match id {
        0 => BRASS,
        1 => MINT,
        _ => ink(0xd7b0ff),
    }
}
const ROSE: Ink = ink(0xff9685);
const BLACK: Ink = ink(0x101920);
const PANEL: Ink = Ink::from_rgba_premultiplied(15, 25, 34, 238);
const BACK: Ink = Ink::from_rgba_premultiplied(14, 23, 31, 209);
const L: Align2 = Align2::LEFT_CENTER;
const C: Align2 = Align2::CENTER_CENTER;
const R: Align2 = Align2::RIGHT_CENTER;

const fn ink(hex: u32) -> Ink {
    Ink::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
fn fade(c: Ink, a: u8) -> Ink {
    Ink::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, data) in [
        (
            "regular",
            include_bytes!("../assets/fonts/Lato-Regular.ttf").as_slice(),
        ),
        (
            "bold",
            include_bytes!("../assets/fonts/Lato-Bold.ttf").as_slice(),
        ),
        (
            "serif",
            include_bytes!("../assets/fonts/Cinzel.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(data).into());
        let mut list = fonts.families[&FontFamily::Proportional].clone();
        list.insert(0, name.into());
        fonts.families.insert(FontFamily::Name(name.into()), list);
    }
    ctx.set_fonts(fonts);
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut contexts: EguiContexts,
    mut initialized: Local<bool>,
    mut atlas: Local<atlas::Atlas>,
    mut drag_start: Local<Option<Pos2>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut s: ResMut<Session>,
    mut g: ResMut<Game>,
    view: Res<View>,
    mut exit: MessageWriter<AppExit>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if !*initialized {
        fonts(ctx);
        *initialized = true;
        return Ok(());
    }
    let size = ctx.content_rect().size();
    if size.min_elem() < 1. {
        return Ok(());
    }
    let scale = (size.y / 800.).min(size.x / 1040.);
    let (mouse, clicked, held, right, wheel) = ctx.input(|i| {
        (
            i.pointer.hover_pos(),
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.secondary_pressed(),
            i.raw_scroll_delta.y,
        )
    });
    let active = s.entered != s.clock && ctx.current_pass_index() == 0;
    let fitting = matches!(s.screen, Screen::Gear | Screen::Shop);
    if !held || (!fitting && s.screen != Screen::Pause) || s.entered == s.clock {
        *drag_start = None;
    }
    if active && clicked && (fitting || s.screen == Screen::Pause) {
        *drag_start = mouse;
    }
    if active && fitting && drag_start.is_some_and(|p| p.x > 490. * scale) {
        s.turntable += ctx.input(|i| i.pointer.delta().x) * 0.012 / scale;
    }
    if fitting && right {
        s.turntable = -0.38;
    }
    let ui = Canvas {
        p: ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            "bellward".into(),
        )),
        scale,
        w: size.x / scale,
        h: size.y / scale,
        keys: &keys,
        active,
        mouse: mouse
            .map(|p| Vec2::new(p.x, p.y) / scale)
            .unwrap_or(Vec2::splat(-10000.)),
        click: active && clicked,
        drag_start: *drag_start,
        right: active && right,
        wheel,
    };
    if ui.hit(Escape)
        && s.binding.is_none()
        && !matches!(s.screen, Screen::Title | Screen::Playing | Screen::Defeat)
    {
        s.close();
    }
    let quit = match s.screen {
        Screen::Title => menus::title(&ui, &mut s, &mut g),
        Screen::Lan => {
            lobby::show(&ui, &mut s, &g);
            false
        }
        Screen::Pause | Screen::Defeat | Screen::Abandon => menus::pause(&ui, &mut s, &mut g),
        _ => {
            match s.screen {
                Screen::Playing => hud::play(&ui, &s, &g, &view, &mut atlas),
                Screen::Gear | Screen::Shop => shop::inventory(&ui, &mut s, &mut g),
                Screen::Skills => shop::skills(&ui, &mut s, &mut g),
                Screen::Map => atlas::full(&ui, &mut s, &g, &mut atlas),
                Screen::Help => menus::help(&ui, &mut s),
                Screen::Bindings => menus::bindings(&ui, &mut s),
                _ => (),
            }
            false
        }
    };
    if quit {
        exit.write(AppExit::Success);
    }
    if s.debug {
        let t = format!(
            "{:.0} fps    ({:.1}, {:.1})    {:.1} m    #{:06}",
            s.fps, g.hero.p.x, g.hero.p.y, view.span, g.valley.seed
        );
        ui.rect([ui.w - 296., ui.h - 27., 296., 27.], 0., BLACK);
        ui.text(ui.w - 10., ui.h - 14., R, 14., MINT, t);
    }
    Ok(())
}

type Area = [f32; 4];
#[derive(Clone)]
struct Canvas<'a> {
    p: Painter,
    scale: f32,
    w: f32,
    h: f32,
    mouse: Vec2,
    click: bool,
    drag_start: Option<Pos2>,
    right: bool,
    wheel: f32,
    active: bool,
    keys: &'a ButtonInput<KeyCode>,
}

impl Canvas<'_> {
    fn pos(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(x * self.scale, y * self.scale)
    }
    fn area(&self, [x, y, w, h]: Area) -> egui::Rect {
        egui::Rect::from_min_max(self.pos(x, y), self.pos(x + w, y + h))
    }
    fn center(&self) -> Vec2 {
        Vec2::new(self.w, self.h) * 0.5
    }
    fn project(&self, view: &View, p: Vec3) -> Vec2 {
        self.center() + view.project(p) * self.h
    }
    fn hit(&self, key: KeyCode) -> bool {
        self.active && self.keys.just_pressed(key)
    }
    fn hover(&self, [x, y, w, h]: Area) -> bool {
        (x..x + w).contains(&self.mouse.x) && (y..y + h).contains(&self.mouse.y)
    }
    fn clicked(&self, r: Area) -> bool {
        if !self.hover(r) {
            return false;
        }
        self.p.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        self.click
    }
    fn rect(&self, r: Area, radius: f32, col: Ink) {
        self.p.rect_filled(self.area(r), self.scale * radius, col);
    }
    fn frame(&self, r: Area, radius: f32, width: f32, col: Ink) {
        self.p.rect_stroke(
            self.area(r),
            self.scale * radius,
            Stroke::new(self.scale * width, col),
            egui::StrokeKind::Inside,
        );
    }
    fn gradient(&self, [x, y, w, h]: Area, left: Ink, right: Ink) {
        let mut mesh = egui::Mesh::default();
        for (a, b, c) in [
            (x, y, left),
            (x + w, y, right),
            (x + w, y + h, right),
            (x, y + h, left),
        ] {
            mesh.colored_vertex(self.pos(a, b), c);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(2, 3, 0);
        self.p.add(mesh);
    }
    fn dot(&self, x: f32, y: f32, r: f32, col: Ink) {
        self.p.circle_filled(self.pos(x, y), r * self.scale, col);
    }
    fn ring(&self, x: f32, y: f32, r: f32, width: f32, col: Ink) {
        self.p.circle_stroke(
            self.pos(x, y),
            r * self.scale,
            Stroke::new(width * self.scale, col),
        );
    }
    fn line(&self, x: f32, y: f32, ex: f32, ey: f32, width: f32, col: Ink) {
        self.p.line_segment(
            [self.pos(x, y), self.pos(ex, ey)],
            Stroke::new(width * self.scale, col),
        );
    }
    fn poly(&self, points: &[(f32, f32)], ink: Ink) {
        let path = points.iter().map(|&(x, y)| self.pos(x, y)).collect();
        self.p
            .add(egui::Shape::convex_polygon(path, ink, Stroke::NONE));
    }
    fn diamond(&self, x: f32, y: f32, r: f32, col: Ink) {
        self.poly(&[(x, y - r), (x + r, y), (x, y + r), (x - r, y)], col);
    }
    fn font(&self, size: f32, family: &'static str) -> FontId {
        FontId::new(size * self.scale, FontFamily::Name(family.into()))
    }
    fn text(&self, x: f32, y: f32, align: Align2, size: f32, col: Ink, t: impl ToString) {
        self.p
            .text(self.pos(x, y), align, t, self.font(size, "regular"), col);
    }
    fn bold(&self, x: f32, y: f32, align: Align2, size: f32, col: Ink, t: impl ToString) {
        self.p
            .text(self.pos(x, y), align, t, self.font(size, "bold"), col);
    }
    fn serif(&self, x: f32, y: f32, align: Align2, size: f32, col: Ink, t: impl ToString) {
        self.p
            .text(self.pos(x, y), align, t, self.font(size, "serif"), col);
    }
    fn prose(&self, x: f32, y: f32, width: f32, size: f32, col: Ink, t: impl ToString) {
        let g = self.p.layout(
            t.to_string(),
            self.font(size, "regular"),
            col,
            width * self.scale,
        );
        self.p.galley(self.pos(x, y), g, col);
    }
    fn tag(&self, x: f32, y: f32, size: f32, col: Ink, text: impl ToString) {
        let galley = self
            .p
            .layout_no_wrap(text.to_string(), self.font(size, "bold"), col);
        let w = galley.size().x / self.scale;
        self.rect(
            [x - w * 0.5 - 11., y - size * 0.5 - 6., w + 22., size + 12.],
            5.,
            BACK,
        );
        self.p
            .galley(self.pos(x, y) - galley.size() * 0.5, galley, col);
    }
    fn button(&self, r: Area, name: impl ToString, primary: bool) -> bool {
        let [x, y, w, h] = r;
        let hot = self.hover(r);
        let color = match (primary, hot) {
            (true, true) => ink(0xffe2a4),
            (true, false) => ink(0xf5c575),
            (false, true) => fade(PALE, 60),
            _ => fade(PALE, 24),
        };
        self.rect(r, 5., color);
        self.bold(
            x + w / 2.,
            y + h / 2.,
            C,
            if h > 43. { 19. } else { 16. },
            if primary { BLACK } else { PAPER },
            name,
        );
        self.clicked(r)
    }
    fn link(&self, r: Area, name: impl ToString) -> bool {
        let [x, y, w, h] = r;
        self.bold(
            x + w * 0.5,
            y + h * 0.5,
            C,
            16.,
            if self.hover(r) { BRASS } else { PALE },
            name,
        );
        self.clicked(r)
    }
    fn dialog(&self, w: f32, h: f32) -> (f32, f32) {
        self.rect([0., 0., self.w, self.h], 0., fade(BLACK, 128));
        let (x, y) = ((self.w - w) * 0.5, (self.h - h) * 0.5);
        self.rect([x, y, w, h], 10., PANEL);
        (x + 34., y + 30.)
    }
    fn bar(&self, r: Area, value: f32, col: Ink) {
        let [x, y, w, h] = r;
        self.rect(r, 1.5, fade(ink(0x05080d), 160));
        let filled = value.clamp(0., 1.) * w;
        if filled > 0. {
            self.rect([x, y, filled, h], 1.5, col);
        }
    }
}
