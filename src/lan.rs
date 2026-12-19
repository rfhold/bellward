mod link;
#[cfg(test)]
mod tests;
mod world;

use crate::{
    app::{Screen, Session},
    game::*,
    gear::{Calling, Patron},
};
use bevy::prelude::{Res, ResMut, Time};
use link::{Dial, Link};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    net::{IpAddr, Ipv4Addr, TcpListener},
    time::Duration,
};
use world::{Reply, World};

pub const PORT: u16 = 38246;
type Result<T> = std::result::Result<T, &'static str>;
type Vote = Option<(u32, u32, Phase)>;
type Hello = (u32, Calling, Patron);

fn private(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_loopback() || ip.is_link_local()
}

#[derive(Serialize, Deserialize)]
struct Input {
    control: Control,
    paused: bool,
    vote: Vote,
    order: Option<Order>,
    round: u32,
}

fn accumulate(old: &mut Control, mut new: Control) {
    // Keep each new click, but carry only the last held state into the next batch.
    new.attack_pressed |= old.attack_pressed || (new.attack && !old.attack);
    new.guard |= old.guard;
    new.power |= old.power;
    new.dodge |= old.dodge;
    new.vault |= old.vault;
    new.fireball |= old.fireball;
    new.beam |= old.beam;
    for i in 0..5 {
        new.spells[i] |= old.spells[i];
        new.use_item[i] |= old.use_item[i];
    }
    *old = new;
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum Status {
    #[default]
    Setup,
    Listening,
    Joining,
    Playing,
}

#[derive(Default)]
pub struct Lan {
    pub status: Status,
    pub addresses: Vec<Ipv4Addr>,
    pub selected: usize,
    pub address: String,
    pub code: String,
    pub message: String,
    pub peer_paused: bool,
    pub stalled: bool,
    pub local: Control,
    server: Option<TcpListener>,
    dial: Option<Dial>,
    link: Option<Link>,
    guest: bool,
    failures: u8,
    remote: Control,
    held: Control,
    pending: Control,
    vote: Vote,
    peer_vote: Vote,
    round: u32,
    queue: VecDeque<Order>,
    reply: Option<Reply>,
    interval: f32,
    blocked: f32,
}

impl Lan {
    pub fn setup() -> Self {
        let mut addresses = if_addrs::get_if_addrs()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|interface| match interface.ip() {
                IpAddr::V4(ip) if private(ip) && !ip.is_loopback() => Some(ip),
                _ => None,
            })
            .collect::<Vec<_>>();
        addresses.sort();
        addresses.dedup();
        addresses.push(Ipv4Addr::LOCALHOST);
        Self {
            addresses,
            ..Self::default()
        }
    }
    pub fn host(&mut self) -> Result<()> {
        let ip = *self
            .addresses
            .get(self.selected)
            .ok_or("No local address")?;
        if !private(ip) {
            return Err("Choose a private IPv4 address");
        }
        let server = TcpListener::bind((ip, PORT))
            .map_err(|_| "Cannot host here · check address and port")?;
        server
            .set_nonblocking(true)
            .map_err(|_| "Cannot set up LAN")?;
        self.code = format!(
            "{:06}",
            getrandom::u32().map_err(|_| "Cannot create invite code")? % 1_000_000
        );
        self.failures = 0;
        self.message.clear();
        self.server = Some(server);
        self.status = Status::Listening;
        Ok(())
    }
    pub fn join(&mut self) -> Result<()> {
        let ip = self
            .address
            .parse()
            .map_err(|_| "Enter the host’s IPv4 address")?;
        if self.code.len() != 6 || !self.code.bytes().all(|c| c.is_ascii_digit()) {
            return Err("Enter the six-digit code");
        }
        self.dial = Some(link::dial(ip)?);
        self.message.clear();
        self.guest = true;
        self.status = Status::Joining;
        Ok(())
    }
    pub fn voting(&self) -> bool {
        self.vote.is_some()
    }
    pub fn partner_ready(&self) -> bool {
        self.peer_vote.is_some()
    }
    fn turn(&self, g: &Game) -> Vote {
        matches!(g.phase, Phase::Prepare | Phase::Fallen).then_some((self.round, g.wave, g.phase))
    }
    pub fn toggle(&mut self, g: &Game) {
        if self.vote.is_some() {
            self.vote = None;
        } else if g.hero.hp > 0. || g.phase == Phase::Fallen {
            self.vote = self.turn(g);
        }
    }
    fn connect(&mut self, g: &mut Game) -> Result<()> {
        if let Some(dial) = &self.dial {
            if !dial.is_finished() {
                return Ok(());
            }
            let mut stream = self
                .dial
                .take()
                .unwrap()
                .join()
                .map_err(|_| "Join cancelled")??;
            let hello: Hello = (
                self.code.parse().map_err(|_| "Enter a valid code")?,
                g.kit.calling,
                g.kit.patron,
            );
            stream.send(&hello)?;
            self.link = Some(stream);
        }
        self.receive_state(g, true)
    }
    fn listen(&mut self, g: &mut Game) -> Result<()> {
        if self.link.is_none() {
            match self.server.as_ref().unwrap().accept() {
                Ok((stream, addr)) if matches!(addr.ip(),IpAddr::V4(ip) if private(ip)) => {
                    self.link = Some(Link::new(stream)?)
                }
                Ok(_) => return Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(()),
                Err(_) => return Err("Cannot accept connections"),
            }
        }
        let link = self.link.as_mut().unwrap();
        match link.read::<Hello>(32) {
            Ok(None) if link.silent() < Duration::from_secs(4) => return Ok(()),
            Ok(Some((code, calling, patron))) if self.code.parse() == Ok(code) => {
                self.server = None;
                self.status = Status::Playing;
                self.code.clear();
                self.peer_paused = true;
                g.add_partner(calling, patron);
                return Ok(());
            }
            _ => {}
        }
        self.link = None;
        self.message = "Invite rejected · still waiting".into();
        self.failures += 1;
        if self.failures >= 6 {
            return Err("Too many failed attempts · host again");
        }
        Ok(())
    }
    fn receive_state(&mut self, g: &mut Game, mut first: bool) -> Result<()> {
        let link = self.link.as_mut().unwrap();
        for _ in 0..8 {
            let Some((world, frame)) = link.read::<(World, Game)>(256 * 1024)? else {
                break;
            };
            world.apply(g, frame, first)?;
            first = false;
            self.status = Status::Playing;
            self.code.clear();
            self.peer_paused = world.paused;
            self.peer_vote = world.vote;
            if world.reply.is_some() {
                self.reply = world.reply;
            }
            if self.round != world.round {
                self.pending = Control::default();
                self.queue.clear();
                self.round = world.round;
            }
        }
        Ok(())
    }
    fn receive_input(&mut self, g: &mut Game) -> Result<()> {
        let link = self.link.as_mut().unwrap();
        let mut batch = Control {
            attack: self.held.attack,
            ..Control::default()
        };
        let mut received = false;
        for _ in 0..12 {
            let Some(input) = link.read::<Input>(256)? else {
                break;
            };
            let c = input.control;
            if !c.movement.is_finite()
                || !c.aim.is_finite()
                || c.movement.abs().max_element() > 1.
                || c.aim.abs().max_element() > 512.
            {
                return Err("Invalid partner controls");
            }
            if input.round != self.round {
                continue;
            }
            self.peer_paused = input.paused;
            self.peer_vote = input.vote;
            accumulate(&mut batch, c);
            self.held = c;
            self.held.clear_edges();
            received = true;
            if let Some(cmd) = input.order {
                g.other(|g| {
                    let err = g.order(cmd).err().map(String::from);
                    self.reply = Some((cmd, err));
                });
            }
        }
        self.remote = if received { batch } else { self.held };
        self.remote.attack |= self.remote.attack_pressed;
        Ok(())
    }
    fn tick(&mut self, g: &mut Game, paused: bool, dt: f32) -> Result<()> {
        if let Some(stream) = &mut self.link {
            if stream.silent() > Duration::from_secs(9) {
                return Err("Partner timed out");
            }
            if stream.flush()? {
                self.blocked = 0.;
            } else {
                self.blocked += dt;
                if self.blocked > 5. {
                    return Err("Partner stopped receiving");
                }
            }
        }
        match self.status {
            Status::Setup => return Ok(()),
            Status::Listening => return self.listen(g),
            Status::Joining => return self.connect(g),
            Status::Playing => {}
        }
        if self.guest {
            self.receive_state(g, false)?;
        } else {
            self.receive_input(g)?;
        }
        let turn = self.turn(g);
        if self.vote != turn {
            self.vote = None;
        }
        if self.peer_vote != turn {
            self.peer_vote = None;
        }
        self.stalled = self.link.as_ref().unwrap().silent() > Duration::from_millis(350)
            || self.blocked > 0.35;
        let waiting = paused || self.peer_paused || self.stalled;
        if self.guest {
            if waiting {
                // The host can resume before the guest sees its next snapshot.
                self.pending = self.local;
                self.pending.clear_edges();
            } else {
                accumulate(&mut self.pending, self.local);
            }
        } else if waiting {
            self.remote = Control::default();
        } else {
            if self.vote.is_some() && self.peer_vote.is_some() && self.vote == self.peer_vote {
                if g.phase == Phase::Fallen {
                    let second = &g.ally.as_ref().unwrap().kit;
                    let mut fresh = Game::new(g.valley.seed, g.kit.calling, g.kit.patron);
                    fresh.add_partner(second.calling, second.patron);
                    *g = fresh;
                    self.round = self.round.wrapping_add(1);
                    self.remote = Control::default();
                    self.held = Control::default();
                } else if g.hero.hp > 0. && g.ally.as_ref().is_some_and(|a| a.hero.hp > 0.) {
                    g.ring();
                }
                self.vote = None;
                self.peer_vote = None;
            }
            if g.phase != Phase::Fallen {
                g.advance_pair(dt, self.local, self.remote);
            }
        }
        self.interval -= dt;
        if self.blocked > 0. || self.interval > 0. && self.queue.is_empty() && self.reply.is_none()
        {
            return Ok(());
        }
        self.interval = (self.interval + 1. / 60.).max(0.);
        let link = self.link.as_mut().unwrap();
        if self.guest {
            let control = std::mem::take(&mut self.pending);
            self.pending.attack = control.attack;
            link.send(&Input {
                control,
                paused: paused || self.stalled,
                vote: self.vote,
                order: self.queue.pop_front(),
                round: self.round,
            })?;
        } else {
            let world = World::capture(
                g,
                paused || self.stalled,
                self.vote,
                self.reply.take(),
                self.round,
            );
            link.send(&(world, &*g))?;
        }
        Ok(())
    }
}

impl Session {
    pub fn order(&mut self, g: &mut Game, cmd: Order) {
        if g.guest {
            if self.lan.queue.len() < 8 {
                self.lan.queue.push_back(cmd);
            }
        } else {
            let error = g.order(cmd).err().map(String::from);
            self.feedback_for((cmd, error));
        }
    }
    fn feedback_for(&mut self, (cmd, err): Reply) {
        if let Some(e) = err {
            self.say(e);
            return;
        }
        match cmd {
            Order::Equip(i) => self.say(format!("Equipped {}", i.name())),
            Order::Sell(i) => self.say(format!("Sold {}", i.name())),
            Order::Undo => self.say("Sale reversed"),
            Order::Buy(i) => {
                if self.screen != Screen::Shop {
                    return;
                }
                let verb = if i.slot().is_some() {
                    if self.tab == 0 {
                        self.purchase = Some((self.index, i));
                    }
                    "Equipped"
                } else if self.tab == 2 {
                    "Inscribed"
                } else {
                    "Bought"
                };
                self.say(format!("{verb} {}", i.name()));
            }
            _ => {}
        }
    }
}

pub fn update(mut session: ResMut<Session>, mut g: ResMut<Game>, time: Res<Time>) {
    let s = &mut *session;
    let before = s.lan.status;
    if before == Status::Setup {
        return;
    }
    let paused = !matches!(s.screen, Screen::Playing | Screen::Defeat);
    if let Err(e) = s.lan.tick(&mut g, paused, time.delta_secs().min(0.1)) {
        let addr = std::mem::take(&mut s.lan.address);
        let guest = s.lan.guest;
        // A complete first snapshot and EOF can arrive in the same read loop.
        let connected = s.lan.status == Status::Playing;
        if connected {
            s.restart(&mut g, false);
            s.show(Screen::Lan);
            s.tab = usize::from(guest);
            s.index = s.tab;
        }
        s.lan = Lan::setup();
        s.lan.address = addr;
        s.lan.message = if !connected && before == Status::Joining && e == "Partner disconnected" {
            "Join refused · check invite code and game version".into()
        } else {
            e.into()
        };
        return;
    }
    if s.lan.status != Status::Playing {
        return;
    }
    if before != Status::Playing || (s.screen == Screen::Defeat && g.phase != Phase::Fallen) {
        s.start(&mut g);
    }
    if g.guest
        && let Some(reply) = s.lan.reply.take()
    {
        s.feedback_for(reply);
    }
    s.opts.best = s.opts.best.max(g.cleared);
    if g.phase == Phase::Fallen && s.screen != Screen::Defeat {
        s.show(Screen::Defeat);
    }
}
