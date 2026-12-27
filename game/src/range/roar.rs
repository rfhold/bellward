//! The falls are audible before the outward pull takes hold.
use bellward_effects::{
    sim::Snapshot,
    terrain::{FALLS, TERRAIN, TIDE},
};
use std::{
    io::Write,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
};

fn volume(metres: f32) -> f32 {
    ((metres - TIDE + 6.) / (FALLS - TIDE + 6.))
        .clamp(0., 1.)
        .sqrt()
}

#[derive(Default)]
struct Spray {
    seed: u32,
    low: f32,
    high: f32,
    gain: f32,
}
impl Spray {
    fn next(&mut self, gain: f32) -> i16 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = (self.seed as i32) as f32 / i32::MAX as f32;
        self.low += (n - self.low) * 0.035;
        self.high += (n - self.high) * 0.34;
        self.gain += (gain - self.gain) * 0.0003;
        (self.gain * (self.low * 15400. + self.high * 1600. + n * 510.)) as i16
    }
}

struct Sound {
    gain: Arc<AtomicU32>,
    sink: Child,
}
impl Sound {
    fn start() -> std::io::Result<Self> {
        let mut sink = Command::new("pw-cat")
            .args([
                "-p",
                "--raw",
                "--media-role",
                "Game",
                "--format",
                "s16",
                "--channels",
                "1",
                "--rate",
                "48000",
                "-",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut pipe = sink.stdin.take().unwrap();
        let gain = Arc::new(AtomicU32::new(0));
        let sound = Self {
            sink,
            gain: gain.clone(),
        };
        std::thread::Builder::new()
            .name("falls".into())
            .spawn(move || {
                let mut wave = Spray::default();
                let mut block = [0u8; 1920];
                loop {
                    let level = f32::from_bits(gain.load(Ordering::Relaxed));
                    for sample in block.chunks_exact_mut(2) {
                        sample.copy_from_slice(&wave.next(level).to_le_bytes());
                    }
                    if pipe.write_all(&block).is_err() {
                        break;
                    }
                }
            })?;
        Ok(sound)
    }
}
impl Drop for Sound {
    fn drop(&mut self) {
        let _ = self.sink.kill();
        let _ = self.sink.wait();
    }
}

#[derive(Default)]
pub struct Sea {
    sound: Option<Sound>,
    silent: bool,
}
impl Sea {
    pub fn listen(&mut self, audible: bool, s: &Snapshot) {
        if self.silent {
            return;
        }
        let gain = if audible && s.solid().is_some() {
            volume(TERRAIN.ocean(s.self_of(s.you()).at))
        } else {
            0.
        };
        if gain == 0. {
            self.sound = None;
            return;
        }
        if self.sound.is_none() {
            if std::env::var_os("BELL_TEST").is_some() || std::env::var_os("BELL_SILENT").is_some()
            {
                self.silent = true;
                return;
            }
            match Sound::start() {
                Ok(sound) => self.sound = Some(sound),
                Err(err) => {
                    bevy::log::warn!("Cannot play the waterfall through pw-cat: {err}");
                    self.silent = true;
                    return;
                }
            }
        }
        let sound = self.sound.as_mut().unwrap();
        sound.gain.store(gain.to_bits(), Ordering::Relaxed);
        if !matches!(sound.sink.try_wait(), Ok(None)) {
            self.sound = None;
            self.silent = true;
        }
    }
}
#[test]
fn the_roar_precedes_the_current_and_grows_without_clipping() {
    let mut spray = Spray::default();
    let mut last = 0;
    for metres in [0., TIDE - 2., TIDE, FALLS - 12., FALLS] {
        let power = (0..48000)
            .map(|_| i64::from(spray.next(volume(metres))).pow(2))
            .sum::<i64>();
        assert!(if metres == 0. {
            power == 0
        } else {
            power > last
        });
        last = power;
    }
    assert!((0..96000).all(|_| spray.next(1.).unsigned_abs() < 18000));
}
