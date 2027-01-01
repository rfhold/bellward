//! How a body gives way when a spell hits it, on top of whatever it does. Only in pictures: the
//! simulation never hears of it.
//!
//! Each hit is read from the picture itself, which says how long ago it came and from where. So every
//! window shows the same, also to somebody who has just come, and nothing shows twice.
//! Another element needs its own arm in `read` and a movement beside `blow`, `hail` and `startle`.
use crate::{
    character::{
        stance::{self, limb},
        strokes::{act, ease},
    },
    sim::{Actor, DT, Kind::*, Snapshot, Spell::*, play::Fighter},
};
use glam::{Quat, Vec2, Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, PI};

/// Where the parts of a body go. Directions lie on the ground, angles are radians toward them.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Recoil {
    /// Lean of the chest, of the spine under it, and of the head beyond both.
    chest: Vec2,
    low: Vec2,
    head: Vec2,
    /// Pitch of the head, positive down.
    nod: f32,
    /// Turn of the chest, positive brings the left side forward.
    twist: f32,
    /// How high the shoulders are drawn up.
    hunch: f32,
    shift: Vec2,
    dip: f32,
    /// What free hands lag behind, and how far they come up before the chest.
    fling: Vec3,
    cower: f32,
    /// The foot that catches the weight, and the one that starts up from the ground.
    step: Vec2,
    hop: f32,
    shrink: Vec2,
}

/// Up to 1 at `peak` at once, and back in rest until `end`.
fn swing(t: f32, peak: f32, end: f32) -> f32 {
    if t <= 0. {
        0.
    } else if t < peak {
        (t / peak * FRAC_PI_2).sin()
    } else {
        1. - ease(peak, end, t)
    }
}
fn bump(from: f32, to: f32, t: f32) -> f32 {
    (((t - from) / (to - from)).clamp(0., 1.) * PI).sin()
}

impl Recoil {
    /// Thrown back by something heavy that flew along `push`. The head follows late.
    fn blow(push: Vec2, ahead: f32, t: f32) -> Self {
        let (now, late) = (swing(t, 0.07, 0.36), swing(t - 0.055, 0.08, 0.32));
        Self {
            chest: push * (0.66 * now),
            low: push * (0.24 * swing(t, 0.06, 0.33)),
            head: push * (0.40 * late),
            nod: -ahead * (0.50 * swing(t, 0.04, 0.15) - 0.60 * late),
            shift: push * (0.11 * now),
            dip: 0.05 * now,
            fling: (Vec3::Y * 0.07 - ground(push) * 0.13) * swing(t - 0.015, 0.075, 0.34),
            step: push * (0.28 * (ease(0.005, 0.085, t) - ease(0.25, 0.39, t))),
            hop: 0.06 * bump(0.005, 0.085, t) + 0.05 * bump(0.25, 0.39, t),
            ..Self::default()
        }
    }
    /// Under something that keeps coming along `push`: one jerk `t` after it began, then turned
    /// away from it behind a raised shoulder for as long as `hold` lasts.
    fn hail(push: Vec2, [ahead, aside]: [f32; 2], jerk: f32, hold: f32) -> Self {
        // In front of it either side will do, and it is always the same one.
        let away = (aside + 0.9 * (-ahead).max(0.)).clamp(-1., 1.);
        Self {
            chest: push * (0.28 * jerk + 0.13 * hold),
            low: push * (0.10 * jerk + 0.05 * hold),
            nod: 0.16 * jerk + 0.30 * hold,
            twist: 0.46 * away * hold,
            hunch: 0.025 * jerk + 0.055 * hold,
            shift: push * (0.05 * jerk + 0.03 * hold),
            dip: 0.02 * jerk + 0.055 * hold,
            fling: (Vec3::Y * 0.03 - ground(push) * 0.05) * jerk,
            cower: hold,
            ..Self::default()
        }
    }
    /// Cold comes over the ground along `push` and reaches the feet.
    fn startle(push: Vec2, t: f32) -> Self {
        let now = swing(t, 0.07, 0.27);
        Self {
            chest: push * (0.25 * now),
            low: push * (0.09 * now),
            nod: 0.30 * swing(t - 0.02, 0.07, 0.27),
            hunch: 0.07 * now,
            shift: push * (0.06 * now),
            // Up on the toes.
            dip: -0.035 * now,
            fling: Vec3::Y * (0.17 * now) - ground(push) * (0.06 * now),
            shrink: push * (0.10 * now),
            hop: 0.19 * bump(0., 0.24, t),
            ..Self::default()
        }
    }
    fn and(self, o: Self) -> Self {
        Self {
            chest: self.chest + o.chest,
            low: self.low + o.low,
            head: self.head + o.head,
            nod: self.nod + o.nod,
            twist: self.twist + o.twist,
            hunch: (self.hunch + o.hunch).min(0.08),
            shift: self.shift + o.shift,
            dip: self.dip + o.dip,
            fling: self.fling + o.fling,
            cower: self.cower.max(o.cower),
            step: self.step + o.step,
            hop: self.hop.max(o.hop),
            shrink: self.shrink + o.shrink,
        }
    }
    fn times(self, k: f32) -> Self {
        Self {
            chest: self.chest * k,
            low: self.low * k,
            head: self.head * k,
            nod: self.nod * k,
            twist: self.twist * k,
            hunch: self.hunch * k,
            shift: self.shift * k,
            dip: self.dip * k,
            fling: self.fling * k,
            cower: self.cower * k,
            step: self.step * k,
            hop: self.hop * k,
            shrink: self.shrink * k,
        }
    }

    /// What ice does to this one in this picture.
    fn read(s: &Snapshot, id: usize) -> Option<Self> {
        let play = s.play.as_ref()?;
        let (f, a) = (play.fighters.get(id)?, &s.actors[id]);
        let give = gives(f, a);
        if give <= 0. {
            return None;
        }
        // Ice that closes round somebody ends it: he stops in the movement he was in.
        let closed = (f.frozen > 0.).then(|| (1.25 - f.frozen - s.lag * DT).max(0.));
        let give = give * closed.map_or(1., |t| 1. - ease(0., 0.12, t));
        if give <= 0. {
            return None;
        }
        let moved = |t: f32| t - closed.unwrap_or(0.);
        let forward = a.dir.normalize_or(Vec2::Y);
        let mut all: Option<Self> = None;
        let mut add = |r: Self| all = Some(all.map_or(r, |q| q.and(r)));

        // A Lance. Only the newest counts, so that two do not fold anybody.
        let lance = (s.effects.iter())
            .filter(|v| v.kind == Hit(Lance) && v.direct == Some(id))
            .min_by(|v, w| v.age.total_cmp(&w.age));
        if let Some(v) = lance
            && (0. ..0.42).contains(&moved(v.age))
        {
            let push = v.b.normalize_or(-forward);
            add(Self::blow(push, push.dot(forward), moved(v.age)));
        }

        // A stream, and what is left of it for a moment after it has gone.
        let streams = || {
            (s.effects.iter().chain(&s.stream_history)).filter(|v| {
                matches!(v.kind, Ray(Ice) | Tail(Ice))
                    && v.direct == Some(id)
                    && v.contact_ticks > 0
                    && v.arrived()
                    && !v.quenched
            })
        };
        if let Some(last) = streams().max_by_key(|v| (v.born, v.contact_ticks)) {
            // Each time it was on him, from tick to tick, the oldest first.
            let mut spells: Vec<(f32, f32)> = vec![];
            for v in streams() {
                let from = (v.born + 1).saturating_sub(v.contact_ticks) as f32;
                let to = v.born as f32;
                match spells.iter_mut().find(|s| s.0 == from) {
                    Some(s) => s.1 = s.1.max(to),
                    None => spells.push((from, to)),
                }
            }
            spells.sort_by(|a, b| a.0.total_cmp(&b.0));
            let now = s.tick as f32 - s.lag - closed.unwrap_or(0.) / DT;
            let (mut hold, mut start, mut end) = (0., f32::MIN, f32::MIN);
            for (from, to) in spells {
                if from > now && start > f32::MIN {
                    break;
                }
                let rest = hold * (1. - ease(0., 0.24, (from - end) * DT));
                // One that had only lost him for a moment does not hit him anew.
                if from - end > 7. {
                    start = from;
                }
                end = to;
                let rise = ease(0.04, 0.24, (now.min(to) - from) * DT);
                hold = rest + (1. - rest) * rise;
            }
            hold *= 1. - ease(0., 0.24, (now - end) * DT);
            let jerk = swing((now - start) * DT, 0.06, 0.24);
            let push = last.heading().normalize_or(-forward);
            let (ahead, left) = (push.dot(forward), push.dot(-forward.perp()));
            add(Self::hail(push, [ahead, -left], jerk, hold));
        } else {
            // The front of Frost. The cold runs out evenly, so it tells when it came.
            let n = &play.balance;
            let wave = (s.effects.iter())
                .filter(|v| v.kind == Wave(Flash) && v.owner != id && v.wane == 0.)
                .find_map(|v| {
                    let t = 1.8 * v.might(n) - a.chill - s.lag * DT;
                    (a.chill > 0. && t > -1.5 * DT && t < 0.28 && v.age + 1.5 * DT >= t)
                        .then_some((v.a, t))
                });
            if let Some((from, t)) = wave {
                add(Self::startle(
                    (a.at - from).normalize_or(-forward),
                    moved(t),
                ));
            }
        }
        all.map(|r| r.times(give))
    }

    fn bend(&self, j: &[Vec3; 17], f: &Fighter, a: &Actor) -> [Vec3; 17] {
        let mut q = *j;
        let forward = ground(a.dir.normalize_or(Vec2::Y));
        let low = toward(self.low);
        let turn = toward(self.chest) * Quat::from_rotation_y(-self.twist);
        q[0] = j[0] + ground(self.shift) - Vec3::Y * self.dip;
        q[1] = q[0] + low * (j[1] - j[0]);
        q[2] = q[0] + low * (j[2] - j[0]);
        let chest = |p: Vec3| q[2] + turn * (p - j[2]);
        let (neck, drawn) = (chest(j[3]), Vec3::Y * self.hunch);
        let arms = [(14, 0), (8, 1)].map(|(arm, slot)| (arm, slot, chest(j[arm])));
        let palms = [chest(j[16]), chest(j[10])];
        let front = turn * forward;
        let heart = q[2] + turn * Vec3::Y * 0.17;
        q[3] = neck - drawn * 0.3;
        q[4] = q[3] + toward(self.head) * turn * (j[4] - j[3]);

        let hands = act(f, 0.).weight;
        // A long weapon keeps both hands where they are on it.
        let bound = f.gear.two_handed() && !f.slung();
        for (arm, slot, root) in arms {
            let root = root + drawn;
            let side = (turn * (j[arm] - j[2])).with_y(0.).normalize_or(Vec3::X);
            let cover = heart + front * 0.21 + side * (0.05 + 0.02 * slot as f32);
            let full = f
                .held([crate::sim::items::OFF, crate::sim::items::MAIN][slot])
                .is_some();
            let draw = self.cower
                * if bound {
                    0.
                } else if full {
                    0.30
                } else {
                    0.80
                };
            let free = (palms[slot] + self.fling).lerp(cover, draw);
            let palm = free.lerp(j[arm + 2], hands[slot]);
            let elbow = j[arm + 1] - (j[arm] + j[arm + 2]) * 0.5;
            let pole = turn * (elbow + (side * 0.3 - Vec3::Y * 0.3 - forward * 0.35) * 0.08);
            bones(&mut q, j, arm, root, palm, pole);
        }
        let apart = crate::draw::flat(j[7] - j[13]);
        for (leg, sign) in [(5, 1.), (11, -1.)] {
            // The outer foot catches the weight, the inner one starts up.
            let on = |way: Vec2| {
                let way = way.normalize_or_zero();
                ease(-0.04, 0.04, sign * apart.dot(way) + 0.012 * sign) * way.length()
            };
            let (out, back) = (on(self.step), on(-self.shrink));
            let foot = j[leg + 2]
                + ground(self.step * out + self.shrink * back)
                + Vec3::Y * (self.hop * out.max(back));
            let root = j[leg] + q[0] - j[0];
            let knee = j[leg + 1] - (j[leg] + j[leg + 2]) * 0.5 + forward * 0.05;
            bones(&mut q, j, leg, root, foot, knee);
        }
        q
    }
}
fn ground(v: Vec2) -> Vec3 {
    vec3(v.x, 0., v.y)
}
/// Tips whatever stands toward `v`, by its length.
fn toward(v: Vec2) -> Quat {
    Quat::from_scaled_axis(vec3(v.y, 0., -v.x))
}
/// A limb from `root` to `end`. Its bones keep their length.
fn bones(q: &mut [Vec3; 17], j: &[Vec3; 17], first: usize, root: Vec3, end: Vec3, pole: Vec3) {
    let long = |k: usize| j[first + k].distance(j[first + k + 1]);
    q[first..first + 3].copy_from_slice(&limb(root, end, pole, long(0), long(1)));
}

/// How much of it a body shows, 0 to 1. None at all where a pose could break.
fn gives(f: &Fighter, a: &Actor) -> f32 {
    let bound = f.doll.is_some()
        || f.clips().is_some()
        || f.seat.is_some()
        || f.saddle.is_some()
        || f.travel.is_some()
        || f.leap.is_some()
        || f.making.is_some()
        || f.toil.is_some()
        || a.hp <= 0.
        || !a.kind.living();
    if bound {
        return 0.;
    }
    let hands = act(f, 0.).weight;
    let busy = hands[0].max(hands[1]).max(stance::sip(f));
    let down = ease(0., 8., f.reaching as f32);
    (1. - stance::tumbling(f))
        * (1. - ease(0.66, 1., f.depth))
        * ease(0.85, 1., f.risen())
        * (1. - 0.5 * busy)
        * (1. - down)
}

impl Snapshot {
    /// This picture with all who were hit bent by it. None if nobody was.
    pub(crate) fn recoiled(&self) -> Option<Self> {
        let play = self.play.as_ref()?;
        let ice = |v: &crate::sim::Effect| match v.kind {
            Ray(Ice) | Tail(Ice) | Hit(Lance) => v.direct.is_some(),
            Wave(Flash) => true,
            _ => false,
        };
        if !self.effects.iter().chain(&self.stream_history).any(ice) {
            return None;
        }
        let bent: Vec<_> = (0..play.fighters.len().min(self.actors.len()))
            .filter_map(|id| {
                let mut r = Recoil::read(self, id)?;
                let (f, a) = (&play.fighters[id], &self.actors[id]);
                // A stride goes on. Only who stands puts a foot elsewhere.
                let still = 1. - ease(0.05, 0.35, a.speed);
                (r.step, r.hop, r.shrink) = (r.step * still, r.hop * still, r.shrink * still);
                let nod = f
                    .shown
                    .map_or_else(|| stance::plan_nod(a, f, self.tick), |s| s.1);
                let joints = r.bend(&f.joints(a, self.tick), f, a);
                Some((id, (joints, nod + r.nod.clamp(-0.7, 0.7))))
            })
            .collect();
        if bent.is_empty() {
            return None;
        }
        let mut s = self.clone();
        let fighters = &mut s.play.as_mut()?.fighters;
        for (id, pose) in bent {
            fighters[id].shown = Some(pose);
        }
        Some(s)
    }
}

#[cfg(test)]
mod tests;
