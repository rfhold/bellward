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
pub const LAVA: [Vec2; 10] = [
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

/// Signed distance to the bank of the lava stream, positive in the stream.
pub fn lava(p: Vec2) -> f32 {
    let d = LAVA
        .windows(2)
        .map(|w| super::to_segment(p, w[0], w[1]).0)
        .fold(f32::MAX, f32::min);
    1.65 + 0.45 * (p.x * 0.63 + p.y * 0.23).sin() - d
}

impl Terrain {
    pub fn area(&self, p: Vec2) -> Area {
        self.relief.area(p)
    }
    /// Signed distance from the sea beach, independent of pools and rivers.
    pub fn ocean(&self, p: Vec2) -> f32 {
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
