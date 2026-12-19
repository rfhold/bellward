use crate::{
    app::{Screen, Session},
    game::{Game, Phase},
};
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};
use std::collections::HashMap;

pub struct Sound;

impl Plugin for Sound {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(Update, mix.after(crate::lan::update));
    }
}

#[derive(Resource)]
struct Bank {
    sources: HashMap<&'static str, Handle<AudioSource>>,
    last: HashMap<&'static str, f32>,
}

#[derive(Component)]
struct Channel {
    name: &'static str,
    gain: f32,
}

macro_rules! cues {
    ($($name:literal),*) => {
        pub const CUES:&[&str]=&[$($name),*];
        const DATA:&[&[u8]]=&[$(include_bytes!(concat!("../assets/sound/",$name,".ogg"))),*];
    };
}
cues!(
    "calm", "siege", "voice1", "voice2", "voice3", "bell", "block", "bolt", "bow", "buy", "chest",
    "coin", "defeat", "dodge", "fire", "foot", "gate", "heal", "heavy", "hit", "hurt", "kill",
    "pot", "prayer", "restore", "roar", "rune", "shatter", "shock", "skill", "splash", "sword",
    "blast", "blink", "chain", "charge", "collapse", "down", "landing", "mend", "nova", "revive",
    "spray", "vault", "pyre", "ray", "detonate", "launch", "dive", "skid", "wood", "stone",
    "split", "cut", "rain"
);
fn load(mut cmds: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let sources: HashMap<_, _> = CUES
        .iter()
        .copied()
        .zip(DATA.iter().map(|&bytes| {
            assets.add(AudioSource {
                bytes: bytes.into(),
            })
        }))
        .collect();
    for name in ["calm", "siege", "rain"] {
        cmds.spawn((
            AudioPlayer(sources[name].clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
            Channel { name, gain: 0. },
        ));
    }
    cmds.insert_resource(Bank {
        sources,
        last: default(),
    });
}

fn mix(
    mut cmds: Commands,
    mut g: ResMut<Game>,
    session: Res<Session>,
    mut bank: ResMut<Bank>,
    time: Res<Time>,
    mut channels: Query<(&mut Channel, &mut AudioSink)>,
) {
    let volume = if session.opts.sound_on {
        session.opts.volume
    } else {
        0.
    };
    let paused =
        session.screen != Screen::Playing || session.lan.peer_paused || session.lan.stalled;
    let music = session.opts.music
        * if g.phase == Phase::Omen {
            0.15
        } else if paused && !session.title() {
            0.39
        } else {
            1.
        };
    let siege = matches!(g.phase, Phase::Siege | Phase::Omen);
    let fade = 1. - (-time.delta_secs() * 2.65).exp();
    for (mut channel, mut sink) in &mut channels {
        if channel.name == "rain" {
            let target = if paused {
                0.
            } else {
                0.29 * crate::art::Sky::over(&g).rain
            };
            channel.gain = channel.gain.lerp(target, fade);
        } else if matches!(channel.name, "siege" | "calm") {
            let target = if (channel.name == "siege") == siege && g.phase != Phase::Fallen {
                music
            } else {
                0.
            };
            channel.gain = channel.gain.lerp(target, fade);
        } else if channel.name.starts_with("voice") {
            if matches!(g.phase, Phase::Prepare | Phase::Fallen) {
                sink.stop();
            } else if paused {
                sink.pause();
            } else if sink.is_paused() {
                sink.play();
            }
        }
        sink.set_volume(Volume::Linear(channel.gain * volume));
    }
    if channels.is_empty() {
        // Bevy cannot create sinks on a machine without an audio device.
        g.sounds.clear();
        return;
    }
    g.sounds.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (name, weight) in g.sounds.drain(..) {
        let last = bank.last.entry(name).or_insert(-1.);
        if session.clock - *last < 0.075 {
            continue;
        }
        *last = session.clock;
        let (gain, pitch) = match name {
            "voice1" | "voice2" | "voice3" => (1., 1.),
            "bell" => (0.49, 1.),
            "wood" | "stone" | "skid" | "split" => (0.49, 1. + 0.074 * (session.clock * 17.).sin()),
            "defeat" | "shatter" | "restore" | "buy" | "skill" | "gate" => (0.76, 1.),
            "coin" | "hit" | "kill" => (0.39, 1. + 0.084 * (session.clock * 37.3).sin()),
            _ => (0.62, 1. + 0.072 * (session.clock * 23.57).sin()),
        };
        let gain = gain * weight;
        cmds.spawn((
            AudioPlayer(bank.sources[name].clone()),
            Channel { name, gain },
            PlaybackSettings::DESPAWN
                .with_speed(pitch)
                .with_volume(Volume::Linear(gain * volume)),
        ));
    }
}
