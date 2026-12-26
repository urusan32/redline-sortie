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

#[derive(Clone, Debug, Deserialize)]
pub struct UpgradeDef {
    pub speed: f32,
    pub turn: f32,
    pub hull: f32,
    pub missiles: f32,
    pub bombs: f32,
    pub cannon: f32,
    pub missile: f32,
    pub bomb: f32,
    pub boost: f32,
    pub boost_refill: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ArenaDef {
    pub radius: f32,
    pub respawn: f32,
}

/// The shaft above the arena, and the crown above that.
#[derive(Clone, Debug, Deserialize)]
pub struct ClimbDef {
    pub half_width: f32,
    pub rate: f32,
    pub leash: f32,
    pub ahead: f32,
    pub closest: f32,
    pub shove: f32,
    pub furthest: f32,
    pub curtain: usize,
    pub curtain_time: f32,
    pub lance_fan: f32,
    pub bloom_side: f32,
    pub rain_rows: usize,
    pub rain_every: f32,
    pub pod_fall: f32,
    pub crown_radius: f32,
    pub crown_gap: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PodsDef {
    pub every: f32,
    pub life: f32,
    pub reach: f32,
    pub speed: f32,
    pub most: usize,
    pub missiles: u32,
    pub bombs: u32,
    pub hull: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SerpentDef {
    pub mask: f32,
    pub body: f32,
    pub mend: f32,
    pub rally: f32,
    pub body_factor: f32,
    pub spacing: f32,
    pub bodies: usize,
    pub shed: usize,
    pub join_time: f32,
    pub speed: f32,
    pub turn_rate: f32,
    pub weave: f32,
    pub rear: f32,
    pub rear_again: f32,
    pub lunge_time: f32,
    pub lunge_speed: f32,
    pub jaw: f32,
    pub bite: f32,
    pub coil_time: f32,
    pub coil_speed: f32,
    pub coil_radius: f32,
    pub coil_every: f32,
    pub coil_damage: f32,
    pub slag_every: f32,
    pub slag_shots: usize,
    pub slag_damage: f32,
    pub slag_speed: f32,
    pub seekers_every: f32,
    pub seekers: usize,
    pub seeker_damage: f32,
    pub seeker_speed: f32,
    pub seeker_turn: f32,
    pub seeker_life: f32,
    pub forecast_every: f32,
    pub forecast_marks: usize,
    pub forecast_first: f32,
    pub forecast_gap: f32,
    pub forecast_radius: f32,
    pub forecast_damage: f32,
    pub denial_every: f32,
    pub denial_time: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TerraDef {
    pub hull: [f32; 3],
    pub mend: f32,
    pub missile_factor: f32,
    pub cannon_factor: f32,
    pub radius: f32,
    pub speed: f32,
    pub clamps: usize,
    pub clamp_hull: f32,
    pub clamp_radius: f32,
    pub clamp_delay: f32,
    pub arrival: f32,
    pub rest: [f32; 3],
    pub lance_aim: f32,
    pub lance_hold: f32,
    pub lance_fire: f32,
    pub lance_width: f32,
    pub lance_turn: [f32; 3],
    pub lance_damage: f32,
    pub bloom_charge: f32,
    pub bloom_radius: [f32; 3],
    pub bloom_damage: f32,
    pub petals: usize,
    pub petal_speed: f32,
    pub petal_damage: f32,
    pub gale_charge: f32,
    pub gale_time: f32,
    pub gale_sweep: f32,
    pub gale_width: f32,
    pub gale_reach: f32,
    pub gale_damage: f32,
    pub gale_throw: f32,
    pub gale_tumble: f32,
    pub wall_damage: f32,
    pub gust_charge: f32,
    pub gust_gap: f32,
    pub gust_speed: f32,
    pub gust_every: f32,
    pub gust_shift: f32,
    pub gusts: usize,
    pub stars: [usize; 3],
    pub star_fuse: f32,
    pub star_radius: f32,
    pub star_damage: f32,
    pub star_scatter: f32,
    pub stars_every: f32,
    pub breach: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EscapeDef {
    pub length: f32,
    pub outside: f32,
    pub half_width: f32,
    pub half_width_outside: f32,
    pub front_speed: f32,
    pub front_start: f32,
    pub front_leash: f32,
    pub debris_gap: f32,
    pub debris_hull: f32,
    pub debris_radius: f32,
    pub debris_damage: f32,
}

/// The two final battles.
#[derive(Clone, Debug, Deserialize)]
pub struct FinaleDef {
    pub jet: UpgradeDef,
    pub arena: ArenaDef,
    pub climb: ClimbDef,
    pub pods: PodsDef,
    pub serpent: SerpentDef,
    pub terra: TerraDef,
    pub escape: EscapeDef,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Voice {
    Elder,
    Jo,
    Controller,
    Terra,
    Pryce,
    Crucible,
    Ledger,
    Bellwether,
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
    pub finale: FinaleDef,
    pub script: Script,
}

fn parse<T: serde::de::DeserializeOwned>(name: &str, bytes: Vec<u8>) -> T {
    let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("{name} is not UTF-8: {e}"));
    toml::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

impl Defs {
    /// A jet as it is by the final battle.
    pub fn upgraded(&self, kind: JetKind) -> JetDef {
        let (d, u) = (self.jets.get(kind), &self.finale.jet);
        let more = |n: u32, by: f32| (n as f32 * by).round() as u32;
        JetDef {
            cruise: d.cruise * u.speed,
            max_speed: d.max_speed * u.speed,
            burner_speed: d.burner_speed * u.speed,
            turn_rate: d.turn_rate * u.turn,
            hull: d.hull * u.hull,
            missiles: more(d.missiles, u.missiles),
            bombs: more(d.bombs, u.bombs),
            ..d.clone()
        }
    }

    /// Panics with the file and line if a data file is malformed.
    pub fn load() -> Self {
        Self {
            jets: parse("data/jets.toml", game_file!("data/jets.toml")),
            weapons: parse("data/weapons.toml", game_file!("data/weapons.toml")),
            enemies: parse("data/enemies.toml", game_file!("data/enemies.toml")),
            level: parse("data/level1.toml", game_file!("data/level1.toml")),
            finale: parse("data/finale.toml", game_file!("data/finale.toml")),
            script: parse("data/script.toml", game_file!("data/script.toml")),
        }
    }
}
