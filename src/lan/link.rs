use super::{PORT, Result, lan_address};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    io::{ErrorKind, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    thread::JoinHandle,
    time::{Duration, Instant},
};

const VERSION: &[u8; 4] = b"BW05";
const LIMIT: usize = 256 * 1024;

pub type Dial = JoinHandle<Result<Link>>;

pub fn dial(ip: Ipv4Addr) -> Result<Dial> {
    if !lan_address(ip) {
        return Err("Enter a LAN or Tailscale IPv4 address");
    }
    std::thread::Builder::new()
        .name("lan-join".into())
        .spawn(move || {
            let addr = SocketAddr::from((ip, PORT));
            let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4))
                .map_err(|_| "Cannot reach host · check address and firewall")?;
            Link::new(stream)
        })
        .map_err(|_| "Cannot start connection")
}

pub struct Link {
    stream: TcpStream,
    input: Vec<u8>,
    output: Vec<u8>,
    sent: usize,
    last: Instant,
}

impl Link {
    pub fn new(stream: TcpStream) -> Result<Self> {
        stream
            .set_nonblocking(true)
            .map_err(|_| "Cannot set up LAN")?;
        stream.set_nodelay(true).map_err(|_| "Cannot set up LAN")?;
        Ok(Self {
            stream,
            input: Vec::new(),
            output: Vec::new(),
            sent: 0,
            last: Instant::now(),
        })
    }
    pub fn silent(&self) -> Duration {
        self.last.elapsed()
    }
    #[cfg(test)]
    pub fn delay(&mut self, time: Duration) {
        self.last -= time;
    }
    pub fn flush(&mut self) -> Result<bool> {
        while self.sent < self.output.len() {
            match self.stream.write(&self.output[self.sent..]) {
                Ok(0) => return Err("Partner disconnected"),
                Ok(n) => self.sent += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(false),
                Err(_) => return Err("Connection lost"),
            }
        }
        self.output.clear();
        self.sent = 0;
        Ok(true)
    }
    pub fn send(&mut self, data: &impl Serialize) -> Result<()> {
        if !self.output.is_empty() {
            return Err("Connection stalled");
        }
        let payload = postcard::to_allocvec(data).map_err(|_| "Cannot send game state")?;
        if payload.len() > LIMIT {
            return Err("Game state exceeds LAN limit");
        }
        self.output.extend(VERSION);
        self.output.extend((payload.len() as u32).to_le_bytes());
        self.output.extend(payload);
        self.flush()?;
        Ok(())
    }
    pub fn read<T: DeserializeOwned>(&mut self, max: usize) -> Result<Option<T>> {
        let mut buf = [0u8; 16384];
        loop {
            if self.input.len() >= 8 {
                let size = header(&self.input, max)?;
                if self.input.len() >= size + 8 {
                    let (data, rest) = postcard::take_from_bytes(&self.input[8..size + 8])
                        .map_err(|_| "Invalid LAN message")?;
                    if !rest.is_empty() {
                        return Err("Incompatible game version");
                    }
                    self.input.drain(..size + 8);
                    self.last = Instant::now();
                    return Ok(Some(data));
                }
            }
            match self.stream.read(&mut buf) {
                Ok(0) => return Err("Partner disconnected"),
                Ok(n) => self.input.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(None),
                Err(_) => return Err("Connection lost"),
            }
        }
    }
}

fn header(data: &[u8], max: usize) -> Result<usize> {
    if data.len() < 8 {
        return Err("Incomplete LAN header");
    }
    if &data[..4] != VERSION {
        return Err("Incompatible game version");
    }
    let len = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    if len == 0 || len > max.min(LIMIT) {
        return Err("Invalid LAN message length");
    }
    Ok(len)
}

#[cfg(test)]
#[test]
fn envelope_limits_and_version() {
    assert_eq!(header(b"BW05\x1a\0\0\0", 32), Ok(26));
    for invalid in [
        b"BW05".as_slice(),
        b"BW04\x01\0\0\0",
        b"BW05\0\0\0\0",
        b"BW05\x21\0\0\0",
        b"BW05\xff\xff\xff\xff",
    ] {
        assert!(header(invalid, 32).is_err());
    }
}
