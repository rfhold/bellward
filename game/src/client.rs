use crate::{
    Frame,
    sim::{BOOK, Command, DT, DURATION, HERO, Server, Snapshot, Spell},
};
use glam::Vec2;

pub use crate::sim::LIVE;
pub struct Range {
    pub server: Server,
    pub frame: Frame,
    pub scene: usize,
    pub spell: usize,
    pub rival: usize,
    pub playing: bool,
    pub speed: f32,
    pub cursor: Vec2,
    pub movement: Vec2,
    pub pressed: bool,
    pub sprint: bool,
    /// The state drawn last when it lay between two ticks.
    pub shown: Option<Snapshot>,
    remainder: f32,
    click: bool,
}
impl Default for Range {
    fn default() -> Self {
        let mut range = Self {
            server: Server::new(0),
            frame: Frame::default(),
            scene: 0,
            spell: 0,
            rival: 0,
            playing: false,
            speed: 1.,
            cursor: Vec2::ZERO,
            movement: Vec2::ZERO,
            pressed: false,
            sprint: false,
            shown: None,
            remainder: 0.,
            click: false,
        };
        range.select(0);
        range
    }
}
impl Range {
    pub fn select(&mut self, scene: usize) {
        self.scene = scene.min(LIVE);
        self.playing = self.scene == LIVE;
        self.pressed = false;
        self.sprint = false;
        self.click = false;
        self.movement = Vec2::ZERO;
        if scene < BOOK.len() {
            self.spell = scene
        }
        self.seek(HERO.get(scene).copied().unwrap_or_default());
    }
    pub fn seek(&mut self, tick: u32) {
        self.remainder = 0.;
        self.server = Server::new(self.scene);
        if self.scene != LIVE {
            for _ in 0..tick.min(DURATION) {
                self.server.demo_step()
            }
        }
    }
    /// What the picture shows: the newest tick, or a moment just before it.
    pub fn view(&self) -> &Snapshot {
        self.shown.as_ref().unwrap_or(self.server.snapshot())
    }
    pub fn fire(&mut self, down: bool) {
        if down && !self.pressed {
            self.click = true
        }
        self.pressed = down;
    }
    pub fn cancel(&mut self) {
        self.pressed = false;
        self.click = false;
        if self.scene == LIVE {
            self.server.cancel_charge(0);
        }
    }
    pub fn advance(&mut self) {
        if self.scene != LIVE {
            if self.server.snapshot().tick >= DURATION {
                self.server = Server::new(self.scene)
            }
            self.server.demo_step();
            return;
        }
        let state = self.server.snapshot();
        let spell = BOOK[self.spell];
        let aim = match spell {
            Spell::Strike => self.frame.cam.strike_aim(self.cursor, state),
            Spell::Wall => self.frame.cam.mouse(self.cursor, 0.),
            _ => self.frame.cam.mouse(self.cursor, 1.15),
        };
        let cmd = Command {
            spell,
            aim,
            movement: self.frame.cam.walk(self.movement),
            pressed: self.pressed || self.click,
            sprint: self.sprint,
        };
        let other = if self.rival == BOOK.len() + 1 {
            let phase = state.tick % 168;
            Some(Command {
                sprint: true,
                movement: match phase {
                    0..=32 => Vec2::Y,
                    64..=111 => -Vec2::Y,
                    139..=153 => Vec2::Y,
                    _ => Vec2::ZERO,
                },
                ..Command::idle(Spell::Beam, state.actors[0].at)
            })
        } else {
            self.rival
                .checked_sub(1)
                .and_then(|i| BOOK.get(i))
                .map(|s| {
                    let p = state.actors[0].at;
                    let rival = state.actors[1].at;
                    Command {
                        spell: *s,
                        aim: if *s == Spell::Wall {
                            rival + (p - rival) * 0.33
                        } else {
                            p
                        },
                        movement: Vec2::ZERO,
                        sprint: false,
                        pressed: state.tick % 150
                            < if *s == Spell::Inferno {
                                crate::sim::CHARGE_TICKS
                            } else {
                                112
                            },
                    }
                })
        };
        self.server.step(cmd, other);
        self.click = false;
    }
    pub fn update(&mut self, delta: f32, aspect: f32) {
        self.frame.cam.ratio = aspect.clamp(0.25, 6.);
        self.frame.cam.update(self.scene, self.server.snapshot());
        if self.playing {
            self.remainder += delta.clamp(0., 0.1) * self.speed;
            while self.remainder >= DT {
                self.advance();
                if self.scene == LIVE {
                    self.frame.cam.update(self.scene, self.server.snapshot());
                }
                self.remainder -= DT
            }
            self.frame.cam.update(self.scene, self.server.snapshot());
        }
        self.frame.paint(self.server.snapshot());
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use std::cell::RefCell;
    thread_local! {static GAME:RefCell<Range>=RefCell::default();}
    #[unsafe(no_mangle)]
    pub extern "C" fn select(scene: usize) {
        GAME.with_borrow_mut(|g| g.select(scene))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn seek(tick: u32) {
        GAME.with_borrow_mut(|g| g.seek(tick))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn advance() {
        GAME.with_borrow_mut(Range::advance)
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fire(down: u32) {
        GAME.with_borrow_mut(|g| g.fire(down != 0))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn cancel() {
        GAME.with_borrow_mut(Range::cancel)
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn render(
        delta: f32,
        aspect: f32,
        yaw: f32,
        zoom: f32,
        speed: f32,
        spell: usize,
        rival: usize,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        sprint: u32,
    ) {
        GAME.with_borrow_mut(|g| {
            g.frame.cam.yaw = yaw;
            g.frame.cam.zoom = zoom.clamp(0.75, 1.55);
            g.playing = speed > 0.;
            g.speed = speed;
            g.spell = spell.min(18);
            g.rival = rival;
            g.cursor = Vec2::new(x, y);
            g.movement = Vec2::new(dx, dy);
            g.sprint = sprint != 0;
            g.update(delta, aspect);
        })
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn read(key: usize) -> usize {
        GAME.with_borrow(|g| {
            let s = g.server.snapshot();
            match key {
                0 => g.frame.solid.as_ptr() as usize,
                1 => g.frame.solid.len(),
                2 => g.frame.fx.as_ptr() as usize,
                3 => g.frame.fx.len(),
                4 => g.frame.uniforms.as_ptr() as usize,
                5 => s.tick as usize,
                6 => s.reaction.as_ptr() as usize,
                7 => s.reaction.len(),
                8 => DURATION as usize,
                9 => HERO.get(g.scene).copied().unwrap_or(0) as usize,
                10..=14 => s.actors.get(key - 10).map_or(0, |p| p.hp.ceil() as usize),
                15 => (s.actors[0].charge * 100.).round() as usize,
                16 => (s.actors[0].speed * 100.).round() as usize,
                _ => 0,
            }
        })
    }
}
