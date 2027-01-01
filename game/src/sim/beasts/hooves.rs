use super::{
    Animal, Beast, Button, Clip, What,
    mind::{Me, Mind, Thought, Wish},
    pose::Act,
};
use crate::sim::{
    Actor, DT, Kind, Server, Solid, Spell,
    ails::{Ail, Bout},
    land,
    play::{Action, Cue, CueKind, Melee, Natural},
    solid::reaches,
    ward_hit,
};
use glam::{Vec2, Vec3, Vec3Swizzles};

const FLASH: f32 = 7.;
/// Metres from which a wild bull charges, and past its foe that it runs on.
const CHARGES: f32 = 16.;
const PAST: f32 = 2.5;
/// Strides of a wild bull after the first one.
const STRIDES: [f32; 2] = [1., 3.];
/// Ticks for which it stands dazed once it has run into something hard.
const RAMMED: u32 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hoof {
    Burst,
    Climb,
    Charge,
    Flash,
    Heal,
}

impl Hoof {
    pub(super) fn fits(self, me: &Me, q: &Actor, gap: f32, ahead: f32) -> bool {
        match self {
            Self::Charge => (3.2..CHARGES).contains(&gap) && ahead > 0.92 && me.sees(q),
            Self::Flash => gap < FLASH - 0.5 && ahead > -0.2 && me.sees(q),
            // Only while its foe is some way off, as a hit breaks it.
            Self::Heal => gap > 5. && me.p.hp < me.f.most_health(&me.scene.play.balance) * 0.75,
            Self::Climb | Self::Burst => false,
        }
    }
}

impl Animal {
    pub(super) fn galloping(&self) -> bool {
        matches!(
            (self.kind, self.act.map(|a| a.clip)),
            (Beast::Bull, Some(Clip::Charge)) | (Beast::Horse, Some(Clip::Running))
        )
    }

    // A single press buys two strides, and a wild bull more. It paws the ground first.
    pub(super) fn more_strides(&self) -> bool {
        self.act.is_some_and(|a| {
            (self.kind == Beast::Bull && a.clip == Clip::ChargeStart)
                || self.galloping() && a.rounds < a.paid.max(1)
        })
    }

    pub(super) fn next_stride(&mut self) -> bool {
        if !self.more_strides() {
            return false;
        }
        let a = self.act.as_mut().unwrap();
        if a.clip == Clip::ChargeStart {
            a.clip = Clip::Charge;
        } else {
            a.rounds += 1;
        }
        a.time = 0.;
        true
    }

    /// While it paws the ground, a wild bull sees how far it has to run.
    pub(super) fn measures(&mut self, far: f32) {
        let m = self.model();
        if self.kind != Beast::Bull {
            return;
        }
        if let Some(a) = (self.act.as_mut()).filter(|a| a.clip == Clip::ChargeStart) {
            let all = ((far + PAST) / m.stride(Clip::Charge)).ceil();
            a.paid = (all - 1.).clamp(STRIDES[0], STRIDES[1]) as u32;
        }
    }

    pub(super) fn hoof_speed(&self, p: &Actor, aim: Vec2, solid: Option<&Solid>) -> Option<f32> {
        let a = self.act?;
        let m = self.model();
        if self.galloping() {
            return Some(m.stride(a.clip) / m.length(a.clip) * self.stride_rate());
        }
        if !self.aloft() {
            return None;
        }
        let [_, down] = m.air(a.clip);
        let left = (down - a.time).max(DT);
        let speed = (aim - p.at).dot(p.dir).max(0.) / left;
        let cap = self.kind.row().paces[2];
        let ahead = p.at + p.dir * cap * DT;
        if solid.is_some_and(|s| s.floor(ahead, self.base + m.rise(a.clip)) > p.lift + 0.12) {
            return Some(0.);
        }
        Some(speed.min(cap))
    }

    pub(super) fn stride_rate(&self) -> f32 {
        if self.kind == Beast::Horse && self.galloping() {
            1.35
        } else {
            1.
        }
    }

    pub(super) fn climb(&self, p: &mut Actor, solid: Option<&Solid>, a: Act) {
        let m = self.model();
        let [up, down] = m.air(a.clip);
        if a.time <= down {
            p.fall = 0.;
            let raised = self.base + m.raise(a.clip, a.time);
            if solid.is_none_or(|s| s.room(p.at, raised)) {
                p.lift = raised;
            }
        } else if let Some(s) = solid {
            s.settle(p);
        } else {
            p.fall += 18. * DT;
            p.lift = (p.lift - p.fall * DT).max(0.);
        }
        if a.time >= down && a.time < down + DT || a.time < up {
            p.locomotion = Vec2::ZERO;
        }
    }

    // Charge hits on contact and Heal works throughout the marked interval.
    pub(super) fn hoof_tick(&self) -> Option<usize> {
        let a = self.act?;
        match self.current()?.what {
            What::Hoof(Hoof::Charge) if a.clip == Clip::Charge => a.number,
            What::Hoof(Hoof::Heal) => {
                let [from, to] = self.model().hold(a.clip)?;
                (from..to).contains(&a.time).then_some(a.number?)
            }
            _ => None,
        }
    }
}

impl Server {
    pub(super) fn hoof_move(&mut self, id: usize, kind: Beast, number: usize, hoof: Hoof) {
        let p = self.state.actors[id];
        if p.hp <= 0. || !p.kind.living() {
            return;
        }
        let play = self.state.play.as_ref().unwrap();
        let might = play.balance.animal(kind).moves[number];
        let f = &play.fighters[id];
        let b = f.beast.as_ref().unwrap();
        match hoof {
            Hoof::Charge => {
                if f.ails.has(Ail::Hold) {
                    return;
                }
                let brow = self.tip(id).0.xz();
                let range = brow.distance(p.at) + 0.35;
                let hit = Melee {
                    range,
                    cos: 0.8,
                    push: 11.,
                    sweep: false,
                };
                let with = Action::Natural(Natural::Butt);
                let cue = Cue::new(CueKind::Slash(with), id, p.at, brow).on(p.lift);
                let damage = might.damage * play.harm(id);
                let wild = Beast::wild(f);
                let ahead = p.at + p.dir * (p.radius() + 0.35);
                let wall = (play.land.solid)
                    .is_some_and(|s| s.room(p.at, p.lift) && !s.room(ahead, p.lift));
                // A trunk or a rock right in its way. It brushes past one beside it.
                let wide = p.radius() + 0.35;
                let all = &self.state.actors;
                let trunk = land::around(Some(&play.land), all.len(), p.at, p.at, wide + 2.)
                    .into_iter()
                    .map(|j| (all[j].at - p.at, &all[j]))
                    .any(|(to, q)| {
                        q.kind.rooted()
                            && q.hp > 0.
                            && to.dot(p.dir) > 0.
                            && to.length() < wide + q.radius()
                            && p.dir.perp_dot(to).abs() < q.radius() + 0.25
                    });
                let (cues, blows) = (play.cues.len(), play.blows.len());
                let met = self.land_blow(id, &p, with, &hit, damage, cue);
                let play = self.state.play.as_mut().unwrap();
                let wards = play.blows.len() > blows;
                let struck = play.cues.len() > cues;
                if wild && met.is_empty() && !struck && !wards && (wall || trunk) {
                    // Now is the time to strike at it.
                    let f = &mut play.fighters[id];
                    f.beast.as_mut().unwrap().rams(&p, f.depth);
                    f.stagger = f.stagger.max(RAMMED);
                    self.state.actors[id].locomotion = Vec2::ZERO;
                } else if !met.is_empty() || struck || wards {
                    let b = play.fighters[id].beast.as_mut().unwrap();
                    b.act = None;
                    b.rest = 24;
                    self.state.actors[id].locomotion = Vec2::ZERO;
                }
            }
            Hoof::Flash => {
                let tip = self.tip(id).0;
                let s = &mut self.state;
                let play = s.play.as_mut().unwrap();
                play.cues.push(
                    Cue::new(CueKind::Blink, id, tip.xz(), tip.xz()).on(p.lift + tip.y - 0.85),
                );
                let Some((ail, ticks, takes)) = might.leaves else {
                    return;
                };
                let bout = Bout::new(ticks, id, Action::Cast(Spell::Spark), takes);
                for j in land::around(Some(&play.land), s.actors.len(), p.at, p.at, FLASH) {
                    let q = &s.actors[j];
                    let to = q.at - p.at;
                    if j == id
                        || q.hp <= 0.
                        || !q.kind.living()
                        || to.length() > FLASH
                        || !reaches(play.land.solid, p.at, p.lift, q.at, q.lift)
                        || s.effects.iter().any(|w| {
                            matches!(w.kind, Kind::Ward(_))
                                && w.owner != id
                                && ward_hit(p.at, to.normalize_or(p.dir), p.lift, *w)
                                    .is_some_and(|(d, _)| d < to.length())
                        })
                    {
                        continue;
                    }
                    play.fighters[j].ails.give(ail, bout);
                }
            }
            Hoof::Heal => {
                let [from, to] = b.model().hold(Clip::Heal).unwrap();
                let elapsed = b.act.unwrap().time - from;
                let most = f.most_health(&play.balance);
                let hp = &mut self.state.actors[id].hp;
                *hp = (*hp + might.damage * DT / (to - from)).min(most);
                self.state.play.as_mut().unwrap().trace.health(
                    id,
                    p.hp,
                    *hp,
                    id,
                    crate::sim::trace::Via::SelfCast,
                );
                if elapsed % 0.6 < DT {
                    let cue = Cue::new(CueKind::Own(4, 2), id, p.at, p.at).on(p.lift);
                    self.state.play.as_mut().unwrap().cues.push(cue);
                }
            }
            Hoof::Burst | Hoof::Climb => {}
        }
    }

    pub(super) fn throw_kick(&mut self, p: Actor, met: &[usize]) {
        let play = self.state.play.as_mut().unwrap();
        for &id in met {
            let q = &mut self.state.actors[id];
            let f = &mut play.fighters[id];
            if !f.firm() && super::yields(q.kind) >= 1. {
                let d = (q.at - p.at).normalize_or(p.dir);
                f.impulse += Vec3::new(d.x * 420., 235., d.y * 420.);
                q.velocity = Vec2::ZERO;
            }
        }
    }
}

impl Mind {
    pub(super) fn sneak(&mut self, me: &Me) -> bool {
        if self.truce > 0 || matches!(self.wish, Wish::Fight(_) | Wish::Flee(..)) {
            return false;
        }
        let mut targets = me.scene.people.iter().filter(|q| !q.wild);
        let Some(q) = targets.find(|q| {
            let other = &me.scene.s.actors[q.id];
            let off = me.p.at - q.at;
            off.length() < 7. && off.dot(other.dir) < -0.6 * off.length() && me.sees(other)
        }) else {
            return false;
        };
        self.defend(me, q.id);
        self.fight.blows = 1;
        self.truce = self.ticks(10., 15.);
        self.towards(me, q.at);
        true
    }

    pub(super) fn hoof_escape(&self, me: &Me, out: &mut Thought) {
        if me.b.aloft()
            || me
                .b
                .act
                .is_some_and(|a| matches!(a.clip, Clip::Bound | Clip::Hop))
        {
            out.pad.aim = me.p.at + me.p.dir * 3.;
            return;
        }
        if !me.b.free() || me.b.rest > 0 || out.pad.movement.dot(me.p.dir) < 0.25 {
            return;
        }
        let fleeing = matches!(self.wish, Wish::Flee(..));
        let horse = me.b.kind == Beast::Horse;
        let distance = if horse { 7. } else { 2. };
        let ahead = me.p.at + me.p.dir * distance;
        let ledge = !horse
            && me.scene.play.land.solid.is_some_and(|s| {
                let clip = if me.b.kind == Beast::Ibex {
                    Clip::Bound
                } else {
                    Clip::Hop
                };
                s.floor(ahead, me.p.lift + me.b.model().rise(clip)) > me.p.lift + 0.3
            });
        if (ledge || fleeing && me.room(me.p.dir) >= distance)
            && me
                .b
                .kind
                .row()
                .moves
                .iter()
                .enumerate()
                .any(|(i, m)| m.button == Button::Space && me.b.rests[i] == 0)
            && me.b.down.key.is_none()
        {
            out.pad.press = Some(Button::Space);
            out.pad.aim = ahead;
        }
    }
}
