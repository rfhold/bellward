//! Pieces of gas, light and hot air for the effects pass in `src/range/plumes.rs`.
//! Each is one card that the graphics card turns into a soft, lit mass.
use crate::draw::{Frame, flat};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// What a piece shows. The baked sheets come first, in the order of `SHEETS` in `plumes.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Show {
    /// A mass that goes off, rolls and turns to smoke, standing on the ground.
    Boom = 0,
    /// A torn piece of burning gas that flies along `x`.
    Gust = 2,
    /// A standing fire that licks along `y` without end.
    Lick = 4,
    /// Arcane: a driven jet, without end along `x`. It has fields of its own, see `jet_body`.
    Flow = 5,
    /// Arcane: a boiling ball, without end in time.
    Star = 6,
    /// Arcane: a ball that breaks open and leaves no smoke.
    Burst = 7,
    /// Arcane: a torn piece that flies along `x`.
    Shred = 9,
    /// Arcane: a piece of a wall that runs along `x`. Its front stands at 0.62 of the way out.
    Surge = 10,
    /// Electricity: one straight piece of a wire along `x`. `y` and `tint` lead to the joints before
    /// and after it, `age` and `worn` are its half widths, see `pieces` in `bolt.rs`.
    Bolt = 12,
    /// A line burnt into the ground, with the same fields. `lit` is its heat.
    Scar = 13,
    /// Healing: a mass of heavy glowing mist, without end in time. `lit` runs from green to gold.
    Balm = 14,
    /// A glowing streak along `x`.
    Spark = 16,
    /// Light without a body.
    Shine = 17,
    /// Arcane: a glowing drop along `x`.
    Drop = 18,
    /// Arcane: a jagged filament along `x`. `worn` bends it toward `y`.
    Arc = 19,
    /// Healing: a piece of a folded sheet with four free corners. `hollow` is how far the fourth lies off
    /// the plane of the others, see `sew` in `cloth.rs`.
    Cloth = 20,
    /// Hot air that bends the picture behind it.
    Shimmer = 32,
    /// A pressure wave that bends the picture along its edge.
    Shock = 33,
    /// Clear glass, whose large planes shift what lies behind them.
    Lens = 34,
    /// The front of a Push, `x` across it and `y` along its way.
    Gale = 35,
    /// Air that is drawn together to one place.
    Draw = 36,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Plume {
    pub at: Vec3,
    /// How far it bulges toward the camera, and how softly it ends at solid things.
    pub deep: f32,
    /// Half its width and half its height, as they lie in the world.
    pub x: Vec3,
    pub show: f32,
    pub y: Vec3,
    /// How far along the sheet, 0 to 1.
    pub age: f32,
    /// Multiplies the temperature. Also the brightness of sparks and shine.
    pub heat: f32,
    /// How much it hides.
    pub cover: f32,
    /// How far noise has eaten it from the edges, 0 to 1.
    pub worn: f32,
    pub seed: f32,
    /// Color of the smoke, or of light without a body.
    pub tint: Vec3,
    /// How much of its own firelight the smoke takes.
    pub lit: f32,
    /// The gas opens round this place as far as `open`, so that whoever stands there is seen.
    pub hollow: Vec3,
    pub open: f32,
}

// Six rows of four floats without gaps.
unsafe impl Zeroable for Plume {}
unsafe impl Pod for Plume {}

/// Smoke of burning wood and cloth.
pub(crate) const SMOKE: Vec3 = Vec3::new(0.150, 0.128, 0.112);

impl Plume {
    /// `variant` picks one of the baked runs, so that neighbours differ.
    pub(crate) fn new(show: Show, variant: usize, at: Vec3, x: Vec3, y: Vec3, age: f32) -> Self {
        let runs = if matches!(show, Show::Boom | Show::Gust | Show::Burst) {
            variant % 2
        } else {
            0
        };
        Self {
            at,
            deep: 0.6 * x.length().min(y.length()),
            x,
            show: f32::from(show as u8) + runs as f32,
            y,
            age: age.clamp(0., 1.),
            heat: 1.,
            cover: 1.,
            worn: 0.,
            seed: crate::draw::rand(variant),
            tint: SMOKE,
            lit: 1.,
            hollow: Vec3::ZERO,
            open: 0.,
        }
    }
    /// Pieces of a wire carry places in `y` and `tint`, not directions.
    pub(crate) fn wired(&self) -> bool {
        self.show == Show::Bolt as u8 as f32 || self.show == Show::Scar as u8 as f32
    }
    /// Cloth. What `show` has beyond the whole number says whose it is, see `share_silk`.
    pub(crate) fn woven(&self) -> bool {
        self.show.floor() == Show::Cloth as u8 as f32
    }
    pub fn bends(&self) -> bool {
        self.show >= Show::Shimmer as u8 as f32
    }
}

impl Frame {
    /// Adds a piece, if it can be seen at all.
    pub(crate) fn gas(&mut self, p: Plume) {
        let reach = p.x.length().max(p.y.length());
        if reach > 0.002 && p.cover > 0.004 && self.shows(flat(p.at), reach, p.at.y + reach) {
            self.plumes.push(p);
        }
    }
}
