//! The real humans and items: read once from their GLB files and merged into one mesh each,
//! with the fitted placement of every item on every human.
//!
//! Every corner points at `slots`: matrices that the renderer looks up per drawn copy.
//! A human's slots are its joints. An item's slots are groups of nodes that move as one.
//! `bring_in_models.py` writes the files this module reads.
use crate::sim::items::ItemIndex;
use crate::sim::items::{ITEMS, Kind};
use crate::sim::{BODIES, GOBLIN};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Quat, Vec3, Vec4};
use serde_json::Value;
use std::{collections::HashMap, sync::OnceLock};

/// The last one is no choice for players.
pub const HUMAN_NAMES: [&str; BODIES] = [
    "reed-cutter",
    "potter",
    "drover",
    "ferryman",
    "ratcatcher",
    "hearth-tender",
    "goblin-smith",
];
/// The goblin smith is built on the ratcatcher and wears everything like that one.
const fn fitting(human: usize) -> usize {
    if human == GOBLIN { 4 } else { human }
}
pub const HUMAN_FILES: [&[u8]; BODIES] = [
    include_bytes!("../../assets/humans/reed-cutter.glb"),
    include_bytes!("../../assets/humans/potter.glb"),
    include_bytes!("../../assets/humans/drover.glb"),
    include_bytes!("../../assets/humans/ferryman.glb"),
    include_bytes!("../../assets/humans/ratcatcher.glb"),
    include_bytes!("../../assets/humans/hearth-tender.glb"),
    include_bytes!("../../assets/humans/goblin-smith.glb"),
];
macro_rules! item_files {
    ($($id:literal)*) => {
        &[$(($id, include_bytes!(concat!("../../assets/items/", $id, ".glb")) as &[u8])),*]
    };
}
/// In the order of `ITEMS`.
const ITEM_FILES: &[(&str, &[u8])] = item_files!(
    "A01" "A02" "A03" "A04" "A05" "A06" "A07" "A08" "B01" "B02" "B03" "B04" "B05" "B06" "B07" "C01" "C02" "C03" "C04"
    "D01" "D02" "D03" "D04" "D05" "E01" "E02" "E03" "E04" "E05" "F01" "F02" "F03" "F04"
    "G01" "G02" "G03" "G04" "G05" "H01" "H02" "H03" "H04" "H05" "H06" "I01" "I02"
    "I03" "I04" "I05" "I06" "I07" "I08" "I09" "I10" "I11" "I12" "I13" "I14" "I15" "I16"
    "I17" "I18" "I19" "I20" "I21" "I22" "I23" "I24" "I25" "I26" "I27" "I28" "I29" "I30"
    "I31" "I32" "I33"
    "J01" "J02" "J03" "J04" "J05" "J06" "J07" "J08" "J09" "K01" "K02" "K03" "K04" "K05" "K06" "K07" "K08" "K09" "K10"
    "L01" "L02" "L03" "L04" "L05" "L06" "L07" "M01" "M02" "M03" "M04" "M05" "M06" "M07"
    "N01" "N02" "N03" "N04" "O01" "O02" "O03" "O04" "O05" "O06" "O07"
    "P01" "P02" "P03" "P04" "P05" "P06" "P07" "P08" "P09" "P10" "P11" "P12" "Q01" "Q02" "Q03" "Q04" "Q05" "Q06" "Q07" "Q08" "Q09" "Q10"
    "R01" "R02" "R03" "R04" "R05" "R06" "R07" "R08"
    "S01" "S02" "S03" "S04" "S05" "S06" "S07" "S08" "S09" "S10" "S11" "S12" "S90" "S91"
    "T01" "T02" "T03" "T04" "T10" "T11" "T12" "T13" "T14" "T15" "T16" "T17"
    "T18" "T19" "T20" "T21" "T22" "T23" "T24" "T25"
    "T30" "T31" "T32" "T33" "T34" "T35" "T36" "T37" "T38" "T39"
    "T40" "T41" "T42" "T43" "T44" "T45" "T46"
    "U01" "U02" "U03" "U04" "U05" "U06" "V01" "V02" "V03" "V04" "V05" "V06" "V07" "V08"
    "W01" "W02" "W03" "W04" "W05"
    "X01" "X02" "X03" "X04" "X05" "X06" "X07"
    "Y01" "Y02" "Y03" "Y04" "Y05" "Y06" "Y07" "Y08" "Y09" "Y10" "Y11" "Y12" "Y13" "Y14" "Y15"
    "Y16" "Y17" "Y18"
    "Z01" "Z02" "Z03" "Z04" "Z05" "Z06" "Z07" "Z08" "Z09" "Z10" "Z11" "Z12" "Z13"
    "Z14" "Z15" "Z16" "Z17" "Z18" "Z19" "Z20" "Z21" "Z22" "Z23" "Z24" "Z25" "Z26" "Z27" "Z28"
    "Z29" "Z30" "Z31" "Z32" "Z33" "Z34" "Z35" "Z36" "Z37" "Z38" "Z39" "Z40" "Z41" "Z42" "Z43"
    "Z44" "Z45" "Z46" "Z47" "Z48" "Z49" "Z50" "Z51"
);
const PLACEMENTS: &str = include_str!("../../assets/placements.json");

/// Joints of a human, then the right and left shoulder turned with the chest.
pub const BONES: usize = 32;
/// Alpha that marks a corner of a human's own textured body.
pub const BODY: f32 = 2.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct Corner {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Linear color, then how polished the surface is, or `BODY`.
    pub color: [f32; 4],
    pub uv: [f32; 2],
    pub slots: [u16; 4],
    pub weights: [f32; 4],
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub corners: Vec<Corner>,
    pub indices: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Region {
    Base,
    Torso,
    Skirt,
    Hands,
    Legs,
    Feet,
    Hair,
}
pub const REGIONS: [(Region, &str); 7] = [
    (Region::Base, "base"),
    (Region::Torso, "torso"),
    (Region::Skirt, "skirt"),
    (Region::Hands, "hands"),
    (Region::Legs, "legs"),
    (Region::Feet, "feet"),
    (Region::Hair, "hair"),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Wear {
    Loose,
    Fitted,
    Tucked,
}
pub struct Human {
    pub regions: HashMap<(Region, Wear), Mesh>,
    pub rest: [Vec3; 30],
    /// Rest places of the off and main palm.
    pub palms: [Vec3; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Fit {
    pub bone: usize,
    pub matrix: Mat4,
}
#[derive(Clone, Debug)]
pub struct Grip {
    pub palm: Vec3,
    /// Where the item's own axes point in the rest pose.
    pub turn: Mat3,
}
#[derive(Clone, Debug)]
pub struct Pose {
    /// One set of fits, slot by slot, for each copy to draw.
    pub copies: Vec<Vec<Fit>>,
    pub grip: Option<Grip>,
}
#[derive(Clone, Copy, Debug)]
pub struct Flex {
    /// Slot that takes over.
    pub twin: usize,
    pub bone: usize,
    pub from: f32,
    pub to: f32,
}
pub struct Slot {
    /// Place of the slot in the item itself.
    pub own: Mat4,
    pub pauldron: bool,
    pub flex: [Option<Flex>; BODIES],
}
pub struct Item {
    /// One mesh, or one per human if the item flexes at the ankle.
    pub meshes: Vec<Mesh>,
    /// Ends that a glove or boot hides.
    pub under: Mesh,
    pub slots: Vec<Slot>,
    /// Slots of the bowstring's ends and of its middle.
    pub string: Option<[usize; 2]>,
    /// Matrices per drawn copy. The slots come first, then flexing twins or the string's middle.
    pub width: usize,
    pub fits: Vec<HashMap<String, Pose>>,
    /// Outlying corners of each node, enough for a shadow.
    pub shapes: Vec<Vec<Corner>>,
}
impl Item {
    pub fn mesh(&self, human: usize) -> &Mesh {
        &self.meshes[human.min(self.meshes.len() - 1)]
    }
    /// Fill the matrices after the plain slots.
    pub fn twins(&self, human: usize, bones: &[Mat4; BONES], mats: &mut [[Mat4; 2]]) {
        for (i, slot) in self.slots.iter().enumerate() {
            if let Some(flex) = slot.flex[human] {
                let rest = mats[i][1];
                mats[flex.twin] = [bones[flex.bone] * rest, rest];
            }
        }
        if let Some([end, middle]) = self.string {
            mats[middle] = mats[end];
        }
    }
    /// Matrices of one copy: the posed one, then the one for the character at rest.
    pub fn place(
        &self,
        human: usize,
        state: &str,
        copy: usize,
        bones: &[Mat4; BONES],
    ) -> Vec<[Mat4; 2]> {
        let mut mats: Vec<_> = self.fits[human][state].copies[copy]
            .iter()
            .map(|f| [bones[f.bone] * f.matrix, f.matrix])
            .collect();
        mats.resize(self.width, [Mat4::ZERO; 2]);
        self.twins(human, bones, &mut mats);
        mats
    }
}
/// Where the matrices put a corner.
pub fn skin(c: &Corner, mats: &[[Mat4; 2]]) -> Vec3 {
    let p = Vec3::from(c.position);
    (0..4)
        .filter(|&k| c.weights[k] > 0.)
        .map(|k| mats[usize::from(c.slots[k])][0].transform_point3(p) * c.weights[k])
        .sum()
}

/// Weights on world directions, as in aims.json.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bearing {
    pub forward: f32,
    pub out: f32,
    pub up: f32,
    /// Along the line from the off palm to the main palm.
    pub hands: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Aim {
    pub y: Bearing,
    pub x: Option<Bearing>,
    pub z: Option<Bearing>,
    /// Replaces the X hint when the hand is near the ground.
    pub low: Option<Bearing>,
    /// Length below the hand. The item leans when there is less room than that.
    pub reach: Option<f32>,
    /// The cutting edge leads the swing.
    pub bit: bool,
}
pub struct Models {
    pub humans: Vec<Human>,
    pub items: Vec<Item>,
    aims: HashMap<(char, String), Aim>,
}
impl Models {
    pub fn aim(&self, item: usize, state: &str) -> Option<&Aim> {
        // A small tool sits in the hand like a knife, though it shares its letter with the axes.
        let letter = match ITEMS[item] {
            i if i.kind == Kind::Maul => 'M',
            i if i.kind == Kind::Rod => 'E',
            i if i.kind.small_tool() => 'B',
            i => i.id.chars().next()?,
        };
        // The left hand aims like the right one.
        let state = state.strip_prefix("left ").unwrap_or(state);
        let state = if state.is_empty() { "carry" } else { state };
        self.aims.get(&(letter, state.to_owned()))
    }
}

struct Glb {
    json: Value,
    bin: &'static [u8],
}
fn index(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn floats<const N: usize>(v: &Value) -> [f32; N] {
    let a = v.as_array().unwrap();
    assert_eq!(a.len(), N);
    std::array::from_fn(|i| a[i].as_f64().unwrap() as f32)
}
impl Glb {
    fn new(data: &'static [u8]) -> Self {
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        Self {
            json: serde_json::from_slice(&data[20..20 + len]).unwrap(),
            bin: &data[28 + len..],
        }
    }
    fn view(&self, i: &Value) -> &'static [u8] {
        let v = &self.json["bufferViews"][index(i)];
        let start = v["byteOffset"].as_u64().unwrap_or(0) as usize;
        assert!(v["byteStride"].is_null());
        &self.bin[start..start + index(&v["byteLength"])]
    }
    /// Packed values of one accessor.
    fn read<T: Pod>(&self, i: &Value) -> Vec<T> {
        let a = &self.json["accessors"][index(i)];
        assert_eq!(a["byteOffset"].as_u64().unwrap_or(0), 0);
        let data = self.view(&a["bufferView"]);
        let size = size_of::<T>();
        assert_eq!(data.len() / size, index(&a["count"]), "component type");
        data.chunks_exact(size)
            .map(bytemuck::pod_read_unaligned)
            .collect()
    }
    fn joints(&self) -> Vec<&str> {
        let Some(joints) = self.json["skins"][0]["joints"].as_array() else {
            return vec![];
        };
        joints
            .iter()
            .map(|j| self.json["nodes"][index(j)]["name"].as_str().unwrap())
            .collect()
    }
}

/// A triangle of a model without joints or textures.
#[derive(Clone)]
pub(crate) struct Facet {
    pub corners: [Vec3; 3],
    pub color: Vec3,
    /// Name of its node.
    pub part: String,
    /// The wind moves it.
    pub leaf: bool,
    /// Shines while somebody works there.
    pub glow: bool,
    /// A sigil is cut into this face. See `world/teleport.rs`.
    pub rune: bool,
}
/// The triangles of an item, by place in `ITEMS`.
pub(crate) fn item_facets(item: ItemIndex) -> Vec<Facet> {
    facets(ITEM_FILES[usize::from(item)].1)
}
pub(crate) fn facets(data: &'static [u8]) -> Vec<Facet> {
    let g = Glb::new(data);
    let mut all = vec![];
    for node in g.json["nodes"].as_array().unwrap() {
        if node["mesh"].is_null() {
            continue;
        }
        let part = node["name"].as_str().unwrap_or_default();
        let mesh = &g.json["meshes"][index(&node["mesh"])];
        for prim in mesh["primitives"].as_array().unwrap() {
            let material = &g.json["materials"][index(&prim["material"])];
            let paint = &material["pbrMetallicRoughness"]["baseColorFactor"];
            let [r, g_, b, _] = floats::<4>(paint);
            let at: Vec<[f32; 3]> = g.read(&prim["attributes"]["POSITION"]);
            let ids: Vec<u16> = g.read(&prim["indices"]);
            let name = material["name"].as_str().unwrap_or_default();
            all.extend(ids.chunks_exact(3).map(|t| Facet {
                corners: [t[0], t[1], t[2]].map(|i| Vec3::from(at[usize::from(i)])),
                color: Vec3::new(r, g_, b),
                part: part.into(),
                leaf: name.starts_with("leaf"),
                glow: name.starts_with("glow"),
                rune: name.starts_with("Rune"),
            }));
        }
    }
    all
}

fn human(data: &'static [u8]) -> Human {
    let g = Glb::new(data);
    let mesh = &g.json["meshes"][0];
    let prim = &mesh["primitives"][0];
    let attr = &prim["attributes"];
    let position: Vec<[f32; 3]> = g.read(&attr["POSITION"]);
    let normal: Vec<[f32; 3]> = g.read(&attr["NORMAL"]);
    let uv: Vec<[f32; 2]> = g.read(&attr["TEXCOORD_0"]);
    let joints: Vec<[u16; 4]> = g.read(&attr["JOINTS_0"]);
    let weights: Vec<[f32; 4]> = g.read(&attr["WEIGHTS_0"]);
    let indices: Vec<u32> = g.read(&prim["indices"]);
    let mut regions = HashMap::new();
    for (region, name) in REGIONS {
        for (wear, state) in [
            (Wear::Loose, "loose"),
            (Wear::Fitted, "fitted"),
            (Wear::Tucked, "tucked"),
        ] {
            let range = &mesh["extras"]["regions"][name][state];
            if range.is_null() {
                continue;
            }
            let (start, count) = (index(&range[0]), index(&range[1]));
            let mut out = Mesh::default();
            let mut seen = HashMap::new();
            for &i in &indices[start..start + count] {
                let at = *seen.entry(i).or_insert_with(|| {
                    let k = i as usize;
                    out.corners.push(Corner {
                        position: position[k],
                        normal: normal[k],
                        color: [1., 1., 1., BODY],
                        uv: uv[k],
                        slots: joints[k],
                        weights: weights[k],
                    });
                    out.corners.len() as u32 - 1
                });
                out.indices.push(at);
            }
            regions.insert((region, wear), out);
        }
    }
    let inverse: Vec<[f32; 16]> = g.read(&g.json["skins"][0]["inverseBindMatrices"]);
    assert_eq!(inverse.len(), 30);
    Human {
        regions,
        rest: std::array::from_fn(|i| -Mat4::from_cols_array(&inverse[i]).w_axis.truncate()),
        palms: [Vec3::ZERO; 2],
    }
}

/// The PNG inside a human's file. Its alpha is the amount of dye, not opacity.
pub fn texture(data: &'static [u8]) -> &'static [u8] {
    let g = Glb::new(data);
    g.view(&g.json["images"][0]["bufferView"])
}

fn fits(v: &Value) -> Vec<HashMap<String, Pose>> {
    let pose = |p: &Value| Pose {
        copies: p["copies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|slots| {
                let slots = slots.as_array().unwrap();
                slots
                    .iter()
                    .map(|f| Fit {
                        bone: index(&f["bone"]),
                        matrix: Mat4::from_cols_array(&floats(&f["matrix"])),
                    })
                    .collect()
            })
            .collect(),
        grip: p.get("grip").map(|g| Grip {
            palm: Vec3::from(floats(&g["palm"])),
            turn: Mat3::from_cols_array(&floats(&g["turn"])),
        }),
    };
    let mut all: Vec<HashMap<String, Pose>> = v["fits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|states| {
            let states = states.as_object().unwrap();
            states.iter().map(|(s, p)| (s.clone(), pose(p))).collect()
        })
        .collect();
    if all.len() == GOBLIN {
        all.push(all[fitting(GOBLIN)].clone());
    }
    all
}

/// Corners that stick out in 26 directions.
pub(crate) fn outline(corners: &[Corner]) -> Vec<Corner> {
    let mut keep: Vec<usize> = vec![];
    for i in 0..27 {
        let d = Vec3::new((i % 3) as f32, (i / 3 % 3) as f32, (i / 9) as f32) - 1.;
        if d == Vec3::ZERO {
            continue;
        }
        let reach = |k: usize| Vec3::from(corners[k].position).dot(d);
        let far = (0..corners.len()).max_by(|&a, &b| reach(a).total_cmp(&reach(b)));
        keep.extend(far.filter(|k| !keep.contains(k)));
    }
    keep.into_iter().map(|k| corners[k]).collect()
}

fn item(id: &str, data: &'static [u8], v: &Value) -> Item {
    let g = Glb::new(data);
    // Loose items with no worn pose share one rigid slot across all their parts.
    let loose;
    let rigid = || {
        use crate::sim::items::{Slot, index};
        index(id).is_some_and(|i| ITEMS[usize::from(i)].slot == Slot::Pack)
    };
    let v = if v.is_null() && rigid() {
        let covers: Vec<_> = g.json["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|node| node.get("mesh").is_some())
            .map(|node| (&node["name"], Value::Null))
            .collect();
        loose = serde_json::json!({
            "slots": [{"covers": covers, "own": Mat4::IDENTITY.to_cols_array()}],
            "fits": []
        });
        &loose
    } else {
        v
    };
    // Give the hanging tackle its own matrix so a cast can put it away.
    let mut rod;
    let v = if id == "I31" {
        rod = v.clone();
        let slots = rod["slots"].as_array_mut().unwrap();
        let mut tackle = slots[0].clone();
        let line = |c: &Value| {
            matches!(
                c[0].as_str(),
                Some("I31 line" | "I31 float" | "I31 line end" | "I31 hook")
            )
        };
        slots[0]["covers"]
            .as_array_mut()
            .unwrap()
            .retain(|c| !line(c));
        tackle["covers"].as_array_mut().unwrap().retain(line);
        slots.push(tackle);
        for human in rod["fits"].as_array_mut().unwrap() {
            for pose in human.as_object_mut().unwrap().values_mut() {
                for copy in pose["copies"].as_array_mut().unwrap() {
                    let original = copy[0].clone();
                    copy.as_array_mut().unwrap().push(original);
                }
            }
        }
        &rod
    } else {
        v
    };
    let fits = fits(v);
    let listed = v["slots"].as_array().unwrap();
    let mut width = listed.len();
    let mut owner: HashMap<(&str, Option<&str>), u16> = HashMap::new();
    let mut slots: Vec<Slot> = vec![];
    for (i, s) in listed.iter().enumerate() {
        for c in s["covers"].as_array().unwrap() {
            owner.insert((c[0].as_str().unwrap(), c[1].as_str()), i as u16);
        }
        let flexes = v["fits"][0][""]["copies"][0][i].get("flex").is_some();
        slots.push(Slot {
            own: Mat4::from_cols_array(&floats(&s["own"])),
            pauldron: s["pauldron"] == true,
            flex: std::array::from_fn(|k| {
                let f = v["fits"][fitting(k)][""]["copies"][0][i].get("flex")?;
                Some(Flex {
                    twin: width,
                    bone: index(&f[0]),
                    from: f[1].as_f64().unwrap() as f32,
                    to: f[2].as_f64().unwrap() as f32,
                })
            }),
        });
        width += usize::from(flexes);
    }
    let string = owner.get(&("String", None)).map(|&end| {
        width += 1;
        [usize::from(end), width - 1]
    });
    let joints = g.joints();
    let (mut mesh, mut under) = (Mesh::default(), Mesh::default());
    let mut shapes = vec![];
    for node in g.json["nodes"].as_array().unwrap() {
        let Some(m) = node.get("mesh") else { continue };
        let name = node["name"].as_str().unwrap();
        let first = mesh.corners.len();
        for prim in g.json["meshes"][index(m)]["primitives"].as_array().unwrap() {
            let attr = &prim["attributes"];
            let position: Vec<[f32; 3]> = g.read(&attr["POSITION"]);
            let normal: Vec<[f32; 3]> = g.read(&attr["NORMAL"]);
            let indices: Vec<u16> = g.read(&prim["indices"]);
            let skin = attr.get("JOINTS_0").map(|j| {
                let weights: Vec<[f32; 4]> = g.read(&attr["WEIGHTS_0"]);
                (g.read::<[u8; 4]>(j), weights)
            });
            let look = &g.json["materials"][index(&prim["material"])]["pbrMetallicRoughness"];
            let mut color = look.get("baseColorFactor").map_or([1.; 4], floats);
            // Every model is matte on paper; the smoother ones are metal, glass and stone.
            let rough = look["roughnessFactor"].as_f64().unwrap_or(1.) as f32;
            color[3] = ((0.84 - rough) / 0.4).clamp(0., 1.);
            let base = mesh.corners.len() as u32;
            for k in 0..position.len() {
                let (mut at, mut weights) = ([0u16; 4], [1., 0., 0., 0.]);
                match &skin {
                    Some((j, w)) => {
                        let sum: f32 = w[k].iter().sum();
                        for n in 0..4 {
                            weights[n] = w[k][n] / sum;
                            if w[k][n] > 0. {
                                let joint = joints[usize::from(j[k][n])];
                                at[n] = *owner
                                    .get(&(name, Some(joint)))
                                    .unwrap_or_else(|| panic!("{id} {name} {joint}"));
                            }
                        }
                    }
                    None => at[0] = owner[&(name, None)],
                }
                if let Some([_, middle]) = string.filter(|_| name == "String")
                    && position[k][1].abs() < 0.02
                {
                    at[0] = middle as u16;
                }
                mesh.corners.push(Corner {
                    position: position[k],
                    normal: normal[k],
                    color,
                    uv: [0.5; 2],
                    slots: at,
                    weights,
                });
            }
            let extra = &prim["extras"];
            let hidden = [&extra["under_gloves"], &extra["under_boots"]]
                .into_iter()
                .find(|r| r.is_array())
                .map_or(0..0, |r| index(&r[0])..index(&r[0]) + index(&r[1]));
            for (n, i) in indices.into_iter().enumerate() {
                let out = if hidden.contains(&n) {
                    &mut under
                } else {
                    &mut mesh
                };
                out.indices.push(base + u32::from(i));
            }
        }
        if name != "String" {
            shapes.push(outline(&mesh.corners[first..]));
        }
    }
    if !under.indices.is_empty() {
        under.corners = mesh.corners.clone();
    }
    // One outline is enough for cloth and plate that wraps the body.
    if !joints.is_empty() {
        shapes = vec![outline(&shapes.concat())];
    }
    let flexing = slots.iter().any(|s| s.flex[0].is_some());
    let meshes = if flexing {
        (0..BODIES)
            .map(|k| {
                let mut mesh = mesh.clone();
                for c in &mut mesh.corners {
                    let slot = usize::from(c.slots[0]);
                    let Some(flex) = slots[slot].flex[k] else {
                        continue;
                    };
                    let m = fits[k][""].copies[0][slot].matrix;
                    let y = m.transform_point3(Vec3::from(c.position)).y;
                    let t = ((y - flex.from) / (flex.to - flex.from)).clamp(0., 1.);
                    let f = t * t * (3. - 2. * t);
                    c.slots[1] = flex.twin as u16;
                    c.weights = [1. - f, f, 0., 0.];
                }
                mesh
            })
            .collect()
    } else {
        vec![mesh]
    };
    Item {
        meshes,
        under,
        slots,
        string,
        width,
        fits,
        shapes,
    }
}

fn bearing(v: &Value) -> Bearing {
    let get = |k: &str| v[k].as_f64().unwrap_or(0.) as f32;
    Bearing {
        forward: get("forward"),
        out: get("out"),
        up: get("up"),
        hands: get("hands"),
    }
}
fn load() -> Models {
    let all: Value = serde_json::from_str(PLACEMENTS).unwrap();
    assert_eq!(ITEM_FILES.len(), ITEMS.len());
    let read = |from: usize| -> Vec<(usize, Item)> {
        (from..ITEM_FILES.len())
            .step_by(4)
            .map(|i| {
                let (id, data) = ITEM_FILES[i];
                assert_eq!(id, ITEMS[i].id);
                (i, item(id, data, &all["items"][id]))
            })
            .collect()
    };
    let (mut humans, mut items) = std::thread::scope(|s| {
        let parts = [0, 1, 2, 3].map(|n| s.spawn(move || read(n)));
        let humans: Vec<_> = HUMAN_FILES.into_iter().map(human).collect();
        let items: Vec<_> = parts.into_iter().flat_map(|p| p.join().unwrap()).collect();
        (humans, items)
    });
    items.sort_by_key(|(i, _)| *i);
    let items: Vec<_> = items.into_iter().map(|(_, item)| item).collect();
    let grip = |kind: Kind, k: usize| {
        let i = ITEMS.iter().position(|i| i.kind == kind).unwrap();
        items[i].fits[k][""].grip.as_ref().unwrap().palm
    };
    for (k, human) in humans.iter_mut().enumerate() {
        human.palms = [grip(Kind::Bow, k), grip(Kind::Sword, k)];
    }
    let mut aims = HashMap::new();
    for (letter, states) in all["aims"].as_object().unwrap() {
        for (state, v) in states.as_object().unwrap() {
            let aim = Aim {
                y: bearing(&v["Y"]),
                x: v.get("X").map(bearing),
                z: v.get("Z").map(bearing),
                low: v.get("low").map(|l| bearing(&l["X"])),
                reach: v["reach"].as_f64().map(|r| r as f32),
                bit: !v["bit"].is_null(),
            };
            aims.insert((letter.chars().next().unwrap(), state.clone()), aim);
        }
    }
    Models {
        humans,
        items,
        aims,
    }
}
pub fn models() -> &'static Models {
    static MODELS: OnceLock<Models> = OnceLock::new();
    MODELS.get_or_init(load)
}

#[test]
fn fishing_rod_can_hide_its_hanging_line_during_a_cast() {
    let i = ITEMS.iter().position(|item| item.id == "I31").unwrap();
    let rod = &models().items[i];
    assert_eq!(rod.slots.len(), 2);
    for slot in [0, 1] {
        assert!(rod.mesh(0).corners.iter().any(|c| c.slots[0] == slot));
    }
    for poses in &rod.fits {
        assert!(poses.contains_key("strike"), "{:?}", poses.keys());
        for pose in poses.values() {
            assert_eq!(pose.copies[0].len(), 2);
        }
    }
}
#[test]
fn desert_items_have_rigid_meshes() {
    for id in [
        "S06", "S07", "S08", "S09", "S10", "S11", "S12", "T25", "Z31", "Z38", "Z40", "Z42", "Z43",
        "Z44", "Z45", "Z46", "Z47", "Z48",
    ] {
        let i = ITEMS.iter().position(|item| item.id == id).unwrap();
        let item = &models().items[i];
        assert_eq!(item.slots.len(), 1);
        assert!(!item.meshes[0].indices.is_empty());
    }
}

fn basis(side: Vec3, up: Vec3) -> Quat {
    let y = up.normalize_or(Vec3::Y);
    let z = side.cross(y).normalize_or(y.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)).normalize()
}
/// What the 17 joints do not say about head, feet and hands.
#[derive(Clone, Copy, Debug, Default)]
pub struct Carriage {
    /// Feet follow the shins, as when swimming, rolling or lying.
    pub down: bool,
    /// Direction of the head of a fallen character.
    pub head: Option<Quat>,
    /// Where the eyes look, how far the head nods, and how much of that the neck follows.
    pub gaze: Option<(Vec3, f32, f32)>,
    /// Direction of each planted foot, left first.
    pub feet: Option<[Vec3; 2]>,
    /// How far each palm bends back to face forward, left first.
    pub palms: [f32; 2],
}
impl Human {
    /// Skin matrices for the 17 simulated joints.
    pub fn bones(&self, p: &[Vec3; 17], c: &Carriage) -> [Mat4; BONES] {
        let b = &self.rest;
        let hips = basis(p[11] - p[5], p[2] - p[0]);
        let chest = basis(p[14] - p[8], p[3] - p[2]);
        let spine = hips.slerp(chest, 0.47);
        let mut rot = [chest; 17];
        rot[0] = hips;
        rot[1] = spine;
        rot[4] = c.head.unwrap_or(chest);
        if let Some((forward, nod, share)) = c.gaze {
            let level = basis(Vec3::Y.cross(forward), Vec3::Y) * Quat::from_rotation_x(nod);
            rot[4] = chest.slerp(level, share);
        }
        rot[3] = chest.slerp(rot[4], 0.5);
        for i in [5, 6, 8, 9, 11, 12, 14, 15] {
            let base = if matches!(i, 5 | 6 | 11 | 12) {
                hips
            } else {
                chest
            };
            let source = base * (b[i + 1] - b[i]).normalize();
            let target = (p[i + 1] - p[i]).normalize_or(source);
            rot[i] = Quat::from_rotation_arc(source, target) * base;
        }
        for i in [7, 13] {
            // The ankle turns part of the way with the hips, so that the shin stays in its boot.
            let ahead = hips * Vec3::Z;
            let forward = c
                .feet
                .map_or(ahead, |f| f[usize::from(i == 7)] * 0.55 + ahead * 0.45);
            let level = Quat::from_rotation_y(forward.x.atan2(forward.z));
            rot[i] = if c.down {
                rot[i - 1]
            } else {
                // A lifted heel tips the foot forward on its ball.
                level.slerp(rot[i - 1], ((p[i].y - 0.1) * 6.).clamp(0., 0.9))
            };
        }
        for (i, bend) in [(16, c.palms[0]), (10, c.palms[1])] {
            let arm = (p[i] - p[i - 1]).normalize_or(Vec3::Z);
            let back =
                Quat::from_axis_angle(arm.cross(Vec3::Y).normalize_or(chest * Vec3::X), bend);
            rot[i] = back * rot[i - 1];
        }
        std::array::from_fn(|i| {
            let (j, rest, q) = match i {
                0..=16 => (i, i, rot[i]),
                17..=20 => {
                    let leg = if i < 19 { 11 } else { 5 };
                    let share = if i % 2 == 1 { 0.77 } else { 0.56 };
                    (leg, leg, hips.slerp(rot[leg], share))
                }
                30 => (8, 8, chest),
                31 => (14, 14, chest),
                _ => (4, 4, rot[4]),
            };
            Mat4::from_rotation_translation(q, p[j] - q * b[rest])
        })
    }
}
/// Columns are where the item's own axes go. `y` is exact, the other one is only a hint.
fn frame(y: Vec3, x: Option<Vec3>, z: Option<Vec3>) -> Mat3 {
    let y = y.normalize_or(Vec3::Y);
    let square = |v: Vec3| {
        (v - y * y.dot(v))
            .try_normalize()
            .unwrap_or_else(|| y.any_orthonormal_vector())
    };
    if let Some(x) = x {
        let x = square(x);
        return Mat3::from_cols(x, y, x.cross(y));
    }
    let z = square(z.unwrap_or(Vec3::Z));
    Mat3::from_cols(y.cross(z), y, z)
}
/// Where a character faces, for aiming what the hand holds.
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    pub forward: Vec3,
    /// Away from the body on the side of the holding hand.
    pub out: Vec3,
    /// Off palm, then main palm.
    pub palms: [Vec3; 2],
    pub floor: f32,
}
impl Aim {
    /// Turn to put in front of the bone's matrix, about the palm. A port of aim.py.
    pub fn turn(&self, bone: Mat4, grip: &Grip, s: &Stance) -> Mat4 {
        let line = (s.palms[1] - s.palms[0]).normalize_or(s.forward);
        let along =
            |b: Bearing| s.forward * b.forward + s.out * b.out + Vec3::Y * b.up + line * b.hands;
        let palm = bone.transform_point3(grip.palm);
        let height = palm.y - s.floor;
        let mut y = along(self.y);
        let mut x = self.x.map(along);
        if let Some(low) = self.low {
            let t = ((0.8 - height) / 0.3).clamp(0., 1.);
            x = x.map(|x| x.lerp(along(low), t));
        }
        if let Some(reach) = self.reach {
            y = y.normalize_or(Vec3::Y);
            let h = (height / reach).clamp(0.1, 1.);
            if y.y > h {
                let flat = Vec3::new(y.x, 0., y.z).normalize_or(s.forward);
                y = flat * (1. - h * h).sqrt() + Vec3::Y * h;
            }
        }
        if self.bit {
            x = Some(y.cross(Vec3::Y.cross(s.forward)));
        }
        set(bone, grip, frame(y, x, self.z.map(along)))
    }
}
/// Turn about the palm that brings the item's own axes to `goal`.
fn set(bone: Mat4, grip: &Grip, goal: Mat3) -> Mat4 {
    let palm = bone.transform_point3(grip.palm);
    let from = Mat3::from_mat4(bone) * grip.turn;
    let q = Mat4::from_mat3(goal * from.transpose());
    Mat4::from_translation(palm) * q * Mat4::from_translation(-palm)
}
/// Point a blade along `tip` with its edge in the plane of a level cut.
pub fn point(bone: Mat4, grip: &Grip, tip: Vec3, right: bool, flip: bool) -> Mat4 {
    let side = Vec3::Y.cross(tip).normalize_or(Vec3::X);
    let sign = if right != flip { 1. } else { -1. };
    set(bone, grip, frame(tip, Some(side * sign), None))
}
/// The unit axes and sizes of a matrix without shear.
pub(crate) fn turn_between(a: Mat4, b: Mat4) -> Quat {
    let unit = |m: Mat4| {
        let axis = |v: Vec4| v.truncate().normalize_or(Vec3::X);
        Mat3::from_cols(axis(m.x_axis), axis(m.y_axis), axis(m.z_axis))
    };
    Quat::from_mat3(&(unit(b) * unit(a).transpose())).normalize()
}
