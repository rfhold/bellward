//! No text may hold a think for long, swallow its own stop or grow without an end.
//! `cargo test --release --test limits -- --nocapture` prints the table.
mod common;
use bellward_mind::{Draft, MEMORY_MOST, Mind, TEXT_MOST, TIME_MOST};
use common::*;
use std::time::{Duration, Instant};

/// Name and text. Each one runs into a limit in its own way.
const HOSTILE: [(&str, &str); 48] = [
    ("empty loop", "while true do end"),
    ("counting", "local n = 0 while true do n += 1 end"),
    ("one long line", "LINE"),
    ("rep of empty text", "while true do string.rep('', 1e9) end"),
    ("rep, longest", "while true do local s = string.rep('x', 10000) end"),
    ("rep as a method", "while true do local s = ('x'):rep(1e8) end"),
    ("doubling a text", "local s = 'x' while true do s = s .. s end"),
    ("doubling in pcall", "local s = 'x' while true do pcall(function() s = s .. s end) end"),
    ("long texts, compared", "local a, b = 'x', 'y' for i = 1, 19 do a, b = a .. a, a .. b end
        while true do local c = a < b end"),
    ("long texts, joined again", "local a = 'x' for i = 1, 19 do a = a .. a end
        local i = 0 while true do i += 1 local c = a .. i end"),
    ("pattern, exponential", "string.find(string.rep('a', 5000), string.rep('a*', 100) .. 'b')"),
    ("pattern, nested lazy", "string.find(string.rep('a', 9000), '.-.-.-.-b')"),
    ("pattern in pcall", "while true do pcall(string.find, string.rep('a', 9000), '.-.-.-b') end"),
    ("plain find", "local s = string.rep('a', 9999)
        while true do string.find(s, string.rep('a', 99) .. 'b', 1, true) end"),
    ("gsub that grows", "while true do string.gsub(string.rep('a', 10000), 'a', string.rep('b', 99)) end"),
    ("gsub with a function", "while true do string.gsub(string.rep('a', 9999), 'a', function() while true do end end) end"),
    ("gsub with a table", "local t = { a = string.rep('b', 10000) }
        while true do string.gsub(string.rep('a', 10000), 'a', t) end"),
    ("gmatch", "while true do for a in string.gmatch(string.rep('a', 9999), '.-') do end end"),
    ("split", "local s = string.rep('a', 9999) while true do string.split(s, '') end"),
    ("format", "local s = string.rep('a', 9999) while true do string.format('%s%s%s%s', s, s, s, s) end"),
    ("format of tables", "local t = {} for i = 1, 99 do t[i] = { { { 1, 2 } } } end
        while true do local s = string.format('%s', t) end"),
    ("reverse and upper", "local s = string.rep('a', 9999) while true do s = s:reverse():upper():lower() end"),
    ("bytes", "local s = string.rep('a', 9999) while true do pcall(function() return { s:byte(1, -1) } end) end"),
    ("utf8", "local s = string.rep('a', 9999) while true do utf8.len(s) utf8.offset(s, 9999) end"),
    ("sort", "local t = {} for i = 1, 2000 do t[i] = -i end while true do table.sort(t) end"),
    ("sort, slow order", "local t = {} for i = 1, 200 do t[i] = i end
        table.sort(t, function(a, b) while true do end end)"),
    ("sort, wrong order in pcall", "local t = {} for i = 1, 999 do t[i] = i end
        while true do pcall(table.sort, t, function() return true end) end"),
    ("concat", "local t = {} for i = 1, 2000 do t[i] = 'xxxxxxxxxxxxxxxxxxxxxxxxx' end while true do table.concat(t) end"),
    ("concat of long texts", "local t = table.create(2000, string.rep('x', 10000)) while true do pcall(table.concat, t) end"),
    ("create", "local t = {} while true do t[#t + 1] = table.create(2000, 1) end"),
    ("move", "local t = table.create(2000, 1) while true do table.move(t, 1, 2000, 2) end"),
    ("move, far", "while true do pcall(table.move, {}, 1, 1e9, 2) pcall(table.move, {}, -1e9, 1, 2) end"),
    ("insert in front", "local t = {} while true do table.insert(t, 1, 1) end"),
    ("find, clone, clear", "local t = {} for i = 1, 9000 do t[i] = i end
        while true do table.find(t, 0) table.clear(table.clone(t)) end"),
    ("table with many names", "local t = {} local i = 0 while true do i += 1 t['k' .. i] = i end"),
    ("large numbers as keys", "local t = {} local i = 0 while true do i += 1 t[i * 7919] = i end"),
    ("unpack", "local t = table.create(2000, 1) while true do select('#', unpack(t)) end"),
    ("recursion", "local function f() return 1 + f() end f()"),
    ("recursion in pcall", "local function f() pcall(f) f() end f()"),
    ("tostring that calls itself", "local t t = setmetatable({}, { __tostring = function() return tostring(t) end })
        while true do tostring(t) print(t) end"),
    ("metatable chain", "local t = {} for i = 1, 99 do t = setmetatable({}, { __index = t }) end while true do local x = t.x end"),
    ("index calls itself", "local t t = setmetatable({}, { __index = function(_, k) return t[k .. 'x'] end }) local x = t.a"),
    ("compare in a metatable", "local m = { __lt = function() while true do end end }
        local a, b = setmetatable({}, m), setmetatable({}, m) while true do pcall(function() return a < b end) end"),
    ("pcall around the stop", "while true do pcall(function() while true do end end) end"),
    ("error in the error handler", "while true do xpcall(function() error('a') end, function() error('b') end) end"),
    ("endless error handler", "while true do xpcall(function() error('a') end, function() while true do end end) end"),
    ("errors of the senses", "while true do pcall(function() return me.nothing end) pcall(cast, 'nothing') end"),
    ("many handlers that hang", "for i = 1, 60 do every(0.1, function() while true do end end) end
        when(function() while true do end end, print) wait(99)"),
];

fn worked() -> Duration {
    #[repr(C)]
    struct Spec(i64, i64);
    unsafe extern "C" {
        fn clock_gettime(clock: i32, spec: *mut Spec) -> i32;
    }
    let mut spec = Spec(0, 0);
    unsafe { clock_gettime(3, &mut spec) };
    Duration::new(spec.0 as u64, spec.1 as u32)
}
/// What the longest think costs, and the longest one that was measured. Every run thinks the same,
/// so the shortest time of each think is what the text costs, without what else the computer does.
fn longest(text: &str) -> (Duration, Duration, usize, String) {
    let draft = Draft::new(text).unwrap_or_else(|p| panic!("{p}"));
    let view = World::new().view();
    let none: [serde_json::Value; 0] = [];
    let mut best = [Duration::MAX; 30];
    let (mut worst, mut failures) = (Duration::ZERO, usize::MAX);
    let mut said = String::new();
    // A busy computer needs more runs.
    for run in 0..60 {
        if run >= 7 && best.iter().all(|b| *b <= 2 * TIME_MOST) {
            break;
        }
        let mut mind = Mind::new(1);
        mind.change(draft.clone(), "", 0.);
        for (i, best) in best.iter_mut().enumerate() {
            let began = worked();
            let t = mind.think::<_, _, Change>(i as f64 * 0.1, &view, &none);
            let took = worked() - began;
            (*best, worst) = (took.min(*best), took.max(worst));
            if let Some(f) = t.failures.first() {
                said = f.message.clone();
            }
        }
        failures = failures.min(mind.failures().count());
    }
    (best.into_iter().max().unwrap(), worst, failures, said)
}

#[test]
fn no_text_holds_a_think() {
    let mut slow = vec![];
    println!("| Script | Longest think, ms | Worst measured | Ends with |\n|---|---|---|---|");
    for (name, text) in HOSTILE {
        let line = "local a = 1 ".to_string() + &"a = a + 1 ".repeat(6000);
        let (took, worst, failures, said) = longest(if text == "LINE" { &line } else { text });
        let ms = |d: Duration| d.as_secs_f64() * 1e3;
        println!("| {name} | {:.2} | {:.2} | {said} |", ms(took), ms(worst));
        assert!(
            failures > 0 || name == "one long line",
            "{name} went on without an end"
        );
        if took > 2 * TIME_MOST {
            slow.push(name);
        }
    }
    assert!(slow.is_empty(), "{slow:?}");
}
fn first(text: &str) -> bellward_mind::Failure {
    let mut play = Play::new(text);
    play.run(0.1);
    assert!(play.guard, "{text}");
    play.failures.remove(0)
}
#[test]
fn steps_have_a_limit() {
    let f = first("while true do end");
    assert_eq!(f.message, "Stopped: 30000 steps without a `wait`.");
}
#[test]
fn memory_has_a_limit() {
    // On a busy computer the time can be over before the memory is full.
    let text = "local t = {} while true do t[#t + 1] = table.create(2000, 1) end";
    let mut said = (0..60).map(|_| first(text).message);
    assert!(said.any(|m| m == "Stopped: the script uses more than 3 MB of memory."));
}
#[test]
fn a_script_cannot_swallow_its_own_stop() {
    for text in [
        "while true do pcall(function() while true do end end) end",
        "pcall(function() while true do end end) print('on') wait(99)",
        "xpcall(function() while true do end end, function() print('on') end) print('on') wait(99)",
        "pcall(table.sort, { 1, 2, 3 }, function() while true do end end) print('on') wait(99)",
    ] {
        let mut play = Play::new(text);
        play.run(0.1);
        assert!(play.guard && play.lines().is_empty(), "{text}");
        assert!(play.failures[0].message.starts_with("Stopped"));
    }
}
#[test]
fn outputs_have_limits() {
    let mut world = World::new();
    world.party = vec!["p1".into()];
    let mut play = Play::with(
        world,
        "while true do
           for i = 1, 22 do print(string.rep('x', 999)) tell_party(string.rep('y', 999)) ask('n' .. i .. time()) drink end
           wait(0.1)
         end"
        .replace("drink ", "")
        .as_str(),
    );
    play.run(0.1);
    assert_eq!(play.lines().len(), 20);
    assert!(play.lines().iter().all(|l| l.len() == 200));
    assert_eq!((play.world.said.len(), play.asks.len()), (3, 5));
    play.run(20.).fine();
    assert_eq!(play.lines().len(), 200);
}
#[test]
fn the_same_ask_comes_twice_a_minute() {
    let mut play = Play::new("while true do ask('help') wait(1) end");
    play.run(59.).fine();
    assert_eq!(play.asks.len(), 2);
}
#[test]
fn a_text_has_a_limit() {
    let p = Draft::new(&" ".repeat(TEXT_MOST + 1)).unwrap_err();
    assert!(p.message.contains("the most is 65536"));
}
#[test]
fn nothing_outside_can_be_reached() {
    for name in [
        "io",
        "os",
        "require",
        "loadstring",
        "load",
        "dofile",
        "debug",
        "coroutine",
        "getfenv",
        "setfenv",
        "collectgarbage",
        "newproxy",
        "_G",
        "_VERSION",
        "buffer",
        "vector",
        "task",
        "gcinfo",
    ] {
        let mut play = Play::new(&format!("print({name}) print(math.randomseed) wait(9)"));
        play.run(0.1).fine();
        assert_eq!(play.lines(), ["nil", "nil"], "{name}");
    }
    let mut play = Play::new(
        r#"print(getmetatable("")) print(pcall(function() string.rep = 1 end))
           print(pcall(function() getmetatable("").__index.rep = 1 end))
           print(pcall(function() me.health = 1 end)) print(pcall(function() cast = 1 end))
           print(pcall(setmetatable, me, {})) print(pcall(rawset, math, "pi", 3)) wait(9)"#,
    );
    play.run(0.1).fine();
    assert!(
        play.lines()[1..].iter().all(|l| l.starts_with("false")),
        "{:?}",
        play.lines()
    );
}
fn resident() -> usize {
    let text = std::fs::read_to_string("/proc/self/statm").unwrap();
    text.split(' ').nth(1).unwrap().parse::<usize>().unwrap() * 4096
}
#[test]
fn a_thousand_changes_need_no_more_memory() {
    let mut play = Play::new("wait(9)");
    let mut before = 0;
    for i in 0..1000 {
        play.change(
            "state.n = (state.n or 0) + 1 on('hurt', print) every(1, print)
             when(function() return me.health < 50 end, print)
             while true do cast('bolt', nearest('person')) end",
        );
        play.run(0.3).fine();
        if i == 200 {
            before = resident();
        }
    }
    assert_eq!(play.mind.version(), 1001);
    assert_eq!(play.mind.state()["n"], 1000);
    let grown = resident().saturating_sub(before);
    println!("800 changes grew the process by {} kB", grown / 1024);
    // One machine is 0.3 MB. The other tests of this file run at the same time.
    assert!(grown < 40 * MEMORY_MOST / 4, "{grown}");
}
#[test]
fn a_change_is_quick() {
    let draft = Draft::new("wait(9)").unwrap();
    let mut mind = Mind::new(1);
    let began = Instant::now();
    for _ in 0..100 {
        mind.change(draft.clone(), "", 0.);
    }
    println!("one change: {:?}", began.elapsed() / 100);
}
