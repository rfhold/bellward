use super::{Keys, Line, Picture, transport::Window};
use crate::{
    bots::{Bond, Bonds},
    link::race::Standing,
    sim::{Pad, Server, Snapshot, items::Pick, mounts::Order},
};
use bellward_gate::Token;
use std::{collections::VecDeque, io, net::SocketAddr, sync::Arc};

const DELAY: u32 = 6;
const REPLAY: usize = 30;

pub struct Remote {
    window: Window,
    pictures: VecDeque<Arc<Picture>>,
    seq: u64,
    pending: VecDeque<Keys>,
    wish: Option<Bond>,
    cancel: bool,
    fresh: bool,
    lasso: Option<u64>,
    seen: Option<u32>,
    shown: u32,
}

impl Remote {
    pub fn connect(
        address: SocketAddr,
        certificate: &[u8],
        token: Token,
        server: &mut Server,
        bonds: &mut Bonds,
    ) -> io::Result<Self> {
        let mut window = Window::connect(address, certificate, token)?;
        let first = window.first()?;
        *server = Server::display(first.slots);
        first.put(server.screen(), bonds);
        Ok(Self {
            window,
            seq: 0,
            pending: VecDeque::new(),
            wish: None,
            cancel: false,
            fresh: false,
            lasso: None,
            seen: None,
            shown: first.tick,
            pictures: VecDeque::from([first]),
        })
    }

    pub fn standing(&self) -> Option<&Standing> {
        self.pictures.back()?.race.as_ref()
    }

    pub fn bond(&mut self, wish: Bond) {
        self.wish = Some(wish);
    }

    pub fn throwing(&self) -> bool {
        self.lasso.is_some()
    }

    pub fn cancel_hand(&mut self) {
        self.cancel = true;
        self.fresh = false;
    }

    pub fn press(&mut self) {
        self.fresh = true;
    }

    pub fn next_input(&self) -> u64 {
        self.seq + 1
    }

    pub fn hand(&self) -> (u64, u64) {
        let last = self.pictures.back().unwrap();
        (last.ack, last.stopped)
    }

    fn accept(&mut self, server: &mut Server, bonds: &mut Bonds, next: Arc<Picture>) {
        let last = self.pictures.back().unwrap();
        let changed = last.turn != next.turn || last.slots != next.slots;
        if changed {
            self.wish = None;
            self.pending.clear();
            self.lasso = None;
            self.shown = next.tick;
        }
        if last.slots == next.slots {
            last.clear(server.screen());
        } else {
            *server = Server::display(next.slots);
        }
        if changed {
            self.pictures.clear();
        }
        next.put(server.screen(), bonds);
        if self.lasso.is_some_and(|seq| seq <= next.ack) {
            self.lasso = None;
        }
        while self.pending.front().is_some_and(|k| k.seq <= next.ack) {
            self.pending.pop_front();
        }
        for keys in self.pending.iter().take(REPLAY) {
            server.predict(keys.pad);
        }
        self.pictures.push_back(next);
        while self.pictures.len() > DELAY as usize + 2 {
            self.pictures.pop_front();
        }
    }

    /// One native tick. Replay only unacknowledged steps, starting at the world's last position.
    pub fn step(
        &mut self,
        server: &mut Server,
        bonds: &mut Bonds,
        pad: Pad,
    ) -> io::Result<Vec<Line>> {
        if let Some(error) = self.window.errors.borrow().as_ref() {
            return Err(io::Error::other(error.clone()));
        }
        // Bind the click to the picture the player acted on, before accepting any correction.
        self.seq += 1;
        let prior = self.pictures.back().unwrap();
        let mut keys = Keys::new(
            self.seq,
            prior.turn,
            prior.tick,
            server.snapshot(),
            pad,
            self.wish.take(),
        );
        keys.cancel = std::mem::take(&mut self.cancel);
        keys.fresh = std::mem::take(&mut self.fresh);
        let next = self.window.pictures.borrow_and_update().clone();
        if let Some(next) = next
            && next.tick > self.pictures.back().unwrap().tick
        {
            if next.turn != keys.turn {
                keys = Keys {
                    seq: self.seq,
                    turn: next.turn,
                    ..Default::default()
                };
            }
            self.accept(server, bonds, next);
        } else {
            let s = server.screen();
            let id = s.you();
            s.play.as_mut().unwrap().fighters[id].events.clear();
            s.tick = s.tick.saturating_add(1);
        }
        if self.pending.len() >= 300 {
            return Err(io::Error::other("The world has stopped answering"));
        }
        let last = self.pictures.back().unwrap();
        let mut lines = Vec::new();
        if self.seen.is_none() && last.ore_news {
            lines.push(Line::Text(crate::link::world::ORE_NEWS.into()));
        }
        if self.seen != Some(last.tick) {
            let f = &mut server.screen().play.as_mut().unwrap().fighters[last.view];
            for report in &last.reports {
                if self.seen.is_none_or(|tick| tick < report.tick) {
                    lines.extend_from_slice(&report.lines);
                    f.events.extend_from_slice(&report.events);
                }
            }
            self.seen = Some(last.tick);
        }
        keys.seen = last.tick;
        if matches!(keys.pad.pick, Some(Pick::Mount(Order::Lasso(_)))) {
            self.lasso.get_or_insert(keys.seq);
        }
        self.window
            .commands
            .try_send(keys.clone())
            .map_err(|_| io::Error::other("Could not send controls to the world"))?;
        if self.pending.len() < REPLAY {
            server.predict(keys.pad);
        }
        self.pending.push_back(keys);
        self.shown = draw_others(&self.pictures, self.shown, server.screen());
        Ok(lines)
    }
}

pub(super) fn draw_others(history: &VecDeque<Arc<Picture>>, shown: u32, s: &mut Snapshot) -> u32 {
    let latest = history.back().unwrap();
    let at = shown.max(s.tick.saturating_sub(DELAY).min(latest.tick));
    let i = history
        .partition_point(|p| p.tick < at)
        .min(history.len() - 1);
    let later = &history[i];
    let earlier = &history[i.saturating_sub(1)];
    let part = at.saturating_sub(earlier.tick) as f32 / (later.tick - earlier.tick).max(1) as f32;
    let mount = s.controlled().saddle;
    for now in &latest.people {
        let id = now.id;
        if id == latest.player || id == latest.view || Some(id) == mount {
            continue;
        }
        let same = |p: &&super::picture::Person| p.id == id && p.life() == now.life();
        if let (Some(a), Some(b)) = (
            earlier.people.iter().find(same),
            later.people.iter().find(same),
        ) {
            a.draw(b, part, s);
        } else {
            now.put(s);
        }
    }
    s.play.as_mut().unwrap().land.note(&s.actors);
    at
}
