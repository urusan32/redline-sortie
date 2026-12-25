//! Mixing: music stems, looping beds, positional effects and ducking.

use kira::{
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween,
    sound::{
        PlaybackState,
        static_sound::{StaticSoundData, StaticSoundHandle},
    },
    track::{TrackBuilder, TrackHandle},
};
use macroquad::prelude::Vec2;
use redline_sortie::game_file;
use std::{collections::HashMap, io::Cursor, time::Duration};

/// Name, loudness in dB, and how many may sound at once.
macro_rules! effects {
    ($($name:literal $db:literal $voices:literal),* $(,)?) => {
        fn effect_files() -> Vec<(&'static str, f32, usize, Vec<u8>)> {
            vec![$(($name, $db, $voices, game_file!(concat!("assets/audio/", $name, ".wav")))),*]
        }
    };
}

effects! {
    "cannon" -11.0 3, "enemy_gun" -10.0 3, "missile" -5.0 3, "lock_whine" -14.0 1, "lock_chirp" -6.0 1,
    "bomb" -2.0 4, "explosion" -4.0 5, "site_destroyed" 0.0 2, "flak" -3.0 4, "hit" -9.0 4,
    "low_fuel" -9.0 1, "refill" -12.0 2, "resupplied" -6.0 1, "click" -6.0 1, "landed" -5.0 1,
    "takeoff" -5.0 1, "ui_move" -10.0 2, "ui_ok" -8.0 2, "radio_open" -10.0 1, "tally" -12.0 3,
    "stamp" 0.0 1, "creak" -6.0 1, "missile_alert" -9.0 1, "siren" -7.0 1, "victory" -3.0 1,
    "roar" -3.0 1, "charge" -8.0 2, "beam" -5.0 1, "gale" -4.0 1, "bloom" -2.0 2, "denied" -5.0 1, "pod" -6.0 1,
    "antimatter" 0.0 1,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Loop {
    Calm,
    Main,
    Combat,
    Alarm,
    Hiss,
    Wind,
    Engine,
    Burner,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Volumes {
    pub master: u8,
    pub music: u8,
    pub effects: u8,
}

struct Effect {
    data: StaticSoundData,
    db: f32,
    limit: usize,
    voices: Vec<StaticSoundHandle>,
}

struct Bed {
    handle: StaticSoundHandle,
    level: f32,
}

struct Mixer {
    /// Kept alive: dropping it stops the sound.
    _manager: AudioManager,
    music: TrackHandle,
    effects: TrackHandle,
    sounds: HashMap<&'static str, Effect>,
    beds: HashMap<Loop, Bed>,
}

pub struct Audio {
    /// `None` when there is no sound device; the game plays on in silence.
    mixer: Option<Mixer>,
    volumes: Volumes,
    duck: f32,
    ducked: bool,
}

fn db(level: f32) -> Decibels {
    if level <= 0.001 { Decibels::SILENCE } else { Decibels(20.0 * level.log10()) }
}

fn over(seconds: f32) -> Tween {
    Tween { duration: Duration::from_secs_f32(seconds), ..Default::default() }
}

fn start() -> Result<Mixer, Box<dyn std::error::Error>> {
    let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())?;
    let mut music = manager.add_sub_track(TrackBuilder::new())?;
    let mut effects = manager.add_sub_track(TrackBuilder::new())?;
    let mut sounds = HashMap::new();
    for (name, db, limit, bytes) in effect_files() {
        let data = StaticSoundData::from_cursor(Cursor::new(bytes))?;
        sounds.insert(name, Effect { data, db, limit, voices: vec![] });
    }
    let mut beds = HashMap::new();
    for (id, bytes) in [
        (Loop::Calm, game_file!("assets/audio/music_calm.wav")),
        (Loop::Main, game_file!("assets/audio/music_main.wav")),
        (Loop::Combat, game_file!("assets/audio/music_combat.wav")),
        (Loop::Alarm, game_file!("assets/audio/music_alarm.wav")),
        (Loop::Hiss, game_file!("assets/audio/hiss.wav")),
        (Loop::Wind, game_file!("assets/audio/wind.wav")),
        (Loop::Engine, game_file!("assets/audio/engine.wav")),
        (Loop::Burner, game_file!("assets/audio/burner.wav")),
    ] {
        let data = StaticSoundData::from_cursor(Cursor::new(bytes))?.loop_region(0.0..).volume(Decibels::SILENCE);
        let stem = matches!(id, Loop::Calm | Loop::Main | Loop::Combat | Loop::Alarm);
        let handle = if stem { music.play(data)? } else { effects.play(data)? };
        beds.insert(id, Bed { handle, level: 0.0 });
    }
    Ok(Mixer { _manager: manager, music, effects, sounds, beds })
}

impl Audio {
    pub fn new(muted: bool) -> Self {
        let mixer = if muted { None } else { start().map_err(|e| eprintln!("no sound: {e}")).ok() };
        let mut a = Self { mixer, volumes: Volumes { master: 8, music: 7, effects: 8 }, duck: 0.0, ducked: false };
        a.apply(0.0);
        a
    }

    pub fn volumes(&self) -> Volumes {
        self.volumes
    }

    pub fn set_volumes(&mut self, v: Volumes) {
        self.volumes = v;
        self.apply(0.05);
    }

    fn apply(&mut self, seconds: f32) {
        let v = self.volumes;
        let level = |part: u8| (part as f32 / 10.0 * v.master as f32 / 10.0).powf(1.6);
        let duck = if self.ducked { 0.3 } else { 1.0 };
        if let Some(m) = &mut self.mixer {
            m.music.set_volume(db(level(v.music) * duck), over(seconds));
            m.effects.set_volume(db(level(v.effects)), over(seconds));
        }
    }

    /// Pulls the music down for a while, so a threat or a voice is heard.
    pub fn duck(&mut self, seconds: f32) {
        self.duck = self.duck.max(seconds);
    }

    pub fn update(&mut self, dt: f32) {
        self.duck = (self.duck - dt).max(0.0);
        let want = self.duck > 0.0;
        if want != self.ducked {
            self.ducked = want;
            self.apply(if want { 0.08 } else { 0.5 });
        }
    }

    pub fn bed(&mut self, id: Loop, level: f32, seconds: f32) {
        if let Some(b) = self.mixer.as_mut().and_then(|m| m.beds.get_mut(&id))
            && (b.level - level).abs() > 0.01
        {
            b.level = level;
            b.handle.set_volume(db(level), over(seconds));
        }
    }

    /// Fades every loop to the given levels; any not listed fall silent.
    pub fn beds(&mut self, levels: &[(Loop, f32)], seconds: f32) {
        for id in
            [Loop::Calm, Loop::Main, Loop::Combat, Loop::Alarm, Loop::Hiss, Loop::Wind, Loop::Engine, Loop::Burner]
        {
            let level = levels.iter().find(|l| l.0 == id).map_or(0.0, |l| l.1);
            self.bed(id, level, seconds);
        }
    }

    pub fn play(&mut self, name: &str) {
        self.play_with(name, 0.0, 0.0, 1.0);
    }

    /// Plays a sound where it happens: quieter with distance, panned by side.
    pub fn play_at(&mut self, name: &str, from: Vec2, ear: Vec2, rate: f32) {
        let gap = from - ear;
        let far = (gap.length() / 1100.0).min(1.0);
        if far < 1.0 {
            self.play_with(name, -26.0 * far, (gap.x / 420.0).clamp(-0.8, 0.8), rate);
        }
    }

    pub fn play_with(&mut self, name: &str, gain: f32, pan: f32, rate: f32) {
        let Some(m) = &mut self.mixer else { return };
        let e = m.sounds.get_mut(name).unwrap_or_else(|| panic!("no sound called '{name}'"));
        e.voices.retain(|v| v.state() != PlaybackState::Stopped);
        if e.voices.len() >= e.limit {
            // Steal the oldest voice so the newest sound is always heard.
            e.voices.remove(0).stop(over(0.01));
        }
        let sound = e.data.volume(e.db + gain).panning(pan).playback_rate(rate as f64);
        if let Ok(h) = m.effects.play(sound) {
            e.voices.push(h);
        }
    }
}
