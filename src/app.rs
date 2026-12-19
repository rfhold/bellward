use crate::preferences::{BELT_KEYS, SKILL_KEYS};
use crate::{game::*, gear::*, preferences::Preferences, valley::*};
use bevy::{
    camera::ScalingMode,
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    window::{CursorOptions, MonitorSelection, PrimaryWindow, WindowMode},
};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Title,
    Lan,
    Playing,
    Skills,
    Gear,
    Shop,
    Map,
    Pause,
    Help,
    Defeat,
    Abandon,
    Bindings,
}

#[derive(Resource)]
pub struct Session {
    pub lan: crate::lan::Lan,
    pub screen: Screen,
    pub prev: Screen,
    pub index: usize,
    pub scroll: usize,
    pub tab: usize,
    pub feedback: String,
    pub message_time: f32,
    pub clock: f32,
    pub entered: f32,
    pub marker: Option<Vec2>,
    pub opts: Preferences,
    pub binding: Option<usize>,
    pub preview: Option<Item>,
    pub turntable: f32,
    pub purchase: Option<(usize, Item)>,
    pub debug: bool,
    pub fps: f32,
    pub mouse_lock: bool,
    pending_tap: Option<(Interaction, f32)>,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            lan: default(),
            screen: Screen::Title,
            prev: Screen::Title,
            index: 0,
            scroll: 0,
            tab: 0,
            feedback: String::new(),
            message_time: 0.,
            clock: 0.,
            entered: -1.,
            marker: None,
            opts: default(),
            binding: None,
            preview: None,
            turntable: -0.38,
            purchase: None,
            debug: false,
            fps: 0.,
            mouse_lock: true,
            pending_tap: None,
        }
    }
}

impl Session {
    pub fn load() -> Self {
        Self {
            opts: Preferences::load(),
            ..default()
        }
    }
    pub fn show(&mut self, screen: Screen) {
        self.entered = self.clock;
        self.prev = self.screen;
        self.screen = screen;
        self.index = 0;
        self.scroll = 0;
        self.tab = 0;
        self.binding = None;
        self.preview = None;
        self.turntable = -0.38;
        self.purchase = None;
        self.feedback.clear();
        self.mouse_lock = true;
        self.pending_tap = None;
    }
    fn interact_input(
        &mut self,
        g: &Game,
        keys: &ButtonInput<KeyCode>,
    ) -> (Option<Interaction>, bool) {
        let held = self.opts.pressed(keys, 12);
        if self.opts.hit(keys, 12)
            && let Some(tap) = g.closest()
        {
            if !held || g.assistance().is_none() {
                return (Some(tap), false);
            }
            self.pending_tap = Some((tap, self.clock + 0.23));
        }
        if let Some((tap, until)) = self.pending_tap {
            if self.clock >= until || g.closest() != Some(tap) {
                self.pending_tap = None;
            } else if held {
                return (None, false);
            } else {
                self.pending_tap = None;
                return (Some(tap), false);
            }
        }
        (None, held)
    }
    pub fn say(&mut self, text: impl Into<String>) {
        self.feedback = text.into();
        self.message_time = self.clock + 2.6;
    }
    pub fn title(&self) -> bool {
        matches!(self.screen, Screen::Title | Screen::Lan)
            || (matches!(self.screen, Screen::Help | Screen::Bindings)
                && self.prev == Screen::Title)
    }
    pub fn keeper_position(&self, g: &Game) -> Vec2 {
        match self.screen {
            Screen::Shop => SHOP + Vec2::new(1.4, 3.05),
            Screen::Gear => START,
            _ => g.hero.p,
        }
    }
    pub fn start(&mut self, game: &mut Game) {
        self.show(Screen::Playing);
        self.marker = None;
        game.sound("skill");
    }
    pub fn restart(&mut self, game: &mut Game, reroll: bool) {
        self.lan = default();
        let seed = if reroll { new_seed() } else { game.valley.seed };
        *game = Game::new(seed, game.kit.calling, game.kit.patron);
        self.marker = None;
        self.show(Screen::Title);
    }
    pub fn close(&mut self) {
        let target = match self.screen {
            Screen::Lan => {
                self.lan = default();
                Screen::Title
            }
            Screen::Help | Screen::Bindings => self.prev,
            Screen::Abandon => Screen::Pause,
            _ => Screen::Playing,
        };
        self.show(target);
    }
}

pub fn new_seed() -> u64 {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    Dice(t as u64).next() % 1_000_000
}
pub fn choose(g: &mut Game, calling: Calling, patron: Patron) {
    g.kit = Kit::new(calling, patron);
    g.hero = Hero::new(&g.kit);
    g.sound("coin");
}

#[derive(Resource)]
pub struct View {
    pub focus: Vec3,
    pub span: f32,
    pub zoom: f32,
    pub aim: Vec2,
    pub angle: f32,
    pub yaw: f32,
    pub aspect: f32,
    pub cursor: Option<Vec2>,
}
impl Default for View {
    fn default() -> Self {
        Self {
            focus: Vec3::ZERO,
            span: 18.,
            zoom: 15.2,
            aim: START + Vec2::Y,
            angle: 0.96,
            yaw: 0.,
            aspect: 1.6,
            cursor: None,
        }
    }
}

impl View {
    pub fn visible(&self, p: Vec2) -> bool {
        let d = (p - self.focus.xz()).abs();
        d.x < self.aspect * self.span * 0.5 + 15. && d.y < self.span * 0.74 + 16.
    }
    pub fn project(&self, p: Vec3) -> Vec2 {
        let d = Quat::from_rotation_y(-self.yaw) * (p - self.focus);
        Vec2::new(d.x, d.z * self.angle.sin() - d.y * self.angle.cos()) / self.span
    }
    fn point(&self, g: &Game, cursor: Vec2) -> Vec2 {
        let (s, c) = self.angle.sin_cos();
        let offset = cursor * self.span;
        let projected =
            |h| self.focus.xz() + Vec2::new(offset.x, (offset.y + (h - self.focus.y) * c) / s);
        let mut h = 9.;
        while h > -1.8 && g.valley.floor(projected(h)) < h {
            h -= 0.17;
        }
        for _ in 0..4 {
            h = h * 0.5 + 0.5 * g.valley.floor(projected(h));
        }
        let mut target = projected(h);
        let mut best = f32::MAX;
        for enemy in &g.enemies {
            let p = enemy.aim_point(&g.valley);
            let score = self.project(p).distance(cursor) * self.span / (enemy.radius() + 0.39);
            if score < 1. && score < best {
                best = score;
                target = enemy.p;
            }
        }
        target
    }
}

#[allow(clippy::too_many_arguments)]
pub fn drive(
    time: Res<Time>,
    mut session: ResMut<Session>,
    mut game: ResMut<Game>,
    mut view: ResMut<View>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    primary: Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    use KeyCode::*;
    let (mut window, mut cursor) = primary.into_inner();
    let dt = time.delta_secs().min(0.1);
    session.lan.local = default();
    session.clock += dt;
    if dt > 0. {
        session.fps += (dt.recip() - session.fps) * (4. * dt).min(1.);
    }
    if keys.just_pressed(F11) {
        window.mode = if window.mode == WindowMode::Windowed {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
    }
    if keys.just_pressed(F3) {
        session.debug = !session.debug;
    }
    if keys.just_pressed(F10) {
        session.opts.sound_on = !session.opts.sound_on;
    }
    let size = window.size().max(Vec2::ONE);
    view.aspect = size.x / size.y;
    view.cursor = window.cursor_position().map(|p| (p - size * 0.5) / size.y);
    cursor.visible = session.screen != Screen::Playing || !window.focused;
    if session.screen != Screen::Playing {
        return;
    }
    if !window.focused {
        session.show(Screen::Pause);
        return;
    }
    for (key, screen) in [
        (Escape, Screen::Pause),
        (KeyK, Screen::Skills),
        (KeyM, Screen::Map),
        (Tab, Screen::Gear),
        (F1, Screen::Help),
    ] {
        if keys.just_pressed(key) {
            session.show(screen);
            return;
        }
    }
    if !buttons.any_pressed([MouseButton::Left, MouseButton::Right, MouseButton::Middle]) {
        session.mouse_lock = false;
    }
    let scroll = wheel.delta.y
        * if wheel.unit == MouseScrollUnit::Pixel {
            0.018
        } else {
            1.
        };
    view.zoom = (view.zoom - scroll * 1.6).clamp(5.2, 35.);
    view.aim = if let Some(c) = view.cursor {
        view.point(&game, c)
    } else {
        game.hero.p + game.hero.face * 5.
    };
    if session.opts.hit(&keys, 14) {
        session.order(&mut game, Order::Recall);
    }
    let mut bell = session.opts.hit(&keys, 13);
    let (action, assist) = session.interact_input(&game, &keys);
    if let Some(action) = action {
        if action == Interaction::Shop {
            session.show(Screen::Shop);
            game.sound("coin");
            return;
        }
        if action == Interaction::Bell {
            bell = true;
        } else {
            session.order(&mut game, Order::Interact);
        }
    }
    if bell {
        if !game.partners.is_empty() {
            session.lan.toggle(&game);
        } else {
            game.ring();
        }
    }
    let opts = &session.opts;
    let axis = |pos, neg| (opts.pressed(&keys, pos) as i8 - opts.pressed(&keys, neg) as i8) as f32;
    let mouse = |b| {
        !session.mouse_lock
            && view.cursor.is_some()
            && (buttons.pressed(b) || buttons.just_pressed(b))
    };
    let attack = mouse(MouseButton::Left);
    let control = Control {
        movement: Vec2::new(axis(3, 1), axis(2, 0)),
        aim: view.aim,
        attack,
        attack_pressed: attack && buttons.just_pressed(MouseButton::Left),
        guard: mouse(MouseButton::Right),
        sprint: opts.pressed(&keys, 4),
        dodge: opts.hit(&keys, 5),
        vault: opts.hit(&keys, 19),
        fireball: opts.pressed(&keys, 21) || opts.hit(&keys, 21) || mouse(MouseButton::Forward),
        beam: opts.pressed(&keys, 22) || opts.hit(&keys, 22) || mouse(MouseButton::Back),
        power: opts.pressed(&keys, 20)
            || mouse(MouseButton::Middle)
            || (game.hero.charge > 0. && buttons.pressed(MouseButton::Middle)),
        assist,
        hasten: opts.pressed(&keys, 13),
        spells: SKILL_KEYS.map(|i| opts.hit(&keys, i)),
        sustain: SKILL_KEYS.map(|i| opts.pressed(&keys, i)),
        use_item: BELT_KEYS.map(|i| opts.hit(&keys, i)),
    };
    if !game.partners.is_empty() {
        session.lan.local = control;
    } else {
        let mut controls = [Control::default(); crate::game::MAX_PLAYERS];
        controls[0] = control;
        game.advance(dt, controls);
    }
    if session.marker.is_some_and(|p| p.distance(game.hero.p) < 2.) {
        session.marker = None;
    }
    session.opts.best = session.opts.best.max(game.cleared);
    if game.phase == Phase::Fallen {
        session.show(Screen::Defeat);
    }
}

pub fn camera(
    time: Res<Time>,
    g: Res<Game>,
    s: Res<Session>,
    mut view: ResMut<View>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let v = &mut *view;
    let dt = time.delta_secs().min(0.1);
    if s.title() {
        v.yaw = 0.44 + (s.clock * 0.095).sin() * 0.085;
        v.angle = 0.60;
        v.span = (34.6 / v.aspect).max(21.9);
        v.focus = Vec3::new(-6.4, 3.1, -2.4);
    } else {
        let preview = matches!(s.screen, Screen::Shop | Screen::Gear);
        let inspect = s.screen == Screen::Gear;
        let span = if inspect {
            2.64
        } else if preview {
            4.38
        } else {
            v.zoom
        };
        let lift = (g.hero.foot_y(&g.valley) - g.valley.floor(g.hero.p)).max(0.);
        let lead = (g.hero.velocity * 0.052).clamp_length_max(span * 0.082);
        let target = g.valley.at(s.keeper_position(&g))
            + if preview {
                Vec3::new(-span * 0.345, 0.99, if inspect { -0.07 } else { -0.42 })
            } else {
                Vec3::new(lead.x, 0.8 + lift * (4.8 / span).clamp(0.23, 0.9), lead.y)
            };
        let cut = v.yaw != 0. || target.distance(v.focus) > 8.;
        v.yaw = 0.;
        let angle = if inspect {
            0.24
        } else if preview {
            0.36
        } else {
            0.49 + 0.49 * ((v.zoom - 5.2) / 13.5).clamp(0., 1.)
        };
        v.angle = if cut {
            angle
        } else {
            v.angle.lerp(angle, 1. - (-dt * 13.).exp())
        };
        v.span = if cut {
            span
        } else {
            v.span.lerp(span, 1. - (-dt * 14.).exp())
        };
        v.focus = if cut {
            target
        } else {
            v.focus.lerp(target, 1. - (-dt * 12.).exp())
        };
    }
    let mut center = v.focus;
    if s.opts.shake && s.screen == Screen::Playing {
        center += Vec3::new((g.time * 104.).sin(), 0., (g.time * 133.).cos()) * g.shake * 0.52;
    }
    let rot = Quat::from_rotation_y(v.yaw) * Quat::from_rotation_x(-v.angle);
    *transform = Transform::from_translation(center + rot * Vec3::Z * 52.).with_rotation(rot);
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        ortho.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: v.span,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ruined_shop_allows_taps_to_trade_and_holds_to_mend() {
        let mut s = Session::default();
        let mut g = Game::new(1813, Calling::Veteran, Patron::Hearth);
        g.hero.p = SHOP + Vec2::Y * 2.8;
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyF);
        assert_eq!(
            s.interact_input(&g, &keys),
            (Some(Interaction::Shop), false)
        );
        keys.reset_all();
        let stall = g.valley.plots.iter().position(|p| p.p == SHOP).unwrap();
        g.fort.houses[stall] = 0.;
        g.sync_damage();
        keys.press(KeyCode::KeyF);
        assert_eq!(s.interact_input(&g, &keys), (None, false));
        keys.clear();
        keys.release(KeyCode::KeyF);
        s.clock += 0.09;
        assert_eq!(
            s.interact_input(&g, &keys),
            (Some(Interaction::Shop), false)
        );

        keys.press(KeyCode::KeyF);
        assert_eq!(s.interact_input(&g, &keys), (None, false));
        keys.clear();
        s.clock += 0.31;
        let (tap, assist) = s.interact_input(&g, &keys);
        assert!(tap.is_none() && assist);
        let gold = g.kit.gold;
        g.advance_pair(
            0.82,
            Control {
                assist,
                ..default()
            },
            default(),
        );
        assert_eq!(g.kit.gold, gold - COST);
        assert!(!g.valley.walkable(SHOP));
        keys.release(KeyCode::KeyF);
        assert_eq!(s.interact_input(&g, &keys), (None, false));
    }
}
