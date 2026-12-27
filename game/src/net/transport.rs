//! An ordered stream carries every control. Copies in QUIC datagrams cover short
//! gaps during retransmission. A late picture never holds up the next picture.
use super::{Keys, Picture};
use bellward_gate::{Token, Tokens};
use quinn::{Connection, Endpoint, RecvStream, SendStream, TransportConfig};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::{self, Write},
    net::SocketAddr,
    os::unix::fs::OpenOptionsExt,
    path::Path,
    sync::{Arc, mpsc as blocking},
    thread,
    time::Duration,
};
use tokio::{
    runtime::Builder,
    sync::{mpsc, oneshot, watch},
    time::timeout,
};

const HOST: &str = "world.bellward";
const VERSION: u32 = 1;
const HELLO: Duration = Duration::from_secs(12);
// A transfer between two books identifies both books and all their pages.
const MAX_KEYS: usize = 4096;
const COPIES: usize = 3;
const MAX_PICTURE: usize = 4 * 1024 * 1024;
const ACCEPT: u8 = 0;
const UNKNOWN: u8 = 1;
pub(super) const ALREADY: u8 = 2;
pub(super) const FULL: u8 = 3;

fn create(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .mode(0o600)
        .create_new(true)
        .write(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

pub(super) const CERTIFICATE: &str = "world.der";
fn identity(dir: &Path) -> io::Result<quinn::ServerConfig> {
    let cert = dir.join(CERTIFICATE);
    let key = dir.join("world.pk8");
    if !cert.try_exists()? && !key.try_exists()? {
        let pair =
            rcgen::generate_simple_self_signed(vec![HOST.into()]).map_err(io::Error::other)?;
        create(&key, &pair.signing_key.serialize_der())?;
        create(&cert, pair.cert.der())?;
    }
    let cert = CertificateDer::from(fs::read(cert)?);
    let key = PrivatePkcs8KeyDer::from(fs::read(key)?);
    let mut config =
        quinn::ServerConfig::with_single_cert(vec![cert], key.into()).map_err(io::Error::other)?;
    let mut transport = settings();
    transport.max_concurrent_bidi_streams(1u32.into());
    transport.max_concurrent_uni_streams(0u32.into());
    config.transport_config(Arc::new(transport));
    Ok(config)
}

fn settings() -> TransportConfig {
    let mut t = TransportConfig::default();
    t.congestion_controller_factory(Arc::new(quinn::congestion::BbrConfig::default()));
    t.keep_alive_interval(Some(Duration::from_secs(1)));
    t.max_idle_timeout(Some(Duration::from_secs(6).try_into().unwrap()));
    t.datagram_receive_buffer_size(Some(16 * 1024));
    t.datagram_send_buffer_size(8 * 1024);
    t
}

/// The game loop alone gives somebody a body, at a tick boundary.
pub(super) struct Arrival {
    pub name: String,
    pub answer: oneshot::Sender<Result<(), u8>>,
    pub keys: mpsc::Receiver<Keys>,
    pub pictures: watch::Sender<Option<Arc<Picture>>>,
}

pub(super) struct Service {
    pub address: SocketAddr,
    pub arrivals: mpsc::Receiver<Arrival>,
    stop: Option<oneshot::Sender<()>>,
    task: Option<thread::JoinHandle<()>>,
}
impl Service {
    pub fn listen(dir: &Path, address: SocketAddr, tokens: Tokens) -> io::Result<Self> {
        let rt = Builder::new_current_thread().enable_all().build()?;
        let endpoint = {
            let _entered = rt.enter();
            Endpoint::server(identity(dir)?, address)?
        };
        let address = endpoint.local_addr()?;
        let (tx, arrivals) = mpsc::channel(64);
        let (stop, mut closed) = oneshot::channel();
        let tokens = Arc::new(tokens);
        let task = thread::Builder::new()
            .name("windows".into())
            .spawn(move || {
                rt.block_on(async move {
                    loop {
                        tokio::select! {
                            _ = &mut closed => break,
                            incoming = endpoint.accept() => {
                                let Some(incoming) = incoming else { break };
                                let (tx, tokens) = (tx.clone(), tokens.clone());
                                tokio::spawn(async move {
                                    if let Ok(Ok(c)) = timeout(HELLO, incoming).await {
                                        let _ = serve(c, tokens, tx).await;
                                    }
                                });
                            }
                        }
                    }
                    endpoint.close(0u32.into(), b"world closed");
                    let _ = timeout(Duration::from_millis(300), endpoint.wait_idle()).await;
                });
            })?;
        Ok(Self {
            address,
            arrivals,
            stop: Some(stop),
            task: Some(task),
        })
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            let _ = task.join();
        }
    }
}

async fn read(stream: &mut RecvStream, max: usize) -> io::Result<Vec<u8>> {
    let mut size = [0; 2];
    stream
        .read_exact(&mut size)
        .await
        .map_err(io::Error::other)?;
    let n = usize::from(u16::from_be_bytes(size));
    if n == 0 || n > max {
        return Err(io::Error::other("Invalid message length"));
    }
    let mut bytes = vec![0; n];
    stream
        .read_exact(&mut bytes)
        .await
        .map_err(io::Error::other)?;
    Ok(bytes)
}
async fn write(stream: &mut SendStream, message: &[u8]) -> io::Result<()> {
    let n = u16::try_from(message.len()).map_err(io::Error::other)?;
    stream.write_all(&n.to_be_bytes()).await?;
    stream.write_all(message).await?;
    Ok(())
}
async fn greet(send: &mut SendStream, recv: &mut RecvStream, version: u32) -> io::Result<()> {
    send.write_all(b"BELL").await?;
    send.write_all(&version.to_be_bytes()).await?;
    let mut hello = [0; 8];
    recv.read_exact(&mut hello)
        .await
        .map_err(io::Error::other)?;
    if &hello[..4] != b"BELL" {
        return Err(io::Error::other("This is not a Bellward world"));
    }
    let other = u32::from_be_bytes(hello[4..].try_into().unwrap());
    if other != version {
        let _ = send.finish();
        let _ = timeout(Duration::from_secs(1), send.stopped()).await;
        return Err(io::Error::other(format!(
            "Bellward protocol versions differ: this end uses {version}, the other uses {other}"
        )));
    }
    Ok(())
}

/// Deliver the next consecutive sample once, whichever path brought it first.
/// A gap beyond the last few samples waits for the reliable stream.
#[derive(Default)]
struct Controls {
    ordered: u64,
    delivered: u64,
}

impl Controls {
    fn accept(&mut self, keys: &Keys, ordered: bool) -> io::Result<bool> {
        if !keys.valid() || (ordered && keys.seq != self.ordered + 1) {
            return Err(io::Error::other("Invalid controls"));
        }
        if ordered {
            self.ordered = keys.seq;
        }
        if keys.seq != self.delivered + 1 || keys.seq > self.ordered + 32 {
            return Ok(false);
        }
        self.delivered = keys.seq;
        Ok(true)
    }
}

fn copies(recent: &mut VecDeque<Keys>, keys: Keys) -> io::Result<Vec<u8>> {
    if recent.len() == COPIES {
        recent.pop_front();
    }
    recent.push_back(keys);
    Ok(super::block::pack(&serde_json::to_vec(recent)?))
}

fn unpack_copies(bytes: &[u8]) -> io::Result<Vec<Keys>> {
    let text = super::block::unpack(bytes, (MAX_KEYS + 1) * COPIES + 1)?;
    let samples: Vec<Keys> = serde_json::from_slice(&text)?;
    if samples.len() > COPIES {
        return Err(io::Error::other("Too many control samples"));
    }
    Ok(samples)
}

async fn controls(
    c: &Connection,
    mut recv: RecvStream,
    commands: mpsc::Sender<Keys>,
) -> io::Result<()> {
    let mut order = Controls::default();
    loop {
        // A datagram must not cancel a partially read length or message.
        let message = read(&mut recv, MAX_KEYS);
        tokio::pin!(message);
        loop {
            let (samples, ordered) = tokio::select! {
                bytes = &mut message => (vec![serde_json::from_slice(&bytes?)?], true),
                bytes = c.read_datagram() => (unpack_copies(&bytes?)?, false),
            };
            for keys in samples {
                if order.accept(&keys, ordered)? {
                    commands
                        .send(keys)
                        .await
                        .map_err(|_| io::Error::other("Window closed"))?;
                }
            }
            if ordered {
                break;
            }
        }
    }
}

async fn serve(c: Connection, tokens: Arc<Tokens>, tx: mpsc::Sender<Arrival>) -> io::Result<()> {
    let start = async {
        let (mut send, mut recv) = c.accept_bi().await?;
        greet(&mut send, &mut recv, VERSION).await?;
        let bytes = read(&mut recv, 200).await?;
        let name = std::str::from_utf8(&bytes)
            .ok()
            .and_then(Token::read)
            .and_then(|t| tokens.authenticate(&t));
        let (commands, keys) = mpsc::channel(32);
        let (pictures, frames) = watch::channel(None);
        let (answer, result) = oneshot::channel();
        let code = match name {
            None => UNKNOWN,
            Some(name) => {
                let request = Arrival {
                    name,
                    answer,
                    keys,
                    pictures,
                };
                tx.send(request)
                    .await
                    .map_err(|_| io::Error::other("World closed"))?;
                result.await.unwrap_or(Err(FULL)).err().unwrap_or(ACCEPT)
            }
        };
        send.write_all(&[code]).await?;
        send.finish().map_err(io::Error::other)?;
        if code != ACCEPT {
            let _ = send.stopped().await;
            return Err(io::Error::other("Window refused"));
        }
        Ok((recv, commands, frames))
    };
    let (recv, commands, mut frames) = timeout(HELLO, start).await??;
    let send_frames = async {
        loop {
            frames
                .changed()
                .await
                .map_err(|_| io::Error::other("Window closed"))?;
            let mut stream = c.open_uni().await?;
            let Some(frame) = frames.borrow_and_update().clone() else {
                continue;
            };
            let bytes = serde_json::to_vec(&*frame)?;
            if bytes.len() > MAX_PICTURE {
                return Err(io::Error::other("Picture too large"));
            }
            stream.write_all(&super::block::pack(&bytes)).await?;
            stream.finish().map_err(io::Error::other)?;
        }
    };
    tokio::select! {
        result = controls(&c, recv, commands) => result,
        result = send_frames => result,
        _ = c.closed() => Ok(()),
    }
}

pub(super) struct Window {
    pub commands: mpsc::Sender<Keys>,
    pub pictures: watch::Receiver<Option<Arc<Picture>>>,
    pub errors: watch::Receiver<Option<String>>,
    stop: Option<oneshot::Sender<()>>,
    task: Option<thread::JoinHandle<()>>,
}
impl Window {
    pub fn first(&mut self) -> io::Result<Arc<Picture>> {
        let rt = Builder::new_current_thread().enable_all().build()?;
        rt.block_on(async {
            timeout(HELLO, self.pictures.changed())
                .await
                .map_err(io::Error::other)?
                .map_err(|_| {
                    io::Error::other(
                        self.errors
                            .borrow()
                            .clone()
                            .unwrap_or_else(|| "World closed".into()),
                    )
                })?;
            self.pictures
                .borrow()
                .clone()
                .ok_or_else(|| io::Error::other("No picture from the world"))
        })
    }

    pub fn connect(address: SocketAddr, cert: &[u8], token: Token) -> io::Result<Self> {
        Self::with_version(address, cert, token, VERSION)
    }
    pub(super) fn with_version(
        address: SocketAddr,
        cert: &[u8],
        token: Token,
        version: u32,
    ) -> io::Result<Self> {
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(CertificateDer::from(cert))
            .map_err(io::Error::other)?;
        let mut config = quinn::ClientConfig::with_root_certificates(Arc::new(roots))
            .map_err(io::Error::other)?;
        let mut limits = settings();
        limits.max_concurrent_bidi_streams(0u32.into());
        limits.max_concurrent_uni_streams(8u32.into());
        config.transport_config(Arc::new(limits));
        let rt = Builder::new_current_thread().enable_all().build()?;
        let (commands, mut input) = mpsc::channel::<Keys>(48);
        let (frames, pictures) = watch::channel(None);
        let (failure, errors) = watch::channel(None);
        let (stop, closed) = oneshot::channel();
        let (ready, started) = blocking::sync_channel(1);
        let task = thread::Builder::new()
            .name("island".into())
            .spawn(move || {
                rt.block_on(async move {
                    let start = async {
                        let local = if address.is_ipv4() {
                            "0.0.0.0:0"
                        } else {
                            "[::]:0"
                        };
                        let mut endpoint = Endpoint::client(local.parse().unwrap())?;
                        endpoint.set_default_client_config(config);
                        let c = endpoint
                            .connect(address, HOST)
                            .map_err(io::Error::other)?
                            .await?;
                        let (mut send, mut recv) = c.open_bi().await?;
                        greet(&mut send, &mut recv, version).await?;
                        write(&mut send, token.show().as_bytes()).await?;
                        let mut code = [0];
                        recv.read_exact(&mut code).await.map_err(io::Error::other)?;
                        match code[0] {
                            ACCEPT => Ok((endpoint, c, send)),
                            ALREADY => Err(io::Error::other("This character is already here")),
                            FULL => Err(io::Error::other("The world has no free place right now")),
                            _ => Err(io::Error::other(
                                "The world did not recognize this window token",
                            )),
                        }
                    };
                    let result = timeout(HELLO, start)
                        .await
                        .map_err(io::Error::other)
                        .and_then(|r| r);
                    let (endpoint, c, mut send) = match result {
                        Ok(connected) => connected,
                        Err(e) => {
                            let _ = ready.send(Err(e));
                            return;
                        }
                    };
                    if ready.send(Ok(())).is_err() {
                        return;
                    }
                    let send_keys = async {
                        let mut recent = VecDeque::with_capacity(COPIES);
                        while let Some(keys) = input.recv().await {
                            let text = serde_json::to_vec(&keys)?;
                            write(&mut send, &text).await?;
                            // The stream also covers copies that exceed this path's MTU.
                            let _ = c.send_datagram(copies(&mut recent, keys)?.into());
                        }
                        Ok::<_, io::Error>(())
                    };
                    let result = tokio::select! {
                        _ = closed => Ok(()),
                        result = send_keys => result,
                        result = receive(&c, frames) => result,
                    };
                    if let Err(e) = result {
                        failure.send_replace(Some(format!("Lost connection to the world: {e}")));
                    }
                    c.close(0u32.into(), b"window closed");
                    let _ = timeout(Duration::from_millis(300), endpoint.wait_idle()).await;
                })
            })?;
        started
            .recv_timeout(HELLO + Duration::from_secs(1))
            .map_err(io::Error::other)??;
        Ok(Self {
            commands,
            pictures,
            errors,
            stop: Some(stop),
            task: Some(task),
        })
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            let _ = task.join();
        }
    }
}

async fn receive(c: &Connection, frames: watch::Sender<Option<Arc<Picture>>>) -> io::Result<()> {
    let mut reading = tokio::task::JoinSet::new();
    loop {
        tokio::select! {
            stream = c.accept_uni(), if reading.len() < 8 => {
                let mut stream = stream?;
                reading.spawn(async move {
                    let bytes = stream.read_to_end(MAX_PICTURE + MAX_PICTURE / 128 + 4).await.map_err(io::Error::other)?;
                    let text = super::block::unpack(&bytes, MAX_PICTURE)?;
                    Ok::<Picture,io::Error>(serde_json::from_slice(&text)?)
                });
            }
            Some(next) = reading.join_next(), if !reading.is_empty() => {
                let picture = next??;
                if frames.borrow().as_ref().is_none_or(|p| p.tick < picture.tick) {
                    frames.send_replace(Some(Arc::new(picture)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{
        Action, Pad, Spell,
        items::{self, Page, Pick, Shelf, Thing},
    };
    use glam::Vec2;

    fn key(seq: u64) -> Keys {
        Keys {
            seq,
            pad: Pad {
                aim: Vec2::new(42.125, -5.6),
                action: (2..24)
                    .contains(&seq)
                    .then_some(Action::Cast(Spell::Inferno)),
                roll: seq == 35,
                ..Default::default()
            },
            fresh: seq == 2,
            ..Default::default()
        }
    }

    #[test]
    fn a_charge_and_a_tap_survive_two_missing_packets_and_a_late_stream() {
        let mut recent = VecDeque::new();
        let mut order = Controls::default();
        let mut received = vec![];
        for seq in 1..=40 {
            let data = copies(&mut recent, key(seq)).unwrap();
            assert!(data.len() <= 1100);
            if seq == 1 || seq >= 26 {
                for n in order.ordered + 1..=seq {
                    let keys = key(n);
                    if order.accept(&keys, true).unwrap() {
                        received.push(keys);
                    }
                }
            }
            if !matches!(seq, 2 | 3 | 15 | 16) {
                for keys in unpack_copies(&data).unwrap() {
                    if order.accept(&keys, false).unwrap() {
                        received.push(keys);
                    }
                }
            }
            if seq == 18 {
                assert_eq!((order.ordered, order.delivered), (1, 18));
            }
        }
        assert!(received.iter().map(|k| k.seq).eq(1..=40));
        assert_eq!(received.iter().filter(|k| k.fresh).count(), 1);
        assert_eq!(received.iter().filter(|k| k.pad.roll).count(), 1);
        assert_eq!(
            received.iter().filter(|k| k.pad.action.is_some()).count(),
            22
        );
    }

    #[test]
    fn copies_never_skip_an_input_and_obey_the_same_controls() {
        let mut order = Controls::default();
        assert!(!order.accept(&key(2), false).unwrap());
        assert!(order.accept(&key(1), false).unwrap());
        assert!(!order.accept(&key(1), true).unwrap());
        let mut wrong = key(2);
        wrong.pad.movement = Vec2::splat(1.);
        assert!(order.accept(&wrong, false).is_err());
        assert!(order.accept(&key(3), true).is_err());
        assert!(order.accept(&key(2), true).unwrap());
        for n in 3..=34 {
            assert!(order.accept(&key(n), false).unwrap());
        }
        assert!(!order.accept(&key(35), false).unwrap());
        assert!(!order.accept(&key(3), true).unwrap());
        assert!(order.accept(&key(35), false).unwrap());
    }

    #[test]
    fn a_page_transfer_between_large_books_fits_in_one_stream_message() {
        let mut book = Thing::new(items::index("G04").unwrap());
        book.pages = vec![Page::new("X06"); items::book_limit(book.item)];
        let mut keys = key(5);
        keys.pad.pick = Some(Pick::Rebind {
            from: Shelf::Packed(10),
            page: 23,
            into: Shelf::Packed(11),
        });
        let mut other = book.clone();
        other.pages.pop();
        keys.selected = vec![book, other];
        assert!(keys.valid());
        assert!(serde_json::to_vec(&keys).unwrap().len() <= MAX_KEYS);
        let bytes = copies(&mut VecDeque::new(), keys.clone()).unwrap();
        assert_eq!(unpack_copies(&bytes).unwrap()[0].selected, keys.selected);
    }
}
