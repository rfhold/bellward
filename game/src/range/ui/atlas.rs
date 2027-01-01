//! Icon sheet, packed at startup from one 128 px PNG per icon.
//! Replace a file under assets/ui and rebuild to change that icon.
//! The sigils of the teleport circles are drawn here from their rows in assets/circles.txt.
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::sim::{
    items::{BELT, ITEMS, Kind, RUNES, fresh_uses},
    teleport::CIRCLES,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{Image, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::Vec2,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::sync::OnceLock;

const CELL: usize = 128;
const COLUMNS: usize = 16;
const MIPS: usize = 4;

macro_rules! art {
    ($folder:literal: $($name:literal)*) => {
        [$(($name, include_bytes!(concat!("../../../assets/ui/", $folder, "/", $name, ".png")) as &[u8])),*]
    };
}
/// Items in ID order, then the pages as they wear.
static ITEM_ART: [(&str, &[u8]); 318] = art!["items":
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
    "X01-worn1" "X01-worn2" "X01-worn3" "X02-worn1" "X02-worn2" "X02-worn3"
    "X03-worn1" "X03-worn2" "X03-worn3" "X04-worn1" "X04-worn2" "X04-worn3"
    "X05-worn1" "X05-worn2" "X05-worn3" "X06-worn1" "X06-worn2" "X06-worn3"
    "X07-worn1" "X07-worn2" "X07-worn3"];
static GLYPHS: [(&str, &[u8]); 12] = art!["glyphs":
    "burn" "frost" "push" "fallen" "wet" "boots" "stride" "bag" "help"
    "map-tree" "map-rock" "map-lantern"];
const COUNT: usize = ITEM_ART.len() + GLYPHS.len();
const WIDE: usize = CELL * COLUMNS;
fn tall() -> usize {
    CELL * (COUNT + CIRCLES.len()).div_ceil(COLUMNS)
}
/// How much of its picture a sigil fills, and the width of the dark line round it, in texels.
const SIGIL: f32 = 0.86;
const LINE: f32 = 7.;

/// A place on the icon sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon(u16);
impl Icon {
    pub fn item(index: ItemIndex) -> Self {
        static PLACES: OnceLock<Vec<Icon>> = OnceLock::new();
        let find = || ITEMS.iter().map(|i| Icon::named(i.id)).collect();
        PLACES.get_or_init(find)[usize::from(index)]
    }
    /// By item ID or glyph name.
    pub fn named(name: &str) -> Self {
        let i = (ITEM_ART.iter().chain(&GLYPHS)).position(|(n, _)| *n == name);
        Self(i.expect("unknown picture") as u16)
    }
    /// A page as worn as its uses say.
    pub fn page(item: ItemIndex, uses: u8) -> Self {
        let id = ITEMS[usize::from(item)].id;
        let fresh = fresh_uses(item);
        let worn = match uses {
            _ if uses >= fresh => return Self::item(item),
            0 | 1 => 3,
            _ if uses * 2 <= fresh => 2,
            _ => 1,
        };
        Self::named(&format!("{id}-worn{worn}"))
    }
    pub fn rune(base: usize) -> Self {
        Self::named(RUNES[base])
    }
    /// The sigil of a teleport circle in its color, by place in `CIRCLES`.
    pub fn sigil(circle: usize) -> Self {
        Self((COUNT + circle) as u16)
    }
    /// Shape shown in an empty equipment slot, by `Gear::worn` order.
    pub fn empty(slot: usize) -> Self {
        let kind = [
            Kind::Sword,
            Kind::Shield,
            Kind::Arrow,
            Kind::Helm,
            Kind::Cuirass,
            Kind::Greaves,
            Kind::Boots,
            Kind::Gloves,
            Kind::Cape,
            Kind::Ring,
            Kind::Necklace,
            Kind::Ring,
        ][slot];
        Self::item(ITEMS.iter().position(|i| i.kind == kind).unwrap() as ItemIndex)
    }
    /// Shape shown in an empty place of the tool belt.
    pub fn tool(place: usize) -> Self {
        let bronze = ITEMS.iter().position(|i| i.kind == BELT[place].1);
        Self::item(bronze.unwrap() as ItemIndex)
    }
    pub(super) fn uv(self) -> [f32; 4] {
        let i = usize::from(self.0);
        let (w, h) = (1. / COLUMNS as f32, CELL as f32 / tall() as f32);
        [(i % COLUMNS) as f32 * w, (i / COLUMNS) as f32 * h, w, h]
    }
}

/// How much of each texel the outlines cover, and how much the line round them does.
fn cut(sigil: &[Vec<Vec2>]) -> Vec<[f32; 2]> {
    const FINE: usize = 8;
    let mut out = vec![[0.; 2]; CELL * CELL];
    for outline in sigil {
        let p: Vec<_> = (outline.iter())
            .map(|p| (*p * SIGIL + 0.5) * CELL as f32)
            .collect();
        let sides = || (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()]));
        for row in 0..CELL * FINE {
            let y = (row as f32 + 0.5) / FINE as f32;
            let through = sides().filter(|(a, b)| (a.y > y) != (b.y > y));
            let mut ends: Vec<_> = through
                .map(|(a, b)| a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y))
                .collect();
            ends.sort_by(f32::total_cmp);
            for span in ends.chunks_exact(2) {
                for x in span[0] as usize..=span[1] as usize {
                    let part = span[1].min(x as f32 + 1.) - span[0].max(x as f32);
                    out[row / FINE * CELL + x][0] += part.max(0.) / FINE as f32;
                }
            }
        }
        for (a, b) in sides() {
            let (low, high) = (a.min(b) - LINE - 1., a.max(b) + LINE + 1.);
            for y in low.y.max(0.) as usize..(high.y as usize + 1).min(CELL) {
                for x in low.x.max(0.) as usize..(high.x as usize + 1).min(CELL) {
                    let q = Vec2::new(x as f32, y as f32) + 0.5;
                    let along = (q - a).dot(b - a) / a.distance_squared(b);
                    let far = q.distance(a.lerp(b, along.clamp(0., 1.)));
                    let dark = &mut out[y * CELL + x][1];
                    *dark = dark.max((LINE + 0.5 - far).clamp(0., 1.));
                }
            }
        }
    }
    out
}

/// Pack every icon into one texture with premultiplied color and small mips.
pub fn sheet() -> Image {
    let (w, h) = (WIDE, tall());
    let light: [f32; 256] = std::array::from_fn(|i| (i as f32 / 255.).powf(2.2));
    let dark: Vec<u8> = (0..=4095)
        .map(|i| ((i as f32 / 4095.).powf(1. / 2.2) * 255.).round() as u8)
        .collect();
    let mut level = vec![[0f32; 4]; w * h];
    for (n, (name, png)) in ITEM_ART.iter().chain(&GLYPHS).enumerate() {
        let art = crate::figures::png(png, true);
        assert_eq!(
            art.size().to_array(),
            [CELL as u32; 2],
            "{name} must be 128 px"
        );
        let data = art.data.as_ref().unwrap();
        let (x, y) = (n % COLUMNS * CELL, n / COLUMNS * CELL);
        for (i, p) in data.chunks_exact(4).enumerate() {
            let a = f32::from(p[3]) / 255.;
            let c = |k: usize| light[usize::from(p[k])] * a;
            level[(y + i / CELL) * w + x + i % CELL] = [c(0), c(1), c(2), a];
        }
    }
    for (n, circle) in (COUNT..).zip(CIRCLES.iter()) {
        let (x, y) = (n % COLUMNS * CELL, n / COLUMNS * CELL);
        let tone = |rgb: u32| [16, 8, 0].map(|k| light[(rgb >> k & 255) as usize]);
        let (own, ink) = (tone(circle.color), tone(super::page::INK));
        for (i, [cover, line]) in cut(&circle.sigil).into_iter().enumerate() {
            let a = f32::max(cover, line).min(1.);
            let c = |k: usize| own[k] * cover + ink[k] * (a - cover);
            level[(y + i / CELL) * w + x + i % CELL] = [c(0), c(1), c(2), a];
        }
    }
    let mut out = Vec::with_capacity(w * h * 16 / 3);
    let (mut w1, mut h1) = (w, h);
    for mip in 0..MIPS {
        if mip > 0 {
            let old = level;
            let wide = w1;
            (w1, h1) = (w1 / 2, h1 / 2);
            level = (0..w1 * h1)
                .map(|i| {
                    let (x, y) = (i % w1 * 2, i / w1 * 2);
                    let at = |dx, dy| old[(y + dy) * wide + x + dx];
                    let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                    std::array::from_fn(|k| four.iter().map(|p| p[k]).sum::<f32>() * 0.25)
                })
                .collect();
        }
        for p in &level {
            let c = |k: usize| dark[(p[k] * 4095.) as usize];
            out.extend([c(0), c(1), c(2), (p[3] * 255. + 0.5) as u8]);
        }
    }
    let size = |mip: u32| Extent3d {
        width: w as u32 >> mip,
        height: h as u32 >> mip,
        depth_or_array_layers: 1,
    };
    let base = vec![0; w * h * 4];
    let mut image = Image::new(
        size(0),
        TextureDimension::D2,
        base,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(out);
    image.texture_descriptor.mip_level_count = MIPS as u32;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

#[test]
fn every_item_and_element_has_its_own_picture() {
    let mut places: Vec<_> = (0..ITEMS.len())
        .map(|i| Icon::item(i as ItemIndex).0)
        .collect();
    places.dedup();
    assert_eq!(places.len(), ITEMS.len());
    assert!(places.is_sorted());
    for id in bellward_effects::sim::items::ALL_PAGES {
        let item = bellward_effects::sim::items::index(id).unwrap();
        let fresh = fresh_uses(item);
        let mut looks: Vec<_> = (1..=fresh).map(|n| Icon::page(item, n).0).collect();
        looks.dedup();
        assert_eq!(looks.len(), usize::from(fresh.min(4)), "{id}");
    }
    assert_eq!(RUNES.len(), crate::grounds::BASES.len());
    for (base, name) in crate::grounds::BASES.iter().enumerate() {
        let id = RUNES[base];
        Icon::rune(base);
        if let Some(item) = ITEMS.iter().find(|i| i.id == id) {
            assert!(item.name.contains(name), "{id} is not {name}");
        }
    }
    for slot in 0..bellward_effects::sim::Gear::default().worn.len() {
        Icon::empty(slot);
    }
    assert_eq!(sheet().size().to_array(), [WIDE as u32, tall() as u32]);
}
/// Outline, size and color, as on the stones.
#[test]
fn every_sigil_is_in_the_sheet() {
    let sheet = sheet();
    let data = sheet.data.as_ref().unwrap();
    let mut seen = vec![];
    for (i, circle) in CIRCLES.iter().enumerate() {
        let place = usize::from(Icon::sigil(i).0);
        let (x, y) = (place % COLUMNS * CELL, place / COLUMNS * CELL);
        let texel = |i: usize, j: usize| {
            let at = (y + j) * WIDE + x + i;
            [0, 1, 2, 3].map(|k| data[at * 4 + k])
        };
        // No neighbor bleeds into it.
        for n in 0..CELL {
            for (i, j) in [(n, 0), (n, CELL - 1), (0, n), (CELL - 1, n)] {
                assert_eq!(texel(i, j)[3], 0, "{}", circle.name);
            }
        }
        let area = |p: &Vec<Vec2>| {
            let turns = (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()]));
            turns.sum::<f32>().abs() / 2.
        };
        let whole: f32 = circle.sigil.iter().map(area).sum();
        let own = cut(&circle.sigil).iter().map(|t| t[0]).sum::<f32>();
        let hope = whole * (SIGIL * CELL as f32).powi(2);
        assert!((own - hope).abs() < 0.01 * hope, "{}", circle.name);
        let color = [16, 8, 0].map(|k| (circle.color >> k) as u8);
        let texels = (0..CELL * CELL).map(|n| texel(n % CELL, n / CELL));
        let own = |t: &[u8; 4]| t[3] == 255 && t.iter().zip(color).all(|(a, b)| a.abs_diff(b) < 3);
        let share = texels.filter(own).count() as f32 / hope;
        assert!(share > 0.8 && share < 1., "{} {share}", circle.name);
        seen.push(place);
    }
    seen.dedup();
    assert_eq!(seen.len(), CIRCLES.len());
    assert!(seen.iter().all(|p| *p >= COUNT));
}
