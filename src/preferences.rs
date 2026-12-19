use crate::app::Session;
use bevy::{input::ButtonInput, prelude::*};
use std::{env, fs, path::PathBuf};

use KeyCode::*;

pub const SKILL_KEYS: [usize; 5] = [6, 7, 8, 15, 16];
pub const BELT_KEYS: [usize; 5] = [9, 10, 11, 17, 18];
pub const ACTIONS: [&str; 23] = [
    "North",
    "West",
    "South",
    "East",
    "Sprint",
    "Dodge",
    "Action I",
    "Action II",
    "Action III",
    "Draught",
    "Fire oil",
    "Storm flask",
    "Interact",
    "Ring bell",
    "Recall",
    "Action IV",
    "Action V",
    "Sky tonic",
    "Powder keg",
    "Jump / air jump",
    "Charge",
    "Fireball",
    "Sun lance",
];

const KEYS: &[KeyCode] = &[
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyL,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Digit0,
    ArrowUp,
    ArrowLeft,
    ArrowDown,
    ArrowRight,
    ShiftLeft,
    ControlLeft,
    Space,
    BracketLeft,
    BracketRight,
    Comma,
    Period,
    Semicolon,
    Slash,
    Minus,
    Equal,
    Backquote,
];

pub fn label(code: KeyCode) -> String {
    match code {
        ShiftLeft => "Shift".into(),
        ControlLeft => "Ctrl".into(),
        BracketLeft => "[".into(),
        BracketRight => "]".into(),
        Comma => ",".into(),
        Period => ".".into(),
        Slash => "/".into(),
        Semicolon => ";".into(),
        Minus => "-".into(),
        Equal => "=".into(),
        Backquote => "`".into(),
        _ => format!("{code:?}")
            .trim_start_matches("Key")
            .trim_start_matches("Digit")
            .trim_start_matches("Arrow")
            .into(),
    }
}

fn normalize(code: KeyCode) -> KeyCode {
    match code {
        ShiftRight => ShiftLeft,
        ControlRight => ControlLeft,
        _ => code,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Preferences {
    pub keys: [KeyCode; ACTIONS.len()],
    pub volume: f32,
    pub music: f32,
    pub shake: bool,
    pub sound_on: bool,
    pub damage: bool,
    pub best: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            keys: [
                KeyW,
                KeyA,
                KeyS,
                KeyD,
                ShiftLeft,
                KeyC,
                KeyQ,
                KeyE,
                KeyR,
                Digit1,
                Digit2,
                Digit3,
                KeyF,
                KeyB,
                KeyT,
                KeyX,
                KeyV,
                Digit4,
                Digit5,
                Space,
                ControlLeft,
                KeyG,
                KeyZ,
            ],
            volume: 0.72,
            music: 0.47,
            shake: true,
            sound_on: true,
            damage: false,
            best: 0,
        }
    }
}
impl Preferences {
    pub fn key(&self, i: usize) -> String {
        label(self.keys[i])
    }
    pub fn pressed(&self, buttons: &ButtonInput<KeyCode>, i: usize) -> bool {
        buttons.get_pressed().any(|&k| normalize(k) == self.keys[i])
    }
    pub fn hit(&self, buttons: &ButtonInput<KeyCode>, i: usize) -> bool {
        buttons
            .get_just_pressed()
            .any(|&k| normalize(k) == self.keys[i])
    }
    pub fn bind(&mut self, i: usize, code: KeyCode) -> bool {
        let key = normalize(code);
        if !KEYS.contains(&key) {
            return false;
        }
        if let Some(old) = self.keys.iter().position(|&k| k == key) {
            self.keys.swap(old, i);
        } else {
            self.keys[i] = key;
        }
        true
    }
    fn encode(&self) -> String {
        let keys = self.keys.map(label).join(" ");
        format!(
            "best {}\nvolume {}\nmusic {}\nsound {}\nshake {}\ndamage {}\nkeys {keys}\n",
            self.best, self.volume, self.music, self.sound_on, self.shake, self.damage
        )
    }
    fn read(text: &str) -> Self {
        let mut opts = Self::default();
        for line in text.lines() {
            let Some((name, val)) = line.split_once(' ') else {
                continue;
            };
            let gain = |x: f32| {
                val.parse()
                    .ok()
                    .filter(|v| (0. ..=1.).contains(v))
                    .unwrap_or(x)
            };
            match name {
                "best" => opts.best = val.parse().unwrap_or_default(),
                "volume" => opts.volume = gain(opts.volume),
                "music" => opts.music = gain(opts.music),
                "sound" => opts.sound_on = val != "false",
                "shake" => opts.shake = val != "false",
                "damage" => opts.damage = val != "false",
                "keys" => {
                    let keys: Option<Vec<_>> = val
                        .split_whitespace()
                        .map(|key| KEYS.iter().copied().find(|&k| label(k) == key))
                        .collect();
                    if let Some(keys) = keys
                        && (keys.len() == opts.keys.len() || matches!(keys.len(), 15 | 21))
                        && keys.iter().enumerate().all(|(i, k)| !keys[..i].contains(k))
                    {
                        for (i, key) in keys.into_iter().enumerate() {
                            opts.bind(i, key);
                        }
                    }
                }
                _ => (),
            }
        }
        opts
    }
    fn dir() -> Option<PathBuf> {
        let path = |k| env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        path("BELLWARD_HOME").or_else(|| {
            #[cfg(target_os = "windows")]
            let state = path("LOCALAPPDATA");
            #[cfg(not(target_os = "windows"))]
            let state =
                path("XDG_STATE_HOME").or_else(|| path("HOME").map(|h| h.join(".local/state")));
            state.map(|dir| dir.join("bellward"))
        })
    }
    pub fn load() -> Self {
        Self::dir()
            .and_then(|d| fs::read_to_string(d.join("profile.txt")).ok())
            .map(|text| Self::read(&text))
            .unwrap_or_default()
    }
    fn write(&self) -> std::io::Result<()> {
        let Some(dir) = Self::dir() else {
            return Ok(());
        };
        fs::create_dir_all(&dir)?;
        let temp = dir.join(format!("profile.{}.tmp", std::process::id()));
        fs::write(&temp, self.encode())?;
        fs::rename(temp, dir.join("profile.txt"))
    }
}

pub fn save(
    s: Res<Session>,
    mut last: Local<Option<Preferences>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut exit: MessageReader<AppExit>,
) {
    let current = last.get_or_insert_with(|| s.opts.clone());
    if current == &s.opts
        || (buttons.pressed(MouseButton::Left)
            && exit.read().next().is_none()
            && current.best == s.opts.best)
    {
        return;
    }
    if let Err(err) = s.opts.write() {
        warn!("Could not save Bellward profile: {err}");
    }
    current.clone_from(&s.opts);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_jump_dodge_and_custom_keys_survive_new_spell_bindings() {
        let previous = "keys W A S D Shift Space Q E R 1 2 3 F B T G V 4 5 C Ctrl";
        let opts = Preferences::read(previous);
        assert_eq!((opts.keys[5], opts.keys[19]), (Space, KeyC));
        assert_eq!(opts.keys[15], KeyG);
        assert_eq!(opts.keys[21], KeyX);
        assert_eq!(opts.keys[22], KeyZ);
        assert_eq!(Preferences::read(&opts.encode()), opts);
    }

    #[test]
    fn bindings_swap_and_survive_invalid_profiles() {
        let mut opts = Preferences {
            best: 11,
            volume: 0.46,
            ..default()
        };
        assert!(opts.bind(6, KeyW));
        assert_eq!(opts.keys[0], KeyQ);
        assert!(!opts.bind(0, KeyM));
        assert!(opts.bind(3, ArrowDown));
        assert_eq!(Preferences::read(&opts.encode()), opts);
        assert_eq!(
            Preferences::read("keys W W\nvolume NaN\nmusic inf"),
            Preferences::default()
        );
    }
}
