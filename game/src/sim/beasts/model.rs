//! The skeleton and the clips of an animal, as the rules and the drawing need them.
use super::{Beast, Json, glb::Glb};
use glam::{Quat, Vec3, Vec3Swizzles};
use std::sync::LazyLock;

/// Room for joints in a pose.
pub const MOST_JOINTS: usize = 32;
/// Frames a second in the clips, once read.
pub(super) const RATE: f32 = 30.;

pub const BAT_FILE: &[u8] = include_bytes!("../../../assets/animals/bat.glb");
pub static BAT: LazyLock<Model> = LazyLock::new(|| Model::read(&Glb::open(BAT_FILE)));

pub static MODELS: LazyLock<Vec<Model>> = LazyLock::new(|| {
    let all = Beast::ALL.iter();
    all.map(|b| {
        let mut model = Model::read(&Glb::open(b.file()));
        super::standin::fill(&mut model, *b);
        if let Some(file) = b.tack_file() {
            let tack = Glb::open(file);
            model.pad = tack.json["nodes"]
                .list()
                .iter()
                .find_map(|n| n["extras"]["seat"].number())
                .unwrap();
        }
        model
    })
    .collect()
});
impl Beast {
    pub fn tack_file(self) -> Option<&'static [u8]> {
        Some(match self {
            Self::Donkey => include_bytes!("../../../assets/animals/donkey-tack.glb"),
            Self::Horse => include_bytes!("../../../assets/animals/horse-tack.glb"),
            Self::Camel => include_bytes!("../../../assets/animals/camel-tack.glb"),
            Self::Ibex => include_bytes!("../../../assets/animals/ibex-tack.glb"),
            _ => return None,
        })
    }
}

macro_rules! clips {
    ($($clip:ident)*) => {
        /// A clip by its name in the file.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        pub enum Clip {
            $($clip),*
        }
        const CLIPS: &[Clip] = &[$(Clip::$clip),*];
    };
}
// All that move by clips have the first nine. The others belong to single moves.
clips! {
    Standing Eating Walking Running Leaping Striking Hurt Falling Rising
    Kick Brace Bray Spit Sting Dig Emerge
    Pounce Howl
    Snatch TakeOff Flying Gliding Landing
    Web Climb Drop
    Roll Sweep Lunge Swimming Dive
    Breath Gust
    Casting Rear Bound Charge ChargeStart Stomp Hop Flash Heal Talk Turn
    Bite Roar Guard Dash Throw Grab RunLoaded Boulder Slam Unearth Wail Pass
    Drink Mist ToBat Change Burst Blink Spray Lay Call Bats CallDead Gaze ThrowIce StoneSkin
    Dazed Backhand Claw
    LateStriking LateClaw StabLeft BiteBack Ready SideStep SideStepRight BackStep Turning Dodge Feint
}
/// How the body is made. The names of the joints tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    FourLegs,
    Bird,
    /// Eight legs round a body of two parts.
    ManyLegs,
    /// Close to the ground, with a heavy tail.
    Long,
    /// Four legs, wings, a long neck and a long tail.
    Dragon,
    /// The first eighteen joints match a person.
    Upright,
}
/// Where a joint is and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Limb {
    pub at: Vec3,
    pub turn: Quat,
}
impl Limb {
    pub fn mix(self, to: Self, t: f32) -> Self {
        Self {
            at: self.at.lerp(to.at, t),
            turn: lean(self.turn, to.turn, t),
        }
    }
    pub fn point(self, local: Vec3) -> Vec3 {
        self.at + self.turn * local
    }
}
/// The short way between two turns.
fn lean(a: Quat, b: Quat, t: f32) -> Quat {
    let b = if a.dot(b) < 0. { -b } else { b };
    (a * (1. - t) + b * t).normalize()
}
/// Limbs between two poses of the same body.
pub fn middle(a: &[Limb], b: &[Limb], t: f32) -> Vec<Limb> {
    a.iter().zip(b).map(|(a, b)| a.mix(*b, t)).collect()
}

/// Turns of all joints against their parents, and the place of the hips.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub hips: Vec3,
    pub turns: [Quat; MOST_JOINTS],
}
impl Pose {
    pub fn mix(&self, to: &Self, t: f32) -> Self {
        if t <= 0. {
            return *self;
        }
        if t >= 1. {
            return *to;
        }
        Self {
            hips: self.hips.lerp(to.hips, t),
            turns: std::array::from_fn(|i| lean(self.turns[i], to.turns[i], t)),
        }
    }
    /// Adds what `now` changes against `from`, as far as `t`.
    pub fn plus(&self, from: &Self, now: &Self, t: f32) -> Self {
        Self {
            hips: self.hips + (now.hips - from.hips) * t,
            turns: std::array::from_fn(|i| {
                let change = from.turns[i].conjugate() * now.turns[i];
                (self.turns[i] * lean(Quat::IDENTITY, change, t)).normalize()
            }),
        }
    }
}
#[derive(Debug)]
pub(super) struct Track {
    pub(super) frames: Vec<Pose>,
    /// Seconds at which it strikes, takes or calls, and the joint and the place in it that does.
    pub(super) hits: Vec<f32>,
    pub(super) by: (usize, Vec3),
    /// Goes round for as long as the key is down.
    pub(super) hold: Option<[f32; 2]>,
    /// No foot is on the ground in between.
    pub(super) air: [f32; 2],
    /// Metres between the ground and the end in the air, below 0 for one under water.
    pub(super) rise: f32,
    /// Height of the hips at the end that is on the ground.
    pub(super) ground: f32,
    /// Metres that one round covers.
    pub(super) stride: f32,
    /// Metres from the middle of the body to the part that strikes, at the first hit. Only if the
    /// file names one.
    pub(super) tip: Option<f32>,
}
/// Metres that one round of steps covers, and the pace at which it was made.
#[derive(Clone, Copy, Debug)]
pub struct Gait {
    pub stride: f32,
    pub speed: f32,
}
#[derive(Debug)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    /// From the parent, and in the whole body at rest. No joint is turned at rest.
    pub offset: Vec3,
    pub rest: Vec3,
}
#[derive(Debug)]
pub struct Model {
    pub seat: Option<(usize, Vec3)>,
    pub pad: f32,
    pub build: Build,
    pub height: f32,
    pub shoulder: f32,
    pub radius: f32,
    /// The farthest that two points of the body can be apart, wings open, at least a metre.
    pub span: f32,
    pub mass: f32,
    /// Metres from the middle to the hips and to the chest. A long body can be hit along all of it.
    pub reach: [f32; 2],
    pub joints: Vec<Joint>,
    /// The other side of each joint, itself in the middle.
    pub twins: Vec<usize>,
    pub walk: Gait,
    pub run: Gait,
    /// Metres from the soles up to the water line, for those that swim.
    pub water: Option<f32>,
    /// Joint and place in it of each of the 17 joints that spells and hits ask for.
    usual: [(usize, Vec3); 17],
    pub(crate) top: (usize, Vec3),
    pub mouth: (usize, Vec3),
    /// The end of a long tail, or of the body behind the legs of a spider.
    pub tail: Option<(usize, Vec3)>,
    /// Tips of horns or antlers, from the head.
    pub horns: [Vec3; 2],
    /// Joints that share a look to the side, from the neck to the head.
    pub neck: Vec<usize>,
    /// How far they turn, in radians.
    pub look: f32,
    /// Metres from each joint to the skin around it.
    pub girth: Vec<f32>,
    /// By clip. No body has all of them.
    tracks: Vec<Option<Track>>,
}
impl Model {
    pub fn joint(&self, name: &str) -> usize {
        let found = self.joints.iter().position(|j| j.name == name);
        found.unwrap_or_else(|| panic!("no joint {name}"))
    }
    fn track(&self, clip: Clip) -> &Track {
        let track = self.tracks[clip as usize].as_ref();
        track.unwrap_or_else(|| panic!("no clip {clip:?}"))
    }
    pub fn has(&self, clip: Clip) -> bool {
        self.tracks[clip as usize].is_some()
    }
    /// Seconds that a clip lasts.
    pub fn length(&self, clip: Clip) -> f32 {
        (self.track(clip).frames.len() - 1) as f32 / RATE
    }
    /// Seconds into a clip at which it strikes, takes or calls.
    pub fn hits(&self, clip: Clip) -> &[f32] {
        &self.track(clip).hits
    }
    /// The joint that does, and the place in it.
    pub fn by(&self, clip: Clip) -> (usize, Vec3) {
        self.track(clip).by
    }
    /// The part that goes round for as long as the key is down.
    pub fn hold(&self, clip: Clip) -> Option<[f32; 2]> {
        self.track(clip).hold
    }
    /// Seconds between which no foot is on the ground.
    pub fn air(&self, clip: Clip) -> [f32; 2] {
        self.track(clip).air
    }
    /// Metres between the ground and the end of a clip that is in the air.
    pub fn rise(&self, clip: Clip) -> f32 {
        self.track(clip).rise
    }
    /// Metres that a clip lifts the body at this time. Crouching before a jump does not count.
    pub fn raise(&self, clip: Clip, time: f32) -> f32 {
        let track = self.track(clip);
        if track.rise == 0. {
            return 0.;
        }
        let over = self.sample(clip, time).hips.y - track.ground;
        over.clamp(track.rise.min(0.), track.rise.max(0.))
    }
    /// Metres that one round of a clip covers.
    pub fn stride(&self, clip: Clip) -> f32 {
        self.track(clip).stride
    }
    /// Metres from the middle of the body to the part that strikes, if the file names one.
    pub fn tip(&self, clip: Clip) -> Option<f32> {
        self.track(clip).tip
    }
    /// The pose `time` seconds into a clip. A clip that is over keeps its last pose.
    pub fn sample(&self, clip: Clip, time: f32) -> Pose {
        let frames = &self.track(clip).frames;
        let at = (time * RATE).clamp(0., (frames.len() - 1) as f32);
        let i = (at as usize).min(frames.len() - 2);
        frames[i].mix(&frames[i + 1], at - i as f32)
    }
    /// The same for a clip that goes round.
    pub fn round(&self, clip: Clip, time: f32) -> Pose {
        self.sample(clip, time.rem_euclid(self.length(clip)))
    }
    /// Where a pose puts every joint of a body that stands at `at`.
    pub fn limbs(&self, pose: &Pose, at: Vec3, yaw: Quat) -> Vec<Limb> {
        let mut out: Vec<Limb> = Vec::with_capacity(self.joints.len());
        for (i, joint) in self.joints.iter().enumerate() {
            let limb = match joint.parent {
                None => Limb {
                    at: at + yaw * pose.hips,
                    turn: yaw * pose.turns[i],
                },
                Some(p) => Limb {
                    at: out[p].point(joint.offset),
                    turn: (out[p].turn * pose.turns[i]).normalize(),
                },
            };
            out.push(limb);
        }
        out
    }
    /// The joints of a person, as far as this body has them.
    pub fn usual(&self, limbs: &[Limb]) -> [Vec3; 17] {
        self.usual.map(|(i, local)| limbs[i].point(local))
    }
    pub fn top(&self, limbs: &[Limb]) -> Vec3 {
        limbs[self.top.0].point(self.top.1)
    }
    /// The same pose with left and right changed.
    pub fn mirror(&self, pose: &Pose) -> Pose {
        let flip = |q: Quat| Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
        let mut turns = pose.turns;
        for (i, &twin) in self.twins.iter().enumerate() {
            turns[i] = flip(pose.turns[twin]);
        }
        Pose {
            hips: pose.hips * Vec3::new(-1., 1., 1.),
            turns,
        }
    }
    pub(crate) fn read(glb: &Glb) -> Self {
        let nodes = glb.json["nodes"].list();
        let skin = glb.json["skins"][0]["joints"].list();
        let bones: Vec<usize> = skin.iter().map(|j| j.count().unwrap()).collect();
        assert!(bones.len() <= MOST_JOINTS);
        let parent = |node: usize| {
            let holds =
                |n: &super::Json| n["children"].list().iter().any(|c| c.count() == Some(node));
            nodes.iter().position(holds)
        };
        let mut joints: Vec<Joint> = vec![];
        for &node in &bones {
            let above = parent(node).and_then(|p| bones.iter().position(|b| *b == p));
            let offset = nodes[node]["translation"].vec3().unwrap_or(Vec3::ZERO);
            // A parent stands before its children.
            let rest = above.map_or(Vec3::ZERO, |p| joints[p].rest) + offset;
            assert!(nodes[node]["rotation"].list().is_empty());
            joints.push(Joint {
                name: nodes[node]["name"].text().to_owned(),
                parent: above,
                offset,
                rest,
            });
        }
        let find = |name: &str| {
            let at = joints.iter().position(|j| j.name == name);
            at.unwrap_or_else(|| panic!("no joint {name}"))
        };
        let anchor = |name: &str| {
            let node = nodes.iter().position(|n| n["name"].text() == name).unwrap();
            let bone = bones.iter().position(|b| Some(*b) == parent(node)).unwrap();
            (
                bone,
                nodes[node]["translation"].vec3().unwrap_or(Vec3::ZERO),
            )
        };
        let named = |name: &str| joints.iter().any(|j| j.name == name);
        let build = match (named("Wing.L"), named("Upper.L")) {
            _ if named("Coxa1.L") => Build::ManyLegs,
            _ if named("UpperArm.L") => Build::Upright,
            (true, true) => Build::Dragon,
            (true, false) => Build::Bird,
            _ if named("Tail4") => Build::Long,
            _ => Build::FourLegs,
        };
        let at = |name: &str| (find(name), Vec3::ZERO);
        let usual = match build {
            Build::FourLegs | Build::Long => [
                "Hips",
                "Spine",
                "Chest",
                "Neck",
                "Head",
                "Thigh.R",
                "Shin.R",
                "Foot.R",
                "Upper.R",
                "Fore.R",
                "ForeFoot.R",
                "Thigh.L",
                "Shin.L",
                "Foot.L",
                "Upper.L",
                "Fore.L",
                "ForeFoot.L",
            ]
            .map(at),
            Build::Bird => {
                // The middle of the body stands for the spine.
                let shin = |side, foot| if named(side) { side } else { foot };
                let mut all = [
                    "Hips",
                    "Hips",
                    "Chest",
                    "Neck",
                    "Head",
                    "Thigh.R",
                    shin("Shin.R", "Foot.R"),
                    "Foot.R",
                    "Wing.R",
                    "Wing2.R",
                    "Wing2.R",
                    "Thigh.L",
                    shin("Shin.L", "Foot.L"),
                    "Foot.L",
                    "Wing.L",
                    "Wing2.L",
                    "Wing2.L",
                ]
                .map(|joint| match joint {
                    "Shin.R" if !named(joint) => at("Thigh.R"),
                    "Shin.L" if !named(joint) => at("Thigh.L"),
                    _ => at(joint),
                });
                all[1].1 = joints[find("Chest")].offset * 0.5;
                (all[10], all[16]) = (anchor("Cast.R"), anchor("Cast.L"));
                all
            }
            Build::Dragon => {
                let mut all = [
                    "Hips",
                    "Hips",
                    "Chest",
                    "Neck",
                    "Head",
                    "Thigh.R",
                    "Shin.R",
                    "Foot.R",
                    "Upper.R",
                    "Fore.R",
                    "ForeFoot.R",
                    "Thigh.L",
                    "Shin.L",
                    "Foot.L",
                    "Upper.L",
                    "Fore.L",
                    "ForeFoot.L",
                ]
                .map(at);
                all[1].1 = joints[find("Chest")].offset * 0.5;
                all
            }
            Build::Upright => [
                "Hips",
                "Spine",
                "Chest",
                "Neck",
                "Head",
                "Thigh.R",
                "Shin.R",
                "Foot.R",
                "UpperArm.R",
                "Forearm.R",
                "Hand.R",
                "Thigh.L",
                "Shin.L",
                "Foot.L",
                "UpperArm.L",
                "Forearm.L",
                "Hand.L",
            ]
            .map(at),
            Build::ManyLegs if !named("Abdomen") => [
                at("Hips"),
                at("Hips"),
                at("Hips"),
                at("Head"),
                anchor("HeadTop"),
                at("Coxa4.R"),
                at("Foot4.R"),
                at("Foot4.R"),
                at("Arm.R"),
                at("Hand.R"),
                anchor("Claw.R"),
                at("Coxa4.L"),
                at("Foot4.L"),
                at("Foot4.L"),
                at("Arm.L"),
                at("Hand.L"),
                anchor("Claw.L"),
            ],
            Build::ManyLegs if !named("Head") => [
                at("Abdomen"),
                at("Hips"),
                at("Hips"),
                anchor("Mouth"),
                anchor("HeadTop"),
                at("Coxa4.R"),
                at("Foot4.R"),
                at("Foot4.R"),
                at("Arm.R"),
                at("Hand.R"),
                anchor("Pincer.R"),
                at("Coxa4.L"),
                at("Foot4.L"),
                at("Foot4.L"),
                at("Arm.L"),
                at("Hand.L"),
                anchor("Pincer.L"),
            ],
            // The first and the last pair of legs stand for arms and legs.
            Build::ManyLegs => [
                "Abdomen", "Hips", "Hips", "Head", "Head", "Coxa4.R", "Knee4.R", "Foot4.R",
                "Coxa1.R", "Knee1.R", "Foot1.R", "Coxa4.L", "Knee4.L", "Foot4.L", "Coxa1.L",
                "Knee1.L", "Foot1.L",
            ]
            .map(at),
        };
        let twins = (joints.iter())
            .map(|j| match j.name.rsplit_once('.') {
                Some((name, "L")) => find(&format!("{name}.R")),
                Some((name, _)) => find(&format!("{name}.L")),
                None => find(&j.name),
            })
            .collect();
        let neck = (joints.iter().enumerate())
            .filter(|(_, j)| ["Neck", "Neck2", "Neck3", "Head"].contains(&j.name.as_str()))
            .map(|(i, _)| i)
            .collect();
        let body = nodes
            .iter()
            .find(|n| n["extras"]["mass"].number().is_some());
        let facts = &body.unwrap()["extras"];
        let fact = |name: &str| facts[name].number().unwrap();
        let clips = glb.json["animations"].list();
        let clip = |c: Clip| {
            let name = format!("{c:?}");
            clips.iter().find(|a| a["name"].text() == name)
        };
        let gait = |c: Clip| {
            if build == Build::Upright && clips.is_empty() {
                // It takes the steps of a person.
                return Gait {
                    stride: 1.,
                    speed: 1.,
                };
            }
            let c = if facts["kind"].text() == "bat" {
                Clip::Flying
            } else {
                c
            };
            let facts = &clip(c).unwrap_or_else(|| panic!("no clip {c:?}"))["extras"];
            Gait {
                stride: facts["stride"].number().unwrap(),
                speed: facts["speed"].number().unwrap(),
            }
        };
        let still = joints[0].offset;
        let read = |c: Clip| {
            let reverse = c == Clip::Landing && clip(Clip::ToBat).is_some();
            let clip = clip(if reverse { Clip::ToBat } else { c })?;
            let facts = &clip["extras"];
            let numbers = |name: &str| -> Vec<f32> {
                let all = facts[name].list().iter();
                all.filter_map(Json::number).collect()
            };
            let pair = |name: &str| <[f32; 2]>::try_from(numbers(name)).ok();
            let by = facts["by"].text();
            let mut frames = frames(glb, clip, &bones, still);
            if reverse {
                frames.reverse();
            }
            let ends = [frames[0].hips.y, frames[frames.len() - 1].hips.y];
            let over = ends.map(|y| (y - still.y).abs());
            // The roll goes round as a whole.
            let whole = [0., (frames.len() - 1) as f32 / RATE];
            Some(Track {
                hits: numbers("hits"),
                by: anchor(if by.is_empty() { "HeadTop" } else { by }),
                hold: pair("hold").or((c == Clip::Roll).then_some(whole)),
                air: pair("air")
                    .map(|[a, b]| if reverse { [0., b - a] } else { [a, b] })
                    .unwrap_or_default(),
                rise: facts["rise"].number().unwrap_or(0.),
                ground: ends[usize::from(over[1] < over[0])],
                stride: facts["stride"].number().unwrap_or(0.),
                tip: (!by.is_empty()).then_some(0.),
                frames,
            })
        };
        let ends = match build {
            Build::Bird => ["Hips", "Neck"],
            Build::ManyLegs if !named("Abdomen") => ["Hips", "Head"],
            Build::ManyLegs if !named("Head") => ["Abdomen", "Hips"],
            Build::ManyLegs => ["Abdomen", "Head"],
            _ => ["Hips", "Chest"],
        };
        let reach = ends.map(|name| joints[find(name)].rest.z);
        let has = |name: &str| nodes.iter().any(|n| n["name"].text() == name);
        let tail = (["TailTip", "Spinner", "Sting"]
            .into_iter()
            .find(|name| has(name)))
        .map(anchor);
        let swims = clip(Clip::Swimming).map(|c| &c["extras"]);
        let girth = girths(glb, &joints);
        let horns = ["Cast.R", "Cast.L"].map(|name| match anchor(name) {
            (bone, tip) if named("Head") && bone == find("Head") => tip,
            _ => Vec3::ZERO,
        });
        let mut model = Self {
            seat: nodes
                .iter()
                .any(|n| n["name"].text() == "Seat")
                .then(|| anchor("Seat")),
            pad: 0.,
            build,
            height: fact("height"),
            shoulder: fact("shoulder"),
            radius: fact("radius"),
            span: span(glb),
            mass: fact("mass"),
            reach,
            twins,
            walk: gait(Clip::Walking),
            run: gait(Clip::Running),
            water: swims.and_then(|facts| facts["water"].number()),
            usual,
            top: anchor("HeadTop"),
            mouth: anchor("Mouth"),
            tail,
            horns,
            neck,
            look: match build {
                Build::ManyLegs if !named("Head") => 0.,
                Build::ManyLegs => 0.35,
                Build::Long => 0.7,
                _ => 1.25,
            },
            girth,
            tracks: CLIPS.iter().map(|c| read(*c)).collect(),
            joints,
        };
        if model.has(Clip::Striking) && model.hits(Clip::Striking).is_empty() {
            model.guess();
        }
        for &c in CLIPS.iter().filter(|c| model.has(**c)).collect::<Vec<_>>() {
            model.measure(c);
        }
        model
    }
    pub(super) fn put(&mut self, clip: Clip, track: Track) {
        self.tracks[clip as usize] = Some(track);
        self.measure(clip);
    }
    /// How far from the middle the striking part is at the first hit.
    fn measure(&mut self, c: Clip) {
        let track = self.track(c);
        let Some(&hit) = track.hits.first().filter(|_| track.tip.is_some()) else {
            return;
        };
        let limbs = self.limbs(&self.sample(c, hit), Vec3::ZERO, Quat::IDENTITY);
        let far = limbs[track.by.0].point(track.by.1).xz().length();
        self.tracks[c as usize].as_mut().unwrap().tip = Some(far);
    }
    /// For files that do not tell: the head is furthest ahead when a blow lands, and a leap is in the
    /// air as long as no foot is down.
    fn guess(&mut self) {
        let place =
            |c: Clip, i: usize| self.limbs(&self.track(c).frames[i], Vec3::ZERO, Quat::IDENTITY);
        let count = |c: Clip| self.track(c).frames.len();
        let ahead = |i: usize| self.top(&place(Clip::Striking, i)).z;
        let far = (0..count(Clip::Striking)).max_by(|a, b| ahead(*a).total_cmp(&ahead(*b)));
        let contact = far.unwrap() as f32 / RATE;
        let feet: Vec<usize> = (0..self.joints.len())
            .filter(|i| self.joints[*i].name.contains("Foot"))
            .collect();
        let low = |i: usize| {
            let limbs = place(Clip::Leaping, i);
            let rise = |f: &usize| limbs[*f].at.y - self.joints[*f].rest.y;
            feet.iter().map(rise).fold(f32::MAX, f32::min)
        };
        let up: Vec<usize> = (0..count(Clip::Leaping))
            .filter(|i| low(*i) > 0.03 * self.shoulder)
            .collect();
        let air = [up[0], up[up.len() - 1]].map(|i| i as f32 / RATE);
        self.tracks[Clip::Striking as usize].as_mut().unwrap().hits = vec![contact];
        self.tracks[Clip::Leaping as usize].as_mut().unwrap().air = air;
    }
}
/// The turns of a clip at even times. Joints without a turn of their own keep their rest.
fn frames(glb: &Glb, clip: &Json, bones: &[usize], still: Vec3) -> Vec<Pose> {
    let mut turns = vec![None; bones.len()];
    let mut hips = None;
    let mut end = 0f32;
    for channel in clip["channels"].list() {
        let sampler = &clip["samplers"][channel["sampler"].count().unwrap()];
        let times: Vec<f32> = glb.floats::<1>(&sampler["input"]).concat();
        end = end.max(times[times.len() - 1]);
        let node = channel["target"]["node"].count();
        let bone = bones.iter().position(|b| Some(*b) == node).unwrap();
        if channel["target"]["path"].text() == "rotation" {
            turns[bone] = Some((times, glb.turns(&sampler["output"])));
        } else {
            assert_eq!(bone, 0);
            hips = Some((times, glb.vectors(&sampler["output"])));
        }
    }
    let span = |times: &[f32], t: f32| {
        let i = times.partition_point(|x| *x <= t).clamp(1, times.len() - 1) - 1;
        let part = (t - times[i]) / (times[i + 1] - times[i]);
        (i, part.clamp(0., 1.))
    };
    let count = (end * RATE).round() as usize;
    let frames = (0..=count).map(|n| {
        let t = n as f32 / RATE;
        let mut pose = Pose {
            hips: still,
            turns: [Quat::IDENTITY; MOST_JOINTS],
        };
        if let Some((times, places)) = &hips {
            let (i, part) = span(times, t);
            pose.hips = places[i].lerp(places[i + 1], part);
        }
        for (turn, keys) in pose.turns.iter_mut().zip(&turns) {
            if let Some((times, all)) = keys {
                let (i, part) = span(times, t);
                *turn = lean(all[i], all[i + 1], part);
            }
        }
        pose
    });
    frames.collect()
}
fn span(glb: &Glb) -> f32 {
    let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for piece in glb.pieces() {
        for p in glb.vectors(&piece["attributes"]["POSITION"]) {
            (low, high) = (low.min(p), high.max(p));
        }
    }
    low.distance(high).max(1.)
}
/// How far the skin of each joint lies from the bone to the next one.
fn girths(glb: &Glb, joints: &[Joint]) -> Vec<f32> {
    let mut sum = vec![(0f32, 0f32); joints.len()];
    for piece in glb.pieces() {
        let from = &piece["attributes"];
        let places = glb.vectors(&from["POSITION"]);
        let slots = glb.slots(&from["JOINTS_0"]);
        let weights = glb.floats::<4>(&from["WEIGHTS_0"]);
        for ((p, slots), weights) in places.into_iter().zip(slots).zip(weights) {
            for (slot, weight) in slots.into_iter().zip(weights) {
                let slot = usize::from(slot);
                let a = joints[slot].rest;
                let next = joints.iter().find(|j| j.parent == Some(slot));
                let b = next.map_or(a, |j| j.rest);
                let t = ((p - a).dot(b - a) / a.distance_squared(b).max(1e-6)).clamp(0., 1.);
                sum[slot].0 += weight * p.distance(a.lerp(b, t));
                sum[slot].1 += weight;
            }
        }
    }
    sum.into_iter().map(|(s, n)| s / n.max(1e-6)).collect()
}
