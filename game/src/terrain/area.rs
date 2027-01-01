use super::{Terrain, Tree, Vec2, Wood, vec2};

/// The numbers in the ground vertices, also used in ink.wgsl.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum Area {
    #[default]
    Road,
    Beach,
    Meadows,
    Hills,
    Desert,
    Swamp,
    Tundra,
    Haunted,
    Waste,
}
impl Area {
    pub const ALL: [Self; 9] = [
        Self::Road,
        Self::Beach,
        Self::Meadows,
        Self::Hills,
        Self::Desert,
        Self::Swamp,
        Self::Tundra,
        Self::Haunted,
        Self::Waste,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Road => "road",
            Self::Beach => "beach",
            Self::Meadows => "meadows",
            Self::Hills => "hills",
            Self::Desert => "desert",
            Self::Swamp => "swamp",
            Self::Tundra => "tundra",
            Self::Haunted => "haunted",
            Self::Waste => "waste",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Road => "River road",
            Self::Beach => "South beach",
            Self::Meadows => "Flower meadows",
            Self::Hills => "Hill woods",
            Self::Desert => "Desert",
            Self::Swamp => "Swamp",
            Self::Tundra => "Snowy tundra",
            Self::Haunted => "Haunted forest",
            Self::Waste => "Volcanic wasteland",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Self::Road => 0x5d6b4a,
            Self::Beach => 0x9f8f67,
            Self::Meadows => 0x7b824b,
            Self::Hills => 0x495e4f,
            Self::Desert => 0x8b6949,
            Self::Swamp => 0x48522c,
            Self::Tundra => 0x8694a2,
            Self::Haunted => 0x333d4b,
            Self::Waste => 0x583731,
        }
    }
    pub(super) fn wood(self) -> Option<&'static Wood> {
        use Tree::*;
        use std::sync::LazyLock;
        static WOODS: LazyLock<[Wood; 5]> = LazyLock::new(|| {
            let stand = |share, trees| Wood {
                share,
                trees,
                rim: vec![],
            };
            [
                stand(0.48, vec![Pine, Pine, Gold, Oak]),
                stand(0.62, vec![Oak, Pine, Oak]),
                stand(0.12, vec![Pine]),
                stand(0.16, vec![Oak]),
                stand(0.028, vec![Oak, Gold]),
            ]
        });
        Some(
            &WOODS[match self {
                Self::Hills => 0,
                Self::Haunted => 1,
                Self::Tundra => 2,
                Self::Swamp => 3,
                Self::Meadows => 4,
                _ => return None,
            }],
        )
    }
}

#[derive(Debug)]
pub struct Model {
    pub name: String,
    pub radius: f32,
    pub height: f32,
    pub color: Option<u32>,
    pub feet: Vec<Footprint>,
}
#[derive(Debug, Clone, Copy)]
pub enum Footprint {
    Box(Vec2, Vec2, f32, f32),
    Post(Vec2, f32, f32, f32),
}

pub const CRATER: Vec2 = vec2(-225., -150.);
pub const FALLS: f32 = 50.;
pub const TIDE: f32 = 25.;
pub const LAVA: [Vec2; 13] = [
    vec2(-213., -162.5),
    vec2(-206.5, -161.5),
    vec2(-199., -162.),
    vec2(-191., -165.),
    vec2(-185., -167.),
    vec2(-178., -172.),
    vec2(-170., -173.),
    vec2(-162., -179.),
    vec2(-157., -177.),
    vec2(-154., -169.),
    vec2(-146., -164.),
    vec2(-143., -155.),
    vec2(-138., -153.),
];

/// How far the lava stands round its source in the pit.
const LAKE: f32 = 3.7;

/// Signed distance to the bank of the lava stream, positive in the stream.
pub fn lava(p: Vec2) -> f32 {
    let d = LAVA
        .windows(2)
        .map(|w| super::to_segment(p, w[0], w[1]).0)
        .fold(f32::MAX, f32::min);
    let wide = 0.45 * (p.x * 0.63 + p.y * 0.23).sin();
    (1.65 + wide - d).max(LAKE + 1.4 * wide - p.distance(LAVA[0]))
}

impl Terrain {
    pub fn area(&self, p: Vec2) -> Area {
        self.relief.area(p)
    }
    /// The two areas whose ground is painted here, and the share of the second in eighths. Borders
    /// wander and run into each other over several metres, but only for the eye: what grows and lives
    /// here goes by `area`. None where nothing may blend: in the middle of the burnt land, and
    /// the sand of the desert runs out by itself, see `Soil::drift`.
    pub fn paint(&self, p: Vec2) -> Option<(Area, Area, u8)> {
        // Other rules hold on burnt land, so its rim stays where it is and only loses its corners.
        let rim = (0..12).map(|i| {
            let far = if i % 2 == 0 { 1.9 } else { 1. };
            self.area(p + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.) * far)
        });
        let (mut burnt, mut other) = (0, None);
        for area in rim.chain([self.area(p)]) {
            if area == Area::Waste {
                burnt += 1;
            } else {
                other = Some(area);
            }
        }
        if let Some(other) = other.filter(|a| burnt > 0 && *a != Area::Desert) {
            let share = (8. * burnt as f32 / 13.).round() as u8;
            return Some((other, Area::Waste, share));
        }
        let hard = |a: Area| matches!(a, Area::Waste | Area::Desert);
        if hard(self.area(p)) {
            return None;
        }
        let shift = |salt| super::wave(p * 0.07, salt) * 7. + super::wave(p * 0.23, salt + 3) * 5.;
        let middle = p + vec2(shift(151), shift(173));
        let around = (0..12).map(|i| {
            let far = if i % 2 == 0 { 4.5 } else { 2.2 };
            middle + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.) * far
        });
        let mut found = [0u8; Area::ALL.len()];
        for q in around.chain([middle]) {
            let area = self.area(q);
            if !hard(area) {
                found[area as usize] += 1;
            }
        }
        let mut order = Area::ALL;
        order.sort_by_key(|a| (std::cmp::Reverse(found[*a as usize]), *a as u8));
        let [first, second] = [order[0], order[1]];
        let (a, b) = (found[first as usize], found[second as usize]);
        (a > 0).then(|| {
            (
                first,
                second,
                (8. * f32::from(b) / f32::from(a + b)).round() as u8,
            )
        })
    }
    /// Whether the plants here stay as they are: in the old woods, on burnt land, in the desert and
    /// on the beach.
    fn settled(&self, p: Vec2, area: Area) -> bool {
        matches!(area, Area::Waste | Area::Desert | Area::Beach)
            || p.cmpge(self.grove[0] - 34.).all() && p.cmple(self.grove[1] + 34.).all()
    }
    /// The area whose trees and plants grow here. It runs up to 20 m over the border, in tongues and
    /// patches of its own that do not follow those of the ground.
    pub fn flora(&self, p: Vec2) -> Area {
        let here = self.area(p);
        if self.settled(p, here) {
            return here;
        }
        let shift =
            |salt| super::wave(p * 0.045, salt) * 15. + super::wave(p * 0.19, salt + 3) * 8.;
        let there = self.area(p + vec2(shift(187), shift(209)));
        if there == Area::Road || self.settled(p, there) {
            here
        } else {
            there
        }
    }
    /// The other area on whose border this lies, if it is less than 14 m away.
    pub fn neighbor(&self, p: Vec2) -> Option<Area> {
        let here = self.area(p);
        if self.settled(p, here) {
            return None;
        }
        (0..8)
            .map(|i| {
                let far = if i % 2 == 0 { 14. } else { 8. };
                self.area(p + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.) * far)
            })
            .find(|a| *a != here && !matches!(a, Area::Waste | Area::Desert | Area::Beach))
    }
    /// Signed distance from the sea beach, independent of pools and rivers.
    pub fn ocean(&self, p: Vec2) -> f32 {
        if self.sky(p) {
            return -FALLS;
        }
        self.relief.ocean(p)
    }
    pub fn current(&self, p: Vec2) -> Vec2 {
        let d = self.ocean(p);
        if d <= TIDE {
            return Vec2::ZERO;
        }
        let slope = |v| self.ocean(p + v) - self.ocean(p - v);
        let out = vec2(slope(Vec2::X), slope(Vec2::Y)).normalize_or_zero();
        out * (6.5 * ((d - TIDE) / (FALLS - TIDE)).min(1.).powf(1.45))
    }
    pub fn beach(&self, p: Vec2) -> Vec2 {
        let mut near = (p, f32::MAX);
        for (&a, &b) in self.coast.iter().zip(self.coast.iter().cycle().skip(1)) {
            let (d, k) = super::to_segment(p, a, b);
            if d < near.1 {
                let q = a.lerp(b, k);
                near = (q + (q - p).normalize_or_zero() * 3.5, d);
            }
        }
        near.0
    }
}
