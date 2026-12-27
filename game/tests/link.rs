//! Whole worlds over real HTTP, as an AI session meets them.
#![cfg(feature = "minds")]
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command, Output, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicU16, Ordering},
    },
    time::{Duration, Instant},
};

static NEXT: AtomicU16 = AtomicU16::new(0);
/// Folders and ports of its own for each world.
struct Home {
    data: PathBuf,
    port: u16,
}
impl Home {
    fn new() -> Self {
        let (n, id) = (NEXT.fetch_add(1, Ordering::Relaxed), std::process::id());
        let data = PathBuf::from(format!("/tmp/opencode/bellward-link-{id}-{n}"));
        std::fs::create_dir_all(&data).unwrap();
        // Below the ports that Linux gives to outgoing connections.
        let port = 28000 + (id % 200) as u16 * 16 + n;
        Self { data, port }
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_world"));
        c.args(args).env("XDG_DATA_HOME", &self.data);
        c
    }
    fn world(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }
    fn folder(&self) -> PathBuf {
        self.data.join("bellward/worlds/yard")
    }
    /// Gives the token.
    fn add(&self, who: &str, more: &[&str]) -> String {
        let out = self.world(&[&["add", "yard", who], more].concat());
        assert!(out.status.success(), "{out:?}");
        let token = std::fs::read_to_string(self.folder().join(format!("{who}.token"))).unwrap();
        let said = String::from_utf8([out.stdout, out.stderr].concat()).unwrap();
        assert!(!said.contains(token.trim()), "the token was printed");
        token.trim().into()
    }
    fn run(&self) -> Running {
        let mut child = self
            .command(&["run", "yard", "--port", &self.port.to_string()])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        out.read_line(&mut line).unwrap();
        assert!(line.contains(&self.port.to_string()), "{line:?}");
        Running(child)
    }
    fn call(&self, token: &str, tool: &str, args: Value) -> Value {
        let params = json!({ "name": tool, "arguments": args });
        let answer = self.ask(token, "tools/call", params);
        let v = answer["result"]["structuredContent"].clone();
        assert!(v.is_object(), "{answer}");
        note(&format!("> {tool} {args}\n< {v}\n"));
        v
    }
    fn good(&self, token: &str, tool: &str, args: Value) -> Value {
        let v = self.call(token, tool, args);
        assert_eq!(v["ok"], true, "{tool}: {v}");
        v
    }
    fn read(&self, token: &str, uri: &str) -> Value {
        let answer = self.ask(token, "resources/read", json!({ "uri": uri }));
        let text = answer["result"]["contents"][0]["text"].as_str();
        let v = serde_json::from_str(text.unwrap_or_else(|| panic!("{answer}"))).unwrap();
        note(&format!("> resource {uri}\n< {v}\n"));
        v
    }
    fn ask(&self, token: &str, method: &str, mut params: Value) -> Value {
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
            "io.modelcontextprotocol/clientCapabilities": {}
        });
        let name = params["name"].as_str().or(params["uri"].as_str());
        let name = name.map_or(String::new(), |n| format!("Mcp-Name: {n}\r\n"));
        let body = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params });
        let body = body.to_string();
        let mut tcp = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        write!(
            tcp,
            "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {token}\r\n\
             Content-Type: application/json\r\nAccept: application/json, text/event-stream\r\n\
             MCP-Protocol-Version: 2026-07-28\r\nMcp-Method: {method}\r\n{name}\
             Connection: close\r\nContent-Length: {}\r\n\r\n{body}",
            self.port,
            body.len()
        )
        .unwrap();
        let mut all = vec![];
        tcp.read_to_end(&mut all).unwrap();
        let end = all.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let head = String::from_utf8_lossy(&all[..end]).to_lowercase();
        let mut rest = &all[end + 4..];
        let mut text = vec![];
        if head.contains("transfer-encoding: chunked") {
            while let Some(i) = rest.windows(2).position(|w| w == b"\r\n") {
                let size = std::str::from_utf8(&rest[..i]).unwrap();
                let size = usize::from_str_radix(size, 16).unwrap();
                if size == 0 {
                    break;
                }
                text.extend_from_slice(&rest[i + 2..i + 2 + size]);
                rest = &rest[i + 4 + size..];
            }
        } else {
            text = rest.to_vec();
        }
        let text = String::from_utf8(text).unwrap();
        let data = text.lines().rev().find_map(|l| l.strip_prefix("data:"));
        serde_json::from_str(data.unwrap_or(&text)).unwrap_or_else(|_| panic!("{head}\n{text}"))
    }
    /// Entries of the history of one kind.
    fn told(&self, token: &str, kind: &str) -> Vec<Value> {
        let h = self.good(token, "history", json!({ "kinds": [kind], "limit": 50 }));
        h["entries"].as_array().unwrap().clone()
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.data);
    }
}
/// `LINK_SESSION=FILE` keeps what was asked and answered. Tokens never go through here.
fn note(text: &str) {
    static LOCK: Mutex<()> = Mutex::new(());
    if let Some(file) = std::env::var_os("LINK_SESSION") {
        let _lock = LOCK.lock();
        let mut open = std::fs::OpenOptions::new();
        let mut file = open.append(true).create(true).open(file).unwrap();
        writeln!(file, "{text}").unwrap();
    }
}
struct Running(Child);
impl Running {
    /// As Ctrl+C or the system would end it.
    fn end(mut self, signal: &str) {
        let id = self.0.id().to_string();
        Command::new("kill").args([signal, &id]).status().unwrap();
        let began = Instant::now();
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                assert!(signal == "-KILL" || status.success(), "{status}");
                return;
            }
            assert!(began.elapsed() < Duration::from_secs(5), "it does not end");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn until(what: &str, seconds: f32, mut good: impl FnMut() -> bool) {
    let began = Instant::now();
    while !good() {
        assert!(began.elapsed().as_secs_f32() < seconds, "never: {what}");
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn an_author_leads_a_character_through_a_restart() {
    let home = Home::new();
    let ash = home.add("Ash", &[]);
    let wren = home.add("Wren", &["--human", "3"]);
    let world = home.run();

    // One process to a world.
    let second = home.world(&["run", "yard", "--port", "46299"]);
    assert!(!second.status.success());
    let why = String::from_utf8_lossy(&second.stderr).to_string();
    assert!(why.contains("held by process"), "{why}");

    std::thread::sleep(Duration::from_millis(300));
    let look = home.good(&ash, "look", json!({}));
    assert_eq!(
        (&look["name"], &look["me"]["name"]),
        (&json!("Ash"), &json!("Ash"))
    );
    assert_eq!(look["script"]["version"], 0);
    assert_eq!(look["same_place_for"], 0);
    assert_eq!(look["land"]["from"], json!({ "x": -680., "y": -512. }));
    assert_eq!(look["land"]["to"], json!({ "x": 332., "y": 268. }));
    let near = look["places"].as_array().unwrap();
    assert_eq!(near[0]["name"], "the start");
    assert!(near.iter().any(|p| p["name"] == "the inn"), "{near:?}");
    let things = look["items"].as_array().unwrap();
    assert!(
        things.is_empty(),
        "nothing is handed out at the start: {things:?}"
    );
    let spots = look["spots"].as_array().unwrap();
    assert!(spots.is_empty(), "nothing grows at the start: {spots:?}");
    assert_eq!(look["more_spots"], 0);
    let me = &look["me"];
    assert_eq!(me["skills"], json!({}));
    let belt = json!({ "axe": "I01", "pickaxe": "I02", "sickle": "I11", "hammer": "I16",
        "knife": "B01", "needle": "I21", "chisel": "I26" });
    assert_eq!(me["belt"], belt, "a full belt of bronze tools");
    assert_eq!(me["costs"].as_array().unwrap().len(), 3);

    let bad = json!({ "text": "while true do\n  wait(1\nend", "based_on": 0, "why": "first try" });
    let bad = home.call(&ash, "write_script", bad);
    assert_eq!(
        (&bad["reason"], &bad["line"]),
        (&json!("does_not_compile"), &json!(3))
    );

    // It visibly walks within a second.
    let walk = "state.starts = (state.starts or 0) + 1\n\
        print(\"start\", state.starts)\nwhile true do\n  walk(place(0, 1))\n  wait(0.5)\nend";
    let walk = json!({ "text": walk, "based_on": 0, "why": "go somewhere" });
    let done = home.good(&ash, "write_script", walk.clone());
    assert_eq!(done["version"], 1);
    std::thread::sleep(Duration::from_millis(800));
    let me = &home.good(&ash, "look", json!({ "part": "me" }))["me"];
    assert!(me["speed"]["y"].as_f64().unwrap() > 1., "{me}");

    let stale = home.call(&ash, "write_script", walk);
    assert_eq!(
        (&stale["reason"], &stale["current"]),
        (&json!("stale"), &json!(1))
    );

    // The same failure again and again is one waking entry.
    let fails = "state.starts = (state.starts or 0) + 1\nwait(0.1)\nlocal foe = nil\nprint(foe.at)";
    home.good(
        &ash,
        "write_script",
        json!({ "text": fails, "based_on": 1, "why": "oops" }),
    );
    std::thread::sleep(Duration::from_secs(4));
    let failed = home.told(&ash, "failed");
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(
        failed[0]["text"].as_str().unwrap().contains("line 4"),
        "{failed:?}"
    );
    let record = home.read(&ash, failed[0]["uri"].as_str().unwrap());
    assert!(record["detail"]["view"]["me"].is_object(), "{record}");
    let look = home.good(&ash, "look", json!({}));
    assert!(look["same_place_for"].as_u64().unwrap() >= 2, "{look}");
    assert!(
        look["script"]["failures"][0]["count"].as_u64().unwrap() > 1,
        "{look}"
    );

    // Come close, then speak.
    let come = "on(\"said\", function(e) print(e.by.name, \"said\", e.text) end)\n\
        state.starts = (state.starts or 0) + 1\nwhile true do\n  go_to(place(0, 4), { near = 1.5 })\n  wait(0.5)\nend";
    let edit = json!({ "text": come, "based_on": 2, "why": "meet" });
    home.good(&ash, "write_script", edit);
    home.good(
        &wren,
        "write_script",
        json!({ "text": come, "based_on": 0, "why": "meet" }),
    );
    until("they meet", 20., || {
        let look = home.good(&ash, "look", json!({ "part": "others" }));
        !look["others"].as_array().unwrap().is_empty()
    });
    home.good(
        &ash,
        "say",
        json!({ "text": "Good day, Wren. Shall we share the pond?" }),
    );
    // The gate names the same limit as the game.
    let long = home.call(&ash, "say", json!({ "text": "a".repeat(201) }));
    assert_eq!(long["reason"], "too_much", "{long}");
    // Only what took a second or more is shown.
    until("the author sees where the script waits", 5., || {
        let look = home.good(&ash, "look", json!({ "part": "script" }));
        let spent = &look["script"]["spent"][0];
        spent["seconds"].as_u64().is_some_and(|s| s >= 1)
            && spent["line"].as_u64().is_some_and(|l| l >= 4)
            && spent["code"].as_str().is_some_and(|c| !c.is_empty())
    });
    until("Wren hears it", 3., || {
        let heard = home.told(&wren, "spoken_to");
        heard.len() == 1 && heard[0]["by"] == "Ash" && heard[0]["their_words"].is_string()
    });
    until("the script hears it", 3., || {
        let lines = home.told(&wren, "printed");
        lines
            .iter()
            .any(|l| l["text"].as_str().unwrap().contains("Ash said Good day"))
    });

    let strike = home.read(&ash, "bellward://spells/strike");
    assert_eq!(strike["element"], "storm");
    assert!(
        home.read(&ash, "bellward://items")
            .as_array()
            .unwrap()
            .len()
            > 100
    );
    // How things are made, by name with a space, by material, and as a part of the handbook.
    let made = home.read(&ash, "bellward://recipes/Iron%20bar");
    let needs = &made["recipe"]["needs"][0];
    assert_eq!(
        (&needs["name"], &needs["count"]),
        (&json!("Iron ore"), &json!(1))
    );
    assert_eq!(made["recipe"]["station"], "furnace");
    let ore = home.read(&ash, "bellward://recipes/Iron%20ore");
    assert!(ore["recipe"].is_null() && ore["used_for"].to_string().contains("Iron bar"));
    assert!(
        home.read(&ash, "bellward://recipes")
            .as_array()
            .unwrap()
            .len()
            > 100
    );
    let part = json!({ "uri": "skill://crafting/SKILL.md" });
    let part = home.ask(&ash, "resources/read", part);
    let part = part["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(part.contains("## Stations"), "{part}");
    let text = format!("{part}{made}{ore}").to_lowercase();
    assert!(!text.contains('%'));
    for word in text.split(|c: char| !c.is_alphabetic()) {
        let bad = ["percent", "chance", "chances", "player", "user", "window"];
        assert!(!bad.contains(&word), "{word}");
    }
    let look = home.good(&ash, "look", json!({}));
    let stations = look["stations"].as_array().unwrap();
    assert!(
        stations
            .iter()
            .all(|s| s["kind"].is_string() && s["distance"].is_number())
    );
    assert!(look["me"]["counts"].is_object() && look["me"]["tools"].is_null());
    assert_eq!(look["me"]["belt"]["hammer"], "I16", "{look}");
    let met = home.read(&ash, "bellward://people/Wren");
    assert_eq!(met["name"], "Wren");

    let draft = "while true do\n  local who = sparring()\n  if who then\n    keep_distance(who, 7)\n    \
        print(cast(\"bolt\", who, { runes = 2 }))\n  \
        else\n    go_to(place(0, 0), { near = 2, within = 0.3 })\n  end\n  wait(0.1)\nend";
    let spar = json!({ "draft": draft, "against": "beam_holder", "fights": 4 });
    let spar = home.good(&ash, "spar", spar);
    assert_eq!(spar["fights"], 4);
    let record = home.read(&ash, spar["uri"].as_str().unwrap());
    assert!(
        !record["worst"]["course"].as_array().unwrap().is_empty(),
        "{record}"
    );

    home.good(
        &ash,
        "write_notes",
        json!({ "text": "Wren is polite.", "based_on": 0 }),
    );
    assert!(record["worst"]["opponent"].is_object(), "{record}");
    let bolts = &record["worst"]["me"]["casts"]["bolt"];
    assert!(bolts.as_u64() > Some(0), "{record}");
    assert_eq!(
        (&met["friend"], &met["party"]),
        (&json!(false), &json!(false))
    );
    let lesson =
        json!({ "name": "greeting", "about": "When you meet someone", "text": "Say the name." });
    home.good(&ash, "write_lesson", lesson);
    let before = home.good(&ash, "history", json!({ "limit": 50 }));
    world.end("-TERM");

    note("--- the world ends and starts again ---\n");
    let world = home.run();
    let script = home.good(&ash, "read_script", json!({}));
    assert_eq!(
        (&script["version"], &script["text"]),
        (&json!(3), &json!(come))
    );
    assert_eq!(
        home.good(&ash, "notes", json!({}))["text"],
        "Wren is polite."
    );
    let lessons = home.call(
        &ash,
        "write_lesson",
        json!({ "name": "nothing", "remove": true }),
    );
    assert!(
        lessons["next"].as_str().unwrap().contains("greeting"),
        "{lessons}"
    );
    let after = home.good(&ash, "history", json!({ "limit": 50 }));
    let ids = |h: &Value| -> Vec<u64> {
        (h["entries"].as_array().unwrap().iter())
            .map(|e| e["id"].as_u64().unwrap())
            .collect()
    };
    assert!(after["cursor"].as_u64() >= before["cursor"].as_u64());
    assert!(ids(&after).iter().any(|i| ids(&before).contains(i)));
    // `state` went on: its fifth start is counted on top of the ones before.
    let show = "print(\"starts\", state.starts)\nbefriend(\"Wren\")\nwhile true do\n  invite(\"Wren\")\n  wait(1)\nend\nwhile true do wait(1) end";
    home.good(
        &ash,
        "write_script",
        json!({ "text": show, "based_on": 3, "why": "count" }),
    );
    until("state is still there", 4., || {
        (home.told(&ash, "printed").iter())
            .filter_map(|l| {
                l["text"]
                    .as_str()?
                    .strip_prefix("starts ")?
                    .parse::<u32>()
                    .ok()
            })
            .any(|n| n >= 5)
    });
    assert_eq!(home.read(&ash, "bellward://people/Wren")["friend"], true);
    until("the invitation is open", 5., || {
        home.good(&ash, "look", json!({}))["invited"] == json!(["Wren"])
    });
    let look = home.good(&ash, "look", json!({}));
    assert_eq!(
        (&look["friends"], &look["party"]),
        (&json!(["Wren"]), &json!([]))
    );
    let others = look["others"].as_array().unwrap();
    assert!(
        others
            .iter()
            .all(|p| p["friend"] == true && p["party"] == false)
    );
    // For the author it is like being spoken to by name.
    let text = "Ash invites you into their party";
    until("Wren's author reads it", 3., || {
        let told = home.told(&wren, "spoken_to");
        told.iter()
            .any(|e| e["text"] == text || e["their_words"] == text)
    });
    let look = home.good(&wren, "look", json!({}));
    assert_eq!(look["invited_by"], json!(["Ash"]));
    let answer = "print(join(\"Ash\"))\nwhile true do wait(1) end";
    let version = home.good(&wren, "read_script", json!({}))["version"].clone();
    let edit = json!({ "text": answer, "based_on": version, "why": "gladly" });
    home.good(&wren, "write_script", edit);
    until("they are a party", 5., || {
        home.good(&ash, "look", json!({}))["party"] == json!(["Wren"])
    });
    assert_eq!(home.read(&wren, "bellward://people/Ash")["party"], true);
    world.end("-INT");
}

/// Four of them blamed a wall: whoever stood in the farmhouse saw the others, and nobody saw them.
#[test]
fn who_is_in_a_house_is_told_that_nobody_sees_in() {
    let home = Home::new();
    let ash = home.add("Ash", &["--at", "-34.4,87.1"]);
    let wren = home.add("Wren", &["--at", "-38,87.7"]);
    let _world = home.run();
    until("the world began", 5., || {
        home.call(&ash, "look", json!({}))["ok"] == true
    });
    let me = |token: &str| home.good(token, "look", json!({ "part": "me" }))["me"].clone();
    let said = me(&ash)["indoors"].to_string();
    assert!(said.contains("nobody outside sees you"), "{said}");
    let said = me(&wren)["indoors"].to_string();
    assert!(said.contains("You are outside"), "{said}");
    // A script has it as true or false.
    let text = "print('indoors', me.indoors)\nwhile true do wait(1) end";
    for (token, inside) in [(&ash, "indoors true"), (&wren, "indoors false")] {
        let edit = json!({ "text": text, "based_on": 0, "why": "to know it" });
        home.good(token, "write_script", edit);
        until("the script said it", 5., || {
            !home.told(token, "printed").is_empty() || !home.told(token, "failed").is_empty()
        });
        assert!(home.told(token, "failed").is_empty());
        let said = home.told(token, "printed")[0].to_string();
        assert!(said.contains(inside), "{said}");
    }
}
#[test]
fn a_kill_in_the_middle_of_saving_loses_no_world() {
    let home = Home::new();
    let ash = home.add("Ash", &[]);
    let mut last = 0;
    let times = std::env::var("LINK_KILLS").map_or(12, |n| n.parse().unwrap());
    for i in 0..times {
        let world = home.run();
        let notes = home.good(&ash, "notes", json!({}));
        let version = notes["version"].as_u64().unwrap();
        // What was written a moment before a kill may be lost, never more.
        assert!(version + 1 >= last, "{version} after {last}");
        let text = format!("{i} {}", "a long note ".repeat(1000));
        let new = home.good(
            &ash,
            "write_notes",
            json!({ "text": text, "based_on": version }),
        );
        last = new["version"].as_u64().unwrap();
        // Writing begins within 10 ticks, so the kill falls before, into and after it.
        std::thread::sleep(Duration::from_millis(i * 13 % 120));
        world.end("-KILL");
        let news: Vec<_> = (std::fs::read_dir(home.folder()).unwrap())
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n.contains("broken"))
            .collect();
        assert!(news.is_empty(), "{news:?}");
    }
    assert!(last > times / 3, "nothing was ever kept: {last}");
}

#[test]
fn a_broken_file_is_put_aside_and_the_one_before_is_used() {
    let home = Home::new();
    let ash = home.add("Ash", &[]);
    for n in 0..2 {
        let world = home.run();
        home.good(
            &ash,
            "write_notes",
            json!({ "text": "hello", "based_on": n }),
        );
        world.end("-TERM");
    }
    let file = home.folder().join("Ash.character.json");
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(
        home.folder().metadata().unwrap().permissions().mode() & 0o777,
        0o700
    );
    std::fs::write(&file, b"{ \"form\": 1, \"name\": ").unwrap();
    let world = home.run();
    assert_eq!(home.good(&ash, "notes", json!({}))["text"], "hello");
    world.end("-TERM");
    let names: Vec<_> = (std::fs::read_dir(home.folder()).unwrap())
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("Ash.character.json.broken-")),
        "{names:?}"
    );
}

#[test]
fn names_are_checked_and_the_removed_stay_out() {
    let home = Home::new();
    let ash = home.add("Ash", &[]);
    for bad in [
        "ash",
        "../Ash",
        "9",
        "bram",
        "a b",
        "abcdefghijklmnopqrstuvwxy",
    ] {
        assert!(!home.world(&["add", "yard", bad]).status.success(), "{bad}");
    }
    assert!(!home.world(&["run", "nowhere"]).status.success());
    home.add("Wren", &["--kit", "healer"]);
    let out = home.world(&["list", "yard"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap().lines().count(), 2);
    assert!(home.world(&["remove", "yard", "Ash"]).status.success());
    let _world = home.run();
    let answer = std::panic::catch_unwind(|| home.ask(&ash, "tools/list", json!({})));
    assert!(answer.is_err() || answer.unwrap()["result"].is_null());
}

#[test]
fn hostile_scripts_hold_nobody_up() {
    let home = Home::new();
    let ash = home.add("Ash", &[]);
    let wren = home.add("Wren", &[]);
    let _world = home.run();
    let scripts = [
        "while true do end",
        "while true do pcall(function() while true do end end) end",
        "local t = {} while true do t[#t + 1] = string.rep(\"x\", 9000) end",
        "local function f() return f() + 1 end f()",
        "while true do for i = 1, 99 do say(\"spam \" .. i) print(i) ask(\"\" .. math.random()) end wait(0) end",
        "while true do cast(\"bolt\", place(0/0, 1/0)) go_to(place(1e300, 0/0)) wait(0) end",
        "state.a = {} state.a.a = state.a while true do wait(0) end",
    ];
    for (n, text) in scripts.iter().enumerate() {
        let write = json!({ "text": text, "based_on": n, "why": "hostile" });
        home.good(&ash, "write_script", write);
        std::thread::sleep(Duration::from_millis(1200));
        let time = |v: Value| v["time"].as_f64().unwrap();
        let (began, first) = (Instant::now(), time(home.good(&wren, "look", json!({}))));
        std::thread::sleep(Duration::from_millis(1000));
        let ran = time(home.good(&wren, "look", json!({}))) - first;
        let real = began.elapsed().as_secs_f64();
        assert!((ran - real).abs() < 0.15, "{text}: {ran} s in {real} s");
    }
}

/// `XDG_DATA_HOME=/tmp/opencode/NEW cargo test --test link -- --ignored --nocapture`
#[test]
#[ignore = "a table for people"]
fn the_longest_frame_while_a_script_changes_and_a_spar_runs() {
    use bellward_effects::link::World;
    let data = std::env::var("XDG_DATA_HOME").unwrap_or_default();
    assert!(
        data.starts_with("/tmp/opencode/"),
        "it needs a data folder of its own"
    );
    let home = Home {
        data: data.into(),
        port: 46268 + 16,
    };
    let tokens: Vec<_> = (0..11).map(|i| home.add(&format!("Ash{i}"), &[])).collect();
    let (mut world, mut server) = World::open("yard", "test", home.port, false).unwrap();
    let (over, home, tokens) = (std::sync::atomic::AtomicBool::new(false), &home, &tokens);
    let text = bellward_mind::guide("examples").unwrap();
    let text = text
        .split("```lua")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    // Close to the longest text allowed, too.
    let long = format!(
        "{text}\n{}",
        "-- a line that only takes room\n".repeat(2000)
    );
    let phase = Mutex::new("nothing");
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let set = |name| {
                std::thread::sleep(Duration::from_millis(500));
                *phase.lock().unwrap() = name;
            };
            std::thread::sleep(Duration::from_secs(2));
            set("changes");
            for (i, text) in [text, long.as_str(), text].into_iter().enumerate() {
                for token in tokens {
                    let write = json!({ "text": text, "based_on": i, "why": "measure" });
                    home.good(token, "write_script", write);
                }
            }
            set("looks");
            for _ in 0..4 {
                tokens
                    .iter()
                    .for_each(|t| drop(home.good(t, "look", json!({}))));
            }
            set("spars");
            std::thread::scope(|scope| {
                for token in &tokens[..2] {
                    let spar = json!({ "against": "fighter", "fights": 50 });
                    scope.spawn(move || home.good(token, "spar", spar));
                }
            });
            over.store(true, Ordering::Relaxed);
        });
        let mut times = std::collections::BTreeMap::<_, Vec<f64>>::new();
        while !over.load(Ordering::Relaxed) {
            let began = Instant::now();
            let pads = world.before(&server);
            server.play_step(pads);
            world.after(&mut server);
            let took = began.elapsed();
            let name = *phase.lock().unwrap();
            times
                .entry(name)
                .or_default()
                .push(took.as_secs_f64() * 1e3);
            std::thread::sleep(Duration::from_millis(16).saturating_sub(took));
        }
        for (name, mut all) in times {
            all.sort_by(f64::total_cmp);
            let (n, mean) = (all.len(), all.iter().sum::<f64>() / all.len() as f64);
            let late = all[n * 99 / 100];
            println!(
                "{name}: {n} ticks, mean {mean:.2} ms, 99 % {late:.2}, longest {:.2}",
                all[n - 1]
            );
        }
    });
}
