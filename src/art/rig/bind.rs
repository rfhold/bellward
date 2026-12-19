use super::*;
use bevy::mesh::VertexAttributeValues;

pub(super) const PELVIS: usize = 0;
pub(super) const SPINE: usize = 1;
pub(super) const CHEST: usize = 2;
pub(super) const NECK: usize = 3;
pub(super) const HEAD: usize = 4;
pub(super) const JAW: usize = 5;
pub(super) const LEFT: usize = 0;
pub(super) const RIGHT: usize = 1;
pub(super) const SIDES: [f32; 2] = [1., -1.];

// Pivots and sockets use the same rest space as the exported meshes (+Z forward).
#[derive(Clone, Copy)]
pub(super) struct Joint {
    pub parent: usize,
    pub bind: Vec3,
    pub radius: f32,
}

#[derive(Default)]
pub(super) struct Skeleton {
    pub joints: Vec<Joint>,
    pub clavicles: [Option<usize>; 2],
    pub arms: [Option<usize>; 2],
    pub legs: [Option<usize>; 2],
    pub wings: [Option<usize>; 2],
    pub cape: Option<usize>,
    pub tail: Option<usize>,
    pub crawlers: Vec<usize>,
    pub family: Option<Family>,
    pub unit: f32,
}

impl Skeleton {
    fn joint(&mut self, parent: usize, bind: Vec3, radius: f32) -> usize {
        let i = self.joints.len();
        self.joints.push(Joint {
            parent,
            bind,
            radius,
        });
        i
    }
    fn chain<const N: usize>(
        &mut self,
        mut parent: usize,
        points: [Vec3; N],
        radii: [f32; N],
    ) -> usize {
        let first = self.joints.len();
        for (p, r) in points.into_iter().zip(radii) {
            parent = self.joint(parent, p, r);
        }
        first
    }
    pub fn p(&self, i: usize) -> Vec3 {
        self.joints[i].bind
    }
    pub fn size(&self) -> usize {
        self.joints.len()
    }
    pub fn dragon(&self) -> bool {
        matches!(self.family, Some(Family::Dragon | Family::Wyvern))
    }
    pub fn crawler(&self) -> bool {
        !self.crawlers.is_empty()
    }

    pub fn build(model: &str, nodes: &HashMap<&str, Vec3>) -> Self {
        use Family::*;
        let family = Family::ALL
            .into_iter()
            .find(|f| f.model(false) == model || f.model(true) == model);
        let pos = |name: &str, fallback: Vec3| nodes.get(name).copied().unwrap_or(fallback);
        let mut rig = Self {
            family,
            ..default()
        };
        let crawl = matches!(family, Some(Spider | Scorpion));
        let dragon = rig.dragon();
        let scale = if family == Some(Wyvern) { 0.718 } else { 1. };
        let head = pos("head", vec3(0., 0.607, 0.52));
        let hip = pos("leg_l", vec3(0.17, 0.76, 0.));
        let shoulder = pos("arm_l", vec3(0.32, 1.335, 0.));
        let h = if dragon {
            1.48 * scale
        } else if crawl {
            0.96
        } else {
            head.y / 1.51
        };
        rig.unit = h;
        let (pelvis, torso, neck) = if dragon {
            (
                vec3(0., 1.25, -0.45) * scale,
                vec3(0., 1.44, 0.56) * scale,
                vec3(0., 1.87, 1.09) * scale,
            )
        } else if crawl {
            (
                vec3(0., 0.69, -0.4),
                vec3(0., 0.59, 0.19),
                vec3(0., 0.58, 0.39),
            )
        } else if family == Some(Serpent) {
            (
                vec3(0., 0.38, 0.5),
                vec3(0., 0.95, 0.07),
                vec3(0., 1.32, 0.16),
            )
        } else {
            let chest = vec3(0., shoulder.y - 0.09 * h, shoulder.z);
            (vec3(0., hip.y, hip.z), chest, chest.lerp(head, 0.58))
        };
        let jaw = if dragon {
            vec3(0., 2.287, 1.932) * scale
        } else {
            head + vec3(0., 0.098, 0.108) * h
        };
        rig.chain(
            0,
            [pelvis, pelvis.lerp(torso, 0.48), torso, neck, head, jaw],
            [0.19 * h, 0.2 * h, 0.24 * h, 0.13 * h, 0.23 * h, 0.13 * h],
        );
        for (i, s) in SIDES.into_iter().enumerate() {
            let side = if i == LEFT { "l" } else { "r" };
            let mirror = |x, y, z| vec3(x * s, y, z);
            if let Some(&a) = nodes.get(format!("arm_{side}").as_str()) {
                let (b, wrist) = match family {
                    Some(Goblin) => (mirror(0.355, 0.628, -0.008), mirror(0.453, 0.516, 0.225)),
                    Some(Skeleton) => (
                        mirror(0.393, 1.063, 0.146),
                        if i == RIGHT {
                            mirror(0.364, 1.237, 0.522)
                        } else {
                            mirror(0.359, 0.858, 0.291)
                        },
                    ),
                    Some(Zombie) => (
                        mirror(0.441, 1.081, 0.454),
                        mirror(0.434, 1.198 + s * 0.134, 0.821),
                    ),
                    Some(Demon) => (mirror(0.641, 1.023, 0.126), mirror(0.758, 0.751, 0.45)),
                    Some(Vampire) => (mirror(0.415, 1.1, 0.042), mirror(0.544, 1.024, 0.349)),
                    Some(Ghost) => (mirror(0.434, 1.103, 0.254), mirror(0.61, 1.097, 0.481)),
                    Some(Troll) => (
                        mirror(1.119, 1.528, 0.398),
                        mirror(1.267, if i == LEFT { 0.751 } else { 1.135 }, 0.816),
                    ),
                    Some(Scorpion) => (mirror(0.738, 0.497, 1.141), mirror(0.7, 0.48, 1.61)),
                    Some(Dragon) => (mirror(0.819, 0.714, 0.694), mirror(0.845, 0.231, 1.243)),
                    None => (mirror(0.347, 1.22, -0.025), mirror(0.354, 1.086, 0.236)),
                    _ => (mirror(0.494, 1.021, 0.102), mirror(0.596, 1.01, 0.44)),
                };
                let hand = wrist + (wrist - b).normalize() * 0.145 * h;
                let socket = if !dragon && !crawl {
                    let pivot = torso.lerp(a, 0.22) + Vec3::Y * (0.056 * h);
                    let clavicle = rig.joint(CHEST, pivot, 0.077 * h);
                    rig.clavicles[i] = Some(clavicle);
                    clavicle
                } else {
                    CHEST
                };
                rig.arms[i] = Some(rig.chain(
                    socket,
                    [a, b, wrist, hand],
                    [0.13 * h, 0.095 * h, 0.11 * h, 0.08 * h],
                ));
            }
            if let Some(&a) = nodes.get(format!("leg_{side}").as_str()) {
                let (knee, ankle) = match family {
                    Some(Goblin) => (mirror(0.258, 0.331, 0.177), mirror(0.363, 0.114, -0.043)),
                    Some(Skeleton) => (mirror(0.256, 0.426, 0.068), mirror(0.319, 0.113, -0.061)),
                    Some(Zombie) => (
                        mirror(0.206, 0.367, 0.112),
                        mirror(0.246, 0.138, -0.126 * s),
                    ),
                    Some(Demon) => (mirror(0.332, 0.447, 0.247), mirror(0.417, 0.137, -0.025)),
                    Some(Vampire) => (mirror(0.183, 0.416, 0.051), mirror(0.206, 0.11, -0.051)),
                    Some(Troll) => (mirror(0.63, 0.654, 0.249), mirror(0.716, 0.263, -0.033)),
                    Some(Dragon | Wyvern) => (
                        mirror(0.752, 0.674, 0.019) * scale,
                        mirror(0.764, 0.222, -0.507) * scale,
                    ),
                    None => (mirror(0.141, 0.565, 0.059), mirror(0.167, 0.104, -0.025)),
                    _ => (mirror(0.234, 0.43, 0.055), mirror(0.261, 0.109, 0.)),
                };
                let toe = ankle + vec3(0., -ankle.y * 0.4, 0.205 * h);
                rig.legs[i] = Some(rig.chain(
                    PELVIS,
                    [a, knee, ankle, toe],
                    [0.14 * h, 0.12 * h, ankle.y, 0.06 * h],
                ));
            }
            if let Some(&a) = nodes.get(format!("wing_{side}").as_str()) {
                rig.wings[i] = Some(rig.chain(
                    CHEST,
                    [
                        a,
                        mirror(1.88, 3.183, 1.352) * scale,
                        mirror(2.986, 2.695, 1.097) * scale,
                        mirror(3.627, 1.477, 0.041) * scale,
                    ],
                    [0.16, 0.14, 0.11, 0.08],
                ));
            }
            if crawl {
                for k in 0..4 {
                    let a = nodes[format!("leg_{side}{}", k + 1).as_str()];
                    let f = k as f32;
                    let b = mirror(
                        0.73 + 0.181 * (f * 1.057).sin(),
                        0.819 + (f * 1.18).sin() * 0.224,
                        0.832 - f * 0.542,
                    );
                    let toe = mirror(1.138 + 0.173 * (f * 1.21).sin(), 0.002, 1.157 - f * 0.754);
                    let index = rig.chain(
                        if k < 2 { CHEST } else { PELVIS },
                        [a, b, toe],
                        [0.104, 0.106, 0.036],
                    );
                    rig.crawlers.push(index);
                }
            }
        }
        if let Some(&anchor) = nodes.get("cape") {
            let len = match family {
                Some(Vampire) => 1.395,
                Some(Goblin) => 0.789,
                Some(Skeleton) => 0.95,
                _ => 1.12,
            };
            let points = [0., 0.24, 0.49, 0.75, 1.].map(|t| {
                let trail = if family.is_none() {
                    0.42
                } else {
                    1.19 - 0.3 * t
                };
                anchor + vec3(0., -len * t, -t * trail)
            });
            rig.cape = Some(rig.chain(CHEST, points, [0.05; 5]));
        }
        if let Some(&a) = nodes.get("tail") {
            let spine = match family {
                Some(Scorpion) => [
                    a,
                    vec3(0., 1.07, -1.104),
                    vec3(0.019, 1.537, -1.147),
                    vec3(0.093, 1.914, -0.83),
                    vec3(0.162, 2.015, -0.431),
                    vec3(0.2, 1.842, 0.081),
                    vec3(0.21, 1.31, 0.38),
                ],
                Some(Serpent) => std::array::from_fn(|i| {
                    let t = i as f32;
                    vec3(
                        0.854 * t.sin(),
                        0.31 + 0.062 * (1.5 * t).sin(),
                        -0.132 + 0.686 * t.cos(),
                    )
                }),
                _ => [
                    vec3(0., 1.169, -0.756),
                    vec3(0.075, 0.91, -1.2),
                    vec3(0.149, 0.644, -1.668),
                    vec3(0.768, 0.396, -2.231),
                    vec3(1.56, 0.467, -2.428),
                    vec3(2.252, 0.902, -2.272),
                    vec3(2.513, 1.392, -1.78),
                ]
                .map(|p| p * scale),
            };
            rig.tail = Some(rig.chain(PELVIS, spine, [0.16; 7]));
        }
        rig
    }
}

struct Weights {
    indices: [u16; 4],
    weights: [f32; 4],
}

impl Weights {
    fn one(i: usize) -> Self {
        Self::blend(i, i, 0.)
    }
    fn blend(a: usize, b: usize, t: f32) -> Self {
        let t = t.clamp(0., 1.);
        let w = t * t * (3. - 2. * t);
        Self {
            indices: [a as u16, b as u16, 0, 0],
            weights: [1. - w, w, 0., 0.],
        }
    }
}

impl Skeleton {
    fn along(&self, first: usize, count: usize, p: Vec3) -> Weights {
        let mut nearest = f32::INFINITY;
        let mut result = Weights::one(first);
        for i in first..first + count - 1 {
            let a = self.p(i);
            let d = self.p(i + 1) - a;
            let u = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
            let distance = p.distance_squared(a + d * u);
            if distance < nearest {
                nearest = distance;
                result = Weights::blend(i, i + 1, u);
            }
        }
        result
    }
    fn limb(&self, k: usize, p: Vec3, arm: bool) -> Weights {
        let (a, b, c) = (self.p(k), self.p(k + 1), self.p(k + 2));
        let (ab, bc) = ((b - a).normalize(), (c - b).normalize());
        let past_joint = (p - b).dot((ab + bc).normalize_or(bc));
        let width = (c - b).length() * 0.3;
        if arm && p.distance(c) < 0.135 * self.unit {
            return Weights::one(k + 2);
        }
        if arm && p.distance(b) > 0.47 * self.unit && p.distance(a) > 0.32 * self.unit {
            return Weights::one(k + 2);
        }
        if past_joint < width
            && (!arm || p.distance(b) < self.unit * 0.32 || p.distance(a) < 0.29 * self.unit)
        {
            Weights::blend(k, k + 1, 0.5 + past_joint / (width * 2.))
        } else {
            let t = if arm { (p - c).dot(bc) } else { c.y - p.y };
            Weights::blend(k + 1, k + 2, 1. + t / (width * 1.6))
        }
    }
    fn weights(&self, node: &str, p: Vec3, tool: bool) -> Weights {
        if node == "bow" {
            return Weights::one(self.arms[RIGHT].unwrap() + 2);
        }
        let side = usize::from(node.contains("_r"));
        if node.starts_with("arm_") {
            let k = self.arms[side].unwrap();
            if tool {
                return Weights::one(k + if side == LEFT { 3 } else { 2 });
            }
            if let Some(collar) = self.clavicles[side] {
                let joint = self.p(k);
                let along = (p - joint).dot((self.p(k + 1) - joint).normalize());
                if along < 0.086 * self.unit && p.distance(joint) < 0.23 * self.unit {
                    return Weights::blend(collar, k, 0.52 + along / (0.18 * self.unit));
                }
            }
            return self.limb(k, p, true);
        }
        if node.starts_with("leg_") {
            if self.crawler() {
                let i = self.crawlers[side * 4 + (node.as_bytes()[5] - b'1') as usize];
                let b = self.p(i + 1);
                let direction =
                    ((b - self.p(i)).normalize() + (self.p(i + 2) - b).normalize()).normalize();
                return Weights::blend(i, i + 1, 0.5 + (p - b).dot(direction) * 3.9);
            }
            return self.limb(self.legs[side].unwrap(), p, false);
        }
        match node {
            "cape" if self.family.is_none() && (p.y > 1.56 || p.z > 0.) => Weights::one(CHEST),
            "cape" => self.along(self.cape.unwrap(), 5, p),
            "tail" => self.along(self.tail.unwrap(), 7, p),
            "wing_l" | "wing_r" => {
                let k = self.wings[side].unwrap();
                let x = p.x.abs() / self.p(k + 1).x.abs();
                if x < 1.4 {
                    Weights::blend(k, k + 1, (x - 0.65) / 0.75)
                } else {
                    Weights::blend(k + 1, k + 2, (x - 1.4) * 2.)
                }
            }
            "head" if self.dragon() && p.z > self.p(JAW).z => {
                let t = (p.y - self.p(JAW).y) / self.unit;
                Weights::blend(HEAD, JAW, (0.03 - t) * 10.)
            }
            "head" => Weights::one(HEAD),
            "body" => {
                if self.family.is_none() && p.y < 0.99 {
                    let thigh = self.legs[usize::from(p.x < 0.)].unwrap();
                    let hem = ((0.99 - p.y) / 0.25).min(1.);
                    return Weights::blend(
                        PELVIS,
                        thigh,
                        hem * (0.48 + 0.48 * (p.x.abs() * 6.).min(1.)),
                    );
                }
                if self.family.is_none() && p.y > self.p(CHEST).y {
                    let bone = self.clavicles[usize::from(p.x < 0.)].unwrap();
                    return Weights::blend(
                        CHEST,
                        bone,
                        ((p.x.abs() - 0.092) * 6.).clamp(0., 1.)
                            * ((p.y - self.p(CHEST).y) * 12.).min(1.),
                    );
                }
                if self.dragon() && p.z > self.p(CHEST).z || self.family == Some(Family::Serpent) {
                    self.along(PELVIS, 5, p)
                } else if self.crawler() || self.dragon() {
                    Weights::blend(PELVIS, CHEST, (p.z + 0.45) / 0.82)
                } else if p.y < self.p(SPINE).y {
                    Weights::blend(
                        PELVIS,
                        SPINE,
                        (p.y - self.p(PELVIS).y) / (self.p(SPINE).y - self.p(PELVIS).y),
                    )
                } else {
                    Weights::blend(
                        SPINE,
                        CHEST,
                        (p.y - self.p(SPINE).y) / (self.p(CHEST).y - self.p(SPINE).y),
                    )
                }
            }
            _ => unreachable!("no bone for {node}"),
        }
    }
}

#[derive(Default)]
struct Skin {
    shape: Geometry,
    indices: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
}
impl Skin {
    fn finish(self) -> Mesh {
        self.shape
            .finish()
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(self.indices),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, self.weights)
    }
}

pub(super) fn load(
    name: &'static str,
    bytes: &[u8],
    outfits: &mut Outfits,
    meshes: &mut Assets<Mesh>,
    binds: &mut Assets<SkinnedMeshInverseBindposes>,
) {
    let glb = gltf::Gltf::from_slice(bytes).unwrap();
    let blob = glb.blob.as_deref().unwrap();
    let nodes = glb
        .nodes()
        .map(|node| {
            (
                node.name().unwrap(),
                Vec3::from(node.transform().decomposed().0),
            )
        })
        .collect::<HashMap<_, _>>();
    let actor = nodes.contains_key("head") || nodes.contains_key("leg_l1");
    let skeleton = if actor {
        let rig = Skeleton::build(name, &nodes);
        let inverse = binds.add(
            rig.joints
                .iter()
                .map(|b| Mat4::from_translation(-b.bind))
                .collect::<Vec<_>>(),
        );
        outfits.rigs.insert(name, (rig, inverse));
        &outfits.rigs[name].0
    } else {
        &outfits.rigs["keeper"].0
    };
    let mut body = Skin::default();
    let mut wings = Skin::default();
    for node in glb.nodes() {
        let n = node.name().unwrap();
        let skin = if n.starts_with("wing_") {
            &mut wings
        } else {
            &mut body
        };
        let mut geom = Geometry::gltf(
            node.mesh().unwrap(),
            blob,
            match n {
                "cape" if name.ends_with("_guest") => 1,
                "cape" if name.ends_with("_violet") => 2,
                _ => 0,
            },
        );
        let m = Mat4::from_cols_array_2d(&node.transform().matrix());
        let normal = m.inverse().transpose();
        for (point, norm) in geom.points.iter_mut().zip(&mut geom.normals) {
            let p = m.transform_point3(Vec3::from(*point));
            *point = p.to_array();
            *norm = normal
                .transform_vector3(Vec3::from(*norm))
                .normalize_or(Vec3::Y)
                .to_array();
            let w = skeleton.weights(n, p, !actor && !nodes.contains_key("body"));
            skin.indices.push(w.indices);
            skin.weights.push(w.weights);
        }
        skin.shape.append(geom);
    }
    if !wings.shape.points.is_empty() {
        outfits.wings.insert(name, meshes.add(wings.finish()));
    }
    outfits.bodies.insert(name, meshes.add(body.finish()));
}
