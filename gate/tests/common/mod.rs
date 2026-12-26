#![allow(dead_code)]

#[path = "../../examples/yard/world.rs"]
pub mod world;

use bellward_gate::*;
use serde_json::{Value, json};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use world::{World, handbook, shelves, view};

pub const VERSION: &str = "2026-07-28";

pub fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Quick enough for tests, and wide enough to hold nothing back.
pub fn quick() -> Settings {
    Settings {
        port: 0,
        limits: Limits {
            settle: ms(20),
            settle_urgent: ms(5),
            settle_party: ms(20),
            gap: ms(30),
            per_hour: 100_000,
            kept_for_urgent: 0,
            hour: ms(3_600_000),
            minute: ms(60_000),
        },
        yardsticks: vec!["duelist".into(), "bear".into()],
        look: view(),
        shelves: shelves(),
        ..Settings::default()
    }
}

/// A gate with a world behind it that ticks every 5 ms.
pub struct Yard {
    gate: Option<Arc<Gate>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    pub world: Arc<Mutex<World>>,
    pub tokens: Arc<Tokens>,
    pub history: Arc<Memory>,
    pub kept: Arc<Keepsakes>,
    pub settings: Settings,
    pub ash: String,
    pub wren: String,
}

impl Yard {
    pub fn open(settings: Settings) -> Self {
        let tokens = Arc::new(Tokens::default());
        let ash = tokens.make("Ash").unwrap().show().to_string();
        let wren = tokens.make("Wren").unwrap().show().to_string();
        let mut yard = Self {
            gate: None,
            stop: Arc::default(),
            thread: None,
            world: Arc::new(Mutex::new(World::new(&["Ash", "Wren"]))),
            tokens,
            history: Arc::default(),
            kept: Arc::default(),
            settings,
            ash,
            wren,
        };
        yard.start();
        yard
    }
    pub fn start(&mut self) {
        let (gate, mut door) = Gate::open(
            self.settings.clone(),
            self.tokens.clone(),
            self.history.clone(),
            self.kept.clone(),
            handbook(),
        )
        .unwrap();
        self.settings.port = gate.port();
        let gate = Arc::new(gate);
        let (g, w) = (gate.clone(), self.world.clone());
        self.stop = Arc::default();
        let stop = self.stop.clone();
        self.thread = Some(std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                for asked in door.take(100) {
                    w.lock().unwrap().answer(asked, &g);
                }
                std::thread::sleep(ms(5));
            }
        }));
        self.gate = Some(gate);
    }
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            t.join().unwrap();
        }
        self.gate = None;
    }
    pub fn port(&self) -> u16 {
        self.settings.port
    }
    pub fn record(&self, who: &str, what: Happening) -> u64 {
        self.gate.as_ref().unwrap().record(who, what)
    }
}

impl Drop for Yard {
    fn drop(&mut self) {
        self.stop();
    }
}

#[derive(Clone)]
pub struct Req {
    pub verb: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Value,
}

pub fn meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": VERSION,
        "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
        "io.modelcontextprotocol/clientCapabilities": {}
    })
}

/// A request as the specification wants it.
pub fn req(port: u16, token: &str, method: &str, mut params: Value) -> Req {
    let name = params["name"].as_str().or(params["uri"].as_str());
    let name = name.map(String::from);
    params["_meta"] = meta();
    let mut headers = vec![
        ("Host", format!("127.0.0.1:{port}")),
        ("Authorization", format!("Bearer {token}")),
        ("Content-Type", "application/json".into()),
        ("Accept", "application/json, text/event-stream".into()),
        ("MCP-Protocol-Version", VERSION.into()),
        ("Mcp-Method", method.into()),
    ];
    if let Some(name) = name {
        headers.push(("Mcp-Name", name));
    }
    Req {
        verb: "POST",
        headers,
        body: json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params }),
    }
}

impl Req {
    pub fn without(mut self, name: &str) -> Self {
        self.headers.retain(|(n, _)| *n != name);
        self
    }
    pub fn with(self, name: &'static str, value: &str) -> Self {
        let mut r = self.without(name);
        r.headers.push((name, value.into()));
        r
    }
    pub fn verb(mut self, verb: &'static str) -> Self {
        self.verb = verb;
        self
    }
    pub fn edit(mut self, f: impl FnOnce(&mut Value)) -> Self {
        f(&mut self.body);
        self
    }
    pub async fn open(&self, port: u16) -> Open {
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let body = self.body.to_string();
        let mut text = format!("{} /mcp HTTP/1.1\r\n", self.verb);
        for (n, v) in &self.headers {
            text += &format!("{n}: {v}\r\n");
        }
        text += &format!(
            "Connection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        tcp.write_all(text.as_bytes()).await.unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(tcp.read_u8().await.expect("an answer"));
        }
        let head = String::from_utf8(head).unwrap().to_lowercase();
        assert!(!head.contains("mcp-session-id"), "{head}");
        Open {
            status: head[9..12].parse().unwrap(),
            chunked: head.contains("transfer-encoding: chunked"),
            head,
            tcp,
            raw: Vec::new(),
            text: String::new(),
        }
    }
    pub async fn send(&self, port: u16) -> (u16, Value) {
        let mut open = self.open(port).await;
        let body = open.rest().await;
        let v = serde_json::from_str(&body).unwrap_or(Value::String(body));
        (open.status, v)
    }
}

/// An answer whose body is still coming.
pub struct Open {
    pub status: u16,
    pub head: String,
    chunked: bool,
    tcp: TcpStream,
    raw: Vec<u8>,
    text: String,
}

impl Open {
    async fn more(&mut self) -> bool {
        let mut buf = [0u8; 16384];
        let n = self.tcp.read(&mut buf).await.unwrap_or(0);
        self.raw.extend_from_slice(&buf[..n]);
        if !self.chunked {
            self.text += &String::from_utf8(std::mem::take(&mut self.raw)).unwrap();
            return n > 0;
        }
        while let Some(i) = self.raw.windows(2).position(|w| w == b"\r\n") {
            let size = std::str::from_utf8(&self.raw[..i]).unwrap();
            let size = usize::from_str_radix(size, 16).unwrap();
            if self.raw.len() < i + 2 + size + 2 {
                break;
            }
            self.text += std::str::from_utf8(&self.raw[i + 2..i + 2 + size]).unwrap();
            self.raw.drain(..i + 2 + size + 2);
            if size == 0 {
                break;
            }
        }
        n > 0
    }
    pub async fn rest(&mut self) -> String {
        while self.more().await {}
        std::mem::take(&mut self.text)
    }
    /// The next message of the stream, `None` when it has ended.
    pub async fn next(&mut self) -> Option<Value> {
        loop {
            while let Some(i) = self.text.find('\n') {
                let line: String = self.text.drain(..=i).collect();
                if let Some(v) = line
                    .strip_prefix("data:")
                    .and_then(|d| serde_json::from_str(d.trim()).ok())
                {
                    return Some(v);
                }
            }
            if !self.more().await {
                return None;
            }
        }
    }
    pub async fn next_event(&mut self) -> Option<Value> {
        loop {
            let v = self.next().await?;
            if v["method"] == "notifications/events/event" {
                return Some(v["params"].clone());
            }
        }
    }
}

pub fn tool(port: u16, token: &str, name: &str, args: Value) -> Req {
    let params = json!({ "name": name, "arguments": args });
    req(port, token, "tools/call", params)
}

async fn structured(port: u16, token: &str, name: &str, args: Value) -> Value {
    let (status, v) = tool(port, token, name, args).send(port).await;
    assert_eq!(status, 200, "{v}");
    let r = &v["result"];
    assert_ne!(r["isError"], true, "{v}");
    let text = r["content"][0]["text"].as_str().unwrap();
    let same: Value = serde_json::from_str(text).unwrap();
    assert_eq!(same, r["structuredContent"]);
    fits(port, token, name, &same).await;
    same
}

/// Every answer in every test is held against the tool's own schema.
async fn fits(port: u16, token: &str, name: &str, answer: &Value) {
    let (_, v) = req(port, token, "tools/list", json!({})).send(port).await;
    let tools = v["result"]["tools"].as_array().unwrap();
    let schema = &tools.iter().find(|t| t["name"] == name).unwrap()["outputSchema"];
    if let Err(e) = jsonschema::validate(schema, answer) {
        panic!("{name}: {e}\n{answer}");
    }
}

pub async fn good(port: u16, token: &str, name: &str, args: Value) -> Value {
    let v = structured(port, token, name, args).await;
    assert_eq!(v["ok"], true, "{v}");
    assert!(v["reason"].is_null() && v["message"].is_null(), "{v}");
    v
}

/// An expected refusal, as one text: reason, message, next and the rest.
pub async fn no(port: u16, token: &str, name: &str, reason: &str, args: Value) -> String {
    let v = structured(port, token, name, args).await;
    assert_eq!(
        (&v["ok"], &v["reason"]),
        (&json!(false), &json!(reason)),
        "{v}"
    );
    assert!(v["message"].is_string(), "{v}");
    v.to_string()
}

/// The text of a real fault.
pub async fn bad(port: u16, token: &str, name: &str, args: Value) -> String {
    let (status, v) = tool(port, token, name, args).send(port).await;
    assert_eq!(status, 200, "{v}");
    assert_eq!(v["result"]["isError"], true, "{v}");
    v["result"]["content"][0]["text"].as_str().unwrap().into()
}

pub async fn read(port: u16, token: &str, uri: &str) -> Result<String, Value> {
    let params = json!({ "uri": uri });
    let (_, v) = req(port, token, "resources/read", params).send(port).await;
    match v["result"]["contents"][0]["text"].as_str() {
        Some(text) => Ok(text.into()),
        None => Err(v["error"].clone()),
    }
}

pub async fn read_json(port: u16, token: &str, uri: &str) -> Value {
    serde_json::from_str(&read(port, token, uri).await.unwrap()).unwrap()
}

pub async fn stream(port: u16, token: &str, more: Value) -> Open {
    let mut params = json!({ "name": EVENT });
    for (k, v) in more.as_object().unwrap() {
        params[k] = v.clone();
    }
    let open = req(port, token, "events/stream", params).open(port).await;
    assert_eq!(open.status, 200);
    open
}
