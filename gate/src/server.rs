use crate::{
    door::{Asked, Door},
    front::{self, BODY_BYTES},
    history::{Happening, History, Kind},
    kept::Keepsakes,
    load::{Load, Long},
    mcp::Handler,
    pace::Pacer,
    resources::{self, Shelf},
    skills::{self, Handbook, SkillFile},
    text::now_ms,
    tokens::Tokens,
    tools,
};
use axum::{Router, middleware};
use rmcp::{
    model::Tool,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
    },
};
use serde_json::{Value, json};
use std::{
    io,
    net::{Ipv4Addr, TcpListener},
    sync::Arc,
    thread::JoinHandle,
    time::Duration,
};
use tokio::sync::{Notify, mpsc, watch};

/// How often a character's author may be woken. Whoever speaks to somebody wants an answer within
/// seconds, so the hourly limit only stops two who would answer each other for ever.
#[derive(Debug, Clone)]
pub struct Limits {
    /// How long after the first happening others are still taken along.
    pub settle: Duration,
    /// The same for `asked` and `failed`.
    pub settle_urgent: Duration,
    /// The same for texts to the party. Its members often write at the same time.
    pub settle_party: Duration,
    /// Least time between two events.
    pub gap: Duration,
    /// Most events within `hour`.
    pub per_hour: usize,
    /// How many of them only `asked` and `failed` may use.
    pub kept_for_urgent: usize,
    /// Shorter only in tests.
    pub hour: Duration,
    /// The minute of `quiet_minutes`. Shorter only in tests.
    pub minute: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            settle: Duration::from_millis(400),
            settle_urgent: Duration::from_millis(200),
            settle_party: Duration::from_millis(1500),
            gap: Duration::from_secs(1),
            per_hour: 240,
            kept_for_urgent: 40,
            hour: Duration::from_secs(3600),
            minute: Duration::from_secs(60),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    /// Public, stable world branch ID. Use a fresh ID for each fork.
    pub branch: Option<String>,
    /// 0 takes any free port.
    pub port: u16,
    /// How long an ask may wait for the game.
    pub answer_within: Duration,
    pub spar_within: Duration,
    /// Asks that may wait at once; more are told that the world is busy.
    pub room: usize,
    pub limits: Limits,
    /// Names that `spar` accepts as opponents.
    pub yardsticks: Vec<String>,
    /// The longest `say`, in characters.
    pub say: usize,
    /// JSON Schema of what the world answers to `Ask::Look`: an object. The
    /// clients see it as the type of `look`.
    pub look: Value,
    pub shelves: Vec<Shelf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            branch: None,
            port: 46250,
            answer_within: Duration::from_secs(5),
            spar_within: Duration::from_secs(180),
            room: 256,
            limits: Limits::default(),
            yardsticks: Vec::new(),
            say: 300,
            look: json!({ "type": "object", "properties": {} }),
            shelves: Vec::new(),
        }
    }
}

pub struct Shared {
    pub branch: Option<String>,
    pub port: u16,
    pub answer_within: Duration,
    pub spar_within: Duration,
    pub limits: Limits,
    pub tokens: Arc<Tokens>,
    pub history: Arc<dyn History>,
    pub kept: Arc<Keepsakes>,
    pub skills: Vec<SkillFile>,
    pub shelves: Vec<Shelf>,
    pub yardsticks: Vec<String>,
    pub say: usize,
    pub tools: Vec<Tool>,
    pub door: mpsc::Sender<Asked>,
    pub load: Arc<Load>,
    /// Changes whenever some character's author is to be woken.
    pub stirred: watch::Sender<()>,
    pub closing: watch::Sender<bool>,
    pacer: Pacer,
    recorded: Notify,
    /// Somebody new waits for events.
    pub looked: Notify,
}

/// The running server. Dropping it closes the port.
pub struct Gate {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

/// How long open streams get to end by themselves.
const FAREWELL: Duration = Duration::from_millis(400);

impl Gate {
    /// Opens the port and serves from a thread of its own. Refuses settings
    /// or a handbook that no client could use.
    pub fn open(
        settings: Settings,
        tokens: Arc<Tokens>,
        history: Arc<dyn History>,
        kept: Arc<Keepsakes>,
        handbook: Handbook,
    ) -> io::Result<(Self, Door)> {
        let bad = |why: String| io::Error::new(io::ErrorKind::InvalidInput, why);
        tools::check_look(&settings.look).map_err(bad)?;
        if settings.branch.as_ref().is_some_and(|id| {
            id.trim().is_empty() || id.len() > 128 || id.contains(char::is_control)
        }) {
            return Err(bad("Expected a public branch ID of 1 to 128 bytes".into()));
        }
        resources::check(&settings.shelves).map_err(bad)?;
        let skills = skills::common(&handbook).map_err(bad)?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, settings.port))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let (tx, door) = Door::new(settings.room.max(1));
        let shared = Arc::new(Shared {
            branch: settings.branch,
            port,
            answer_within: settings.answer_within,
            spar_within: settings.spar_within,
            limits: settings.limits,
            tools: tools::list(&settings.look, &settings.yardsticks, settings.say),
            tokens,
            history,
            kept,
            skills,
            shelves: settings.shelves,
            yardsticks: settings.yardsticks,
            say: settings.say,
            door: tx,
            load: Arc::default(),
            stirred: watch::Sender::new(()),
            closing: watch::Sender::new(false),
            pacer: Pacer::default(),
            recorded: Notify::new(),
            looked: Notify::new(),
        });
        for who in shared.tokens.characters() {
            shared.pacer.resume(&who, &*shared.history);
        }
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()?;
        let serving = shared.clone();
        let thread = std::thread::Builder::new()
            .name("gate".into())
            .spawn(move || {
                if let Err(e) = runtime.block_on(serve(serving, listener)) {
                    eprintln!("The gate on port {port} stopped: {e}");
                }
                runtime.shutdown_background();
            })?;
        let gate = Self {
            shared,
            thread: Some(thread),
        };
        Ok((gate, door))
    }

    pub fn port(&self) -> u16 {
        self.shared.port
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/mcp", self.shared.port)
    }

    /// Keeps a happening and wakes the author when it is time. Returns its id.
    /// Everything that goes into the history must come through here.
    /// `Kind::Quiet` makes the gate itself.
    pub fn record(&self, who: &str, mut what: Happening) -> u64 {
        let s = &self.shared;
        what.wakes = what.wakes && s.kept.attention(who).wants(what.kind);
        let wakes = what.wakes;
        let id = s.pacer.record(who, &*s.history, what);
        if wakes {
            s.recorded.notify_one();
        }
        id
    }

    /// Ends all streams and frees the port, within a second.
    pub fn close(self) {}
}

impl Drop for Gate {
    fn drop(&mut self) {
        self.shared.closing.send_replace(true);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

async fn serve(shared: Arc<Shared>, listener: TcpListener) -> io::Result<()> {
    let listener = tokio::net::TcpListener::from_std(listener)?;
    let ours = ["127.0.0.1", "localhost"].map(|h| format!("{h}:{}", shared.port));
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_stateless_protocol_metadata_required(true)
        .with_max_request_body_bytes(BODY_BYTES)
        .with_allowed_hosts(ours.clone())
        .with_allowed_origins(ours.map(|h| format!("http://{h}")));
    let handler = Handler(shared.clone());
    let service = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    let app = Router::new()
        .route_service("/mcp", service)
        .route_layer(middleware::from_fn_with_state(shared.clone(), front::check));
    let mut closing = shared.closing.subscribe();
    let mut closed = shared.closing.subscribe();
    let server = axum::serve(listener, app).with_graceful_shutdown(async move {
        let _ = closing.wait_for(|c| *c).await;
    });
    tokio::select! {
        r = server => r,
        _ = wake(&shared) => Ok(()),
        _ = async {
            let _ = closed.wait_for(|c| *c).await;
            tokio::time::sleep(FAREWELL).await;
        } => Ok(()),
    }
}

async fn wake(s: &Shared) {
    let opened = now_ms();
    let (mut tokens, mut kept) = (s.tokens.watch(), s.kept.watch());
    loop {
        let quiet = quiet(s, opened);
        let (any, next) = s.pacer.turn(&*s.history, &s.limits);
        if any {
            s.stirred.send_replace(());
        }
        let next = next.map_or(quiet, |n| n.min(quiet));
        tokio::select! {
            _ = s.recorded.notified() => {}
            _ = s.looked.notified() => {}
            _ = tokens.changed() => {}
            _ = kept.changed() => {}
            _ = tokio::time::sleep(next) => {}
        }
    }
}

/// Tells those whom nothing woke for as long as they chose, and returns when
/// to look again. While nobody listens it is not told.
fn quiet(s: &Shared, opened: u64) -> Duration {
    let (now, minute) = (now_ms(), s.limits.minute.as_millis() as u64);
    let mut next = minute * 60;
    for who in s.tokens.characters() {
        let a = s.kept.attention(&who);
        if !a.wants(Kind::Quiet) {
            continue;
        }
        let last = s.pacer.last(&who).max(opened).max(a.since);
        let due = last + minute * u64::from(a.quiet_minutes);
        if now < due {
            next = next.min(due - now);
            continue;
        }
        if s.load.any(&who, Long::Stream) || s.load.any(&who, Long::Wait) {
            let text = format!("Nothing woke you for {} minutes", a.quiet_minutes);
            s.pacer
                .record(&who, &*s.history, Happening::new(Kind::Quiet, text));
        }
        next = next.min(minute);
    }
    Duration::from_millis(next.max(1))
}
