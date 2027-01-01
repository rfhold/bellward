//! The start screen. `--launcher` opens it: somebody picks a fight, plays it, and comes back.
//! `--island NAME` adds a button that opens that saved world. The fights are in `bots::fights`.
//!
//! Capture scenes: `launcher/Bosses/Against=Dragon/Place=Training field` shows the screen with these
//! cells chosen. `launcher-fight/...` plays that fight with a bot in the player's place, and
//! `launcher-pause/...`, `launcher-won/...`, `launcher-lost/...` and `launcher-draw/...` show the panels.
use super::*;
use crate::{
    grounds::{self, Session},
    keys::{Act, Now, Press},
    ui::{
        launcher::{Spot, spots},
        page::Page,
    },
};
use bellward_effects::{
    bots::{
        Bots,
        arena::Score,
        fights::{Fight, Kind, Row, Setup, stage},
    },
    sim::{DT, Server},
};
use serde_json::{Value, json};
use std::path::PathBuf;

/// What one can do with a fight that is over or stands still.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    On,
    Again,
    Change,
    Back,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Result {
    Won,
    Lost,
    Draw,
}
/// A fight that somebody plays, or that stands still behind the screen.
struct Bout {
    setup: Setup,
    sides: Vec<u8>,
    score: Score,
    start: u32,
    /// How it ended, after how many seconds, and how long ago.
    end: Option<(Result, f32, f32)>,
    age: f32,
}
pub struct Launcher {
    all: [Setup; 5],
    pub kind: usize,
    /// The screen is open. Otherwise somebody plays.
    pub open: bool,
    /// The row that the keys are on, 0 for the kinds, and the seat in it.
    pub row: usize,
    pub seat: usize,
    pub over: Option<Spot>,
    /// The place on the panel of a fight that the keys are on.
    pub deed: usize,
    seed: u32,
    bout: Option<Bout>,
    /// The fight that Esc goes back to.
    kept: Option<(Server, Bots, Bout)>,
    /// Counts the places that were shown, so each one is drawn.
    pub drawn: usize,
    file: Option<PathBuf>,
    /// The saved world of the button, and what went wrong with it.
    pub island: Option<String>,
    pub trouble: Option<String>,
    sails: bool,
    quits: bool,
}
/// Seconds of the line at the start, and from the end of a fight to its panel. Whoever still clicks
/// about them in the last moment chooses nothing.
pub const LINE: f32 = 5.;
const AFTER: f32 = 1.2;
const DEAF: f32 = 0.5;

/// The screen, if the start asked for it.
pub fn wish() -> Option<Launcher> {
    let args: Vec<_> = std::env::args().collect();
    args.iter().find(|a| *a == "--launcher")?;
    let mut all = Launcher::default();
    all.file = grounds::settings_path(|name| std::env::var_os(name))
        .map(|path| path.with_file_name("launcher.json"));
    if let Some(data) = all.file.as_ref().and_then(|path| std::fs::read(path).ok()) {
        match grounds::parse(&data) {
            Ok(file) => all.read(&file),
            Err(why) => warn!("The last choice of the launcher cannot be read: {why}"),
        }
    }
    let now = std::time::UNIX_EPOCH.elapsed();
    all.seed = now.map_or(all.seed, |t| t.as_millis() as u32);
    let at = args.iter().position(|a| a == "--island");
    all.island = at.and_then(|i| args.get(i + 1).cloned());
    Some(all)
}
impl Default for Launcher {
    fn default() -> Self {
        Self {
            all: Kind::ALL.map(Setup::usual),
            kind: 0,
            open: true,
            row: 0,
            seat: 0,
            over: None,
            deed: 0,
            seed: 35,
            bout: None,
            kept: None,
            drawn: 0,
            file: None,
            island: None,
            trouble: None,
            sails: false,
            quits: false,
        }
    }
}
impl Launcher {
    pub fn setup(&self) -> &Setup {
        &self.all[self.kind]
    }
    pub fn rows(&self) -> Vec<Row> {
        self.setup().rows()
    }
    /// A fight waits behind the screen.
    pub fn waits(&self) -> bool {
        self.kept.is_some()
    }
    /// Who is whose: `Some(true)` for those on the side of the player.
    pub fn friend(&self, id: usize) -> Option<bool> {
        let sides = &self.bout.as_ref()?.sides;
        Some(*sides.get(id)? == sides[0])
    }
    /// The line at the start, the place, and the seconds since then.
    pub fn line(&self) -> Option<(String, &'static str, f32)> {
        let b = self.bout.as_ref().filter(|b| !self.open && b.age < LINE)?;
        Some((b.setup.title(), b.setup.place(), b.age))
    }
    /// How the fight ended and after how many seconds, once its panel is there.
    pub fn end(&self) -> Option<(Result, f32)> {
        let (result, seconds, age) = self.bout.as_ref()?.end?;
        (!self.open && age >= AFTER).then_some((result, seconds))
    }
    /// What the panel over a fight offers now.
    pub fn deeds(&self, paused: bool) -> &'static [Deed] {
        use Deed::*;
        match self.end() {
            _ if self.open => &[],
            Some(_) => &[Again, Change, Back],
            None if paused => &[On, Again, Change, Back],
            None => &[],
        }
    }
    fn read(&mut self, file: &Value) {
        self.all = Kind::ALL.map(|kind| Setup::read(kind, &file[kind.name()]));
        let last = |kind: &Kind| file["last"].as_str() == Some(kind.name());
        self.kind = Kind::ALL.iter().position(last).unwrap_or(0);
    }
    fn write(&self) -> Value {
        let mut all = json!({ "last": Kind::ALL[self.kind].name() });
        for setup in &self.all {
            all[setup.kind.name()] = setup.write();
        }
        all
    }
    fn save(&self) {
        let Some(path) = &self.file else { return };
        let text = serde_json::to_vec_pretty(&self.write()).unwrap_or_default();
        if let Err(e) = grounds::replace(path, &text) {
            warn!("The choice of the launcher is not saved: {e}");
        }
    }
    /// The world has gone on by one tick.
    pub fn count(&mut self, server: &Server) {
        let Some(b) = self.bout.as_mut().filter(|b| b.end.is_none() && !self.open) else {
            return;
        };
        b.score.count(server, b.start);
        if b.setup.practice() {
            return;
        }
        let s = server.snapshot();
        let me = b.sides[0];
        let left = b.score.standing(server);
        let alone = b.setup.kind == Kind::All && s.actors[0].hp <= 0.;
        let result = match left[..] {
            [] => Result::Draw,
            _ if alone || !left.contains(&me) => Result::Lost,
            [_] => Result::Won,
            _ => return,
        };
        b.end = Some((result, (s.tick - b.start) as f32 * DT, 0.));
    }
    /// What the cell under the mouse or the key does. `true`: other people stand there now.
    fn take(&mut self, row: usize, cell: usize) -> bool {
        let old = self.setup().clone();
        if let Some(r) = self.rows().get(row) {
            self.all[self.kind].choose(r.ask, cell);
        }
        *self.setup() != old
    }
    fn turn_to(&mut self, kind: usize) -> bool {
        let new = self.kind != kind;
        (self.kind, self.row, self.seat) = (kind, 0, 0);
        new
    }
    /// One step with the keys.
    fn step(&mut self, across: i32, down: i32) -> bool {
        let rows = self.rows();
        let wrap = |now: usize, by: i32, n: usize| (now as i32 + by).rem_euclid(n as i32) as usize;
        if down != 0 {
            self.row = wrap(self.row, down, rows.len() + 1);
            self.seat = 0;
        }
        if across == 0 {
            return false;
        }
        let Some(r) = self.row.checked_sub(1).and_then(|i| rows.get(i)) else {
            self.kind = wrap(self.kind, across, 5);
            return true;
        };
        match r.chosen {
            Some(now) => self.take(self.row - 1, wrap(now, across, r.cells.len())),
            None => {
                self.seat = wrap(self.seat, across, r.cells.len());
                false
            }
        }
    }
}

/// Everybody in their places: for a fight, or standing still behind the screen.
pub fn begin(p: &mut Session, g: &mut Range) {
    place(p, g, true);
}
fn place(p: &mut Session, g: &mut Range, player: bool) {
    let l = p.launcher.as_mut().expect("the start screen");
    let setup = l.setup().clone();
    let Fight {
        server,
        bots,
        sides,
    } = stage(&setup, l.seed, player);
    (g.server, p.bots) = (server, bots);
    let s = g.server.snapshot();
    l.bout = Some(Bout {
        setup,
        score: Score::new(&sides),
        sides,
        start: s.tick,
        end: None,
        age: 0.,
    });
    l.drawn += 1;
    l.deed = 0;
    g.playing = !l.open && !p.scripted;
    p.paused = false;
    p.drill = 0;
    frame(p, g);
    shut(p);
}
/// As near as it can be with everybody in the picture. The screen leaves only its right part free,
/// and whoever plays stands in the middle.
pub fn frame(p: &Session, g: &mut Range) {
    let Some(l) = p.launcher.as_ref() else { return };
    let Some(b) = &l.bout else { return };
    let s = g.server.snapshot();
    let cam = &mut g.frame.cam;
    (cam.zoom, cam.aside) = (1., Vec2::ZERO);
    cam.update(bellward_effects::LIVE, s);
    let me = s.actors[0];
    cam.lift = me.lift;
    // Metres to the right and up in the picture, from the feet of the player.
    let (mut low, mut high) = (Vec2::ZERO, Vec2::ZERO);
    let fighters = &s.play.as_ref().unwrap().fighters;
    for (a, f) in s.actors[..b.sides.len()].iter().zip(fighters) {
        let d = Vec3::new(a.at.x - me.at.x, a.lift - me.lift, a.at.y - me.at.y);
        let at = Vec2::new(d.dot(cam.right), d.dot(cam.up));
        let model = f.beast.as_ref().map(|b| b.model());
        let wide = model.map_or(0.8, |m| 2. * m.radius + 0.5);
        let tall = model.map_or(1.8, |m| m.height) * cam.up.y + 0.6;
        // From the head to the tail, which is far for the dragon.
        let long = a.dir * model.map_or(0., |m| m.span * 0.45);
        let long = Vec3::new(long.x, 0., long.y);
        let long = Vec2::new(long.dot(cam.right), long.dot(cam.up));
        for end in [at - long, at, at + long] {
            low = low.min(end - Vec2::new(wide, wide * 0.6));
            high = high.max(end + Vec2::new(wide, tall));
        }
    }
    let all = Vec2::new(cam.width, cam.width / cam.ratio);
    if !l.open {
        // Over the head of the player is the line, and below the bars of the game.
        let need = low.abs().max(high.abs()) * 2.;
        cam.zoom = (all / need.max(Vec2::ONE)).min_element().clamp(0.5, 1.);
        return;
    }
    let taken = crate::ui::launcher::RIGHT / Page::size(cam.ratio).x;
    let free = all * Vec2::new(1. - taken, 1.) * 0.94;
    cam.zoom = (free / (high - low)).min_element().clamp(0.4, 1.);
    let to = (low + high) * 0.5 - Vec2::new(all.x * taken * 0.5 / cam.zoom, 0.);
    let up = cam.up.xz();
    cam.aside = cam.right.xz() * to.x + up * (to.y / up.length_squared());
}
/// Every window of the game closes.
fn shut(p: &mut Session) {
    (p.screen, p.trade, p.store, p.shop, p.stake) = (None, None, None, None, None);
    (p.chat.typing, p.menu, p.hover) = (None, None, None);
    p.queued = None;
}
/// The next one is not the same again.
pub fn again(p: &mut Session) {
    if let Some(l) = &mut p.launcher {
        l.seed = l.seed.wrapping_add(1);
    }
}
fn play(p: &mut Session, g: &mut Range) {
    let Some(l) = &mut p.launcher else { return };
    (l.open, l.kept, l.trouble) = (false, None, None);
    l.save();
    again(p);
    p.reset(g);
    if let Some((title, place, _)) = p.launcher.as_ref().and_then(Launcher::line) {
        p.tell(&format!("{title}, {place}"));
    }
}
pub fn act(p: &mut Session, g: &mut Range, deed: Deed) {
    let Some(l) = &mut p.launcher else { return };
    match deed {
        Deed::On => p.resume(g),
        Deed::Again => {
            // The fight is what it was, whatever the screen shows since.
            if let Some(b) = &l.bout {
                l.all[l.kind] = b.setup.clone();
            }
            play(p, g);
        }
        Deed::Change | Deed::Back => {
            p.let_go(g);
            let l = p.launcher.as_mut().unwrap();
            let bout = l.bout.take();
            (l.open, l.over, l.seat) = (true, None, 0);
            l.row = usize::from(deed == Deed::Change);
            let bout = bout.filter(|b| deed == Deed::Change && b.end.is_none());
            // The screen puts other people into the picture.
            let server = std::mem::replace(&mut g.server, Server::grounds(0));
            let bots = std::mem::take(&mut p.bots);
            l.kept = bout.map(|b| (server, bots, b));
            p.reset(g);
        }
    }
}
/// Back from the screen to the fight as it stood, still paused.
fn return_to(p: &mut Session, g: &mut Range) {
    let Some(l) = &mut p.launcher else { return };
    let Some((server, bots, bout)) = l.kept.take() else {
        return;
    };
    l.kind = bout.setup.kind as usize;
    l.all[l.kind] = bout.setup.clone();
    (l.bout, l.open, l.deed) = (Some(bout), false, 0);
    l.drawn += 1;
    (g.server, p.bots) = (server, bots);
    g.shown = None;
    frame(p, g);
    p.pause(g);
}

fn pressed(keys: &ButtonInput<KeyCode>, all: &[KeyCode]) -> bool {
    keys.any_just_pressed(all.iter().copied())
}
/// The steps across and down.
fn steps(keys: &ButtonInput<KeyCode>) -> (i32, i32) {
    use KeyCode::*;
    let axis = |more: [KeyCode; 2], less: [KeyCode; 2]| {
        i32::from(pressed(keys, &more)) - i32::from(pressed(keys, &less))
    };
    (
        axis([ArrowRight, KeyD], [ArrowLeft, KeyA]),
        axis([ArrowDown, KeyS], [ArrowUp, KeyW]),
    )
}
/// What the mouse and the keys do here. `true`: the game itself sees none of them.
pub fn input(
    p: &mut Session,
    g: &mut Range,
    now: &Now,
    (keys, mouse): (&ButtonInput<KeyCode>, &ButtonInput<MouseButton>),
    window: &Window,
    dt: f32,
) -> bool {
    let Some(l) = &mut p.launcher else {
        return false;
    };
    let size = Page::size(window.width() / window.height().max(1.));
    let at = window.cursor_position();
    let at = at.map(|xy| xy / window.size().max(Vec2::ONE) * size);
    let all = spots(l, p.paused, size);
    let over = at.and_then(|at| all.iter().find(|(_, r)| r.holds(at)).map(|(s, _)| *s));
    let click = mouse.just_pressed(MouseButton::Left);
    let enter = pressed(keys, &[KeyCode::Enter, KeyCode::NumpadEnter]);
    let escape = keys.just_pressed(KeyCode::Escape);
    // Whatever is down now does nothing else until it is let go.
    let swallow = |p: &mut Session| {
        (p.off).extend(keys.get_just_pressed().map(|&k| Press::Key(k)));
        (p.off).extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
    };
    if !l.open {
        if g.playing {
            let b = l.bout.as_mut().unwrap();
            b.age += dt;
            let before = b.end.map(|e| e.2);
            if let Some(end) = &mut b.end {
                end.2 += dt;
            }
            // The panel comes up now, and the hands are free for it.
            if before.is_some_and(|age| age < AFTER) && l.end().is_some() {
                p.let_go(g);
                shut(p);
                return true;
            }
        }
        let l = p.launcher.as_mut().unwrap();
        let deeds = l.deeds(p.paused);
        l.over = over;
        if deeds.is_empty() || !window.focused || p.away || p.asks.is_some() {
            return false;
        }
        let ended = l.end().is_some();
        if ended && l.bout.as_ref().unwrap().end.unwrap().2 < AFTER + DEAF {
            swallow(p);
            return true;
        }
        let (_, down) = steps(keys);
        l.deed = (l.deed as i32 + down).rem_euclid(deeds.len() as i32) as usize;
        if let Some(Spot::Deed(d)) = over {
            let moved = deeds.iter().position(|x| *x == d).filter(|_| down == 0);
            l.deed = moved.unwrap_or(l.deed);
        }
        let deed = match over {
            Some(Spot::Deed(d)) if click => Some(d),
            _ if enter => Some(deeds[l.deed]),
            _ if now.just(Act::Again) => Some(Deed::Again),
            _ if escape => Some(if ended { Deed::Back } else { Deed::On }),
            _ => None,
        };
        if let Some(deed) = deed {
            swallow(p);
            act(p, g, deed);
            return true;
        }
        if ended {
            swallow(p);
        }
        return ended || down != 0 || over.is_some() && click;
    }

    g.playing = false;
    // The window may have another shape by now.
    frame(p, g);
    if !window.focused || p.away {
        p.away = !window.focused;
        return true;
    }
    swallow(p);
    let l = p.launcher.as_mut().unwrap();
    l.over = over;
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ];
    let mut new = false;
    if let Some(kind) = digits.iter().position(|k| keys.just_pressed(*k)) {
        new |= l.turn_to(kind);
    }
    let (across, down) = steps(keys);
    new |= l.step(across, down);
    if keys.just_pressed(KeyCode::Space) && l.row > 0 {
        new |= l.take(l.row - 1, l.seat) && l.rows()[l.row - 1].chosen.is_none();
    }
    let mut starts = enter;
    match over.filter(|_| click) {
        Some(Spot::Kind(kind)) => new |= l.turn_to(kind),
        Some(Spot::Cell(row, cell)) => {
            new |= l.take(row, cell);
            (l.row, l.seat) = (row + 1, 0);
            if l.rows().get(row).is_some_and(|r| r.chosen.is_none()) {
                l.seat = cell;
            }
        }
        Some(Spot::Start) => starts = true,
        Some(Spot::Island) => l.sails = true,
        Some(Spot::Quit) => l.quits = true,
        Some(Spot::Return) => {
            return_to(p, g);
            return true;
        }
        _ => {}
    }
    if starts {
        play(p, g);
    } else if escape {
        return_to(p, g);
    } else if new {
        p.reset(g);
    }
    true
}
/// The two buttons that leave the screen for good.
pub fn doors(
    mut game: ResMut<Game>,
    mut session: ResMut<Session>,
    over: Res<worlds::Over>,
    mut exit: MessageWriter<AppExit>,
) {
    let p = &mut *session;
    let g = &mut game.0;
    let Some(l) = &mut p.launcher else { return };
    if l.quits {
        exit.write(AppExit::Success);
    }
    if !std::mem::take(&mut l.sails) {
        return;
    }
    let Some(name) = &l.island else { return };
    match worlds::open(name, 0, &over) {
        Ok((world, server)) => {
            (p.launcher, p.world, g.server) = (None, Some(world), server);
            p.bots = default();
            p.reset(g);
            (g.frame.cam.zoom, g.frame.cam.aside) = (1., Vec2::ZERO);
            g.playing = true;
        }
        Err(why) => l.trouble = Some(why),
    }
}

/// Scripted pictures, see the top of this file.
pub fn scene(p: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let (what, spec) = name.split_once('/').unwrap_or((name, ""));
    let Some(what) = what.strip_prefix("launcher") else {
        return false;
    };
    if t == 0 {
        let mut l = Launcher::default();
        let mut words = spec.split('/');
        let kind = words.next().unwrap_or_default();
        l.kind = (Kind::ALL.iter().position(|k| k.name() == kind)).unwrap_or(0);
        for (label, cell) in words.filter_map(|w| w.split_once('=')) {
            let rows = l.rows();
            let row = rows.iter().position(|r| r.label == label).expect(label);
            let cells = &rows[row].cells;
            l.take(row, cells.iter().position(|c| c == cell).expect(cell));
        }
        l.open = what.is_empty();
        l.island = Some("trial".into());
        p.launcher = Some(l);
        place(p, g, what != "-fight");
        p.paused = what == "-pause";
        let b = p.launcher.as_mut().unwrap().bout.as_mut().unwrap();
        let result = match what {
            "-won" => Some(Result::Won),
            "-lost" => Some(Result::Lost),
            "-draw" => Some(Result::Draw),
            _ => None,
        };
        b.end = result.map(|r| (r, 47., 9.));
        b.age = if result.is_some() { 99. } else { 0. };
    }
    if what == "-fight" {
        let pads = p.bots.pads(g.server.snapshot());
        g.server.play_step(pads);
        let l = p.launcher.as_mut().unwrap();
        l.count(&g.server);
        l.bout.as_mut().unwrap().age += DT;
    }
    true
}

#[cfg(test)]
mod tests;
