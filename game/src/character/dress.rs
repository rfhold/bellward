//! What a character shows: body regions, worn gear and whatever the hands or the back hold.
//! The result is a list of meshes with matrices. Nothing here touches a vertex.
use crate::sim::items::ItemIndex;
use crate::{
    character::{crafting, picking, strokes},
    draw::*,
    models::{
        BONES, Carriage, Corner, Human, Item as Model, Models, Region, Stance, Wear, models, point,
        skin, turn_between,
    },
    sim::{
        Action, Actor, Beast, Body, Fighter, Snapshot,
        arrow::NOCK,
        items::{self, Gear, ITEMS, Kind},
    },
    stance::{self, Chop},
};
use glam::{Mat4, Quat, Vec3, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shape {
    Body {
        human: u8,
        region: Region,
        wear: Wear,
    },
    /// `human` is 0 for a mesh that all humans share.
    Item {
        item: ItemIndex,
        human: u8,
    },
    /// Plate ends that a glove or boot hides.
    Under {
        item: ItemIndex,
    },
    Beast(Beast),
    Tack(Beast),
    Bat,
    Spiderling,
    Egg {
        broken: bool,
    },
    BareGoblin,
    WolfShadow,
}
/// The high bit distinguishes a ghost from its body in the list of actors.
pub const GHOST: usize = 1 << (usize::BITS - 1);
/// The player and the nearest hundred others.
pub const VISIBLE: usize = 101;
/// Owner of a draw that belongs to nobody.
pub const NOBODY: u8 = (2 * VISIBLE) as u8;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draw {
    pub shape: Shape,
    /// First matrix in `Figures::mats`.
    pub first: u32,
    /// Index in `Figures::owners`, or `NOBODY`.
    pub owner: u8,
}
/// Everything to draw with a real model this frame.
#[derive(Default)]
pub struct Figures {
    pub draws: Vec<Draw>,
    /// The posed matrix of each slot, then its matrix at rest.
    pub mats: Vec<[Mat4; 2]>,
    /// Actor indices in draw order. A ghost has its own entry.
    pub owners: Vec<usize>,
    selected: Vec<bool>,
}
impl Figures {
    /// Reserve the local player's place even when the camera follows somebody else.
    pub fn select(&mut self, state: &Snapshot, player: usize, view: usize) {
        self.selected.clear();
        let Some(play) = &state.play else { return };
        if play.fighters.len() <= VISIBLE {
            return;
        }
        let me = state.self_of(view);
        let eye = me.at;
        let below = crate::terrain::cave::below;
        let level = below(me.at, me.lift);
        let same = |a: &Actor| state.solid().is_none() || below(a.at, a.lift) == level;
        let mut near = Vec::with_capacity(play.fighters.len());
        for (i, (f, a)) in play.fighters.iter().zip(&state.actors).enumerate() {
            if i == player
                || i != view
                    && f.beast.as_ref().is_some_and(|b| b.buried())
                    && !play.fighters[view].reveals(
                        &state.actors[view],
                        a.at,
                        a.lift,
                        play.land.solid,
                    )
            {
                continue;
            }
            let mut distance = f
                .ghost
                .as_ref()
                .filter(|g| same(&g.me))
                .map_or(f32::INFINITY, |g| g.me.at.distance_squared(eye));
            if same(a)
                && (a.kind != Body::Gone
                    || f.beast.as_ref().is_some_and(|b| b.left > 0.)
                    || f.wisp.is_some_and(|w| !w.dark))
            {
                distance = distance.min(a.at.distance_squared(eye));
            }
            if distance.is_finite() {
                near.push((if i == view { -1. } else { distance }, i));
            }
        }
        if near.len() >= VISIBLE {
            near.select_nth_unstable_by(VISIBLE - 1, |a, b| {
                a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
            });
            near.truncate(VISIBLE - 1);
        }
        self.selected.resize(play.fighters.len(), false);
        self.selected[player] = true;
        for (_, i) in near {
            self.selected[i] = true;
        }
    }
    pub fn selected(&self, id: usize) -> bool {
        self.selected.is_empty() || self.selected.get(id).copied().unwrap_or(false)
    }
    pub(crate) fn clear(&mut self) {
        self.draws.clear();
        self.mats.clear();
        self.owners.clear();
    }
    pub(crate) fn owner(&mut self, i: usize) -> Option<u8> {
        if !self.selected(i & !GHOST) || self.owners.len() >= usize::from(NOBODY) {
            return None;
        }
        let owner = self.owners.len() as u8;
        self.owners.push(i);
        Some(owner)
    }
    pub(crate) fn add(
        &mut self,
        shapes: impl IntoIterator<Item = Shape>,
        owner: u8,
        mats: &[[Mat4; 2]],
    ) {
        let first = self.mats.len() as u32;
        self.mats.extend_from_slice(mats);
        let draws = shapes.into_iter();
        self.draws.extend(draws.map(|shape| Draw {
            shape,
            first,
            owner,
        }));
    }
    pub(crate) fn item(
        &mut self,
        item: ItemIndex,
        human: u8,
        owner: u8,
        under: bool,
        mats: &[[Mat4; 2]],
    ) {
        let model = &models().items[usize::from(item)];
        let human = if model.meshes.len() > 1 { human } else { 0 };
        let under = (under && !model.under.indices.is_empty()).then_some(Shape::Under { item });
        self.add(
            [Shape::Item { item, human }].into_iter().chain(under),
            owner,
            mats,
        );
    }
}

fn wears(g: &Gear, slot: usize) -> bool {
    g.worn[slot].is_some()
}
/// The state of each body region under this gear.
pub fn regions(g: &Gear) -> [(Region, Wear); 7] {
    let fit = |on: bool| if on { Wear::Fitted } else { Wear::Loose };
    let [chest, legs, feet, hands] =
        [items::CHEST, items::LEGS, items::FEET, items::HANDS].map(|s| wears(g, s));
    // The kettle helm and the wizard hat sit on loose hair.
    let covered = g
        .item(items::HEAD)
        .is_some_and(|i| !matches!(i.id, "J01" | "J06"));
    [
        (Region::Base, Wear::Loose),
        (Region::Torso, fit(chest)),
        (Region::Skirt, if legs { Wear::Tucked } else { fit(chest) }),
        (Region::Hands, fit(hands)),
        (Region::Legs, fit(legs || feet)),
        (Region::Feet, fit(feet)),
        (Region::Hair, fit(covered)),
    ]
}
/// The placement of a worn item under this gear, or None for what the hands hold.
pub fn worn_state(slot: usize, g: &Gear) -> Option<&'static str> {
    let armor = wears(g, items::CHEST);
    let cape = wears(g, items::CAPE);
    let gloved = wears(g, items::HANDS);
    Some(match slot {
        items::CAPE | items::NECKLACE if armor => "armor",
        items::RING => ["", "gloved"][usize::from(gloved)],
        items::RING2 => ["left", "left gloved"][usize::from(gloved)],
        items::AMMO => match (cape, armor) {
            (false, false) => "",
            (false, true) => "armor",
            (true, false) => "cape",
            (true, true) => "cape armor",
        },
        items::MAIN | items::OFF => return None,
        _ => "",
    })
}
/// The placement on the back, if the item has one.
pub fn back_state(kind: Kind, left: bool, g: &Gear) -> Option<&'static str> {
    if matches!(kind, Kind::Wand | Kind::Book) || kind.small_tool() {
        return None;
    }
    let set = if kind == Kind::Knife && left {
        [
            "left back",
            "left back armor",
            "left back cape",
            "left back cape armor",
        ]
    } else {
        ["back", "back armor", "back cape", "back cape armor"]
    };
    Some(set[usize::from(wears(g, items::CHEST)) + 2 * usize::from(wears(g, items::CAPE))])
}

/// How a held item sits: from one placement towards another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub from: &'static str,
    /// The placement it moves to, and how far it has got.
    pub to: Option<(&'static str, f32)>,
    /// Follow the hand bone alone, as a limp or rolling character does.
    pub limp: bool,
    /// Where a striking blade points in the world, instead of along the hand.
    pub tip: Option<Vec3>,
}
fn ramp(age: f32, rise: f32, hold: f32, fall: f32) -> f32 {
    let t = (age / rise).min(1.) * (1. - ((age - hold) / fall).clamp(0., 1.));
    t * t * (3. - 2. * t)
}
/// What becomes of the item in one hand, 0 left or 1 right. None hides it.
pub fn hold(kind: Kind, side: usize, f: &Fighter) -> Option<Hold> {
    let g = &f.gear;
    let hand = f.gesture;
    let left = side == 0 && kind == Kind::Knife;
    let limp = f.doll.is_some() || f.roll > 0;
    let casting = matches!(hand.action, Some(Action::Cast(_)));
    let still = |from| {
        Some(Hold {
            from,
            to: None,
            limp: false,
            tip: None,
        })
    };
    if !limp && f.depth > 1.04 {
        return back_state(kind, left, g).and_then(still);
    }
    if !limp && casting && !matches!(kind, Kind::Wand | Kind::Book) {
        // Slung across the back while both hands work a spell.
        return back_state(kind, left, g).and_then(still);
    }
    if side == 0 && !limp && hand.action.is_none() && stance::sip(f) > 0.15 {
        // The left hand has a bottle in it.
        return back_state(kind, left, g).and_then(still);
    }
    let from = if left { "left carry" } else { "" };
    let age = (hand.age + hand.release) as f32;
    let release = hand.release as f32;
    let acting = hand.lead() == side;
    let action = hand.action.filter(|_| !limp);
    let to = match (kind, action) {
        (Kind::Sword, Some(Action::Sword)) => Some(("strike", ramp(age, 2., 13., 9.))),
        (Kind::Knife, Some(Action::Knife)) if acting => {
            let to = if left { "left strike" } else { "strike" };
            Some((to, ramp(age, 0.9, 14., 6.)))
        }
        (_, Some(Action::Punch)) if acting && kind.small_tool() => {
            Some(("strike", ramp(age, 1.9, 13., 6.)))
        }
        (Kind::Wand, Some(Action::Wand)) => Some(("strike", ramp(age, 2.5, 11., 10.))),
        (Kind::Staff, Some(Action::Staff)) => Some(("strike", ramp(age, 5., 16., 12.))),
        (Kind::Bow, Some(Action::Bow)) => {
            Some(("draw", (age / 7.).min(1.) * (1. - (release / 14.).min(1.))))
        }
        (Kind::Shield, Some(Action::Block)) => {
            Some(("block", (age / 3.).min(1.) * (1. - (release / 7.).min(1.))))
        }
        (Kind::Book, Some(Action::Cast(_))) => Some((
            "use",
            ramp(age, 4., 1e6, 1.) * (1. - (release / 8.).min(1.)),
        )),
        (Kind::Maul | Kind::Axe | Kind::Pick, _) => Chop::current(f).map(|c| ("strike", c.weight)),
        (Kind::Sickle, None) if !limp => {
            (f.picks()).map(|t| ("strike", strokes::ease(0., 12., t.age as f32)))
        }
        (_, None) if !limp && f.crafts().is_some_and(|m| m.wields(kind, side)) => {
            let m = f.crafts()?;
            let ready = if m.past.is_empty() { m.age } else { 12 };
            // Only a knife has a stroke of its own for the left hand.
            let to = match (left, kind) {
                (false, _) => "strike",
                (true, Kind::Knife) => "left strike",
                (true, _) => "left carry",
            };
            Some((to, strokes::ease(0., 12., ready as f32)))
        }
        _ => None,
    };
    Some(Hold {
        from,
        to,
        limp,
        tip: None,
    })
}
/// Whether an arrow lies on the string, and whether the hand has the string.
pub fn nocked(f: &Fighter) -> [bool; 2] {
    let h = f.gesture;
    let ready = h.action == Some(Action::Bow)
        && h.release == 0
        && f.doll.is_none()
        && f.roll == 0
        && f.depth <= 1.04;
    [
        ready && h.age > NOCK / 3 && wears(&f.gear, items::AMMO),
        ready && h.age * 3 > NOCK * 2,
    ]
}

/// One held item, aimed the way aim.py does.
pub fn held(
    all: &Models,
    item: usize,
    human: usize,
    how: Hold,
    bones: &[Mat4; BONES],
    stance: &Stance,
) -> Vec<[Mat4; 2]> {
    let model = &all.items[item];
    // A tool that is carried and worked with in the same way.
    let worked = |state: &str| {
        how.to
            .is_some_and(|t| t.0 == state && state.ends_with("carry"))
    };
    let at = |state: &str| {
        // A block turns the plain carry.
        let named = if state == "block" { "" } else { state };
        let mut mats = model.place(human, named, 0, bones);
        let pose = &model.fits[human][named];
        if let Some(grip) = pose.grip.as_ref()
            && let Some(aim) = all.aim(item, state).filter(|_| !how.limp)
        {
            let bone = bones[pose.copies[0][0].bone];
            let turn = aim.turn(bone, grip, stance);
            for m in &mut mats {
                m[0] = turn * m[0];
            }
        }
        if let Some(tip) = (how.tip).filter(|_| state.ends_with("strike") || worked(state))
            && let Some(grip) = pose.grip.as_ref()
        {
            let hand = pose.copies[0][0].bone;
            let wand = ITEMS[item].kind == Kind::Wand;
            let turn = point(bones[hand], grip, tip, hand == 10, wand);
            for m in &mut mats {
                m[0] = turn * m[0];
            }
        }
        mats
    };
    let mut mats = at(how.from);
    if worked(how.from) {
        return mats;
    }
    let Some((to, t)) = how.to.filter(|(_, t)| *t > 0.) else {
        return mats;
    };
    let goal = at(to);
    if t >= 1. {
        return goal;
    }
    // Both ends hold the item rigidly, so one turn about the palm and one shift join them.
    let palm = bones[model.fits[human][how.from].copies[0][0].bone]
        .transform_point3(model.fits[human][how.from].grip.as_ref().unwrap().palm);
    let q = turn_between(mats[0][0], goal[0][0]);
    let turned = |q: Quat, p: Vec3| palm + q * (p - palm);
    let shift = goal[0][0].w_axis.truncate() - turned(q, mats[0][0].w_axis.truncate());
    let part = Quat::IDENTITY.slerp(q, t);
    let step = Mat4::from_translation(palm + shift * t)
        * Mat4::from_quat(part)
        * Mat4::from_translation(-palm);
    for m in &mut mats {
        m[0] = step * m[0];
    }
    mats
}

impl Frame {
    /// The shadow of a convex cloud of corners.
    pub(crate) fn shade(&mut self, shape: &[Corner], mats: &[[Mat4; 2]]) {
        let mut points: Vec<Vec3> = shape.iter().map(|c| Self::cast(skin(c, mats))).collect();
        points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.z.total_cmp(&b.z)));
        let half = |points: &mut dyn Iterator<Item = &Vec3>| {
            let mut edge: Vec<Vec3> = vec![];
            for &p in points {
                while let [.., a, b] = edge[..]
                    && flat(b - a).perp_dot(flat(p - b)) <= 0.
                {
                    edge.pop();
                }
                edge.push(p);
            }
            edge.pop();
            edge
        };
        let mut hull = half(&mut points.iter());
        hull.extend(half(&mut points.iter().rev()));
        for k in 2..hull.len() {
            self.face([hull[0], hull[k - 1], hull[k]], Vec3::splat(0.03), 14.);
        }
    }
    fn wear(&mut self, owner: u8, human: usize, item: ItemIndex, mats: &[[Mat4; 2]], under: bool) {
        self.figures.item(item, human as u8, owner, under, mats);
    }

    pub(crate) fn dress(&mut self, i: usize, joints: &[Vec3; 17], f: &Fighter, a: &Actor) {
        // The middle of the picture lies on the ground, far from whoever stands high in a tower.
        if !self.shows(a.at, 4., 2.5) {
            return;
        }
        // A ghost casts no shadow and has its weapons put away.
        let mob = f.beast.as_deref().filter(|b| !b.human_shape());
        let solid = i & GHOST == 0;
        let shadow = solid && !self.moon_shadows;
        let Some(owner) = self.figures.owner(i) else {
            return;
        };
        let all = models();
        let body = &all.humans[f.human];
        let down = f.doll.is_some() || f.roll > 0 || f.depth > 1.;
        let up = f.risen();
        let (face, feet) = f.facing(a);
        let live = f.doll.is_none();
        let act = strokes::act(f, 0.);
        let empty = |slot: usize| {
            let kind = g_kind(f, slot);
            !matches!(kind, Some(Kind::Wand | Kind::Book))
        };
        let flat = if !live || f.roll > 0 {
            0.
        } else {
            strokes::flat_palms(f.gesture)
        };
        let bones = body.bones(
            joints,
            &Carriage {
                down,
                head: f.doll.as_ref().map(|d| d.head),
                gaze: (live && f.roll == 0).then(|| {
                    let tick = (self.time * 60.).round() as u32;
                    let nod = f
                        .shown
                        .map_or_else(|| stance::plan_nod(a, f, tick), |s| s.1);
                    (face, nod, if down { 0.5 } else { 0.72 } * up)
                }),
                feet: (live && !down && up >= 1.).then_some(feet),
                palms: [items::OFF, items::MAIN].map(|slot| {
                    let side = usize::from(slot == items::MAIN);
                    if empty(slot) {
                        flat * act.weight[side]
                    } else {
                        0.
                    }
                }),
            },
        );
        let mats: [_; 30] = std::array::from_fn(|k| [bones[k], Mat4::IDENTITY]);
        let human = f.human as u8;
        let g = &f.gear;
        let shapes = regions(g).map(|(region, wear)| Shape::Body {
            human,
            region,
            wear,
        });
        let drawn = shapes.into_iter().filter(|s| {
            let Shape::Body { region, wear, .. } = *s else {
                return false;
            };
            !body.regions[&(region, wear)].indices.is_empty()
        });
        if let Some(b) = mob {
            // The joints of a person, and a jaw that goes with the head.
            let bones: Vec<_> = (0..17).chain([21]).map(|k| mats[k]).collect();
            self.skin(owner, b.kind, b.left, &bones);
        } else {
            self.figures.add(drawn, owner, &mats);
        }

        for slot in items::AMMO..g.worn.len() {
            let (Some(item), Some(state)) = (g.worn[slot], worn_state(slot, g)) else {
                continue;
            };
            let model = &all.items[usize::from(item)];
            let under = match slot {
                items::CHEST => !wears(g, items::HANDS),
                items::LEGS => !wears(g, items::FEET),
                _ => false,
            };
            let bones = if slot == items::CAPE {
                &drape(body, joints, &bones)
            } else {
                &bones
            };
            for copy in 0..model.fits[f.human][state].copies.len() {
                let mut mats = model.place(f.human, state, copy, bones);
                if slot == items::CHEST && wears(g, items::CAPE) {
                    hide_shoulders(model, &mut mats);
                }
                if slot == items::AMMO {
                    snug(&mut mats, true, model, f, copy, bones);
                }
                if slot == items::CAPE && state == "armor" {
                    lower(&mut mats, &model.place(f.human, "", copy, bones));
                }
                self.wear(owner, f.human, item, &mats, under);
                if shadow && matches!(slot, items::HEAD | items::CAPE | items::AMMO) {
                    for shape in &model.shapes {
                        self.shade(shape, &mats);
                    }
                }
            }
        }

        let forward = pos(a.dir, 0.);
        let left = UP.cross(forward);
        let palms = [16, 10].map(|b| bones[b].transform_point3(body.palms[usize::from(b == 10)]));
        let own = [(0, items::OFF), (1, items::MAIN)].map(|(side, slot)| (side, g.worn[slot]));
        let tool = (1, f.tool.filter(|_| solid));
        for (n, (side, item)) in own.into_iter().chain([tool]).enumerate() {
            let Some(item) = item else { continue };
            let kind = ITEMS[usize::from(item)].kind;
            let own = n < 2;
            // A bow fills both hands but rides in the left one. Other long things ride in the right.
            if own && g.two_handed() && (kind == Kind::Bow) != (side == 0) {
                continue;
            }
            // The hand that helps at a station puts away what it holds.
            let aside = |m: &crate::sim::Making| !m.wields(kind, side);
            let away = f.slung()
                || f.travel.is_some()
                || f.saddle.is_some()
                || f.rope.is_some()
                || f.crafts().is_some_and(aside);
            let how = if solid && !(own && away) {
                hold(kind, side, f)
            } else {
                back_state(kind, side == 0, g).map(|from| Hold {
                    from,
                    to: None,
                    limp: false,
                    tip: None,
                })
            };
            let Some(mut how) = how else {
                continue;
            };
            let out = left * if side == 0 { 1. } else { -1. };
            if f.gesture.lead() == side {
                how.tip = act.tip.map(|t| out * t.x + UP * t.y + forward * t.z);
            }
            if let Some(t) = f.picks().filter(|_| side == 1) {
                let t = picking::blade(t);
                how.tip = Some(out * t.x + UP * t.y + forward * t.z);
            }
            if let Some(m) = f.crafts().filter(|m| m.wields(kind, side)) {
                let t = crafting::tip(m);
                how.tip = Some(out * t.x + UP * t.y + forward * t.z);
            }
            let cast = f
                .gathering
                .filter(|g| own && solid && kind == Kind::Rod && g.target.cow.is_none());
            if let Some(g) = cast {
                how.to = Some(("strike", strokes::ease(0., 12., g.age as f32)));
                how.tip = Some(forward + UP * (0.55 + 0.04 * (self.time * 3.).sin()));
            }
            let stance = Stance {
                forward,
                out,
                palms,
                floor: -f.depth.min(1.04),
            };
            let index = usize::from(item);
            let mut mats = held(all, index, f.human, how, &bones, &stance);
            let model = &all.items[index];
            if let Some(g) = cast {
                let tip = mats[0][0].transform_point3(vec3(-0.150, -0.002, 0.806));
                mats[1][0] = Mat4::from_translation(tip) * Mat4::from_scale(Vec3::splat(0.0001));
                let bob = pos(
                    g.target.at,
                    g.target.lift + 0.115 + 0.03 * (self.time * 5.).sin(),
                );
                let end = tip.lerp(bob, strokes::ease(0., 15., g.age as f32));
                self.line(tip, end, 0.014, color(0xfff5d5, 0.94));
                self.line(end - UP * 0.07, end + UP * 0.07, 0.055, color(0xe33c24, 1.));
                self.line(end, end + UP * 0.06, 0.057, color(0xfff5d5, 1.));
            }
            if how.from.contains("back") {
                snug(&mut mats, false, model, f, 0, &bones);
            }
            if kind == Kind::Bow {
                let [arrow, string] = nocked(f);
                if string && let Some([_, middle]) = model.string {
                    mats[middle][0].w_axis = palms[1].extend(1.);
                }
                if arrow && let Some(ammo) = g.worn[items::AMMO] {
                    let how = Hold {
                        from: "nocked",
                        to: None,
                        limp: false,
                        tip: None,
                    };
                    let mats = held(all, usize::from(ammo), f.human, how, &bones, &stance);
                    self.wear(owner, f.human, ammo, &mats, false);
                }
            }
            self.wear(owner, f.human, item, &mats, false);
            for shape in model.shapes.iter().filter(|_| shadow) {
                self.shade(shape, &mats);
            }
        }
        // It shows once both hands have it.
        let have = !down && palms[0].distance(palms[1]) < 0.3;
        if let Some(t) = f.travel.filter(|_| have) {
            // Held out flat, so that its sigil shows from above, and upright to who stands before.
            let x = (palms[0] - palms[1]).normalize_or(left);
            let y = (UP * 0.97 + forward * 0.24).cross(x).normalize_or(-forward);
            let z = x.cross(y);
            let item = crate::sim::teleport::CIRCLES[t.to].tablet;
            let model = &all.items[usize::from(item)];
            // The fingers of the potter stand higher.
            let above = if f.human == 1 { 0.108 } else { 0.06 };
            let foot = palms[0].lerp(palms[1], 0.5) + z * above - y * 0.085;
            let set = Mat4::from_cols(x.extend(0.), y.extend(0.), z.extend(0.), foot.extend(1.));
            let mut mats: Vec<_> = model.slots.iter().map(|s| [set * s.own, s.own]).collect();
            mats.resize(model.width, [Mat4::ZERO; 2]);
            self.wear(owner, f.human, item, &mats, false);
            self.tablet_light(&t, set);
        }
        let bottle = f.notice.filter(|_| f.gesture.action.is_none() && !down);
        if let Some(n) = bottle.filter(|_| stance::sip(f) > 0.15) {
            let model = &all.items[usize::from(n.item)];
            // The neck turns to the mouth and meets it.
            let sip = stance::sip(f);
            let lips = bones[4].transform_point3(body.rest[4] + vec3(0., 0.075, 0.13));
            let y = UP
                .lerp((lips - palms[0]).normalize_or(UP), sip)
                .normalize_or(UP);
            let x = y.cross(forward).normalize_or(left);
            let near = palms[0] - y * 0.078;
            let at = near.lerp(lips - y * 0.156, sip * sip);
            let set = Mat4::from_cols(
                x.extend(0.),
                y.normalize().extend(0.),
                x.cross(y.normalize()).extend(0.),
                at.extend(1.),
            );
            let mut mats: Vec<_> = model.slots.iter().map(|s| [set * s.own, s.own]).collect();
            mats.resize(model.width, [Mat4::ZERO; 2]);
            self.wear(owner, f.human, n.item, &mats, false);
        }
    }
}
/// The fitted places on the back clear a cape spread wide by both arms. It hangs closer than that,
/// and closer still in water or on the ground.
fn snug(
    mats: &mut [[Mat4; 2]],
    arrows: bool,
    model: &Model,
    f: &Fighter,
    copy: usize,
    bones: &[Mat4; BONES],
) {
    let g = &f.gear;
    let fits = &model.fits[f.human];
    let armor = wears(g, items::CHEST);
    let names = |cape: bool| match (fits.contains_key("back"), cape, armor) {
        (true, false, false) => "back",
        (true, false, true) => "back armor",
        (true, true, false) => "back cape",
        (true, true, true) => "back cape armor",
        (false, false, false) => "",
        (false, false, true) => "armor",
        (false, true, false) => "cape",
        (false, true, true) => "cape armor",
    };
    let depth = |cape: bool| fits[names(cape)].copies[copy][0].matrix.w_axis.z;
    let loose = f.doll.is_some() || f.depth > 1.04;
    let ahead = if wears(g, items::CAPE) {
        (depth(false) - depth(true)) * if loose { 0.8 } else { 0.42 }
    } else {
        0.03
    };
    let shift = if arrows {
        // Arrows lie nearer the spine, clear of the elbow, and lean in at the top like the back does.
        let tilt = if wears(g, items::CAPE) { 0.3 } else { 0.14 };
        // The leaves of O02 stand up, so arrows rest on their tips.
        let leaves = g.worn[items::CAPE].is_some_and(|i| ITEMS[usize::from(i)].id == "O02");
        let close = if leaves { 0.008 } else { 0.045 };
        let foot = vec3(0., 1.2, depth(wears(g, items::CAPE)));
        let place = Mat4::from_translation(foot + vec3(0.075, -0.09, ahead + close))
            * Mat4::from_rotation_x(tilt)
            * Mat4::from_translation(-foot);
        bones[2] * place * bones[2].inverse()
    } else {
        Mat4::from_translation(bones[2].transform_vector3(Vec3::Z * ahead))
    };
    for m in mats {
        m[0] = shift * m[0];
    }
}
/// A cape lies smoothly over the chest plate once its pauldrons are gone.
fn hide_shoulders(model: &Model, mats: &mut [[Mat4; 2]]) {
    for (slot, m) in model.slots.iter().zip(mats) {
        if slot.pauldron {
            m[0] = Mat4::ZERO;
        }
    }
}
/// The fitted cape over armor is lifted clear of the pauldrons, which opens gaps at the collar.
/// They are hidden, so it keeps its width and only a third of the lift.
fn lower(mats: &mut [[Mat4; 2]], plain: &[[Mat4; 2]]) {
    for (m, plain) in mats.iter_mut().zip(plain) {
        let bone = m[0] * m[1].inverse();
        m[1].w_axis = plain[1].w_axis.lerp(m[1].w_axis, 0.33);
        m[0] = bone * m[1];
    }
}
fn g_kind(f: &Fighter, slot: usize) -> Option<Kind> {
    f.held(slot).map(|i| i.kind)
}
/// How much of an arm's movement a cape follows. An arm swung back carries it fully.
const DRAPE: f32 = 0.3;
/// Joints for a cape: it hangs from the shoulders and gives way to an arm, but is not worn by it.
fn drape(body: &Human, p: &[Vec3; 17], bones: &[Mat4; BONES]) -> [Mat4; BONES] {
    let mut out = *bones;
    let chest = Quat::from_mat4(&bones[2]);
    for (arm, side) in [(8, -1.), (14, 1.)] {
        let hang = chest * vec3(side * 0.42, -1., 0.06).normalize();
        let now = (p[arm + 1] - p[arm]).normalize_or(hang);
        let back = (-now.dot(chest * Vec3::Z) / 0.5).clamp(0., 1.);
        let soft = hang
            .lerp(now, DRAPE + (1. - DRAPE) * back)
            .normalize_or(hang);
        let rest = chest * (body.rest[arm + 1] - body.rest[arm]).normalize();
        let q = Quat::from_rotation_arc(rest, soft) * chest;
        out[arm] = Mat4::from_rotation_translation(q, p[arm] - q * body.rest[arm]);
    }
    out
}
