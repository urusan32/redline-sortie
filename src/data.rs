//! Tuning and content, read from the TOML files in `data/`.

use serde::Deserialize;
use std::collections::HashMap;

/// Reads a file from the source tree if it is there, so tuning needs no
/// rebuild, and falls back to the copy built into the binary.
#[macro_export]
macro_rules! game_file {
    ($path:expr) => {{
        const DISK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/", $path);
        const BUILT_IN: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $path));
        std::fs::read(DISK).unwrap_or_else(|_| BUILT_IN.to_vec())
    }};
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JetKind {
    Kestrel,
    Bulwark,
}

impl JetKind {
    pub fn other(self) -> Self {
        match self {
            Self::Kestrel => Self::Bulwark,
            Self::Bulwark => Self::Kestrel,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct JetDef {
    pub name: String,
    pub role: String,
    pub sprite: String,
    pub cruise: f32,
    pub max_speed: f32,
    pub burner_speed: f32,
    pub turn_rate: f32,
    pub hull: f32,
    pub fuel: f32,
    pub rounds: u32,
    pub missiles: u32,
    pub bombs: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Flight {
    pub min_throttle: f32,
    pub throttle_rate: f32,
    pub turn_response: f32,
    pub grip: f32,
    pub accel: f32,
    pub burner_accel: f32,
    pub drain_slow: f32,
    pub drain_cruise: f32,
    pub drain_max: f32,
    pub drain_burner: f32,
    pub radius: f32,
    pub spawn_shield: f32,
    pub radar_range: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Jets {
    pub kestrel: JetDef,
    pub bulwark: JetDef,
    pub flight: Flight,
}

impl Jets {
    pub fn get(&self, kind: JetKind) -> &JetDef {
        match kind {
            JetKind::Kestrel => &self.kestrel,
            JetKind::Bulwark => &self.bulwark,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Cannon {
    pub damage: f32,
    pub ground_factor: f32,
    pub primary_factor: f32,
    pub rate: f32,
    pub speed: f32,
    pub life: f32,
    pub spread: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MissileDef {
    pub damage: f32,
    pub cone: f32,
    pub range: f32,
    pub lock_time: f32,
    pub speed: f32,
    pub turn_rate: f32,
    pub life: f32,
    pub cooldown: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BombDef {
    pub damage: f32,
    pub fall_time: f32,
    pub blast: f32,
    pub carry: f32,
    pub cooldown: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Weapons {
    pub cannon: Cannon,
    pub missile: MissileDef,
    pub bomb: BombDef,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DartDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
    pub speed: f32,
    pub turn_rate: f32,
    pub sight: f32,
    pub hunters: usize,
    pub gun_range: f32,
    pub burst: u32,
    pub burst_gap: f32,
    pub reload: f32,
    pub close_range: f32,
    pub close_burst: u32,
    pub damage: f32,
    pub bullet_speed: f32,
    pub attack_time: f32,
    pub break_time: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MuleDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
    pub speed: f32,
    pub turn_rate: f32,
    pub bombs: u32,
    pub bomb_gap: f32,
    pub bomb_damage: f32,
    pub warn_range: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BuggyDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
    pub speed: f32,
    pub gun_range: f32,
    pub reload: f32,
    pub damage: f32,
    pub bullet_speed: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TruckDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
    pub speed: f32,
    pub spacing: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FlakDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
    pub range: f32,
    pub reload: f32,
    pub traverse: f32,
    pub shots: u32,
    pub spread: f32,
    pub damage: f32,
    pub bullet_speed: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GunDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
    pub range: f32,
    pub reload: f32,
    pub traverse: f32,
    pub burst: u32,
    pub burst_gap: f32,
    pub damage: f32,
    pub bullet_speed: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SamDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
    pub range: f32,
    pub reload: f32,
    pub traverse: f32,
    pub speed: f32,
    pub turn_rate: f32,
    pub life: f32,
    pub damage: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BuildingDef {
    pub hull: f32,
    pub score: i32,
    pub radius: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BayDef {
    pub hull: f32,
    pub radius: f32,
    pub dart_every: f32,
    pub stagger: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MastDef {
    pub hull: f32,
    pub radius: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Enemies {
    pub dart: DartDef,
    pub mule: MuleDef,
    pub buggy: BuggyDef,
    pub truck: TruckDef,
    pub flak: FlakDef,
    pub gun: GunDef,
    pub sam: SamDef,
    pub fuel: BuildingDef,
    pub scrap: BuildingDef,
    pub generator: BuildingDef,
    pub bay: BayDef,
    pub mast: MastDef,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Timing {
    pub first_darts: f32,
    pub convoy_call: f32,
    pub convoy: f32,
    pub forward_pad_delay: f32,
    pub respawn: f32,
    pub resupply: f32,
    pub rearm: f32,
    pub land_hold: f32,
    pub land_speed: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MuleWaves {
    pub first: f32,
    pub every: f32,
    pub gap: f32,
    pub waves: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DartCap {
    pub from: f32,
    pub max: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PadDef {
    pub radius: f32,
    pub hull: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ScoreDef {
    pub bay: i32,
    pub mast: i32,
    pub convoy: i32,
    pub no_pad_lost: i32,
    pub jet_lost: i32,
    pub per_second_under_par: i32,
    pub convoy_dart_slowdown: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(non_snake_case)]
pub struct Ranks {
    pub S: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LevelDef {
    pub name: String,
    pub par_time: f32,
    pub timing: Timing,
    pub mules: MuleWaves,
    pub dart_cap: Vec<DartCap>,
    pub pads: PadDef,
    pub score: ScoreDef,
    pub ranks: Ranks,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Voice {
    Elder,
    Jo,
    Controller,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Line {
    pub who: Voice,
    pub text: String,
    /// The radio hiss stops completely while this line plays.
    #[serde(default)]
    pub quiet: bool,
}

pub type Script = HashMap<String, Line>;

#[derive(Clone, Debug)]
pub struct Defs {
    pub jets: Jets,
    pub weapons: Weapons,
    pub enemies: Enemies,
    pub level: LevelDef,
    pub script: Script,
}

fn parse<T: serde::de::DeserializeOwned>(name: &str, bytes: Vec<u8>) -> T {
    let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("{name} is not UTF-8: {e}"));
    toml::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

impl Defs {
    /// Panics with the file and line if a data file is malformed.
    pub fn load() -> Self {
        Self {
            jets: parse("data/jets.toml", game_file!("data/jets.toml")),
            weapons: parse("data/weapons.toml", game_file!("data/weapons.toml")),
            enemies: parse("data/enemies.toml", game_file!("data/enemies.toml")),
            level: parse("data/level1.toml", game_file!("data/level1.toml")),
            script: parse("data/script.toml", game_file!("data/script.toml")),
        }
    }
}
