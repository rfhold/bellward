//! One local combat sample. The trial owns the run, branch, controller/version and retention.
use super::*;
use crate::sim::Action;
use glam::Vec2;

/// Each comparison can change a single behavior. The default retains the original policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tactics {
    pub spacing: bool,
    pub defense: bool,
    pub attacks: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Response {
    Step,
    Dash,
    Roll,
    Guard,
    Pinned,
    TooLate,
    Recover,
    Turn,
    OutOfReach,
    LineBlocked,
    PreserveStamina,
    Strike,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Perception {
    pub at: Vec2,
    pub speed: Vec2,
    pub facing: Vec2,
    pub height: f32,
    pub stamina: f32,
    pub health: f32,
    pub doing: Option<Doing>,
    pub weapons: Weapons,
    pub melee_reach: Option<f32>,
    pub can_roll: bool,
    pub rolling: bool,
    pub helpless: bool,
    pub broken: bool,
    pub sliding: f32,
    pub wet: bool,
    pub others: Vec<Person>,
    pub spells: Vec<Flying>,
    pub wards: Vec<Ward>,
    pub solids: Vec<Solid>,
    /// The map's walls are separate from solids. Probe both sides of the earliest incoming ball.
    #[serde(default)]
    pub flanks: Option<[Flank; 2]>,
    pub events: Vec<Event>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Flank {
    pub direction: Vec2,
    pub wall_clear: bool,
    pub route_clear: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Decision {
    pub tick: u32,
    pub who: usize,
    pub life: Option<u32>,
    /// Tick of the scene used for this pad. Self motion is current.
    pub observation_tick: u32,
    /// Last time the brain ran; None during the initial stagger.
    pub decision_tick: Option<u32>,
    pub fault: bool,
    pub fallback: bool,
    pub tactics: Tactics,
    pub view: Perception,
    pub response: Option<Response>,
    pub orders: Orders,
    pub pad: Pad,
    /// The private item controls were omitted. Use the separate input tape for replay.
    pub redacted: bool,
}

impl Decision {
    pub(super) fn capture(s: &Snapshot, b: &Bot, thought: &Thought) -> Self {
        let v = &thought.view;
        let m = &v.me;
        let weapon = m.weapons.main.unwrap_or(Action::Punch);
        let others = v
            .others
            .iter()
            .chain(&v.bodies)
            .cloned()
            .map(|mut p| {
                p.name.clear();
                p
            })
            .collect();
        let events = v
            .events
            .iter()
            .filter_map(|e| match e {
                Event::Hurt { .. }
                | Event::Healed { .. }
                | Event::CastAtMe { .. }
                | Event::StaminaEmpty
                | Event::Broken { .. }
                | Event::Done { .. }
                | Event::NoWay { .. }
                | Event::Blocked { .. } => Some(e.clone()),
                Event::Refused { .. } => Some(Event::Refused { why: None }),
                _ => None,
            })
            .collect();
        let flanks = v
            .spells
            .iter()
            .filter(|p| matches!(p.shape, Shape::Ball { .. }) && tactics::harms(m, p))
            .filter_map(|p| p.meets.map(|seconds| (seconds, p)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, p)| {
                let side = p.speed.normalize_or(m.facing).perp();
                [side, -side].map(|direction| Flank {
                    direction,
                    wall_clear: v.open(m.at + direction * tactics::ROLL_PATH, m.height),
                    route_clear: tactics::roll_clear(v, Some(p), direction),
                })
            });
        let view = Perception {
            flanks,
            at: m.at,
            speed: m.speed,
            facing: m.facing,
            height: m.height,
            health: m.health,
            stamina: m.stamina,
            doing: m.doing,
            weapons: m.weapons,
            melee_reach: (!matches!(weapon, Action::Bow | Action::Block | Action::Cast(_)))
                .then(|| weapon.reach()),
            can_roll: m.can_roll,
            rolling: m.rolling,
            helpless: m.helpless,
            broken: m.broken,
            sliding: m.sliding,
            wet: m.wet,
            others,
            spells: v.spells.clone(),
            wards: v.wards.clone(),
            solids: v.solids.clone(),
            events,
        };
        let o = &b.orders;
        let mut orders = Orders {
            walk: o.walk,
            run: o.run,
            face: o.face,
            raw: o.raw,
            ..Orders::default()
        };
        if matches!(
            o.hands,
            Hands::Free | Hands::Strike { .. } | Hands::Cast { .. } | Hands::Block { .. }
        ) {
            orders.hands = o.hands;
        }
        orders.once.extend(
            o.once
                .iter()
                .copied()
                .filter(|a| matches!(a, Once::Roll(_) | Once::Dash(_) | Once::Own { .. })),
        );
        let redacted =
            o.hands != orders.hands || o.once.len() != orders.once.len() || o.trade.is_some();
        Self {
            tick: s.tick,
            who: b.id,
            life: s.play.as_ref().map(|p| p.fighters[b.id].life),
            observation_tick: s.tick.saturating_sub(ticks(v.lag)),
            decision_tick: b.last_thought,
            fallback: b.fallback,
            fault: thought.reports.iter().any(|r| r.reason == Reason::Failed),
            tactics: b.body.trial,
            view,
            response: o.response,
            orders,
            pad: Pad::default(),
            redacted,
        }
    }

    pub(super) fn finish(&mut self, mut pad: Pad) {
        self.redacted |= pad.pick.take().is_some()
            | pad.make.take().is_some()
            | pad.check_recipe.take().is_some()
            | pad.trade.take().is_some();
        self.pad = pad;
    }
}
