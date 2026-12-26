//! Icon sheet, packed at startup from one 128 px PNG per icon.
//! Replace a file under assets/ui and rebuild to change that icon.
use bellward_effects::sim::items::{BELT, ITEMS, Kind, RUNES, fresh_uses};
use bevy::{
    asset::RenderAssetUsages,
    image::{Image, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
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
static ITEM_ART: [(&str, &[u8]); 208] = art!["items":
    "A01" "A02" "A03" "A04" "A05" "B01" "B02" "B03" "B04" "B05" "C01" "C02" "C03"
    "D01" "D02" "D03" "D04" "D05" "E01" "E02" "E03" "E04" "F01" "F02" "F03"
    "G01" "G02" "G03" "G04" "H01" "H02" "H03" "H04" "H05" "I01" "I02"
    "I03" "I04" "I05" "I06" "I07" "I08" "I09" "I10" "I11" "I12" "I13" "I14" "I15" "I16"
    "I17" "I18" "I19" "I20" "I21" "I22" "I23" "I24" "I25" "I26" "I27" "I28" "I29" "I30"
    "J01" "J02" "J03" "J04" "J05" "J06" "J07" "K01" "K02" "K03" "K04" "K05" "K06" "K07"
    "L01" "L02" "L03" "L04" "L05" "L06" "L07" "M01" "M02" "M03" "M04" "M05"
    "N01" "N02" "N03" "O01" "O02" "O03" "O04"
    "P01" "P02" "P03" "P04" "P05" "P06" "P07" "P08" "Q01" "Q02" "Q03" "Q04" "Q05" "Q06" "Q07" "Q08"
    "R01" "R02" "R03" "R04" "R05" "R06" "R07" "R08" "S01" "S02" "S03" "S04" "S05" "T01" "T02" "T03"
    "U01" "U02" "U03" "U04" "U05" "U06" "V01" "V02" "V03" "V04" "V05" "V06" "V07" "V08"
    "W01" "W02" "W03" "W04" "W05"
    "X01" "X02" "X03" "X04" "X05" "X06"
    "Y01" "Y02" "Y03" "Y04" "Y05" "Y06" "Y07" "Y08" "Y09" "Y10" "Y11" "Y12" "Y13" "Y14" "Y15"
    "Z01" "Z02" "Z03" "Z04" "Z05" "Z06" "Z07" "Z08" "Z09" "Z10" "Z11" "Z12" "Z13"
    "Z14" "Z15" "Z16" "Z17" "Z18" "Z19" "Z20" "Z21"
    "X01-worn1" "X01-worn2" "X01-worn3" "X02-worn1" "X02-worn2" "X02-worn3"
    "X03-worn1" "X03-worn2" "X03-worn3" "X04-worn1" "X04-worn2" "X04-worn3"
    "X05-worn1" "X05-worn2" "X05-worn3" "X06-worn1" "X06-worn2" "X06-worn3"];
static GLYPHS: [(&str, &[u8]); 12] = art!["glyphs":
    "burn" "frost" "push" "fallen" "wet" "boots" "stride" "bag" "help"
    "map-tree" "map-rock" "map-lantern"];
const COUNT: usize = ITEM_ART.len() + GLYPHS.len();
const ROWS: usize = COUNT.div_ceil(COLUMNS);
const WIDE: usize = CELL * COLUMNS;
const TALL: usize = CELL * ROWS;

/// A place on the icon sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon(u16);
impl Icon {
    pub fn item(index: u8) -> Self {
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
    pub fn page(item: u8, uses: u8) -> Self {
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
        Self::item(ITEMS.iter().position(|i| i.kind == kind).unwrap() as u8)
    }
    /// Shape shown in an empty place of the tool belt.
    pub fn tool(place: usize) -> Self {
        let bronze = ITEMS.iter().position(|i| i.kind == BELT[place].1);
        Self::item(bronze.unwrap() as u8)
    }
    pub(super) fn uv(self) -> [f32; 4] {
        let i = usize::from(self.0);
        let (w, h) = (1. / COLUMNS as f32, CELL as f32 / TALL as f32);
        [(i % COLUMNS) as f32 * w, (i / COLUMNS) as f32 * h, w, h]
    }
}

/// Pack every icon into one texture with premultiplied color and small mips.
pub fn sheet() -> Image {
    let (w, h) = (WIDE, TALL);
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
    let mut places: Vec<_> = (0..ITEMS.len()).map(|i| Icon::item(i as u8).0).collect();
    places.dedup();
    assert_eq!(places.len(), ITEMS.len());
    assert!(places.is_sorted());
    for id in bellward_effects::sim::items::PAGES {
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
    assert_eq!(sheet().size().to_array(), [WIDE as u32, TALL as u32]);
}
