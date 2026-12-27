//! A running world accepts controls at the beginning of a tick. Only the world advances the game.
use crate::{
    link::{World, world::ORE_NEWS},
    sim::{Pad, Server, Snapshot, ails::Ail, rules::Event},
};
use input::Keys;
use picture::Picture;
use std::{io, net::SocketAddr, path::PathBuf, sync::Arc};
use tokio::sync::{mpsc, watch};

mod block;
mod input;
mod picture;
#[cfg(test)]
mod tests;
mod transport;
mod window;
pub use window::Remote;

const GRACE: u32 = 15 * 60;
const INTERVAL: u32 = 3;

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
    message: Option<String>,
    events: Vec<Event>,
    first: bool,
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
                c.events.clear();
                c.first = true;
            }
        }
    }

    fn disconnect(&mut self, server: &mut Server) {
        self.connection = None;
        let s = server.snapshot();
        let play = s.play.as_ref().unwrap();
        let f = &play.fighters[self.id];
        let a = &s.actors[self.id];
        let stays = play.wasteland(a)
            || f.ails.has(Ail::Poison)
            || a.heat > 0.
            || self.combat.is_some_and(|t| s.tick.wrapping_sub(t) < GRACE);
        self.expires = s.tick.wrapping_add(if stays { GRACE } else { 0 });
        let play = server.field().1;
        if let Some(leader) = play.fighters[self.id].ridden {
            play.unbind(leader);
        }
        play.unbind(self.id);
    }

    fn pad(&mut self, world: &mut World, s: &Snapshot) -> Pad {
        self.refresh(s);
        let idle = Pad::still(&s.actors[self.id]);
        let Some(c) = self.connection.as_mut() else {
            return idle;
        };
        let resting = s.play.as_ref().unwrap().fighters[self.id].unaware();
        // The number of packets received never changes the number of steps.
        if let Ok(keys) = c.keys.try_recv() {
            c.ack = keys.seq;
            if keys.turn != self.turn || resting {
                c.previous = None;
                return idle;
            }
            let pad = keys.checked(s, self.id);
            if let Some(wish) = keys.bond
                && let Err(why) = world.bots.bond(s, self.body.0, wish)
            {
                c.message = Some(why.into());
            }
            c.previous = Some((s.tick, input::held(pad)));
            return pad;
        }
        match c.previous {
            Some((t, pad)) if !resting && s.tick.wrapping_sub(t) <= 6 => pad,
            _ => idle,
        }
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
            message: world.take_ore_news(&seat.name).then(|| ORE_NEWS.into()),
            events: Vec::new(),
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
            pads[seat.id] = seat.pad(world, server.snapshot());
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
                    .any(|t| t.amount > 0. && (t.id == seat.id || t.by == seat.id))
            {
                seat.combat = Some(s.tick);
            }
            let Some(c) = seat.connection.as_mut() else {
                continue;
            };
            c.events
                .extend_from_slice(&play.fighters[seat.body.0].events);
            if seat.id != seat.body.0 {
                c.events.extend(
                    play.fighters[seat.id]
                        .events
                        .iter()
                        .filter(|e| matches!(e, Event::Possessed(_))),
                );
            }
            if let Some((note, 150)) = play.fighters[seat.body.0].mount_note {
                c.message = Some(note.into());
            }
            if c.first || s.tick.is_multiple_of(INTERVAL) {
                c.first = false;
                let frame = Picture::of(
                    world,
                    s,
                    seat.id,
                    seat.turn,
                    c.ack,
                    std::mem::take(&mut c.events),
                    c.message.take(),
                );
                c.pictures.send_replace(Some(Arc::new(frame)));
            }
        }
    }
}
