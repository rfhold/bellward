//! Graves and the ghosts of the dead.
use crate::{
    draw::*,
    dress::GHOST,
    models::{Facet, facets},
    sim::{CueKind, Snapshot, ghost::Ghost, play::Play},
};
use glam::{Vec2, Vec3, vec3, vec4};
use std::sync::OnceLock;

const FILE: &[u8] = include_bytes!("../../assets/world/grave.glb");
/// Ticks in which a grave comes up or sinks, and a ghost appears.
const CHANGE: f32 = 42.;
/// Height of the stone.
const TALL: f32 = 0.9;

#[test]
fn crowd_floors_keep_graves_ghosts_and_tethers_at_their_heights() {
    use crate::sim::{Server, ghost::Grave};
    let mut s = Server::grounds(35);
    let (actors, play) = s.stage();
    actors[0].at = Vec2::ZERO;
    actors[0].lift = 3.;
    let f = &mut play.fighters[0];
    let mut g = Ghost::new(&actors[0], f, Vec2::X, true);
    g.me.lift = 1.;
    g.age = 60;
    f.ghost = Some(g);
    play.graves.push(Grave {
        owner: 1,
        at: Vec2::ZERO,
        dir: Vec2::X,
        gear: Default::default(),
        age: 60,
    });
    let state = s.snapshot();
    let play = state.play.as_ref().unwrap();
    let draw = |previous| {
        let mut frame = Frame::default();
        frame.cam.update(crate::LIVE, state);
        frame.level(previous);
        frame.graves(play);
        frame.ghosts(state, play);
        frame.level(0.);
        frame
    };
    let ground = draw(0.);
    let high = draw(6.);
    assert!(!high.solid.is_empty());
    assert_eq!(high.solid[0].position, ground.solid[0].position);
    assert!(!high.figures.mats.is_empty());
    assert_eq!(high.figures.mats, ground.figures.mats);
    let mut local = Frame::default();
    local.cam = high.cam;
    let f = &play.fighters[0];
    let g = f.ghost.as_ref().unwrap();
    let joints = g.form.joints(&g.me, state.tick);
    local.dress(GHOST, &joints, &g.form, &g.me);
    let y = |frame: &Frame| frame.figures.mats[0][0].w_axis.y;
    assert!((y(&high) - y(&local) - g.me.lift).abs() < 0.001);
    let chest = |j: [Vec3; 17]| j[2].lerp(j[3], 0.2);
    let body = chest(f.joints(&state.actors[0], state.tick)) + UP * 3.;
    let ghost = chest(joints) + UP;
    let way = (ghost - body).normalize() * 0.13;
    let midpoint = |a: usize, b: usize| {
        (Vec3::from(high.fx[a].position) + Vec3::from(high.fx[b].position)) * 0.5
    };
    let n = high.fx.len();
    assert!(midpoint(0, 1).distance(body + UP * 0.12 + way) < 0.001);
    assert!(midpoint(n - 2, n - 1).distance(ghost - way) < 0.001);
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Frame {
    /// How much of a ghost is there, from 0 to 1.
    pub fn presence(&self, ghost: &Ghost) -> f32 {
        smooth(self.ticks(ghost.age) / CHANGE)
    }
    pub(crate) fn graves(&mut self, play: &Play) {
        self.level(0.);
        for g in &play.graves {
            self.grave(g.at, smooth(self.ticks(g.age) / CHANGE));
        }
        for c in &play.cues {
            if matches!(c.kind, CueKind::Back) {
                let left = 1. - smooth(self.ticks(c.age) / CHANGE);
                self.grave(c.end, left);
                // Whoever rises is pale for a moment.
                self.character_light[c.owner] = [0.55, 0.75, 0.95, left * 0.5];
            }
        }
    }
    /// The foot is on the side of +Z.
    pub(super) fn grave(&mut self, at: Vec2, up: f32) {
        static MODEL: OnceLock<Vec<Facet>> = OnceLock::new();
        if up <= 0. || !self.shows(at, 1.2, 1.) {
            return;
        }
        let base = pos(at, (up - 1.) * TALL);
        for f in MODEL.get_or_init(|| facets(FILE)) {
            let p = f.corners.map(|c| {
                let sway = if f.leaf { c.y.max(0.) * 0.16 } else { 0. };
                let wind = (self.time * 1.3 + at.x + c.x * 3.).sin();
                base + c + vec3(wind * sway, 0., wind * sway * 0.4)
            });
            self.face(p, f.color, 1.);
            let throws = f.part.ends_with("marker") || f.part.ends_with("stones");
            if throws && p.iter().any(|v| v.y > 0.) && self.faces_light(p) {
                // Only what is above the ground throws one.
                self.shadow(p.map(|v| v.with_y(v.y.max(0.))));
            }
        }
    }
    pub(crate) fn ghosts(&mut self, state: &Snapshot, play: &Play) {
        for (i, f) in play.fighters.iter().enumerate() {
            let Some(g) = &f.ghost else { continue };
            if !self.figures.selected(i) || self.covered(g.me.at, g.me.lift) {
                continue;
            }
            self.level(g.me.lift);
            let joints = g.form.joints(&g.me, state.tick);
            self.dress(GHOST | i, &joints, &g.form, &g.me);
            if g.bound {
                let body = f.joints(&state.actors[i], state.tick);
                let chest = |j: &[Vec3; 17]| j[2].lerp(j[3], 0.2);
                let a = chest(&body) + UP * (state.actors[i].lift - g.me.lift);
                let b = chest(&joints);
                let way = (b - a).normalize_or_zero() * 0.13;
                // From skin to skin, so that nothing of it is lost inside.
                self.tether(i, a + UP * 0.12 + way, b - way, self.presence(g));
            }
        }
    }
    /// From the body to its ghost.
    fn tether(&mut self, id: usize, body: Vec3, ghost: Vec3, there: f32) {
        let far = body.distance(ghost);
        if far < 0.05 || !self.shows(flat(ghost), 3.5, 1.5) {
            return;
        }
        let side = self.cam.eye.cross(ghost - body).normalize_or_zero();
        let (time, seed) = (self.time, id as f32 * 2.3);
        // From far away a line needs more width to be seen, close up it does not.
        let half = 0.075 * (0.4 + self.cam.width * 0.058).clamp(1., 1.5);
        self.strip(20, vec4(far, 0., 0., there), 176., seed, |t| {
            let slack = (t * std::f32::consts::PI).sin();
            let drift = (time * 0.7 + t * 3.5 + seed).sin() * 0.05;
            let p = body.lerp(ghost, t) - UP * slack * 0.10 + side * (slack * drift);
            (p, side * half)
        });
    }
}
