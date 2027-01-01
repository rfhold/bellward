use super::{Keys, Line, Picture, transport::Window};
use crate::{
    bots::{Bond, Bonds},
    link::race::Standing,
    sim::replay::{self, Moment},
    sim::{
        Action, Pad, Server, Snapshot, beasts::boss::Summon, isle::Leap, items::Pick, mounts::Order,
    },
};
use bellward_gate::Token;
use std::{collections::VecDeque, io, net::SocketAddr, sync::Arc};

/// Ticks that the others are shown behind the clock, and what the own character does.
/// The own one waits just long enough for the next picture.
const DELAY: u32 = 6;
const OWN: u32 = 3;
/// Pictures after which a clock that runs too far ahead waits.
const STEADY: u32 = 20;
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
    clock: Clock,
}

/// The tick on screen. Pictures arrive unevenly, but it goes on one by one.
pub(super) struct Clock {
    pub tick: u32,
    /// How far ahead of an arriving picture it always was lately.
    spare: u32,
    count: u32,
    wait: u32,
}
impl Clock {
    pub fn new(tick: u32) -> Self {
        Self {
            tick,
            spare: DELAY,
            count: 0,
            wait: 0,
        }
    }
    pub fn step(&mut self, latest: u32, arrived: bool) {
        if self.wait > 0 {
            self.wait -= 1;
        } else {
            self.tick += 1;
        }
        self.tick = self.tick.clamp(latest, latest + DELAY);
        if arrived {
            self.spare = self.spare.min(self.tick - latest);
            self.count += 1;
            if self.count == STEADY {
                self.wait = self.spare;
                (self.spare, self.count) = (DELAY, 0);
            }
        }
    }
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
            clock: Clock::new(first.tick),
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

    /// Whether the world has this action in the player's hand. The arm on screen comes later.
    pub fn holds(&self, action: Action) -> bool {
        let last = self.pictures.back().unwrap();
        let mut me = last.people.iter().filter(|p| p.id == last.view);
        me.any(|p| p.holds(action))
    }

    fn accept(&mut self, server: &mut Server, bonds: &mut Bonds, next: Arc<Picture>) {
        let last = self.pictures.back().unwrap();
        let changed = last.turn != next.turn || last.slots != next.slots;
        let falls = |s: &Snapshot| s.play.as_ref()?.fighters[s.you()].leap;
        let shown = falls(server.snapshot()).filter(|_| !changed);
        if changed {
            self.wish = None;
            self.pending.clear();
            self.lasso = None;
            self.shown = next.tick;
            self.clock = Clock::new(next.tick);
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
        // The world falls on while inputs are late, and then takes them all at once. The own body waits
        // for it then, for nobody falls back up. This tick brings it one further.
        if let Some(shown) = shown {
            let step = u32::from(self.pending.len() < REPLAY);
            let behind = |l: &Leap| l.from == shown.from && l.age + step < shown.age;
            for _ in 0..REPLAY {
                if !falls(server.snapshot()).is_some_and(|l| behind(&l)) {
                    break;
                }
                server.predict(Pad::default());
            }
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
        for p in prior
            .people
            .iter()
            .filter(|p| p.id == prior.player || p.id == prior.view)
        {
            p.grip(server.screen());
        }
        let next = self.window.pictures.borrow_and_update().clone();
        let mut arrived = false;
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
            arrived = true;
        } else {
            let s = server.screen();
            let id = s.you();
            s.play.as_mut().unwrap().fighters[id].events.clear();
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
        self.clock.step(self.pictures.back().unwrap().tick, arrived);
        server.screen().tick = self.clock.tick;
        self.shown = draw_others(&self.pictures, self.shown, server.screen());
        draw_sights(&self.pictures, server.screen());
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
    let m = Moment::new(earlier.tick, later.tick, at);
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
            a.draw(b, part, m, s);
        } else {
            now.put(s);
        }
    }
    s.play.as_mut().unwrap().summons = helpers(earlier, later, at, part);
    s.play.as_mut().unwrap().land.note(&s.actors);
    at
}

/// Helpers walk between two pictures, at the same time as the people whom they bite. One that only
/// the later picture has is shown from then on, for nobody knows where it was before.
fn helpers(earlier: &Picture, later: &Picture, at: u32, part: f32) -> Vec<Summon> {
    let ago = later.tick.saturating_sub(at.max(earlier.tick));
    let past = later.tick.saturating_sub(earlier.tick);
    let between = |(i, h): (usize, &Summon)| {
        // Those that were called together keep their order. If one of them is out of sight in one
        // of the pictures, the nearest is most likely the same.
        let twin = |o: &Summon| (o.owner, o.kind, o.age) == (h.owner, h.kind, h.age);
        let old = |e: &&Summon| (e.owner, e.kind, e.age + past) == (h.owner, h.kind, h.age);
        let twins = later.summons.iter().filter(|o| twin(o)).count();
        let nth = later.summons[..i].iter().filter(|o| twin(o)).count();
        let mut olds = earlier.summons.iter().filter(old);
        let was = if olds.clone().count() == twins {
            olds.nth(nth)
        } else {
            let far = |e: &Summon| e.at.distance_squared(h.at);
            olds.min_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let mut now = h.clone();
        if let Some(e) = was {
            now.age -= ago;
            now.at = e.at.lerp(h.at, part);
            now.lift = e.lift + (h.lift - e.lift) * part;
        }
        (was.is_some() || ago == 0).then_some(now)
    };
    let all = later.summons.iter().enumerate();
    all.filter_map(between).collect()
}

/// Fire, blows, numbers and the own arm. Each belongs to somebody and keeps to the time of its body.
pub(super) fn draw_sights(history: &VecDeque<Arc<Picture>>, s: &mut Snapshot) {
    let latest = history.back().unwrap();
    let own = |id: usize| id == latest.player || id == latest.view;
    let all: Vec<_> = history.iter().map(|p| (p.tick, &p.sights)).collect();
    let all = replay::sights(&all, s.tick, own, (OWN, DELAY));
    let ticks: Vec<u32> = history.iter().map(|p| p.tick).collect();
    let (a, b, m) = replay::around(&ticks, s.tick, OWN);
    let (a, b) = (&history[a], &history[b]);
    for id in [latest.player, latest.view] {
        let of = |p: &'_ Arc<Picture>| p.people.iter().position(|q| q.id == id);
        if let (Some(i), Some(j)) = (of(a), of(b))
            && a.people[i].life() == b.people[j].life()
        {
            a.people[i].reach(&b.people[j], m, s);
        }
    }
    all.put(s);
}
