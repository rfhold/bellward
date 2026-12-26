//! Against a stand-in for `opencode api`.

use bellward_gate::Tokens;
use bellward_minds::*;
use serde_json::{Value, json};
use std::{
    cell::RefCell, collections::BTreeMap, fs, os::unix::fs::PermissionsExt, path::PathBuf,
    time::Duration,
};

#[derive(Default)]
struct Service {
    sessions: BTreeMap<String, Value>,
    automations: BTreeMap<String, Value>,
    contexts: BTreeMap<String, u64>,
    running: Vec<String>,
    /// How often the model fails to make the watch.
    clumsy: usize,
    prompts: Vec<String>,
    /// First rounds: message id, session, text.
    rounds: Vec<(String, String, String)>,
    /// What a session holds, the newest message first.
    messages: BTreeMap<String, Vec<Value>>,
    made: usize,
    closed: bool,
    down: bool,
    /// Calls until it goes down, to cut a command short.
    left: Option<usize>,
    log: Vec<String>,
}

#[derive(Default)]
struct Fake(RefCell<Service>);

impl Service {
    fn automation(&mut self, session: &str, spec: &Value) -> Value {
        self.made += 1;
        let id = format!("aut_{}", self.made);
        let mut info = spec.clone();
        info["id"] = json!(id);
        info["sessionID"] = json!(session);
        info["status"] = json!("active");
        info["runCount"] = json!(0);
        self.automations.insert(id, info.clone());
        info
    }
}

impl Api for Fake {
    fn call(&self, verb: &str, path: &str, body: Option<&Value>) -> Result<Value, Fault> {
        let s = &mut *self.0.borrow_mut();
        if let Some(left) = &mut s.left {
            if *left == 0 {
                s.down = true;
            } else {
                *left -= 1;
            }
        }
        if s.down {
            return Err(Fault::Other("no service".into()));
        }
        if verb != "GET" {
            s.log.push(format!("{verb} {path}"));
        }
        let data = |v: Value| Ok(json!({ "data": v }));
        let parts: Vec<&str> = path.trim_start_matches("/api/").split('/').collect();
        match (verb, parts.as_slice()) {
            ("POST", ["session"]) => {
                let id = body.unwrap()["id"].as_str().unwrap().to_string();
                let mut info = body.unwrap().clone();
                info["cost"] = json!(0.0);
                if info["model"].is_object() {
                    info["model"]["variant"] = json!("default");
                }
                data(s.sessions.entry(id).or_insert(info).clone())
            }
            ("GET", ["session", "active"]) => {
                data(s.running.iter().map(|id| (id.clone(), json!({}))).collect())
            }
            ("GET", ["session", id]) => s
                .sessions
                .get(*id)
                .cloned()
                .map_or(Err(Fault::Missing), data),
            ("DELETE", ["session", id]) => match s.sessions.remove(*id) {
                Some(_) => Ok(Value::Null),
                None => Err(Fault::Missing),
            },
            ("POST", ["session", id, "model"]) => {
                s.sessions.get_mut(*id).unwrap()["model"] = body.unwrap()["model"].clone();
                Ok(Value::Null)
            }
            ("POST", ["session", id, "compact"]) => {
                s.contexts.insert(id.to_string(), 3000);
                data(json!({}))
            }
            ("POST", ["session", id, "prompt"]) => {
                let text = body.unwrap()["text"].as_str().unwrap().to_string();
                let Some(spec) = text.split("const spec = ").nth(1) else {
                    let msg = body.unwrap()["id"].as_str().unwrap().to_string();
                    assert!(msg.starts_with("msg_") && s.sessions.contains_key(*id));
                    // The same id again is the same prompt.
                    if !s.rounds.iter().any(|r| r.0 == msg) {
                        s.rounds.push((msg, id.to_string(), text));
                    }
                    return data(json!({}));
                };
                let spec = spec.split("\n\nconst made").next().unwrap();
                let spec: Value = serde_json::from_str(spec).unwrap();
                s.prompts.push(text);
                if s.clumsy > 0 {
                    s.clumsy -= 1;
                } else {
                    s.automation(id, &spec);
                }
                data(json!({}))
            }
            ("GET", ["session", id, query]) if query.starts_with("message?limit=") => {
                assert!(query.ends_with("&order=desc"));
                if !s.sessions.contains_key(*id) {
                    return Err(Fault::Missing);
                }
                data(json!(s.messages.get(*id).cloned().unwrap_or_default()))
            }
            ("POST", ["experimental", "session", _, "wait"]) => Ok(Value::Null),
            ("GET", ["experimental", "session", id, "context", "usage"]) => {
                data(json!({ "estimatedTotal": s.contexts.get(*id).copied().unwrap_or(900) }))
            }
            ("POST", ["experimental", "automation"]) => {
                let body = body.unwrap();
                let id = body["sessionID"].as_str().unwrap().to_string();
                let info = s.automation(&id, body);
                data(info)
            }
            ("GET", ["experimental", query]) if query.starts_with("automation?") => {
                let id = query
                    .strip_prefix("automation?sessionID=")
                    .expect("only by session");
                if !s.sessions.contains_key(id) {
                    return Err(Fault::Missing);
                }
                let all = s.automations.values().filter(|a| a["sessionID"] == id);
                data(all.cloned().collect())
            }
            ("GET", ["experimental", "automation", id]) => s
                .automations
                .get(*id)
                .cloned()
                .map_or(Err(Fault::Missing), data),
            ("DELETE", ["experimental", "automation", id]) => match s.automations.remove(*id) {
                Some(_) => Ok(Value::Null),
                None => Err(Fault::Missing),
            },
            ("POST", ["experimental", "automation", id, what]) => {
                let Some(a) = s.automations.get_mut(*id) else {
                    return Err(Fault::Missing);
                };
                let stuck = a["stuck"] == true;
                a["status"] = json!(if *what == "pause" || stuck {
                    "paused"
                } else {
                    "active"
                });
                data(a.clone())
            }
            ("GET", [mcp, ..]) if mcp.starts_with("mcp?location") => {
                let status = if s.closed { "failed" } else { "connected" };
                data(json!([{ "name": "bellward", "status": { "status": status } }]))
            }
            ("DELETE", ["debug", place, ..]) if place.starts_with("location?location") => {
                Ok(Value::Null)
            }
            ("POST", ["experimental", "mcp", "bellward", connect, ..])
                if connect.starts_with("connect?location") =>
            {
                Ok(Value::Null)
            }
            _ => panic!("{verb} {path}"),
        }
    }
}

struct Yard {
    api: Fake,
    folder: PathBuf,
}

impl Yard {
    fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("bellward-minds-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        Self {
            api: Fake::default(),
            folder,
        }
    }
    fn on(&self, today: &str) -> Minds<'_> {
        Minds {
            api: &self.api,
            store: self.store(),
            today: today.into(),
            step: Duration::ZERO,
        }
    }
    fn store(&self) -> Store {
        let store = Store {
            folder: self.folder.clone(),
        };
        drop(store.lock(Duration::ZERO).unwrap());
        store
    }
    fn state(&self) -> State {
        self.store().load().unwrap()
    }
    fn mind(&self, name: &str) -> Mind {
        self.state().minds[name].clone()
    }
    fn with(self, names: &[&str]) -> Self {
        for name in names {
            self.on(DAY).add(name, wish()).unwrap();
        }
        self
    }
    fn cost(&self, name: &str, cost: f64) {
        let id = self.mind(name).mind.unwrap();
        self.api.0.borrow_mut().sessions.get_mut(&id).unwrap()["cost"] = json!(cost);
    }
    fn runs(&self, name: &str, runs: u64) {
        let id = self.mind(name).watch.unwrap();
        self.api.0.borrow_mut().automations.get_mut(&id).unwrap()["runCount"] = json!(runs);
    }
    fn status(&self, name: &str) -> String {
        let id = self.mind(name).watch.unwrap();
        self.api.0.borrow().automations[&id]["status"]
            .as_str()
            .unwrap()
            .into()
    }
    fn counts(&self) -> (usize, usize) {
        let s = self.api.0.borrow();
        (s.sessions.len(), s.automations.len())
    }
}

impl Drop for Yard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

const DAY: &str = "2026-12-25";
const NEXT: &str = "2026-12-26";

fn wish() -> Wish {
    Wish {
        ideal: Some("Leave things better.".into()),
        token: Some(Tokens::default().make("x").unwrap()),
        ..Wish::default()
    }
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} is not {b}");
}

#[test]
fn add_makes_all_once() {
    let yard = Yard::new("add");
    let w = wish();
    let token = w.token.as_ref().unwrap().show().to_string();
    let said = yard.on(DAY).add("Ash", w).unwrap();
    assert!(
        said.contains("session mind") && said.contains("watch aut_1"),
        "{said}"
    );
    let mode = |p: &str| {
        fs::metadata(yard.folder.join(p))
            .unwrap()
            .permissions()
            .mode()
            & 0o777
    };
    assert_eq!(
        (mode("Ash"), mode("Ash/opencode.json"), mode("minds.json")),
        (0o700, 0o600, 0o600)
    );

    let log = yard.api.0.borrow().log.len();
    let again = yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert!(again.contains("already"), "{again}");
    // Only the connection is new, or OpenCode would drop events in a new form.
    let new = yard.api.0.borrow().log[log..].to_vec();
    let connect = "POST /api/experimental/mcp/bellward/connect?location";
    assert!(new.len() == 1 && new[0].starts_with(connect), "{new:?}");
    assert_eq!(yard.counts(), (2, 1));
    let model = Some("openai/other".into());
    let other = yard.on(DAY).add(
        "Ash",
        Wish {
            model,
            ..Wish::default()
        },
    );
    assert!(other.unwrap().contains("model of mind changed"));

    // The token is in the one file that needs it and nowhere else.
    let config = fs::read_to_string(yard.folder.join("Ash/opencode.json")).unwrap();
    assert!(config.contains(&token));
    let state = fs::read_to_string(yard.folder.join("minds.json")).unwrap();
    let list = yard.on(DAY).list().unwrap();
    let prompts = yard.api.0.borrow().prompts.join("");
    assert!(
        ![state, list, said, prompts]
            .iter()
            .any(|t| t.contains(&token))
    );
}

#[test]
fn add_tries_three_times() {
    let yard = Yard::new("clumsy");
    yard.api.0.borrow_mut().clumsy = 2;
    assert!(yard.on(DAY).add("Ash", wish()).unwrap().contains("3 tries"));
    yard.api.0.borrow_mut().clumsy = 9;
    let said = yard.on(DAY).add("Wren", wish()).unwrap_err();
    assert!(said.contains("3 tries"), "{said}");
    assert_eq!(yard.api.0.borrow().prompts.len(), 6);
    yard.api.0.borrow_mut().clumsy = 0;
    yard.on(DAY).add("Wren", Wish::default()).unwrap();
    assert_eq!(yard.counts(), (4, 2));
}

#[test]
fn a_closed_game_costs_no_prompt() {
    let yard = Yard::new("closed");
    yard.api.0.borrow_mut().closed = true;
    let said = yard.on(DAY).add("Ash", wish()).unwrap_err();
    assert!(said.contains("does not reach the game"), "{said}");
    assert!(yard.api.0.borrow().prompts.is_empty());
    yard.api.0.borrow_mut().closed = false;
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert_eq!(yard.counts(), (2, 1));
}

#[test]
fn add_repairs_each_part() {
    let yard = Yard::new("repair").with(&["Ash"]);
    let old = yard.mind("Ash");
    let delete = |path: String| yard.api.call("DELETE", &path, None).unwrap();

    delete(format!(
        "/api/experimental/automation/{}",
        old.watch.clone().unwrap()
    ));
    assert!(
        yard.on(DAY)
            .list()
            .unwrap()
            .contains("the watch is missing")
    );
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert_eq!(
        (yard.mind("Ash").mind, yard.counts()),
        (old.mind.clone(), (2, 1))
    );

    // A new session of the mind needs a watch that points to it.
    delete(format!("/api/session/{}", old.mind.clone().unwrap()));
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    let now = yard.mind("Ash");
    assert_ne!(now.mind, old.mind);
    assert_eq!(yard.counts(), (2, 1));
    let target = yard.api.0.borrow().automations[&now.watch.unwrap()]["action"]["to"].clone();
    assert_eq!(target["session"], now.mind.unwrap());

    // A second watch in the warden's session goes.
    let warden = yard.mind("Ash").warden.unwrap();
    {
        let s = &mut *yard.api.0.borrow_mut();
        let copy = s.automations.values().next().unwrap().clone();
        s.automation(&warden, &copy);
    }
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert_eq!(yard.counts(), (2, 1));

    // One that paused itself is started, or made anew when it does not start.
    for stuck in [false, true] {
        let id = yard.mind("Ash").watch.unwrap();
        {
            let s = &mut *yard.api.0.borrow_mut();
            let a = s.automations.get_mut(&id).unwrap();
            (a["status"], a["stuck"]) = (json!("paused"), json!(stuck));
        }
        yard.on(DAY).add("Ash", Wish::default()).unwrap();
        assert_eq!(yard.status("Ash"), "active");
        assert_eq!(yard.mind("Ash").watch.unwrap() != id, stuck);
        assert_eq!(yard.counts(), (2, 1));
    }

    fs::remove_file(yard.folder.join("Ash/opencode.json")).unwrap();
    assert!(
        yard.on(DAY)
            .add("Ash", Wish::default())
            .unwrap_err()
            .contains("--token-file")
    );
    yard.on(DAY)
        .add(
            "Ash",
            Wish {
                token: wish().token,
                ..Wish::default()
            },
        )
        .unwrap();
    assert_eq!(yard.counts(), (2, 1));
}

#[test]
fn a_command_cut_short_anywhere_is_finished_by_the_next() {
    for calls in 0..20 {
        let yard = Yard::new(&format!("cut{calls}"));
        yard.api.0.borrow_mut().left = Some(calls);
        let _ = yard.on(DAY).add("Ash", wish());
        let up = || {
            let s = &mut *yard.api.0.borrow_mut();
            (s.left, s.down) = (None, false);
        };
        up();
        yard.on(DAY).add("Ash", Wish::default()).unwrap();
        assert_eq!(yard.counts(), (2, 1), "add after {calls}");
        assert_eq!(yard.api.0.borrow().rounds.len(), 1, "add after {calls}");
        yard.api.0.borrow_mut().left = Some(calls);
        let _ = yard.on(DAY).remove("Ash");
        up();
        if yard.state().minds.contains_key("Ash") {
            yard.on(DAY).remove("Ash").unwrap();
        }
        assert_eq!(yard.counts(), (0, 0), "remove after {calls}");
        assert!(!yard.folder.join("Ash").exists());
    }
}

#[test]
fn a_folder_of_somebody_else_is_left_alone() {
    let yard = Yard::new("foreign");
    fs::create_dir_all(yard.folder.join("Ash")).unwrap();
    assert!(
        yard.on(DAY)
            .add("Ash", wish())
            .unwrap_err()
            .contains("not made by")
    );
    assert!(yard.on(DAY).remove("Ash").is_err());
    assert!(yard.folder.join("Ash").exists());
}

#[test]
fn cost_is_neither_lost_nor_doubled() {
    let yard = Yard::new("ledger").with(&["Ash"]);
    let spent = || yard.state().day.cost();
    yard.cost("Ash", 1.0);
    yard.on(DAY).check(None, None).unwrap();
    yard.on(DAY).check(None, None).unwrap();
    near(spent(), 1.0);

    // A session keeps its cost when it is compacted, and gets a little more.
    let id = yard.mind("Ash").mind.unwrap();
    yard.api.0.borrow_mut().contexts.insert(id.clone(), 25_000);
    yard.runs("Ash", 3);
    let line = yard.on(DAY).check(None, None).unwrap();
    assert!(
        line.contains("Ash compacted at 25000") && line.contains("4 wakes"),
        "{line}"
    );
    yard.cost("Ash", 1.25);
    yard.on(DAY).check(None, None).unwrap();
    near(spent(), 1.25);

    // A new session starts at nothing.
    yard.api
        .call("DELETE", &format!("/api/session/{id}"), None)
        .unwrap();
    yard.on(DAY).check(None, None).unwrap();
    near(spent(), 1.25);
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    yard.cost("Ash", 0.5);
    yard.on(DAY).check(None, None).unwrap();
    near(spent(), 1.75);

    // Midnight: only what is new counts for the new day.
    yard.on(NEXT).check(None, None).unwrap();
    near(spent(), 0.0);
    yard.cost("Ash", 0.75);
    yard.on(NEXT).check(None, None).unwrap();
    near(spent(), 0.25);

    // The cost of a removed one stays in the day.
    yard.cost("Ash", 1.0);
    yard.on(NEXT).remove("Ash").unwrap();
    near(spent(), 0.5);
}

#[test]
fn compacts_only_idle_ones_and_once_for_each_wake() {
    let yard = Yard::new("compact").with(&["Ash"]);
    let id = yard.mind("Ash").mind.unwrap();
    let times = || {
        let s = yard.api.0.borrow();
        s.log.iter().filter(|l| l.ends_with("/compact")).count()
    };
    let long = || yard.api.0.borrow_mut().contexts.insert(id.clone(), 30_000);
    long();
    yard.runs("Ash", 1);
    yard.api.0.borrow_mut().running.push(id.clone());
    yard.on(DAY).check(None, None).unwrap();
    assert_eq!(times(), 0);
    yard.api.0.borrow_mut().running.clear();
    yard.on(DAY).check(None, Some(40_000)).unwrap();
    assert_eq!(times(), 0);
    yard.on(DAY).check(None, Some(20_000)).unwrap();
    assert_eq!(times(), 1);
    long();
    yard.on(DAY).check(None, None).unwrap();
    assert_eq!(times(), 1);
    yard.runs("Ash", 2);
    yard.on(DAY).check(None, None).unwrap();
    assert_eq!(times(), 2);
}

#[test]
fn the_limit_stops_all_and_starts_only_its_own() {
    let yard = Yard::new("limit").with(&["Ash", "Elm", "Wren"]);
    yard.on(DAY).pause(Some("Wren")).unwrap();
    // Elm was paused by somebody in OpenCode itself.
    let elm = yard.mind("Elm").watch.unwrap();
    yard.api.0.borrow_mut().automations.get_mut(&elm).unwrap()["status"] = json!("paused");
    yard.cost("Ash", 20.0);
    yard.cost("Wren", 9.9);
    yard.on(DAY).check(None, None).unwrap();
    assert_eq!(yard.status("Ash"), "active");
    yard.cost("Ash", 20.1);
    let line = yard.on(DAY).check(None, None).unwrap();
    assert!(
        line.contains("Ash paused, 30 dollars a day are spent"),
        "{line}"
    );
    assert!(
        !line.contains("Elm") && !line.contains("Wren") && !line.contains('\n'),
        "{line}"
    );
    let paused = |n| yard.mind(n).paused;
    assert_eq!(paused("Ash"), Some(Paused::Limit));
    assert_eq!((paused("Elm"), paused("Wren")), (None, Some(Paused::User)));
    assert!(yard.on(DAY).list().unwrap().contains("Stopped: 30 dollars"));

    // Neither a resume nor a new character gets around it.
    assert!(
        yard.on(DAY)
            .resume(Some("Ash"))
            .unwrap()
            .contains("until tomorrow")
    );
    assert_eq!(yard.status("Ash"), "paused");
    yard.on(DAY).add("Oak", wish()).unwrap();
    assert_eq!(
        (yard.status("Oak").as_str(), paused("Oak")),
        ("paused", Some(Paused::Limit))
    );

    // Listing on the next day changes nothing, checking does.
    yard.on(NEXT).list().unwrap();
    assert_eq!(yard.status("Ash"), "paused");
    let line = yard.on(NEXT).check(None, None).unwrap();
    assert!(line.contains("Ash resumed; Oak resumed"), "{line}");
    let status = ["Ash", "Oak", "Elm", "Wren"].map(|n| yard.status(n));
    assert_eq!(status, ["active", "active", "paused", "paused"]);
    assert_eq!(yard.state().day.stopped, None);
}

#[test]
fn a_pause_by_the_user_outlives_the_limit() {
    let yard = Yard::new("both").with(&["Ash"]);
    yard.cost("Ash", 0.01);
    yard.on(DAY).check(Some(0.001), None).unwrap();
    assert_eq!(yard.status("Ash"), "paused");
    yard.on(DAY).pause(None).unwrap();
    yard.on(NEXT).check(None, None).unwrap();
    assert_eq!(yard.status("Ash"), "paused");
    near(yard.state().limit, 0.001);
    yard.on(NEXT).resume(None).unwrap();
    assert_eq!(yard.status("Ash"), "active");
}

#[test]
fn a_limit_cut_short_is_finished_by_the_next_check() {
    for calls in 0..12 {
        let yard = Yard::new(&format!("limitcut{calls}")).with(&["Ash", "Wren"]);
        yard.cost("Ash", 31.0);
        for day in [DAY, NEXT] {
            yard.api.0.borrow_mut().left = Some(calls);
            let _ = yard.on(day).check(None, None);
            {
                let s = &mut *yard.api.0.borrow_mut();
                (s.left, s.down) = (None, false);
            }
            yard.on(day).check(None, None).unwrap();
            let expect = if day == DAY { "paused" } else { "active" };
            assert_eq!(
                [yard.status("Ash"), yard.status("Wren")],
                [expect; 2],
                "{day} {calls}"
            );
        }
    }
}

#[test]
fn a_silent_service_changes_nothing() {
    let yard = Yard::new("down").with(&["Ash"]);
    yard.cost("Ash", 2.0);
    yard.on(DAY).check(None, None).unwrap();
    yard.api.0.borrow_mut().down = true;
    let line = yard.on(DAY).check(None, None).unwrap_err();
    assert!(
        line.contains("no service") && !line.contains('\n'),
        "{line}"
    );
    assert!(yard.on(DAY).list().unwrap().contains("does not answer"));
    assert!(yard.on(DAY).add("Ash", Wish::default()).is_err());
    assert!(yard.on(DAY).remove("Ash").is_err());
    assert!(yard.folder.join("Ash/opencode.json").exists());
    yard.api.0.borrow_mut().down = false;
    yard.on(DAY).check(None, None).unwrap();
    near(yard.state().day.cost(), 2.0);
    assert_eq!(yard.counts(), (2, 1));
}

#[test]
fn a_damaged_file_is_not_written_over() {
    let yard = Yard::new("damaged").with(&["Ash"]);
    let path = yard.folder.join("minds.json");
    fs::write(&path, "{ half").unwrap();
    assert!(
        yard.on(DAY)
            .check(None, None)
            .unwrap_err()
            .contains("damaged")
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ half");
}

#[test]
fn one_command_at_a_time() {
    let yard = Yard::new("lock");
    let store = yard.store();
    let first = store.lock(Duration::ZERO).unwrap();
    assert!(first.is_some() && store.lock(Duration::ZERO).unwrap().is_none());
    drop(first);
    assert!(store.lock(Duration::ZERO).unwrap().is_some());
}

#[test]
fn the_timer_may_run_only_its_command() {
    let yard = Yard::new("timer").with(&["Ash"]);
    let command = "/bin/bellward-minds --folder /x check";
    yard.on(DAY).timer_on(command).unwrap();
    assert!(yard.on(DAY).timer_on(command).unwrap().contains("already"));
    assert_eq!(yard.counts(), (3, 2));
    let id = yard.state().steward.unwrap().session;
    let rules = yard.api.0.borrow().sessions[&id]["permissions"].clone();
    assert_eq!(
        rules,
        json!([
            { "action": "*", "resource": "*", "effect": "deny" },
            { "action": "shell", "resource": command, "effect": "allow" },
        ])
    );
    yard.on(DAY).timer_on("/new/bellward-minds check").unwrap();
    assert_eq!(yard.counts(), (3, 2));
    assert!(yard.on(DAY).timer_on("/a*/bellward-minds check").is_err());
    yard.on(DAY).timer_off().unwrap();
    assert_eq!(yard.counts(), (2, 1));
}

#[test]
fn only_its_own_things_are_touched() {
    let yard = Yard::new("own");
    {
        let s = &mut *yard.api.0.borrow_mut();
        s.sessions.insert(
            "ses_other".into(),
            json!({ "cost": 99.0, "title": "Ash, a mind in Bellward" }),
        );
        s.automation("ses_other", &json!({ "name": "Ash is woken" }));
    }
    let yard = yard.with(&["Ash"]);
    yard.cost("Ash", 40.0);
    yard.on(DAY).check(None, None).unwrap();
    near(yard.state().day.cost(), 40.0);
    yard.on(DAY).remove("Ash").unwrap();
    assert_eq!(yard.counts(), (1, 1));
    assert!(
        !yard
            .api
            .0
            .borrow()
            .log
            .iter()
            .any(|l| l.contains("ses_other"))
    );
    assert_eq!(yard.api.0.borrow().automations["aut_1"]["status"], "active");
}

#[test]
fn the_child_process_and_its_errors() {
    let yard = Yard::new("child");
    let _ = yard.store();
    let run = |script: &str, patience| {
        let program = yard.folder.join("opencode");
        fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let api = OpenCode {
            program,
            patience: Duration::from_millis(patience),
        };
        api.call("GET", "/api/x", Some(&json!({ "a": 1 })))
    };
    let echo = r#"printf '["%s","%s","%s","%s"]' "$1" "$2" "$3" "$4""#;
    assert_eq!(
        run(echo, 5000).unwrap(),
        json!(["api", "GET", "/api/x", "--data"])
    );
    assert_eq!(run("exit 0", 5000).unwrap(), Value::Null);
    assert_eq!(
        run("echo '{}'; echo 'HTTP 404 Not Found' >&2; exit 1", 5000),
        Err(Fault::Missing)
    );
    let Err(Fault::Other(text)) = run("echo no >&2; echo HTTP 503; exit 1", 5000) else {
        panic!()
    };
    assert!(text.contains("no HTTP 503"), "{text}");
    let Err(Fault::Other(text)) = run("exec sleep 20", 100) else {
        panic!()
    };
    assert!(text.contains("in time"), "{text}");
}

const PLUGIN: &str = "Ash/.opencode/plugins/clean.js";

#[test]
fn add_writes_the_plugin_and_repairs_it() {
    let yard = Yard::new("plugin").with(&["Ash"]);
    let file = yard.folder.join(PLUGIN);
    let read = || fs::read_to_string(&file).unwrap();
    let mode = |p: PathBuf| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(read(), include_str!("../src/clean.js"));
    assert_eq!(mode(file.clone()), 0o600);
    assert_eq!(mode(yard.folder.join("Ash/.opencode")), 0o700);

    let written = || fs::metadata(&file).unwrap().modified().unwrap();
    let before = written();
    let again = yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert!(again.contains("already"), "{again}");
    assert_eq!(written(), before);

    for harm in ["change", "open", "delete"] {
        match harm {
            "change" => fs::write(&file, "export default {}").unwrap(),
            "open" => fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap(),
            _ => fs::remove_file(&file).unwrap(),
        }
        let list = yard.on(DAY).list().unwrap();
        assert!(list.contains("clean.js is missing or changed"), "{list}");
        assert!(yard.on(DAY).check(None, None).is_err());
        let said = yard.on(DAY).add("Ash", Wish::default()).unwrap();
        assert!(said.contains("plugin clean.js"), "{said}");
        assert_eq!(read(), include_str!("../src/clean.js"));
        assert!(yard.on(DAY).check(None, None).is_ok());
    }
}

#[test]
fn a_request_that_was_not_clean_is_shown() {
    let yard = Yard::new("sent").with(&["Ash"]);
    let now = fs::metadata(yard.folder.join(PLUGIN))
        .and_then(|m| m.modified())
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let ran = |busy: i64, idle: i64| {
        let id = yard.mind("Ash").mind.unwrap();
        let s = &mut *yard.api.0.borrow_mut();
        s.sessions.get_mut(&id).unwrap()["time"] = json!({ "busy": busy, "idle": idle });
    };
    let wrote = |report: Value| {
        fs::write(yard.folder.join("Ash/sent-mind.json"), report.to_string()).unwrap()
    };
    let shows = |clean: &str, why: &str| {
        let list = yard.on(DAY).list().unwrap();
        let line = list.lines().nth(1).unwrap();
        assert!(line.ends_with(&format!(" {clean}")), "{list}");
        assert!(list.contains(why), "{list}");
        let check = yard.on(DAY).check(None, None);
        assert_eq!(check.is_err(), clean == "no", "{check:?}");
        assert!(clean != "no" || check.unwrap_err().contains(why));
        let add = yard.on(DAY).add("Ash", Wish::default());
        assert_eq!(add.is_err(), clean == "no", "{add:?}");
    };

    shows("-", "");
    // Before the plugin was there, and still running.
    ran(now - 900, now - 800);
    shows("-", "");
    ran(now + 1000, now - 800);
    shows("-", "");
    // Ended without a word of the plugin, or with an old one.
    ran(now + 1000, now + 2000);
    shows("no", "did not see its last request");
    wrote(json!({ "at": now + 900, "ok": true }));
    shows("no", "did not see its last request");
    wrote(json!({ "at": now + 1500, "ok": true, "cut": [["core/instructions", 6001]] }));
    shows("yes", "");
    wrote(json!({ "at": now + 1500, "ok": false, "why": "another plugin\nchanged it" }));
    shows("no", "was stopped: another plugin changed it");
}

#[test]
fn the_rule_of_the_plugin() {
    let yard = Yard::new("rule");
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/clean.mjs");
    let run = |with: &str| {
        std::process::Command::new(with)
            .args([script.as_ref(), yard.folder.as_os_str()])
            .output()
    };
    match run("node").or_else(|_| run("bun")) {
        Ok(out) => assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        ),
        Err(_) => eprintln!("SKIPPED: neither node nor bun is here"),
    }
}

#[test]
fn a_new_character_begins_once() {
    let yard = Yard::new("first");
    let said = yard.on(DAY).add("Ash", wish()).unwrap();
    assert!(said.contains("first round started"), "{said}");
    let rounds = || yard.api.0.borrow().rounds.clone();
    assert_eq!(rounds().len(), 1);
    assert_eq!(rounds()[0].1, yard.mind("Ash").mind.unwrap());
    assert!(rounds()[0].2.contains("since 0"));
    assert_eq!(yard.state().day.by["Ash"].wakes, 1);

    let again = yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert!(again.contains("already"), "{again}");
    yard.on(DAY).check(None, None).unwrap();
    // OpenCode shall load a folder that is new, and only then.
    let log = yard.api.0.borrow().log.clone();
    let fresh: Vec<_> = log.iter().filter(|l| l.contains("location?")).collect();
    assert!(fresh.len() == 1 && fresh[0].ends_with("/Ash"), "{fresh:?}");
    // A repair, even with a new session, is no new beginning.
    let mind = yard.mind("Ash").mind.unwrap();
    yard.api
        .call("DELETE", &format!("/api/session/{mind}"), None)
        .unwrap();
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert_eq!(rounds().len(), 1);

    // Those that an earlier version of this command made have begun long ago.
    let file = yard.folder.join("minds.json");
    let mut old: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    old["minds"]["Ash"].as_object_mut().unwrap().remove("first");
    fs::write(&file, old.to_string()).unwrap();
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    yard.on(DAY).check(None, None).unwrap();
    assert_eq!(rounds().len(), 1);
}

#[test]
fn a_first_round_waits_for_the_world() {
    let yard = Yard::new("later");
    yard.api.0.borrow_mut().closed = true;
    let said = yard.on(DAY).add("Ash", wish()).unwrap_err();
    assert!(said.contains("then run add Ash again"), "{said}");
    yard.on(DAY).timer_on("x check").unwrap();
    let said = yard.on(DAY).add("Wren", wish()).unwrap_err();
    assert!(said.contains("the timer does the rest"), "{said}");
    assert!(yard.on(DAY).check(None, None).is_err());
    let list = yard.on(DAY).list().unwrap();
    assert!(list.contains("first round is still to come"), "{list}");
    assert!(yard.api.0.borrow().rounds.is_empty());

    yard.api.0.borrow_mut().closed = false;
    let said = yard.on(DAY).check(None, None).unwrap();
    assert_eq!(said.matches("first round started").count(), 2, "{said}");
    yard.on(DAY).check(None, None).unwrap();
    assert_eq!(yard.api.0.borrow().rounds.len(), 2);
}

#[test]
fn a_first_round_keeps_to_the_limit_and_the_pause() {
    let yard = Yard::new("held").with(&["Ash"]);
    yard.cost("Ash", 50.0);
    assert!(yard.on(DAY).check(None, None).is_ok());
    yard.on(DAY).add("Wren", wish()).unwrap();
    yard.on(DAY).check(None, None).unwrap();
    assert_eq!(yard.api.0.borrow().rounds.len(), 1);
    yard.on(NEXT).check(None, None).unwrap();
    assert_eq!(yard.api.0.borrow().rounds.len(), 2);

    yard.api.0.borrow_mut().closed = true;
    assert!(yard.on(NEXT).add("Tarn", wish()).is_err());
    yard.api.0.borrow_mut().closed = false;
    let _ = yard.on(NEXT).pause(Some("Tarn"));
    yard.on(NEXT).check(None, None).unwrap();
    assert_eq!(yard.api.0.borrow().rounds.len(), 2);
    // Paused before it was whole: add makes the rest, resume begins.
    yard.on(NEXT).add("Tarn", Wish::default()).unwrap();
    assert_eq!(yard.api.0.borrow().rounds.len(), 2);
    let said = yard.on(NEXT).resume(Some("Tarn")).unwrap();
    assert!(said.contains("Tarn: first round started"), "{said}");
    assert_eq!(yard.api.0.borrow().rounds.len(), 3);
}

#[test]
fn a_word_to_all_starts_a_round_for_each_that_is_not_paused() {
    let yard = Yard::new("tell").with(&["Ash", "Fern", "Wren"]);
    yard.on(DAY).pause(Some("Fern")).unwrap();
    let ash = yard.mind("Ash").mind.unwrap();
    // As OpenCode keeps the message of an automation.
    let woken = |since: u32, cursor: u32| {
        let data = json!({ "count": 1, "cursor": cursor, "kinds": ["quiet"], "since": since });
        let event = json!({ "id": "1-1-1798241171368", "data": data });
        json!({
            "type": "synthetic",
            "metadata": { "automation": { "event": "bellward.stirred", "run": 1 } },
            "text": format!("Do one round.\n```json\n{event}\n```"),
        })
    };
    let messages = vec![
        json!({ "type": "compaction", "summary": "bellward.stirred, cursor: 998" }),
        json!({ "type": "assistant", "text": "bellward.stirred, cursor: 999" }),
        woken(31, 47),
        woken(9, 31),
    ];
    yard.api
        .0
        .borrow_mut()
        .messages
        .insert(ash.clone(), messages);
    yard.api.0.borrow_mut().rounds.clear();
    let said = yard.on(DAY).tell(&["all".into()], " Go. ").unwrap();
    assert_eq!(
        said,
        "Ash: told, since 47\nFern: paused, left alone\nWren: told, since 0"
    );
    let rounds = yard.api.0.borrow().rounds.clone();
    assert_eq!(rounds.len(), 2);
    assert!(rounds[0].1 == ash && rounds[0].2.contains(": Go.\n"));
    assert!(rounds[0].2.ends_with("since 47") && rounds[1].2.ends_with("since 0"));
    assert_ne!(rounds[0].0, rounds[1].0);
    let state = yard.state();
    let wakes = |n: &str| state.day.by[n].wakes;
    assert_eq!((wakes("Ash"), wakes("Fern"), wakes("Wren")), (2, 1, 2));
}

#[test]
fn one_that_is_not_reached_does_not_stop_the_others() {
    let yard = Yard::new("tell-gone").with(&["Ash", "Fern", "Wren"]);
    let gone = yard.mind("Fern").mind.unwrap();
    yard.api.0.borrow_mut().sessions.remove(&gone);
    yard.api.0.borrow_mut().rounds.clear();
    let names = ["Fern", "Ash", "Wren", "Ash"].map(String::from);
    let said = yard.on(DAY).tell(&names, "Go.").unwrap_err();
    assert!(said.contains("Fern: not told"), "{said}");
    assert!(said.contains("Ash: told") && said.contains("Wren: told"));
    assert_eq!(yard.api.0.borrow().rounds.len(), 2);

    for (names, text) in [
        (vec!["Ash", "Nobody"], "Go."),
        (vec![], "Go."),
        (vec!["Ash"], " "),
    ] {
        let names: Vec<_> = names.into_iter().map(String::from).collect();
        yard.on(DAY).tell(&names, text).unwrap_err();
    }
    yard.on(DAY).check(Some(0.5), None).ok();
    yard.cost("Ash", 0.6);
    let said = yard.on(DAY).tell(&["Ash".into()], "Go.").unwrap_err();
    assert!(said.contains("dollars a day are spent"), "{said}");
    assert_eq!(yard.api.0.borrow().rounds.len(), 2);
}

#[test]
fn a_task_is_kept_shown_and_changed() {
    let yard = Yard::new("task").with(&["Wren"]);
    let with = |task: &str| Wish {
        task: Some(task.into()),
        ..wish()
    };
    let system = || {
        let file = fs::read_to_string(yard.folder.join("Ash/opencode.json")).unwrap();
        let file: Value = serde_json::from_str(&file).unwrap();
        file["agents"]["mind"]["system"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let long =
        "Be the first team at the top level, together with Wren, Fern and Moss, by any means.";
    yard.on(DAY).add("Ash", with(long)).unwrap();
    assert!(system().contains(&format!("What is asked of you: {long}")));
    yard.on(DAY).add("Ash", Wish::default()).unwrap();
    assert!(system().contains(long));
    let list = yard.on(DAY).list().unwrap();
    assert!(
        list.contains("task: Be the first team at the top level"),
        "{list}"
    );
    assert!(!list.contains("by any means") && list.matches("task:").count() == 1);
    yard.on(DAY).add("Ash", with("Rest.")).unwrap();
    assert!(system().contains("asked of you: Rest.") && !system().contains(long));
    let said = yard.on(DAY).add("Ash", with(&"x".repeat(601))).unwrap_err();
    assert!(said.contains("600"), "{said}");
    assert_eq!(yard.mind("Ash").task, "Rest.");
}
