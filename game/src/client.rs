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
                                crate::sim::Numbers::default().holding.inferno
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
