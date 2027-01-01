//! A running world accepts controls at the beginning of a tick. Only the world advances the game.
use crate::{
    bots::Bond,
    link::World,
    sim::{
        Action, Notice, Pad, Server, Snapshot,
        ails::Ail,
        rules::{BLINK_TICKS, Event},
    },
};
use input::Keys;
use picture::Picture;
use std::{collections::VecDeque, io, net::SocketAddr, path::PathBuf, sync::Arc};
use tokio::sync::{mpsc, watch};

mod block;
mod input;
mod picture;
#[cfg(test)]
mod recoil_tests;
#[cfg(test)]
mod tests;
mod transport;
mod window;
pub use input::same_choice;
pub use window::Remote;

const GRACE: u32 = 15 * 60;
/// For somebody who fights a duel.
const DUEL_GRACE: u32 = 30 * 60;
const INTERVAL: u32 = 3;
const HOLD: u32 = 6;
/// Samples that may wait for their tick. A longer queue would delay everything the player does.
const BACKLOG: usize = 6;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Line {
    Item(Notice),
    Text(String),
}

/// The window may skip late pictures. Keep their news until the next input acknowledges it.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Report {
    tick: u32,
    events: Vec<Event>,
    lines: Vec<Line>,
}

pub struct Host {
    service: transport::Service,
    seats: Vec<Seat>,
    pub certificate: PathBuf,
}

struct Connection {
    keys: mpsc::Receiver<Keys>,
    pictures: watch::Sender<Option<Arc<Picture>>>,
    ack: u64,
    previous: Option<(u32, Pad)>,
    interrupted: Option<Action>,
    stopped: u64,
    gaps: u32,
    reply: Option<String>,
    reports: VecDeque<Report>,
    first: bool,
}

impl Connection {
    fn stop(&mut self) {
        self.interrupted = self.previous.and_then(|(_, p)| p.action);
        if self.interrupted.is_some() {
            self.stopped = self.ack;
        }
    }

    fn interrupt(&mut self, s: &Snapshot, id: usize) {
        let f = &s.play.as_ref().unwrap().fighters[id];
        if f.roll == 1
            || f.dash == 1
            || f.blink_cd == BLINK_TICKS
            || f.events
                .iter()
                .any(|e| matches!(e, Event::Teleported { .. }))
            || f.stagger > 0
            || f.doll.is_some()
            || f.frozen > 0.
            || s.actors[id].hp <= 0.
        {
            self.stop();
        }
    }

    fn action(&mut self, mut p: Pad, fresh: bool) -> Pad {
        if fresh || p.action != self.interrupted {
            self.interrupted = None;
        } else {
            p.action = None;
        }
        p
    }

    fn sample(&mut self, turn: u32) -> Option<Keys> {
        let mut keys = self.keys.try_recv().ok()?;
        // Preserve every change of action and every tap. Never advance the world twice.
        loop {
            let late = self.keys.len() >= BACKLOG;
            let skip = if keys.turn != turn {
                late
            } else {
                self.previous.is_some_and(|(_, p)| {
                    keys.continues(p) && (late || self.gaps > 0 && keys.pad.movement == p.movement)
                })
            };
            if !skip {
                break;
            }
            let Ok(next) = self.keys.try_recv() else {
                break;
            };
            self.gaps = self.gaps.saturating_sub(1);
            keys = next;
        }
        self.ack = keys.seq;
        while self.reports.front().is_some_and(|r| r.tick <= keys.seen) {
            self.reports.pop_front();
        }
        Some(keys)
    }
}

struct Seat {
    name: String,
    id: usize,
    connection: Option<Connection>,
    expires: u32,
    combat: Option<u32>,
    turn: u32,
    body: (usize, u32, Option<usize>),
}

fn body(s: &Snapshot, id: usize) -> (usize, u32, Option<usize>) {
    let f = &s.play.as_ref().unwrap().fighters;
    let led = s.leads(id);
    (led, f[led].life, f[id].ridden)
}

impl Seat {
    fn refresh(&mut self, s: &Snapshot) {
        let next = body(s, self.id);
        if self.body != next {
            self.body = next;
            self.turn = self.turn.wrapping_add(1);
            if let Some(c) = &mut self.connection {
                c.previous = None;
                c.interrupted = None;
                c.gaps = 0;
                c.first = true;
            }
        }
    }

    fn disconnect(&mut self, server: &mut Server) {
        self.connection = None;
        if self.body.2.is_none() {
            server.cancel_hand(self.body.0);
        }
        let s = server.snapshot();
        let play = s.play.as_ref().unwrap();
        let f = &play.fighters[self.id];
        let a = &s.actors[self.id];
        let stays = play.wasteland(a)
            || f.ails.has(Ail::Poison)
            || a.heat > 0.
            || self.combat.is_some_and(|t| s.tick.wrapping_sub(t) < GRACE);
        let grace = match stays {
            _ if play.duels(self.id) => DUEL_GRACE,
            true => GRACE,
            false => 0,
        };
        self.expires = s.tick.wrapping_add(grace);
        let play = server.field().1;
        if let Some(leader) = play.fighters[self.id].ridden {
            play.unbind(leader);
        }
        play.unbind(self.id);
    }

    fn pad(&mut self, world: &mut World, server: &mut Server) -> Pad {
        let s = server.snapshot();
        self.refresh(s);
        let idle = Pad::still(&s.actors[self.id]);
        let Some(c) = self.connection.as_mut() else {
            return idle;
        };
        let resting = s.play.as_ref().unwrap().fighters[self.id].unaware();
        // The number of packets received never changes the number of steps.
        if let Some(keys) = c.sample(self.turn) {
            world.take_ore_news(&self.name);
            if keys.turn != self.turn || resting {
                c.previous = None;
                return idle;
            }
            let pad = keys.checked(s, self.id, &mut c.reply);
            if let Some(wish) = keys.bond {
                let reply = match world.bots.bond(s, self.body.0, wish.clone()) {
                    Err(why) => why.into(),
                    Ok(()) => match wish {
                        Bond::Befriend(n) => format!("{n} is your friend now"),
                        Bond::Unfriend(n) => format!("{n} is no longer your friend"),
                        Bond::Invite(n) => format!("You invite {n} into your party"),
                        Bond::Join(n) => format!("You are in a party with {n}"),
                        Bond::Leave => "You left the party".into(),
                    },
                };
                c.reply = Some(reply);
            }
            c.previous = Some((s.tick, input::held(pad)));
            if keys.cancel {
                server.cancel_hand(self.body.0);
            }
            if keys.fresh {
                server.field().1.fighters[self.body.0].stale = None;
            }
            return c.action(pad, keys.fresh);
        }
        if let Some((t, pad)) = c.previous
            && !resting
        {
            c.gaps = (c.gaps + 1).min(32);
            if s.tick.wrapping_sub(t) <= HOLD {
                return c.action(pad, false);
            }
            if s.tick.wrapping_sub(t) == HOLD + 1 {
                server.cancel_hand(self.body.0);
                c.stop();
            }
        }
        idle
    }
}

impl Host {
    pub fn listen(world: &World, address: SocketAddr) -> io::Result<Self> {
        let dir = world.directory();
        let service = transport::Service::listen(dir, address, world.window_tokens())?;
        Ok(Self {
            service,
            seats: Vec::new(),
            certificate: dir.join(transport::CERTIFICATE),
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.service.address
    }

    fn admit(&mut self, world: &mut World, server: &mut Server, arrival: transport::Arrival) {
        let transport::Arrival {
            name,
            answer,
            keys,
            pictures,
        } = arrival;
        if answer.is_closed() {
            return;
        }
        let seat = match self.seats.iter_mut().find(|p| p.name == name) {
            Some(p) if p.connection.is_some() => {
                let _ = answer.send(Err(transport::ALREADY));
                return;
            }
            Some(p) => p,
            None => {
                let Some(id) = world.admit(server, &name) else {
                    let _ = answer.send(Err(transport::FULL));
                    return;
                };
                self.seats.push(Seat {
                    id,
                    name,
                    connection: None,
                    expires: 0,
                    combat: None,
                    turn: 0,
                    body: body(server.snapshot(), id),
                });
                self.seats.last_mut().unwrap()
            }
        };
        seat.connection = Some(Connection {
            keys,
            pictures,
            ack: 0,
            previous: None,
            interrupted: None,
            stopped: 0,
            gaps: 0,
            reply: None,
            reports: VecDeque::new(),
            first: true,
        });
        let _ = answer.send(Ok(()));
    }

    pub fn before(&mut self, world: &mut World, server: &mut Server) -> Vec<Pad> {
        for seat in &mut self.seats {
            if seat
                .connection
                .as_ref()
                .is_some_and(|c| c.keys.is_closed() || c.pictures.is_closed())
            {
                seat.disconnect(server);
            }
        }
        for _ in 0..16 {
            let Ok(arrival) = self.service.arrivals.try_recv() else {
                break;
            };
            self.admit(world, server, arrival);
        }
        self.seats.retain(|seat| {
            if seat.connection.is_none()
                && server.snapshot().tick.wrapping_sub(seat.expires) < u32::MAX / 2
            {
                world.leave(server, &seat.name);
                return false;
            }
            true
        });
        let mut pads = world.before(server);
        for seat in &mut self.seats {
            pads[seat.id] = seat.pad(world, server);
        }
        pads
    }

    pub fn after(&mut self, world: &World, server: &Server) {
        let s = server.snapshot();
        let play = s.play.as_ref().unwrap();
        for seat in &mut self.seats {
            seat.refresh(s);
            if play.fighters[seat.id].hurt
                || play
                    .touches
                    .iter()
                    .chain(&play.shocks)
                    .any(|t| t.amount > 0. && (t.id == seat.id || t.by == seat.id))
            {
                seat.combat = Some(s.tick);
            }
            let Some(c) = seat.connection.as_mut() else {
                continue;
            };
            c.interrupt(s, seat.body.0);
            let f = &play.fighters[seat.body.0];
            let mut events = f.events.clone();
            if seat.id != seat.body.0 {
                events.extend(
                    play.fighters[seat.id]
                        .events
                        .iter()
                        .filter(|e| matches!(e, Event::Possessed(_))),
                );
            }
            let mut lines = Vec::new();
            if let Some(reply) = c.reply.take() {
                lines.push(Line::Text(reply));
            }
            if let Some((note, 150)) = f.mount_note {
                lines.push(Line::Text(note.into()));
            }
            if let Some(n) = f.notice.filter(|n| n.age == 0) {
                lines.push(Line::Item(n));
            }
            if !events.is_empty() || !lines.is_empty() {
                c.reports.push_back(Report {
                    tick: s.tick,
                    events,
                    lines,
                });
                if c.reports.len() > 300 {
                    c.reports.pop_front();
                }
            }
            if c.first || s.tick.is_multiple_of(INTERVAL) {
                c.first = false;
                let mut frame = Picture::of(
                    world,
                    s,
                    seat.id,
                    seat.turn,
                    c.ack,
                    c.reports.iter().cloned().collect(),
                );
                frame.stopped = c.stopped;
                c.pictures.send_replace(Some(Arc::new(frame)));
            }
        }
    }
}
