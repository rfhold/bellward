//! Drawing primitives and the shared look: one palette, type scale and panel style.
use super::atlas::Icon;
use bevy::math::{Vec2, Vec3, Vec4};

pub const INK: u32 = 0x0e0b09;
pub const CREAM: u32 = 0xebe3d4;
pub const MUTED: u32 = 0xa9a094;
/// The one accent: whatever is selected.
pub const BRASS: u32 = 0xd6a552;
pub const GOOD: u32 = 0x9cc276;
pub const BAD: u32 = 0xe4785c;
pub const BLOOD: u32 = 0xa63a2c;
/// Panels, the cells on them, a cell under the mouse, and every hairline.
pub const COAL: u32 = 0x1b1816;
pub const CELL_TONE: u32 = 0x292522;
pub const LIFT: u32 = 0x3a342f;
pub const LINE: u32 = 0x554c43;
/// The tone of the circle around the party.
pub const PARTY: u32 = 0xb9dfe0;
/// The shape in an empty slot.
pub const GHOST: u32 = 0x4a433c;

/// Type size in page units, and whether it uses the serif face.
/// Only damage numbers are serif.
#[derive(Clone, Copy)]
pub struct Type(pub f32, pub bool);
pub const SMALL: Type = Type(13., false);
/// Only for numbers in the stamina bar, names under the stones and long names of keys.
pub const TINY: Type = Type(11., false);

const CELL: f32 = 80.;
const EM: f32 = 52.;
static ADVANCE: &[u8; 384] = include_bytes!("../../../assets/ui/letters.bin");

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn holds(self, p: Vec2) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
    pub fn middle(self) -> Vec2 {
        Vec2::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
    pub fn grow(self, by: f32) -> Self {
        Self::new(self.x - by, self.y - by, self.w + by * 2., self.h + by * 2.)
    }
}

#[derive(Clone, Copy)]
pub struct Dot {
    pub position: [f32; 3],
    pub color: [f32; 4],
    /// Texture or local coordinates, mode and one mode parameter.
    pub uv: [f32; 4],
    /// Half size, corner cut and border width of a box. For icons, flat shapes and
    /// triangles: the place in a round window and its radius, or zeros.
    pub shape: [f32; 4],
}
#[derive(Clone, Copy)]
enum Mode {
    Letter,
    Splat,
    Icon,
    Shade,
    Box,
    Mark,
    Rim,
    Sweep,
    Flat,
    Triangle,
}

const SQUARE: [Vec2; 4] = [
    Vec2::new(-1., -1.),
    Vec2::new(1., -1.),
    Vec2::new(1., 1.),
    Vec2::new(-1., 1.),
];
pub fn linear(rgb: u32) -> Vec3 {
    let c = Vec3::new(
        (rgb >> 16) as f32,
        ((rgb >> 8) & 255) as f32,
        (rgb & 255) as f32,
    ) / 255.;
    // Close to the sRGB curve over the whole range.
    c * (c * (c * 0.305_306 + 0.682_171_1) + 0.012_522_878)
}

pub struct Page {
    pub w: f32,
    pub h: f32,
    /// Physical pixels per unit, to keep small type on the pixel grid.
    pub scale: f32,
    pub dots: Vec<Dot>,
}
impl Page {
    /// Page size for a window shape. One unit is one pixel at 1280x720.
    pub fn size(ratio: f32) -> Vec2 {
        let h = (1232. / ratio).max(720.);
        Vec2::new(h * ratio, h)
    }
    #[cfg(test)]
    pub fn sized(w: f32, h: f32) -> Self {
        Self {
            w,
            h,
            scale: 1.,
            dots: vec![],
        }
    }
    fn quad(
        &mut self,
        r: Rect,
        uv: [f32; 4],
        rgb: u32,
        a: f32,
        mode: Mode,
        k: f32,
        shape: [f32; 4],
    ) {
        let color = linear(rgb).extend(a).to_array();
        for c in [
            Vec2::ZERO,
            Vec2::X,
            Vec2::ONE,
            Vec2::ONE,
            Vec2::Y,
            Vec2::ZERO,
        ] {
            self.dots.push(Dot {
                position: [
                    (r.x + r.w * c.x) * 2. / self.w - 1.,
                    1. - (r.y + r.h * c.y) * 2. / self.h,
                    0.5,
                ],
                color,
                uv: [
                    uv[0] + uv[2] * c.x,
                    uv[1] + uv[3] * c.y,
                    f32::from(mode as u8),
                    k,
                ],
                shape,
            });
        }
    }
    fn shape(&mut self, r: Rect, cut: f32, border: f32, rgb: u32, a: f32) {
        let half = [r.w * 0.5, r.h * 0.5];
        let g = r.grow(1.);
        let uv = [-half[0] - 1., -half[1] - 1., g.w, g.h];
        self.quad(
            g,
            uv,
            rgb,
            a,
            Mode::Box,
            0.,
            [half[0], half[1], cut, border],
        );
    }
    pub fn fill(&mut self, r: Rect, cut: f32, rgb: u32, a: f32) {
        self.shape(r, cut, 0., rgb, a);
    }
    pub fn edge(&mut self, r: Rect, cut: f32, width: f32, rgb: u32, a: f32) {
        self.shape(r, cut, width, rgb, a);
    }
    /// On the pixel grid, so a hairline stays one line.
    pub fn crisp(&self, r: Rect) -> Rect {
        let snap = |v: f32| (v * self.scale).round() / self.scale;
        let (x, y) = (snap(r.x), snap(r.y));
        Rect::new(x, y, snap(r.x + r.w) - x, snap(r.y + r.h) - y)
    }
    /// Flat charcoal, slightly see-through, in one hairline.
    pub fn panel(&mut self, r: Rect) {
        self.backed(r, 0.92);
    }
    /// A panel for text over the world. Bright things behind it stay out of the lines.
    pub fn sheet(&mut self, r: Rect) {
        self.backed(r, 0.985);
    }
    fn backed(&mut self, r: Rect, a: f32) {
        let r = self.crisp(r);
        self.fill(r, 0., COAL, a);
        self.edge(r, 0., 1., LINE, 1.);
    }
    /// The title line of a panel. Returns the baseline.
    pub fn title(&mut self, r: Rect, s: &str) -> f32 {
        let y = r.y + 15.5;
        self.text(r.x + 7., y, s, SMALL, CREAM);
        self.rule(r.x + 1., r.y + super::layout::TITLE - 1., r.w - 2.);
        y
    }
    pub fn rule(&mut self, x: f32, y: f32, w: f32) {
        let r = self.crisp(Rect::new(x, y, w, 1.));
        self.fill(r, 0., LINE, 0.6);
    }
    /// A cell on a panel. The gap to the next one is the divider.
    pub fn cell(&mut self, r: Rect, over: bool) {
        let r = self.crisp(r);
        self.fill(r, 0., if over { LIFT } else { CELL_TONE }, 1.);
    }
    /// A picture that fills its slot, in a hairline.
    pub fn slot(&mut self, r: Rect, icon: Option<Icon>, over: bool) {
        self.cell(r, over);
        let r = self.crisp(r);
        if let Some(icon) = icon {
            self.icon(icon, r.middle(), r.w, 1.);
        }
        self.edge(r, 0., 1., if over { MUTED } else { LINE }, 1.);
    }
    /// The brass line around whatever is selected.
    pub fn chosen(&mut self, r: Rect) {
        let r = self.crisp(r);
        self.edge(r, 0., 1.5, BRASS, 1.);
    }
    /// A flat bar on a dark ground.
    pub fn meter(&mut self, r: Rect, t: f32, rgb: u32) {
        let r = self.crisp(r);
        self.fill(r, 0., INK, 0.9);
        let w = r.w * t.clamp(0., 1.);
        if w > 0.3 {
            self.fill(Rect { w, ..r }, 0., rgb, 1.);
        }
    }
    /// The dark part of a slot that is still recovering, 1 at the start.
    pub fn sweep(&mut self, r: Rect, left: f32) {
        self.quad(
            r.grow(-1.),
            [-1., -1., 2., 2.],
            0,
            1.,
            Mode::Sweep,
            left,
            [0.; 4],
        );
    }
    pub fn rim(&mut self, at: Vec2, radius: f32, width: f32) {
        let b = Rect::new(at.x, at.y, 0., 0.).grow(radius + 1.);
        let uv = [-radius - 1., -radius - 1., b.w, b.h];
        self.quad(b, uv, LINE, 1., Mode::Rim, 0., [radius, width, 0., 0.]);
    }
    pub fn disc(&mut self, at: Vec2, radius: f32, rgb: u32, a: f32) {
        let b = Rect::new(at.x, at.y, 0., 0.).grow(radius + 1.);
        let uv = [-radius - 1., -radius - 1., b.w, b.h];
        self.quad(b, uv, rgb, a, Mode::Rim, 0., [radius, radius * 2., 0., 0.]);
    }
    /// One corner of a plain triangle. Call it three times.
    pub fn flat(&mut self, at: Vec2, color: Vec3, a: f32) {
        self.dots.push(Dot {
            position: [at.x * 2. / self.w - 1., 1. - at.y * 2. / self.h, 0.5],
            color: color.extend(a).to_array(),
            uv: [0., 0., f32::from(Mode::Flat as u8), 0.],
            shape: [0.; 4],
        });
    }
    pub fn line(&mut self, from: Vec2, to: Vec2, width: f32, rgb: u32) {
        let side = (to - from).normalize_or_zero().perp();
        let soft = 0.5 / self.scale;
        let cuts = [
            (-width * 0.5 - soft, 0.),
            (-width * 0.5 + soft, 1.),
            (width * 0.5 - soft, 1.),
            (width * 0.5 + soft, 0.),
        ];
        for k in 0..3 {
            let [(p, a), (q, b)] = [cuts[k], cuts[k + 1]];
            for (at, out, a) in [
                (from, p, a),
                (from, q, b),
                (to, q, b),
                (to, q, b),
                (to, p, a),
                (from, p, a),
            ] {
                self.flat(at + side * out, linear(rgb), a);
            }
        }
    }
    /// A slim triangle that points along `dir`, `size` wide and long.
    pub fn triangle(&mut self, at: Vec2, dir: Vec2, size: Vec2, rgb: u32) {
        let side = -dir.perp();
        let color = linear(rgb).extend(1.).to_array();
        for i in [0, 1, 2, 2, 3, 0] {
            // Room for the soft edge. The base is a third of the length behind `at`.
            let c = SQUARE[i] * (1. + 3. / size);
            let p = at + (side * -c.x * size.x - dir * (c.y - 0.33) * size.y) * 0.5;
            self.dots.push(Dot {
                position: [p.x * 2. / self.w - 1., 1. - p.y * 2. / self.h, 0.5],
                color,
                uv: [c.x, c.y, f32::from(Mode::Triangle as u8), size.x / size.y],
                shape: [0.; 4],
            });
        }
    }
    /// Cut everything drawn since `first` to a circle. For icons, flat shapes and triangles.
    pub fn cut(&mut self, first: usize, at: Vec2, radius: f32) {
        for d in &mut self.dots[first..] {
            let [x, y, _] = d.position;
            let p = Vec2::new((x + 1.) * self.w, (1. - y) * self.h) * 0.5 - at;
            d.shape = [p.x, p.y, radius, 0.];
        }
    }
    pub fn width(s: &str, t: Type) -> f32 {
        s.chars().map(|c| advance(c, t)).sum()
    }
    fn run(&mut self, x: f32, y: f32, s: &str, t: Type, rgb: u32, a: f32, thick: f32) {
        let k = t.0 / EM;
        let snap = |v: f32| (v * self.scale).round() / self.scale;
        let (mut pen, y) = (snap(x), snap(y));
        for c in s.chars() {
            if c != ' ' {
                let n = glyph(c, t.1);
                let at = Rect::new(pen - 10. * k, y - 58. * k, CELL * k, CELL * k);
                let uv = [
                    (n % 16) as f32 / 16.,
                    (n / 16) as f32 / 12.,
                    1. / 16.,
                    1. / 12.,
                ];
                self.quad(at, uv, rgb, a, Mode::Letter, thick, [0.; 4]);
            }
            pen += advance(c, t);
        }
    }
    /// Left aligned text on the baseline `y`. Returns the end.
    pub fn text(&mut self, x: f32, y: f32, s: &str, t: Type, rgb: u32) -> f32 {
        self.run(x, y, s, t, rgb, 1., 0.);
        x + Self::width(s, t)
    }
    pub fn mid(&mut self, x: f32, y: f32, s: &str, t: Type, rgb: u32) {
        self.text(x - Self::width(s, t) * 0.5, y, s, t, rgb);
    }
    pub fn right(&mut self, x: f32, y: f32, s: &str, t: Type, rgb: u32) {
        self.text(x - Self::width(s, t), y, s, t, rgb);
    }
    /// Text with a dark rim, for use over the world and over icons.
    pub fn rim_text(&mut self, x: f32, y: f32, s: &str, t: Type, rgb: u32) -> f32 {
        self.run(x, y, s, t, INK, 0.95, 4.);
        self.text(x, y, s, t, rgb)
    }
    pub fn rimmed(&mut self, x: f32, y: f32, s: &str, t: Type, rgb: u32) {
        self.rim_text(x - Self::width(s, t) * 0.5, y, s, t, rgb);
    }
    /// Text broken to a width.
    pub fn lines(w: f32, s: &str, t: Type) -> Vec<String> {
        let mut all = vec![];
        let mut line = String::new();
        for word in s.split(' ') {
            if !line.is_empty() && Self::width(&line, t) + Self::width(word, t) + 4. > w {
                all.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        all.push(line);
        all
    }
    pub fn icon(&mut self, i: Icon, at: Vec2, size: f32, a: f32) {
        let r = Rect::new(at.x - size * 0.5, at.y - size * 0.5, size, size);
        self.quad(r, i.uv(), 0xffffff, a, Mode::Icon, 0., [0.; 4]);
    }
    /// An icon much smaller than its picture, with more of its detail.
    pub fn sharp(&mut self, i: Icon, at: Vec2, size: f32, light: f32) {
        let r = Rect::new(at.x - size * 0.5, at.y - size * 0.5, size, size);
        self.quad(r, i.uv(), 0xffffff, 1., Mode::Icon, light, [0.; 4]);
    }
    /// Only the outline of an icon, filled with one color.
    pub fn shade(&mut self, i: Icon, at: Vec2, size: f32, rgb: u32, a: f32) {
        let r = Rect::new(at.x - size * 0.5, at.y - size * 0.5, size, size);
        self.quad(r, i.uv(), rgb, a, Mode::Shade, 0., [0.; 4]);
    }
    pub fn key_width(s: &str) -> f32 {
        (Self::width(s, SMALL) + 8.).max(17.)
    }
    /// A keycap. `x` is its left edge and `y` its middle. Returns the right edge.
    pub fn key(&mut self, x: f32, y: f32, s: &str) -> f32 {
        let w = Self::key_width(s);
        let r = self.crisp(Rect::new(x, y - 8.5, w, 17.));
        self.fill(r, 0., LIFT, 1.);
        self.mid(x + w * 0.5, y + 4.5, s, SMALL, CREAM);
        x + w
    }
    /// The key of an act before its text, if it has one. Returns where the text begins.
    pub fn cap(&mut self, x: f32, y: f32, key: &Option<String>) -> f32 {
        (key.as_ref()).map_or(x + 1., |key| self.key(x, y, key) + 6.)
    }
    /// The width that `cap` takes.
    pub fn cap_width(key: &Option<String>) -> f32 {
        (key.as_ref()).map_or(1., |key| Self::key_width(key) + 7.)
    }
    /// The small type, or the tiny one if the text is wider than this.
    pub fn fit(s: &str, w: f32) -> Type {
        if Self::width(s, SMALL) <= w {
            SMALL
        } else {
            TINY
        }
    }
    /// The letters drawn so far, without the spaces.
    #[cfg(test)]
    pub fn letters(&self) -> String {
        let all = self.dots.iter().filter(|d| d.uv[2] == 0.);
        let each = all
            .step_by(6)
            .map(|d| (d.uv[0] * 16. + d.uv[1] * 192.).round() as u8);
        each.map(|n| char::from(n % 96 + 32)).collect()
    }
    /// Triangle up for better, down for worse, a bar for the same.
    pub fn verdict(&mut self, at: Vec2, order: std::cmp::Ordering) {
        use std::cmp::Ordering::*;
        let (k, rgb) = match order {
            Greater => (1., GOOD),
            Less => (-1., BAD),
            Equal => (0., MUTED),
        };
        let r = Rect::new(at.x - 5.5, at.y - 5.5, 11., 11.);
        self.quad(r, [-1., -1., 2., 2.], rgb, 1., Mode::Mark, k, [0.; 4]);
    }
    /// A brushed dark mark behind a damage number.
    pub fn splat(&mut self, at: Vec2, amount: &str, scale: f32, fade: f32, seed: f32) {
        let span = Vec2::new(23. + amount.len() as f32 * 7.5, 18.) * scale;
        let r = Rect::new(at.x - span.x, at.y - span.y, span.x * 2., span.y * 2.);
        self.quad(
            r,
            [0., 0., 1., 1.],
            0xffffff,
            fade,
            Mode::Splat,
            seed,
            [0.; 4],
        );
        let t = Type(20. * scale, true);
        let x = at.x - Self::width(amount, t) * 0.5;
        self.run(x, at.y + 7. * scale, amount, t, INK, fade, 3.);
        self.run(x, at.y + 7. * scale, amount, t, CREAM, fade, 0.);
    }
    /// Fade everything drawn since `first`.
    pub fn fade(&mut self, first: usize, by: f32) {
        for d in &mut self.dots[first..] {
            d.color[3] *= by;
        }
    }
}
fn glyph(c: char, serif: bool) -> usize {
    let n = match c {
        '\u{d7}' => 95,
        _ => (c as usize).clamp(32, 126) - 32,
    };
    n + if serif { 96 } else { 0 }
}
fn advance(c: char, t: Type) -> f32 {
    let i = glyph(c, t.1) * 2;
    f32::from(u16::from_le_bytes([ADVANCE[i], ADVANCE[i + 1]])) / 64. * t.0 / EM
}
pub fn project(rows: &bellward_effects::Rows, size: Vec2, p: Vec3) -> Vec2 {
    let row = |i: usize| Vec4::from_array(rows[i]).dot(p.extend(1.));
    Vec2::new((1. + row(0)) * size.x * 0.5, (1. - row(1)) * size.y * 0.5)
}
