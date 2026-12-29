//! What the player can do, and the one or two keys for each of it. Input asks this table, and
//! every text on the screen takes the names of keys from it. Esc and the wheel are not in it.
use bellward_effects::sim::Button;
use bevy::prelude::{ButtonInput, KeyCode, KeyCode::*, MouseButton};
use serde_json::{Map, Value};

/// A key, or a button of the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Key(KeyCode),
    Mouse(MouseButton),
}
/// Every key that can be chosen, with its name and a shorter one for small places. The names are
/// those of an American keyboard. Files use the names of the variants.
const NAMES: [(KeyCode, &str, &str); 104] = [
    (KeyA, "A", ""),
    (KeyB, "B", ""),
    (KeyC, "C", ""),
    (KeyD, "D", ""),
    (KeyE, "E", ""),
    (KeyF, "F", ""),
    (KeyG, "G", ""),
    (KeyH, "H", ""),
    (KeyI, "I", ""),
    (KeyJ, "J", ""),
    (KeyK, "K", ""),
    (KeyL, "L", ""),
    (KeyM, "M", ""),
    (KeyN, "N", ""),
    (KeyO, "O", ""),
    (KeyP, "P", ""),
    (KeyQ, "Q", ""),
    (KeyR, "R", ""),
    (KeyS, "S", ""),
    (KeyT, "T", ""),
    (KeyU, "U", ""),
    (KeyV, "V", ""),
    (KeyW, "W", ""),
    (KeyX, "X", ""),
    (KeyY, "Y", ""),
    (KeyZ, "Z", ""),
    (Digit1, "1", ""),
    (Digit2, "2", ""),
    (Digit3, "3", ""),
    (Digit4, "4", ""),
    (Digit5, "5", ""),
    (Digit6, "6", ""),
    (Digit7, "7", ""),
    (Digit8, "8", ""),
    (Digit9, "9", ""),
    (Digit0, "0", ""),
    (F1, "F1", ""),
    (F2, "F2", ""),
    (F3, "F3", ""),
    (F4, "F4", ""),
    (F5, "F5", ""),
    (F6, "F6", ""),
    (F7, "F7", ""),
    (F8, "F8", ""),
    (F9, "F9", ""),
    (F10, "F10", ""),
    (F11, "F11", ""),
    (F12, "F12", ""),
    (Backquote, "`", ""),
    (Minus, "-", ""),
    (Equal, "=", ""),
    (BracketLeft, "[", ""),
    (BracketRight, "]", ""),
    (Backslash, "\\", ""),
    (IntlBackslash, "<", ""),
    (Semicolon, ";", ""),
    (Quote, "'", ""),
    (Comma, ",", ""),
    (Period, ".", ""),
    (Slash, "/", ""),
    (Space, "Space", ""),
    (Enter, "Enter", ""),
    (Tab, "Tab", ""),
    (Backspace, "Backspace", "Bksp"),
    (ShiftLeft, "Left Shift", "L Shift"),
    (ShiftRight, "Right Shift", "R Shift"),
    (ControlLeft, "Left Ctrl", "L Ctrl"),
    (ControlRight, "Right Ctrl", "R Ctrl"),
    (AltLeft, "Left Alt", "L Alt"),
    (AltRight, "Right Alt", "R Alt"),
    (CapsLock, "Caps Lock", "Caps"),
    (ArrowUp, "Arrow up", "Arr up"),
    (ArrowDown, "Arrow down", "Arr dn"),
    (ArrowLeft, "Arrow left", "Arr left"),
    (ArrowRight, "Arrow right", "Arr rt"),
    (Insert, "Insert", "Ins"),
    (Delete, "Delete", "Del"),
    (Home, "Home", ""),
    (End, "End", ""),
    (PageUp, "Page Up", "PgUp"),
    (PageDown, "Page Down", "PgDn"),
    (PrintScreen, "Print Screen", "PrtSc"),
    (ScrollLock, "Scroll Lock", "ScrLk"),
    (Pause, "Pause", ""),
    (ContextMenu, "Menu", ""),
    (NumLock, "Num Lock", "NumLk"),
    (Numpad0, "Num 0", ""),
    (Numpad1, "Num 1", ""),
    (Numpad2, "Num 2", ""),
    (Numpad3, "Num 3", ""),
    (Numpad4, "Num 4", ""),
    (Numpad5, "Num 5", ""),
    (Numpad6, "Num 6", ""),
    (Numpad7, "Num 7", ""),
    (Numpad8, "Num 8", ""),
    (Numpad9, "Num 9", ""),
    (NumpadAdd, "Num +", ""),
    (NumpadSubtract, "Num -", ""),
    (NumpadMultiply, "Num *", ""),
    (NumpadDivide, "Num /", ""),
    (NumpadDecimal, "Num .", ""),
    (NumpadEnter, "Num Enter", "N Ent"),
    (F13, "F13", ""),
    (F14, "F14", ""),
];
const BUTTONS: [(MouseButton, &str, &str, &str); 5] = [
    (MouseButton::Left, "MouseLeft", "Left", ""),
    (MouseButton::Right, "MouseRight", "Right", ""),
    (MouseButton::Middle, "MouseMiddle", "Middle", ""),
    (MouseButton::Back, "MouseBack", "Mouse back", "M back"),
    (
        MouseButton::Forward,
        "MouseForward",
        "Mouse forward",
        "M fwd",
    ),
];
impl Press {
    /// Its name and the shorter one.
    fn names(self) -> [String; 2] {
        let (name, short) = match self {
            Self::Key(k) => (NAMES.iter().find(|n| n.0 == k)).map_or(("?", ""), |n| (n.1, n.2)),
            Self::Mouse(MouseButton::Other(n)) => return [format!("Mouse {n}"), format!("M {n}")],
            Self::Mouse(b) => (BUTTONS.iter().find(|n| n.0 == b)).map_or(("?", ""), |n| (n.2, n.3)),
        };
        [name, if short.is_empty() { name } else { short }].map(Into::into)
    }
    /// The way an arrow key points. Its cell shows an arrow, like the key.
    pub fn arrow(self) -> Option<bevy::math::Vec2> {
        use bevy::math::Vec2;
        match self {
            Self::Key(ArrowUp) => Some(Vec2::NEG_Y),
            Self::Key(ArrowDown) => Some(Vec2::Y),
            Self::Key(ArrowLeft) => Some(Vec2::NEG_X),
            Self::Key(ArrowRight) => Some(Vec2::X),
            _ => None,
        }
    }
    pub fn name(self) -> String {
        let [name, _] = self.names();
        name
    }
    pub fn short(self) -> String {
        let [_, short] = self.names();
        short
    }
    fn write(self) -> String {
        match self {
            Self::Key(k) => format!("{k:?}"),
            Self::Mouse(MouseButton::Other(n)) => format!("Mouse{n}"),
            Self::Mouse(b) => format!("Mouse{b:?}"),
        }
    }
    fn read(name: &str) -> Option<Self> {
        let key = NAMES.iter().find(|n| format!("{:?}", n.0) == name);
        let button = || BUTTONS.iter().find(|n| n.1 == name);
        let other = || {
            Some(MouseButton::Other(
                name.strip_prefix("Mouse")?.parse().ok()?,
            ))
        };
        key.map(|n| Self::Key(n.0))
            .or_else(|| button().map(|n| Self::Mouse(n.0)))
            .or_else(|| other().map(Self::Mouse))
    }
    fn down(self, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> bool {
        match self {
            Self::Key(k) => keys.pressed(k),
            Self::Mouse(b) => mouse.pressed(b),
        }
    }
    fn new(self, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> bool {
        match self {
            Self::Key(k) => keys.just_pressed(k),
            Self::Mouse(b) => mouse.just_pressed(b),
        }
    }
}
/// What was pressed in this frame, if the table can hold it.
pub fn pressed(keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> Option<Press> {
    let key = NAMES.iter().find(|n| keys.just_pressed(n.0));
    let button = mouse.get_just_pressed().next().copied();
    key.map(|n| Press::Key(n.0))
        .or_else(|| button.map(Press::Mouse))
}

/// In the order of the page Keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Up,
    Left,
    Down,
    Right,
    Cursor,
    Sprint,
    Roll,
    TurnLeft,
    TurnRight,
    One,
    Two,
    Three,
    Four,
    Five,
    First,
    Second,
    Third,
    Own,
    Clear,
    Ring,
    Ring2,
    Use,
    Drop,
    Drink,
    Trade,
    Talk,
    Invite,
    Friend,
    Pack,
    Worn,
    Skills,
    Elements,
    Keys,
    Help,
    Again,
    Human,
    Drill,
    Hide,
    Balance,
    Possess,
    Wisp,
    Lasso,
    Mount,
}
/// Up, left, down and right, as W A S D are read.
pub const WALK: [Act; 4] = [Act::Up, Act::Left, Act::Down, Act::Right];
pub const ELEMENTS: [Act; 5] = [Act::One, Act::Two, Act::Three, Act::Four, Act::Five];
/// They cast the three spells of the queued element.
pub const CASTS: [Act; 3] = [Act::First, Act::Second, Act::Third];
/// What the same keys are for whoever leads a mob.
pub const LEADS: [(Act, Button); 6] = [
    (Act::First, Button::Left),
    (Act::Second, Button::Right),
    (Act::Third, Button::Space),
    (Act::One, Button::One),
    (Act::Two, Button::Two),
    (Act::Three, Button::Three),
];

pub struct Row {
    pub act: Act,
    /// Its name in the file.
    file: &'static str,
    /// Its name on the page Keys, and what the tooltip says there.
    pub name: &'static str,
    pub about: [&'static str; 2],
    keys: Places,
}
type Places = [Option<Press>; 2];
const fn row(
    act: Act,
    file: &'static str,
    name: &'static str,
    about: [&'static str; 2],
    keys: Places,
) -> Row {
    Row {
        act,
        file,
        name,
        about,
        keys,
    }
}
const NONE: Places = [None; 2];
const fn one(k: KeyCode) -> Places {
    [Some(Press::Key(k)), None]
}
const fn two(a: KeyCode, b: KeyCode) -> Places {
    [Some(Press::Key(a)), Some(Press::Key(b))]
}
const fn click(b: MouseButton) -> Places {
    [Some(Press::Mouse(b)), None]
}
pub const COUNT: usize = 43;
/// Every act, in the order of `Act`, with the keys that it has at first.
pub static ACTS: [Row; COUNT] = [
    row(Act::Up, "up", "Up", ["Walk up", ""], one(KeyW)),
    row(Act::Left, "left", "Left", ["Walk left", ""], one(KeyA)),
    row(Act::Down, "down", "Down", ["Walk down", ""], one(KeyS)),
    row(Act::Right, "right", "Right", ["Walk right", ""], one(KeyD)),
    row(
        Act::Cursor,
        "to_cursor",
        "To the cursor",
        [
            "Walk to the cursor",
            "Tap: you go there and find the way. Hold: you follow the cursor.",
        ],
        [
            Some(Press::Key(KeyV)),
            Some(Press::Mouse(MouseButton::Back)),
        ],
    ),
    row(
        Act::Sprint,
        "sprint",
        "Sprint, dash",
        ["Sprint", "Tap it to dash a short way."],
        two(ShiftLeft, ShiftRight),
    ),
    row(
        Act::Roll,
        "roll",
        "Roll",
        ["Roll", ""],
        two(ControlLeft, ControlRight),
    ),
    row(
        Act::TurnLeft,
        "view_left",
        "View left",
        ["Turn the view left", ""],
        two(KeyZ, ArrowLeft),
    ),
    row(
        Act::TurnRight,
        "view_right",
        "View right",
        ["Turn the view right", ""],
        two(KeyE, ArrowRight),
    ),
    row(
        Act::One,
        "element_1",
        "Element 1",
        ["Queue the first element", QUEUE],
        one(Digit1),
    ),
    row(
        Act::Two,
        "element_2",
        "Element 2",
        ["Queue the second element", QUEUE],
        one(Digit2),
    ),
    row(
        Act::Three,
        "element_3",
        "Element 3",
        ["Queue the third element", QUEUE],
        one(Digit3),
    ),
    row(
        Act::Four,
        "element_4",
        "Element 4",
        ["Queue the fourth element", QUEUE],
        one(Digit4),
    ),
    row(
        Act::Five,
        "element_5",
        "Element 5",
        ["Queue the fifth element", QUEUE],
        one(Digit5),
    ),
    row(
        Act::First,
        "spell_1",
        "Spell 1, main",
        [
            "Spell 1 or main hand",
            "The first spell of the queued element. With none queued, what your main hand holds.",
        ],
        click(MouseButton::Left),
    ),
    row(
        Act::Second,
        "spell_2",
        "Spell 2, off",
        [
            "Spell 2 or off hand",
            "The second spell of the queued element. With none queued, what your off hand holds.",
        ],
        click(MouseButton::Right),
    ),
    row(
        Act::Third,
        "spell_3",
        "Spell 3",
        [
            "Spell 3",
            "The third spell of the queued element. Most need a page.",
        ],
        one(Space),
    ),
    row(
        Act::Own,
        "on_yourself",
        "On yourself",
        ["Cast on yourself", "With the queued element."],
        click(MouseButton::Middle),
    ),
    row(
        Act::Clear,
        "clear",
        "Clear queue",
        ["Clear the queue", ""],
        one(Backspace),
    ),
    row(
        Act::Ring,
        "ring_1",
        "First ring",
        ["Use the first ring", ""],
        one(KeyX),
    ),
    row(
        Act::Ring2,
        "ring_2",
        "Second ring",
        ["Use the second ring", ""],
        one(KeyC),
    ),
    row(
        Act::Use,
        "use",
        "Take, work",
        [
            "Take, open a station",
            "Hold it to gather, or to rise as a ghost.",
        ],
        one(KeyF),
    ),
    row(
        Act::Drop,
        "drop",
        "Drop",
        ["Drop the held item", ""],
        one(KeyG),
    ),
    row(
        Act::Drink,
        "drink",
        "Drink",
        ["Drink a potion", ""],
        one(KeyQ),
    ),
    row(
        Act::Trade,
        "trade",
        "Trade, chest",
        [
            "Trade within 4 m",
            "Use your personal chest where one stands.",
        ],
        one(KeyT),
    ),
    row(Act::Talk, "talk", "Talk", ["Talk", ""], one(Enter)),
    row(
        Act::Invite,
        "invite",
        "Invite, leave",
        [
            "Invite into the party",
            "With the cursor on somebody. Hold it over nobody to leave the party.",
        ],
        one(KeyP),
    ),
    row(
        Act::Friend,
        "friend",
        "Friend",
        ["Friend, or not", "With the cursor on somebody."],
        one(KeyB),
    ),
    row(Act::Pack, "pack", "Pack", ["Open the pack", ""], one(KeyI)),
    row(Act::Worn, "worn", "Worn", ["Open what you wear", ""], NONE),
    row(
        Act::Skills,
        "skills",
        "Skills",
        ["Open the skills", ""],
        NONE,
    ),
    row(
        Act::Elements,
        "elements",
        "Elements",
        ["Open the elements", ""],
        one(Tab),
    ),
    row(Act::Keys, "keys", "Keys", ["Open the keys", ""], NONE),
    row(Act::Help, "help", "Help", ["Open the help", ""], one(KeyH)),
    row(
        Act::Again,
        "again",
        "Start again",
        ["Start again", "Not in a saved world."],
        one(KeyR),
    ),
    row(
        Act::Human,
        "human",
        "Next human",
        ["Change your human", "Not in a saved world."],
        one(KeyK),
    ),
    row(
        Act::Drill,
        "drill",
        "Next drill",
        ["Change the drill", "Not in a saved world."],
        one(KeyJ),
    ),
    row(
        Act::Hide,
        "hide",
        "Hide display",
        ["Hide the display", ""],
        one(F1),
    ),
    row(
        Act::Balance,
        "balance",
        "Read balance",
        ["Read balance.txt again", ""],
        one(F5),
    ),
    row(
        Act::Possess,
        "possess",
        "Possess",
        [
            "Use the Possession tablet",
            "Point at a character. Press again to return.",
        ],
        one(KeyO),
    ),
    row(
        Act::Wisp,
        "wisp",
        "Wisp",
        [
            "Use the Wisp lantern",
            "Fly through walls. Press again to land.",
        ],
        one(KeyU),
    ),
    row(
        Act::Lasso,
        "lasso",
        "Lasso",
        [
            "Point at a wild mount and hold",
            "Keep holding against the pull.",
        ],
        one(KeyN),
    ),
    row(
        Act::Mount,
        "mount",
        "Mount",
        [
            "Ride, whistle, care or unload",
            "Press again while riding to get off.",
        ],
        one(KeyM),
    ),
];
const QUEUE: &str = "Again for up to 3 runes. The tab Elements says which it is.";
/// The groups on the page Keys and how many acts each has.
pub const GROUPS: [(&str, usize); 6] = [
    ("Walk", 9),
    ("Fight", 12),
    ("Hands", 3),
    ("People", 4),
    ("Tabs", 6),
    ("Game", 9),
];

/// The key that a row of the file puts there, or that there is none. Nothing if it says nothing
/// that is known.
fn given(row: Option<&Value>, place: usize) -> Option<Option<Press>> {
    match row?.get(place)? {
        Value::Null => Some(None),
        Value::String(name) => Press::read(name).map(Some),
        _ => None,
    }
}

/// The keys of every act. No key is in two places.
#[derive(Clone, Debug, PartialEq)]
pub struct Table([Places; COUNT]);
impl Default for Table {
    fn default() -> Self {
        Self(std::array::from_fn(|i| ACTS[i].keys))
    }
}
impl Table {
    pub fn of(&self, act: Act) -> Places {
        self.0[act as usize]
    }
    /// Put a key into a cell. If another cell has it, the two trade places.
    pub fn set(&mut self, act: Act, place: usize, new: Press) {
        let old = self.0[act as usize][place];
        if let Some(cell) = self.0.iter_mut().flatten().find(|c| **c == Some(new)) {
            *cell = old;
        }
        self.0[act as usize][place] = Some(new);
    }
    pub fn empty(&mut self, act: Act, place: usize) {
        self.0[act as usize][place] = None;
    }
    /// What a text calls the key of an act: the first one, or `Shift` for both of them.
    fn names(&self, act: Act) -> Option<[String; 2]> {
        for (name, pair) in [
            ("Shift", [ShiftLeft, ShiftRight]),
            ("Ctrl", [ControlLeft, ControlRight]),
            ("Alt", [AltLeft, AltRight]),
        ] {
            let pair = pair.map(|k| Some(Press::Key(k)));
            if pair.iter().all(|k| self.of(act).contains(k)) {
                return Some([name.into(), name.into()]);
            }
        }
        self.of(act).into_iter().flatten().next().map(Press::names)
    }
    pub fn name(&self, act: Act) -> Option<String> {
        self.names(act).map(|[name, _]| name)
    }
    /// The name for a small place.
    pub fn short(&self, act: Act) -> Option<String> {
        self.names(act).map(|[_, short]| short)
    }
    /// What a text calls one of the two places for a ring.
    pub fn ring_slot(&self, n: usize) -> String {
        match self.name([Act::Ring, Act::Ring2][n]) {
            Some(key) => format!("ring slot {key}"),
            None => ["the first ring slot", "the second ring slot"][n].into(),
        }
    }
    /// Several acts in one word, such as `1 to 5` or `W A S D`. Nothing if none has a key.
    pub fn several(&self, acts: &[Act]) -> Option<String> {
        let names: Vec<_> = acts.iter().filter_map(|&a| self.short(a)).collect();
        if acts.iter().all(|&a| self.arrows(a)) {
            return Some("Arrows".into());
        }
        // `Num 8 4 5 6` says it once.
        let word = names.first()?.split_inclusive(' ').next()?;
        let same = word.ends_with(' ') && names.iter().all(|n| n.starts_with(word));
        let ends = names
            .iter()
            .map(|n| if same { &n[word.len()..] } else { n });
        let ends: Vec<_> = ends.collect();
        // `F1` and `1` are no neighbours.
        let number = |n: &str| {
            let bare = n.strip_prefix('F');
            Some((bare.is_some(), bare.unwrap_or(n).parse::<u8>().ok()?))
        };
        let next = |n: &str| number(n).map(|(f, n)| (f, n + 1));
        let row =
            (ends.windows(2)).all(|p| next(p[0]) == number(p[1])) && number(ends[0]).is_some();
        let first = if same { word } else { "" };
        Some(match ends[..] {
            [from, .., to] if row && ends.len() > 2 && names.len() == acts.len() => {
                format!("{first}{from} to {to}")
            }
            _ => format!("{first}{}", ends.join(" ")),
        })
    }
    fn arrows(&self, act: Act) -> bool {
        (self.of(act).into_iter().flatten().next()).is_some_and(|p| p.arrow().is_some())
    }
    /// This table with what somebody has changed from `old` to `new`.
    pub fn changed(mut self, old: &Self, new: &Self) -> Self {
        for act in ACTS.iter().map(|row| row.act) {
            let (was, is) = (old.of(act), new.of(act));
            for place in (0..2).filter(|&i| was[i] != is[i]) {
                match is[place] {
                    Some(key) => self.set(act, place, key),
                    // Another game may have put something else there.
                    None if self.of(act)[place] == was[place] => self.empty(act, place),
                    None => {}
                }
            }
        }
        self
    }
    /// The acts whose keys are not those from the start, for the file.
    pub fn write(&self) -> Value {
        let mut file = Value::Null;
        self.write_to(&mut file);
        file
    }
    /// The same into what a file says already. A row with these keys stays as it is, and so does
    /// what only another version knows.
    pub fn write_to(&self, file: &mut Value) {
        let mut all = match file.take() {
            Value::Object(all) => all,
            _ => Map::new(),
        };
        let name = |p: &Option<Press>| p.map_or(Value::Null, |p| p.write().into());
        for (row, now) in ACTS.iter().zip(&self.0) {
            let said = all.get(row.file);
            let said: Places = std::array::from_fn(|i| given(said, i).unwrap_or(row.keys[i]));
            if row.keys == *now && said != *now {
                all.remove(row.file);
            } else if said != *now {
                all.insert(row.file.into(), now.iter().map(name).collect());
            }
        }
        *file = Value::Object(all);
    }
    /// What the file does not say, or says with an unknown name, stays as at the start. A key that
    /// the file gives to one act is gone from every other.
    pub fn read(file: &Value) -> Self {
        let mut said = [[false; 2]; COUNT];
        let mut all = Self::default();
        for (i, row) in ACTS.iter().enumerate() {
            for place in 0..2 {
                if let Some(new) = given(file.get(row.file), place) {
                    (all.0[i][place], said[i][place]) = (new, true);
                }
            }
        }
        // What the file says goes first, and of two cells in it the upper one.
        let cells = || (0..COUNT).flat_map(|i| [(i, 0), (i, 1)]);
        let mut seen = vec![];
        for first in [true, false] {
            for (i, place) in cells().filter(|&(i, place)| said[i][place] == first) {
                let cell = &mut all.0[i][place];
                match *cell {
                    Some(key) if seen.contains(&key) => *cell = None,
                    Some(key) => seen.push(key),
                    None => {}
                }
            }
        }
        all
    }
}

/// What is down in one frame. A press in `off` belongs to something else until it is let go.
#[derive(Clone, Copy)]
pub struct Now<'a> {
    pub table: &'a Table,
    pub keys: &'a ButtonInput<KeyCode>,
    pub mouse: &'a ButtonInput<MouseButton>,
    pub off: &'a [Press],
}
impl Now<'_> {
    fn own(&self, act: Act) -> impl Iterator<Item = Press> {
        let all = self.table.of(act).into_iter().flatten();
        all.filter(|p| !self.off.contains(p))
    }
    pub fn held(&self, act: Act) -> bool {
        self.own(act).any(|p| p.down(self.keys, self.mouse))
    }
    pub fn just(&self, act: Act) -> bool {
        self.own(act).any(|p| p.new(self.keys, self.mouse))
    }
    /// 1, -1, or 0 for both or none.
    pub fn axis(&self, more: Act, less: Act) -> i32 {
        i32::from(self.held(more)) - i32::from(self.held(less))
    }
    /// What is down of these.
    pub fn down(&self, of: &[Press]) -> Vec<Press> {
        let mut all = of.to_vec();
        all.retain(|p| p.down(self.keys, self.mouse));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::page::{Page, SMALL};
    use serde_json::json;

    const V: Press = Press::Key(KeyV);
    #[test]
    fn the_table_has_every_act_once_and_no_key_twice() {
        for (i, row) in ACTS.iter().enumerate() {
            assert_eq!(row.act as usize, i, "{}", row.file);
            assert!(ACTS[..i].iter().all(|r| r.file != row.file), "{}", row.file);
        }
        assert_eq!(GROUPS.iter().map(|g| g.1).sum::<usize>(), COUNT);
        let all: Vec<_> = (Table::default().0.into_iter().flatten().flatten()).collect();
        for (i, key) in all.iter().enumerate() {
            assert!(!all[..i].contains(key), "{key:?}");
            assert_ne!(key.names()[0], "?");
        }
    }
    #[test]
    fn every_key_has_one_name_in_the_file_and_one_on_the_screen() {
        let mut all: Vec<_> = NAMES.iter().map(|n| Press::Key(n.0)).collect();
        all.extend(BUTTONS.iter().map(|b| Press::Mouse(b.0)));
        all.push(Press::Mouse(MouseButton::Other(9)));
        for (i, key) in all.iter().enumerate() {
            assert_eq!(Press::read(&key.write()), Some(*key));
            let same = |other: &Press| (0..2).any(|n| other.names()[n] == key.names()[n]);
            assert!(!all[..i].iter().any(same), "{key:?}");
            // A cell of the page Keys has room for this.
            let w = Page::width(&key.short(), SMALL);
            assert!(w <= 47., "{} {w}", key.short());
        }
        for name in ["", "Escape", "Mouse", "KeyÄ", "mouseleft"] {
            assert_eq!(Press::read(name), None, "{name}");
        }
    }
    #[test]
    fn a_key_that_another_act_has_trades_places() {
        let mut t = Table::default();
        t.set(Act::Up, 0, V);
        assert_eq!(t.of(Act::Up), one(KeyV));
        assert_eq!(t.of(Act::Cursor)[0], Some(Press::Key(KeyW)));
        // Into an empty cell: the other one is empty then.
        t.set(Act::Worn, 1, V);
        assert_eq!((t.of(Act::Worn), t.of(Act::Up)), ([None, Some(V)], NONE));
        // Its own other cell, and its own cell.
        t.set(Act::Worn, 0, V);
        assert_eq!(t.of(Act::Worn), one(KeyV));
        t.set(Act::Worn, 0, V);
        assert_eq!(t.of(Act::Worn), one(KeyV));
    }
    #[test]
    fn only_changed_keys_are_written_and_come_back() {
        let mut t = Table::default();
        assert_eq!(t.write(), json!({}));
        t.set(Act::Roll, 1, Press::Mouse(MouseButton::Other(9)));
        t.empty(Act::Cursor, 1);
        t.set(Act::Skills, 0, Press::Key(KeyW));
        let file = t.write();
        assert_eq!(
            file,
            json!({ "roll": ["ControlLeft", "Mouse9"], "to_cursor": ["KeyV", null],
                "skills": ["KeyW", null], "up": [null, null] })
        );
        assert_eq!(Table::read(&file), t);
    }
    #[test]
    fn a_change_comes_back_from_every_file() {
        let g = Press::Key(KeyG);
        for file in [
            json!(null),
            // The same key three times, and names that nobody knows.
            json!({ "fly": ["KeyU"], "drink": ["KeyG", "KeyG"], "use": ["KeyG", "Nothing"] }),
            json!({ "drink": ["KeyE"], "roll": ["Bogus", "KeyL"], "drop": ["KeyL"] }),
        ] {
            let old = Table::read(&file);
            for act in ACTS.iter().map(|row| row.act) {
                for (place, key) in [(0, Some(g)), (1, Some(g)), (1, Some(V)), (0, None)] {
                    let mut new = old.clone();
                    match key {
                        Some(key) => new.set(act, place, key),
                        None => new.empty(act, place),
                    }
                    let mut now = file.clone();
                    Table::read(&now).changed(&old, &new).write_to(&mut now);
                    assert_eq!(Table::read(&now), new, "{now}");
                    assert_eq!(now.get("fly"), file.get("fly"));
                }
            }
        }
        // A row that says the same already stays as it was written.
        let mut file = json!({ "roll": ["Bogus", "KeyL"] });
        let old = Table::read(&file);
        old.write_to(&mut file);
        assert_eq!(file, json!({ "roll": ["Bogus", "KeyL"] }));
        // Two games give one key to two acts, a free one or that of a third act. The later one has
        // it, and nobody loses the last key.
        for key in [KeyL, KeyK].map(Press::Key) {
            let old = Table::default();
            let [mut one, mut two] = [old.clone(), old.clone()];
            one.set(Act::Drink, 0, key);
            two.set(Act::Roll, 0, key);
            let both = one.changed(&old, &two);
            assert_eq!(both.of(Act::Roll)[0], Some(key));
            for act in ACTS.iter().map(|row| row.act) {
                assert_eq!(both.of(act) == NONE, old.of(act) == NONE);
            }
        }
        // One game puts a new key into a cell, and the other has moved the old one to an empty cell.
        let (old, free) = (Table::default(), Press::Key(KeyL));
        let was = old.of(Act::Roll)[1].unwrap();
        assert_eq!(old.of(Act::Drink)[1], None);
        let [mut one, mut two] = [old.clone(), old.clone()];
        one.set(Act::Roll, 1, free);
        two.set(Act::Drink, 1, was);
        let both = one.changed(&old, &two);
        assert_eq!(both.of(Act::Roll)[1], Some(free));
        assert_eq!(both.of(Act::Drink)[1], Some(was));
    }
    #[test]
    fn what_a_file_says_wrong_stays_as_at_the_start() {
        let first = Table::default();
        for file in [
            json!(null),
            json!([1, 2]),
            json!({ "jump": ["KeyL"], "roll": "KeyL", "talk": ["Escape", 5], "use": {} }),
        ] {
            assert_eq!(Table::read(&file), first, "{file}");
        }
        // One cell is unknown, and the other holds.
        let t = Table::read(&json!({ "roll": ["Bogus", "KeyL"] }));
        assert_eq!(t.of(Act::Roll), two(ControlLeft, KeyL));
        // The act that had the key at first loses it. Of two in the file the first has it.
        let t = Table::read(&json!({ "roll": ["KeyW"], "drop": ["KeyL"], "drink": ["KeyL"] }));
        assert_eq!(t.of(Act::Roll), two(KeyW, ControlRight));
        assert_eq!(t.of(Act::Up), NONE);
        assert_eq!((t.of(Act::Drop), t.of(Act::Drink)), (one(KeyL), NONE));
    }
    #[test]
    fn texts_name_the_keys_that_are_set() {
        let mut t = Table::default();
        let name = |t: &Table, act| t.name(act).unwrap_or_default();
        assert_eq!(name(&t, Act::Sprint), "Shift");
        assert_eq!(name(&t, Act::Worn), "");
        assert_eq!(t.several(&WALK).unwrap(), "W A S D");
        assert_eq!(t.several(&ELEMENTS).unwrap(), "1 to 5");
        assert_eq!(t.several(&CASTS).unwrap(), "Left Right Space");
        t.empty(Act::Sprint, 1);
        assert_eq!(name(&t, Act::Sprint), "Left Shift");
        t.empty(Act::Sprint, 0);
        assert_eq!(t.name(Act::Sprint), None);
        t.empty(Act::Three, 0);
        assert_eq!(t.several(&ELEMENTS).unwrap(), "1 2 4 5");
        for (act, key) in WALK.into_iter().zip([Numpad8, Numpad4, Numpad5, Numpad6]) {
            t.set(act, 0, Press::Key(key));
        }
        assert_eq!(t.several(&WALK).unwrap(), "Num 8 4 5 6");
        for (act, key) in WALK
            .into_iter()
            .zip([ArrowUp, ArrowLeft, ArrowDown, ArrowRight])
        {
            t.set(act, 0, Press::Key(key));
        }
        assert_eq!(t.several(&WALK).unwrap(), "Arrows");
        for (act, key) in ELEMENTS.into_iter().zip([F1, F2, F3, F4, F5]) {
            t.set(act, 0, Press::Key(key));
        }
        assert_eq!(t.several(&ELEMENTS).unwrap(), "F1 to F5");
        for (act, key) in ELEMENTS
            .into_iter()
            .zip([F1, Digit2, Digit3, Digit4, Digit5])
        {
            t.set(act, 0, Press::Key(key));
        }
        assert_eq!(t.several(&ELEMENTS).unwrap(), "F1 2 3 4 5");
        for act in WALK {
            t.empty(act, 0);
        }
        assert_eq!(t.several(&WALK), None);
    }
}
