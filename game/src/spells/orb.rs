use crate::{
    draw::*,
    sim::{Effect, Kind, Snapshot, orb_time},
    spells::{
        beam::{hits_rock, smooth, stone_contact},
        weft::round,
    },
};
use glam::Vec3;
use std::f32::consts::TAU;

/// Radius of the drawn ball at size 1.
pub(crate) const ORB: f32 = 0.40;

impl Frame {
    pub(crate) fn orb_launch(&mut self, v: Effect) {
        let p = pos(v.a, 1.32);
        let s = v.size();
        let energy = (1. - v.progress()).powi(3);
        self.plasma_glow(v.a, v.a, energy * 0.6, 1.);
        self.knot(p, pos(v.b, 0.), s, energy, 71);
        // What still held it at the hand bursts after it.
        let u = v.progress();
        let forward = pos(v.b, 0.);
        self.puff_after(p + forward * (0.15 + 0.9 * s * u), 0.52 * s, u, 77);
    }

    pub(crate) fn orb(&mut self, v: Effect) {
        if v.a.distance(self.cam.center)
            > self
                .cam
                .width
                .hypot(self.cam.width / self.cam.ratio / self.cam.eye.y)
                * 0.5
                + 4.
        {
            return;
        }
        let p = pos(v.a, 1.29);
        let forward = pos(v.b, 0.);
        // In the training grounds the orb has grown in the hand and leaves at its full size, with
        // its round head where the hand held it.
        let s = if self.grounds {
            v.size()
        } else {
            // Strong bolts swell evenly behind the nose as they leave the hand.
            1. + (v.size() - 1.) * (v.flight / 1.8).min(1.)
        };
        let p = if self.grounds {
            p + forward * ((s - 0.47) * (1. - smooth(v.flight / 1.8)))
        } else {
            p
        };
        let r = ORB * s;
        self.plasma_glow(v.a, v.a - v.b * v.flight.min(1.1), 0.68, s);
        self.orb_body(p, forward, r, 1.22, 1., 911 + v.owner * 7);
    }

    /// What it leaves in the air: shreds that thin to violet vapor, and drops.
    pub(crate) fn orb_wake(&mut self, v: Effect, age: f32) {
        let forward = pos(v.b, 0.);
        let origin = pos(v.a, 1.27) - forward * v.flight;
        let elapsed = orb_time(v.flight) + age;
        let key = v.owner * 7;
        let s = v.size().sqrt();
        // Close behind it the pieces are dense; they thin out within a few of its lengths.
        const EACH: f32 = 6.5;
        let last = (v.flight * EACH) as usize;
        for i in last.saturating_sub(52)..last {
            let d = (i as f32 + rand(i + 43)) / EACH;
            let at = origin + forward * d;
            let since = elapsed - orb_time(d);
            self.torn_after(at, forward, s, since, i * 59 + key);
            if i % 3 == 0 {
                let out = round(forward, TAU * rand(i + 677));
                let r = 0.014 + 0.022 * rand(i + 9).powi(2);
                self.droplet(at + out * 0.2, out * 1.8 + forward * 5., since, 0.34, r);
            }
        }
    }

    pub(crate) fn orb_hit(&mut self, v: Effect, state: &Snapshot) {
        if v.power == 0. {
            return;
        }
        let ward = matches!(v.kind, Kind::OrbWard);
        let rock = if state.play.is_some() {
            v.direct
                .map(|i| &state.actors[i])
                .filter(|p| p.kind == crate::sim::Body::Rock)
        } else {
            state.actors.iter().find(|p| hits_rock(v, p))
        };
        let dir = pos(v.b, 0.);
        let normal = if v.height > 0. {
            -dir
        } else if let Some(p) = rock {
            pos((v.a - p.at).normalize_or_zero(), 0.)
        } else {
            pos(v.ward_normal.unwrap_or(-v.b), 0.)
        };
        let end = if v.height > 0. {
            pos(v.a, v.height)
        } else {
            rock.map_or(pos(v.a, 1.29), |p| stone_contact(v, *p))
        };
        let t = v.age;
        if !ward {
            if rock.is_some() {
                self.quarry(end, -normal, t, (t - 0.054).max(0.));
            }
            // On a body the hit sits at its surface, not where the middle of the orb stopped.
            let sunk = if rock.is_some() || v.height > 0. {
                0.05
            } else {
                -0.20
            };
            let struck = v
                .direct
                .and_then(|i| state.actors.get(i))
                .filter(|_| rock.is_none());
            let struck = struck.map(|a| (pos(a.at, a.waist()), a.bulk()));
            self.orb_burst(end + normal * sunk, v, normal, struck);
            return;
        }
        self.orb_burst(end + normal * 0.10, v, normal, None);
        self.ward_warmth(end + normal * 0.06, 1.15, (1. - smooth(t / 0.30)).powi(2));
    }

    /// The hit: for three ticks it falls in on itself, then it lets go.
    fn orb_burst(&mut self, p: Vec3, v: Effect, out: Vec3, struck: Option<(Vec3, f32)>) {
        const PULL: f32 = 0.05;
        let (t, s) = (v.age, v.size());
        let seed = v.born as usize % 4096 * 37 + v.owner * 11;
        if t < PULL {
            let u = t / PULL;
            self.plasma_glow(v.a, v.a, 0.4 + 0.4 * u, 1.1);
            self.collapses(p, pos(v.b, 0.), ORB * s, u, seed);
            return;
        }
        let t = t - PULL;
        let light = (1. - smooth(t / 0.34)).powi(2);
        self.plasma_glow(v.a, v.a, 1.25 * light, 1.7 * s);
        self.bursts(p, out, v.radius(), t, struck, seed);
    }
}
