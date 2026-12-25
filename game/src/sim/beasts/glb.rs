//! Reads what a GLB file holds. The rules need the skeleton and the clips of an animal also where
//! neither the window nor the scripts are built, so this asks for no other library.
use glam::{Quat, Vec3};
use std::ops::Index;

#[derive(Debug)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
const NOTHING: Json = Json::Null;

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    fn peek(&mut self) -> u8 {
        while self.text[self.at].is_ascii_whitespace() {
            self.at += 1;
        }
        self.text[self.at]
    }
    fn next(&mut self) -> u8 {
        self.at += 1;
        self.text[self.at - 1]
    }
    /// Is there another entry? Steps over the comma or the closing mark.
    fn more(&mut self, first: bool, end: u8) -> bool {
        let c = self.peek();
        if c == end || c == b',' {
            self.at += 1;
        }
        c != end && (first || c == b',')
    }
    fn string(&mut self) -> String {
        assert_eq!(self.peek(), b'"');
        self.at += 1;
        let mut out = vec![];
        loop {
            match self.next() {
                b'"' => return String::from_utf8(out).unwrap(),
                b'\\' => match self.next() {
                    b'n' => out.push(b'\n'),
                    b't' => out.push(b'\t'),
                    c @ (b'"' | b'\\' | b'/') => out.push(c),
                    c => panic!("escape {}", c as char),
                },
                c => out.push(c),
            }
        }
    }
    fn value(&mut self) -> Json {
        match self.peek() {
            b'{' => {
                self.at += 1;
                let mut all = vec![];
                while self.more(all.is_empty(), b'}') {
                    let key = self.string();
                    assert_eq!(self.peek(), b':');
                    self.at += 1;
                    all.push((key, self.value()));
                }
                Json::Map(all)
            }
            b'[' => {
                self.at += 1;
                let mut all = vec![];
                while self.more(all.is_empty(), b']') {
                    all.push(self.value());
                }
                Json::List(all)
            }
            b'"' => Json::Text(self.string()),
            _ => {
                let from = self.at;
                while self.at < self.text.len() && !b",]} \n\r\t".contains(&self.text[self.at]) {
                    self.at += 1;
                }
                match std::str::from_utf8(&self.text[from..self.at]).unwrap() {
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    "null" => Json::Null,
                    word => Json::Number(word.parse().unwrap()),
                }
            }
        }
    }
}
impl Json {
    pub fn read(text: &[u8]) -> Self {
        Reader { text, at: 0 }.value()
    }
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(all) => all,
            _ => &[],
        }
    }
    pub fn number(&self) -> Option<f32> {
        match self {
            Json::Number(n) => Some(*n as f32),
            _ => None,
        }
    }
    pub fn count(&self) -> Option<usize> {
        self.number().map(|n| n as usize)
    }
    pub fn text(&self) -> &str {
        match self {
            Json::Text(t) => t,
            _ => "",
        }
    }
    pub fn vec3(&self) -> Option<Vec3> {
        let all: Option<Vec<f32>> = self.list().iter().map(Json::number).collect();
        <[f32; 3]>::try_from(all?).ok().map(Vec3::from)
    }
}
impl Index<&str> for Json {
    type Output = Json;
    fn index(&self, key: &str) -> &Json {
        match self {
            Json::Map(all) => all
                .iter()
                .find(|(k, _)| k == key)
                .map_or(&NOTHING, |(_, v)| v),
            _ => &NOTHING,
        }
    }
}
impl Index<usize> for Json {
    type Output = Json;
    fn index(&self, i: usize) -> &Json {
        self.list().get(i).unwrap_or(&NOTHING)
    }
}

pub struct Glb<'a> {
    pub json: Json,
    bin: &'a [u8],
}
impl<'a> Glb<'a> {
    pub fn open(data: &'a [u8]) -> Self {
        assert_eq!(&data[..4], b"glTF");
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        Self {
            json: Json::read(&data[20..20 + len]),
            bin: &data[28 + len..],
        }
    }
    /// The values of an accessor, each as wide as its type says.
    fn raw(&self, accessor: &Json) -> (&'a [u8], u32) {
        let a = &self.json["accessors"][accessor.count().unwrap()];
        let view = &self.json["bufferViews"][a["bufferView"].count().unwrap()];
        assert!(view["byteStride"].count().is_none());
        let from = a["byteOffset"].count().unwrap_or(0) + view["byteOffset"].count().unwrap_or(0);
        let wide = match a["type"].text() {
            "SCALAR" => 1,
            "VEC3" => 3,
            "VEC4" => 4,
            other => panic!("{other}"),
        };
        let kind = a["componentType"].count().unwrap() as u32;
        let size = if kind == 5123 { 2 } else { 4 };
        let len = a["count"].count().unwrap() * wide * size;
        (&self.bin[from..from + len], kind)
    }
    pub fn floats<const N: usize>(&self, accessor: &Json) -> Vec<[f32; N]> {
        let (bytes, kind) = self.raw(accessor);
        assert_eq!(kind, 5126);
        let all = bytes.chunks_exact(4 * N);
        all.map(|c| {
            std::array::from_fn(|i| f32::from_le_bytes(c[i * 4..][..4].try_into().unwrap()))
        })
        .collect()
    }
    pub fn vectors(&self, accessor: &Json) -> Vec<Vec3> {
        self.floats::<3>(accessor)
            .into_iter()
            .map(Vec3::from)
            .collect()
    }
    pub fn turns(&self, accessor: &Json) -> Vec<Quat> {
        let all = self.floats::<4>(accessor).into_iter();
        all.map(|q| Quat::from_array(q).normalize()).collect()
    }
    pub fn slots(&self, accessor: &Json) -> Vec<[u16; 4]> {
        let (bytes, kind) = self.raw(accessor);
        assert_eq!(kind, 5123);
        let all = bytes.chunks_exact(8);
        all.map(|c| std::array::from_fn(|i| u16::from_le_bytes([c[i * 2], c[i * 2 + 1]])))
            .collect()
    }
    pub fn indices(&self, accessor: &Json) -> Vec<u32> {
        let (bytes, kind) = self.raw(accessor);
        let size = if kind == 5123 { 2 } else { 4 };
        let all = bytes.chunks_exact(size);
        all.map(|c| c.iter().rev().fold(0, |n, b| n << 8 | u32::from(*b)))
            .collect()
    }
    /// Every painted piece of the file: a mesh of the scene, or a part of one.
    pub fn pieces(&self) -> impl Iterator<Item = &Json> {
        let meshes = self.json["meshes"].list().iter();
        meshes.flat_map(|m| m["primitives"].list())
    }
}
