//! The simulation. Everything here is a pure function of the starting state
//! and the stream of [`Input`]s, so a recorded stream is a replay.

use crate::data::{BuildingDef, Defs, Flight, JetDef, JetKind};
use crate::level::{Level, Route, Surface};
use glam::{Vec2, vec2};
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

pub const DT: f32 = 1.0 / 60.0;

/// Aircraft bounce off a wall this far inside the edge of the map.
pub const EDGE: f32 = 16.0;

/// One tick of player intent. `missile` and `bomb` act while held; `swap`
/// acts once per press.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// -1 is left, 1 is right.
    pub turn: f32,
    /// -1 slows down, 1 speeds up.
    pub throttle: f32,
    pub burner: bool,
    pub fire: bool,
    pub missile: bool,
    pub bomb: bool,
    /// Changes to the other jet while landed.
    pub swap: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Dart,
    Mule,
    Buggy,
    Truck,
    /// A flak nest at the bridge. Clearing these opens the forward pad.
    Flak,
    /// The same gun as a nest, anywhere else.
    Battery,
    Gun,
    Sam,
    Fuel,
    Scrap,
    Generator,
    Bay,
    Mast,
}

impl Kind {
    /// Ground sites that shoot at the player.
    pub fn anti_air(self) -> bool {
        matches!(self, Kind::Flak | Kind::Battery | Kind::Gun | Kind::Sam)
    }
}

/// What a bomb did to a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wreck {
    Crater,
    /// A span of the bridge that is now in the river.
    Collapsed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Fuel,
    Flak,
    Gunfire,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    WheelsUp {
        first: bool,
        full: bool,
    },
    Landed {
        pad: usize,
        first: bool,
        fuel: f32,
        hull: f32,
    },
    Resupplied,
    JetSwapped {
        from: JetKind,
        to: JetKind,
    },
    /// An aircraft came off the wall at the edge of the map.
    Bounced {
        pos: Vec2,
        player: bool,
    },
    RefillTick,
    CannonFired {
        pos: Vec2,
    },
    EnemyFired {
        pos: Vec2,
    },
    FlakFired {
        pos: Vec2,
    },
    MissileFired {
        pos: Vec2,
    },
    LockAcquired,
    SamFired {
        pos: Vec2,
    },
    /// An enemy missile hit the player, was shot down or burnt out.
    SeekerBurst {
        pos: Vec2,
    },
    EmptyClick,
    BombDropped,
    OutOfBombs,
    BombHit {
        pos: Vec2,
    },
    MissileHit {
        pos: Vec2,
    },
    Hit {
        pos: Vec2,
    },
    PlayerHit {
        pos: Vec2,
        damage: f32,
    },
    Destroyed {
        kind: Kind,
        pos: Vec2,
    },
    DartsLaunched,
    RiverCrossed,
    MuleLaunched {
        id: u32,
    },
    MuleNearPad {
        id: u32,
        pad: usize,
    },
    PadHit {
        pad: usize,
    },
    PadLost {
        pad: usize,
    },
    ForwardPadOpened,
    ConvoyArrived,
    ConvoyDestroyed,
    ConvoyEscaped,
    PrimariesDestroyed,
    PlayerDown {
        cause: Cause,
        pos: Vec2,
        losses: u32,
    },
    Respawned,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JetState {
    Landed { pad: usize },
    Flying,
    Down { timer: f32 },
}

#[derive(Clone, Debug)]
pub struct Jet {
    pub state: JetState,
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: f32,
    pub turn_vel: f32,
    /// Target speed as a multiple of cruise.
    pub throttle: f32,
    pub burner: bool,
    pub hull: f32,
    pub fuel: f32,
    pub rounds: u32,
    pub missiles: u32,
    pub bombs: u32,
    pub shield: f32,
    /// Seconds spent slow over a pad.
    pub land_timer: f32,
    refill: [f32; 3],
    pub(crate) gun_cd: f32,
    pub(crate) missile_cd: f32,
    pub(crate) bomb_cd: f32,
}

impl Jet {
    /// Fully supplied, at rest and facing east.
    pub(crate) fn new(d: &JetDef, pos: Vec2, state: JetState) -> Self {
        Self {
            state,
            pos,
            vel: Vec2::ZERO,
            heading: 0.0,
            turn_vel: 0.0,
            throttle: 1.0,
            burner: false,
            hull: d.hull,
            fuel: d.fuel,
            rounds: d.rounds,
            missiles: d.missiles,
            bombs: d.bombs,
            shield: 0.0,
            land_timer: 0.0,
            refill: [0.0; 3],
            gun_cd: 0.0,
            missile_cd: 0.0,
            bomb_cd: 0.0,
        }
    }

    /// One tick of flight, before any walls. This is how the jet feels, so
    /// every kind of mission shares it.
    pub(crate) fn steer(&mut self, f: &Flight, d: &JetDef, input: Input) {
        let top = d.max_speed / d.cruise;
        let travel = (top - f.min_throttle) * f.throttle_rate * DT;
        self.throttle = (self.throttle + input.throttle.clamp(-1.0, 1.0) * travel).clamp(f.min_throttle, top);
        self.burner = input.burner;

        let turn = input.turn.clamp(-1.0, 1.0);
        self.turn_vel += (turn * d.turn_rate.to_radians() - self.turn_vel) * (f.turn_response * DT).min(1.0);
        self.heading = (self.heading + self.turn_vel * DT).rem_euclid(TAU);

        let (target, accel) =
            if self.burner { (d.burner_speed, f.burner_accel) } else { (d.cruise * self.throttle, f.accel) };
        let speed = self.vel.length();
        let speed = speed + (target - speed) * (accel * DT).min(1.0);
        let nose = heading_vec(self.heading);
        // The flight path swings after the nose: that lag is the momentum.
        let dir = angle_of(self.vel);
        let swing = angle_diff(dir, self.heading) * (f.grip * DT).min(1.0);
        self.vel = if self.vel.length_squared() < 1.0 { nose * speed } else { heading_vec(dir + swing) * speed };
        self.pos += self.vel * DT;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ai {
    Patrol,
    /// `strafed` once this pass has had its point-blank burst.
    Attack {
        time: f32,
        strafed: bool,
    },
    Break {
        time: f32,
        dir: f32,
    },
}

/// A Dart or a Mule.
#[derive(Clone, Debug)]
pub struct Plane {
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: f32,
    pub hull: f32,
    pub bay: usize,
    pub ai: Ai,
    pub target_pad: Option<usize>,
    pub start: Vec2,
    pub bombs: u32,
    burst: u32,
    gun_cd: f32,
    crossed: bool,
    warned: bool,
}

/// A buggy or a truck, following a route.
#[derive(Clone, Debug)]
pub struct Vehicle {
    pub kind: Kind,
    pub route: String,
    pub along: f32,
    pub dir: f32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: f32,
    pub hull: f32,
    gun_cd: f32,
}

/// A fixed enemy site. Dead ones stay in the list as rubble.
#[derive(Clone, Debug)]
pub struct Site {
    pub kind: Kind,
    pub name: String,
    pub pos: Vec2,
    pub hull: f32,
    pub max_hull: f32,
    pub aim: f32,
    pub cd: f32,
    burst: u32,
}

impl Site {
    pub fn alive(&self) -> bool {
        self.hull > 0.0
    }
    pub fn primary(&self) -> bool {
        matches!(self.kind, Kind::Bay | Kind::Mast)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadState {
    Closed,
    Open,
    Lost,
}

#[derive(Clone, Debug)]
pub struct Pad {
    pub pos: Vec2,
    pub hull: f32,
    pub forward: bool,
    pub state: PadState,
}

#[derive(Clone, Debug)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub damage: f32,
    /// `None` for the player's own rounds.
    pub cause: Option<Cause>,
}

#[derive(Clone, Debug)]
pub struct Missile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: f32,
    pub life: f32,
    pub target: u32,
}

#[derive(Clone, Debug)]
pub struct Bomb {
    pub pos: Vec2,
    pub vel: Vec2,
    pub timer: f32,
    /// Hostile bombs damage pads; the player's damage enemies.
    pub hostile: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convoy {
    Pending,
    Rolling,
    Destroyed,
    Escaped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub kill_points: i32,
    pub kills: u32,
    pub objective_points: i32,
    pub rounds_fired: u32,
    pub jets_lost: u32,
    pub pads_lost: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScoreSheet {
    pub rows: Vec<(&'static str, i32)>,
    pub total: i32,
    pub rank: char,
}

/// xorshift32; small, seedable and the same on every machine.
#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    /// Uniform in -1..1.
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

pub fn heading_vec(a: f32) -> Vec2 {
    vec2(a.cos(), a.sin())
}

pub fn angle_of(v: Vec2) -> f32 {
    v.y.atan2(v.x)
}

/// Shortest signed turn from `a` to `b`.
pub fn angle_diff(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}

/// Mirrors an aircraft off the edge of the map. True if it hit.
fn bounce(pos: &mut Vec2, vel: &mut Vec2, heading: &mut f32, size: Vec2) -> bool {
    let mut nose = heading_vec(*heading);
    let mut hit = false;
    for i in 0..2 {
        let (low, high) = (EDGE, size[i] - EDGE);
        let (wall, inward) = match pos[i] {
            p if p < low => (low, 1.0),
            p if p > high => (high, -1.0),
            _ => continue,
        };
        pos[i] = (2.0 * wall - pos[i]).clamp(low, high);
        vel[i] = inward * vel[i].abs();
        nose[i] = inward * nose[i].abs();
        hit = true;
    }
    if hit {
        *heading = angle_of(nose);
    }
    hit
}

pub(crate) fn turn_towards(a: f32, b: f32, max: f32) -> f32 {
    a + angle_diff(a, b).clamp(-max, max)
}

#[derive(Clone)]
pub struct World {
    pub defs: Arc<Defs>,
    pub level: Arc<Level>,
    pub kind: JetKind,
    /// Mission time. It starts at the first wheels-up.
    pub clock: f32,
    pub launched: bool,
    pub jet: Jet,
    pub planes: Vec<Plane>,
    pub vehicles: Vec<Vehicle>,
    pub sites: Vec<Site>,
    pub pads: Vec<Pad>,
    pub bullets: Vec<Bullet>,
    pub missiles: Vec<Missile>,
    /// Enemy missiles, all after the player. `target` is unused.
    pub seekers: Vec<Missile>,
    pub bombs: Vec<Bomb>,
    /// Bombed tiles, by index into the level's layers.
    pub wrecks: BTreeMap<usize, Wreck>,
    /// Plane being tracked, and how far the lock has built, 0 to 1.
    pub lock: Option<(u32, f32)>,
    pub convoy: Convoy,
    pub forward_timer: Option<f32>,
    pub primaries_down: bool,
    pub outcome: Outcome,
    pub stats: Stats,
    pub events: Vec<Event>,
    waves_sent: usize,
    /// Launch time and bay for the rest of the current bomber wave.
    mules_due: Vec<(f32, usize)>,
    has_landed: bool,
    refill_tick: f32,
    prev: Input,
    next_id: u32,
    rng: Rng,
}

impl World {
    pub fn new(defs: Arc<Defs>, level: Arc<Level>, kind: JetKind, seed: u32) -> Self {
        let e = &defs.enemies;
        let mut sites = Vec::new();
        let mut site = |kind, p: &crate::level::Placement| {
            let hull = site_stats(&defs, kind).0;
            sites.push(Site {
                kind,
                name: p.name.clone(),
                pos: p.pos,
                hull,
                max_hull: hull,
                aim: PI,
                cd: 0.0,
                burst: 0,
            })
        };
        for p in &level.bays {
            site(Kind::Bay, p);
        }
        site(Kind::Mast, &crate::level::Placement { name: "radar_mast".into(), pos: level.mast });
        for p in &level.flak {
            site(Kind::Flak, p);
        }
        for (name, pos) in &level.sites {
            let kind = match name.as_str() {
                "battery" => Kind::Battery,
                "gun" => Kind::Gun,
                "sam" => Kind::Sam,
                "fuel" => Kind::Fuel,
                "scrap" => Kind::Scrap,
                "generator" => Kind::Generator,
                other => panic!("no enemy site is called '{other}'"),
            };
            site(kind, &crate::level::Placement { name: name.clone(), pos: *pos });
        }
        for (i, s) in sites.iter_mut().filter(|s| s.kind == Kind::Bay).enumerate() {
            s.cd = defs.level.timing.first_darts + (i / 2) as f32 * e.bay.stagger;
        }
        let pads: Vec<Pad> = level
            .pads
            .iter()
            .map(|p| {
                let forward = p.name == "forward";
                let state = if forward { PadState::Closed } else { PadState::Open };
                Pad { pos: p.pos, hull: defs.level.pads.hull, forward, state }
            })
            .collect();
        let vehicles = level
            .buggies
            .iter()
            .map(|b| {
                let route = &level.routes[&b.path];
                let along = route.length * b.at;
                let (pos, d) = route.at(along);
                Vehicle {
                    kind: Kind::Buggy,
                    route: b.path.clone(),
                    along,
                    dir: 1.0,
                    pos,
                    vel: Vec2::ZERO,
                    heading: angle_of(d),
                    hull: e.buggy.hull,
                    gun_cd: 1.0,
                }
            })
            .collect();
        let home = pads.iter().position(|p| p.state == PadState::Open).expect("a home pad");
        let d = defs.jets.get(kind);
        let jet = Jet::new(d, pads[home].pos, JetState::Landed { pad: home });
        Self {
            defs,
            level,
            kind,
            clock: 0.0,
            launched: false,
            jet,
            planes: vec![],
            vehicles,
            sites,
            pads,
            bullets: vec![],
            missiles: vec![],
            seekers: vec![],
            bombs: vec![],
            wrecks: BTreeMap::new(),
            lock: None,
            convoy: Convoy::Pending,
            forward_timer: None,
            primaries_down: false,
            outcome: Outcome::Playing,
            stats: Stats::default(),
            events: vec![],
            waves_sent: 0,
            mules_due: vec![],
            has_landed: false,
            refill_tick: 0.0,
            prev: Input::default(),
            next_id: 1,
            rng: Rng::new(seed),
        }
    }

    pub fn def(&self) -> &JetDef {
        self.defs.jets.get(self.kind)
    }

    pub fn flying(&self) -> bool {
        self.jet.state == JetState::Flying
    }

    pub fn fuel_frac(&self) -> f32 {
        self.jet.fuel / self.def().fuel
    }

    pub fn hull_frac(&self) -> f32 {
        self.jet.hull / self.def().hull
    }

    pub fn mast_up(&self) -> bool {
        self.sites.iter().any(|s| s.kind == Kind::Mast && s.alive())
    }

    pub fn alive_count(&self, kind: Kind) -> usize {
        self.sites.iter().filter(|s| s.kind == kind && s.alive()).count()
    }

    pub fn nearest_pad(&self, from: Vec2) -> Option<usize> {
        self.pads
            .iter()
            .enumerate()
            .filter(|(_, p)| p.state == PadState::Open)
            .min_by(|a, b| a.1.pos.distance_squared(from).total_cmp(&b.1.pos.distance_squared(from)))
            .map(|(i, _)| i)
    }

    /// Where a bomb dropped this instant would land.
    pub fn bomb_sight(&self) -> Vec2 {
        let b = &self.defs.weapons.bomb;
        self.jet.pos + self.jet.vel * b.carry * b.fall_time
    }

    fn full(&self) -> bool {
        let (j, d) = (&self.jet, self.def());
        j.hull >= d.hull && j.fuel >= d.fuel && j.rounds == d.rounds && j.missiles == d.missiles && j.bombs == d.bombs
    }

    fn fill(&mut self) {
        let d = self.def().clone();
        let j = &mut self.jet;
        (j.hull, j.fuel, j.rounds, j.missiles, j.bombs) = (d.hull, d.fuel, d.rounds, d.missiles, d.bombs);
        j.refill = [0.0; 3];
    }

    /// Advances one tick of [`DT`]. `events` then holds what happened in it.
    pub fn step(&mut self, input: Input) {
        self.events.clear();
        if self.outcome != Outcome::Playing {
            return;
        }
        let defs = self.defs.clone();
        if self.launched {
            self.clock += DT;
        }
        self.step_jet(&defs, input);
        self.step_weapons(&defs, input);
        self.step_spawns(&defs);
        self.step_planes(&defs);
        self.step_vehicles(&defs);
        self.step_defences(&defs);
        self.step_seekers(&defs);
        self.step_bullets(&defs);
        self.step_missiles(&defs);
        self.step_bombs(&defs);
        self.step_pads();
        self.check_player();
        self.prev = input;
    }

    // --- the player ----------------------------------------------------------

    fn step_jet(&mut self, defs: &Defs, input: Input) {
        let f = &defs.jets.flight;
        let d = self.def().clone();
        self.jet.shield = (self.jet.shield - DT).max(0.0);
        match self.jet.state {
            JetState::Down { timer } => {
                self.jet.state = JetState::Down { timer: timer - DT };
                if timer - DT <= 0.0 {
                    self.respawn(defs);
                }
            }
            JetState::Landed { pad } => {
                let target = self.pads[pad].pos;
                self.jet.pos += (target - self.jet.pos) * (DT * 6.0).min(1.0);
                self.jet.vel = Vec2::ZERO;
                self.jet.burner = false;
                if input.swap && !self.prev.swap {
                    self.swap_jet();
                }
                let d = self.def().clone();
                self.jet.heading += input.turn * d.turn_rate.to_radians() * 0.6 * DT;
                self.resupply(defs, &d);
                if input.throttle > 0.3 || input.burner {
                    self.take_off();
                }
            }
            JetState::Flying => {
                let j = &mut self.jet;
                let top = d.max_speed / d.cruise;
                j.steer(f, &d, input);
                if bounce(&mut j.pos, &mut j.vel, &mut j.heading, self.level.size()) {
                    self.events.push(Event::Bounced { pos: j.pos, player: true });
                }

                let drain = if j.burner {
                    f.drain_burner
                } else if j.throttle <= 1.0 {
                    let t = (j.throttle - f.min_throttle) / (1.0 - f.min_throttle);
                    f.drain_slow + (f.drain_cruise - f.drain_slow) * t
                } else {
                    f.drain_cruise + (f.drain_max - f.drain_cruise) * (j.throttle - 1.0) / (top - 1.0)
                };
                j.fuel = (j.fuel - drain * DT).max(0.0);
                self.try_land(defs);
            }
        }
    }

    fn try_land(&mut self, defs: &Defs) {
        let t = &defs.level.timing;
        let slow = self.jet.vel.length() < t.land_speed;
        let over = self
            .pads
            .iter()
            .position(|p| p.state == PadState::Open && p.pos.distance(self.jet.pos) < defs.level.pads.radius);
        match over {
            Some(pad) if slow => {
                self.jet.land_timer += DT;
                if self.jet.land_timer >= t.land_hold {
                    let (fuel, hull) = (self.fuel_frac(), self.hull_frac());
                    self.jet.state = JetState::Landed { pad };
                    self.jet.land_timer = 0.0;
                    self.jet.turn_vel = 0.0;
                    self.lock = None;
                    self.events.push(Event::Landed { pad, first: !self.has_landed, fuel, hull });
                    self.has_landed = true;
                    if self.primaries_down {
                        self.finish(Outcome::Won);
                    }
                }
            }
            _ => self.jet.land_timer = 0.0,
        }
    }

    fn resupply(&mut self, defs: &Defs, d: &JetDef) {
        if self.full() {
            return;
        }
        let t = &defs.level.timing;
        let (step, load) = (DT / t.resupply, DT / t.rearm);
        let j = &mut self.jet;
        j.fuel = (j.fuel + d.fuel * step).min(d.fuel);
        j.hull = (j.hull + d.hull * step).min(d.hull);
        // Whole rounds arrive as their fractions add up.
        let slots = [(&mut j.rounds, d.rounds), (&mut j.missiles, d.missiles), (&mut j.bombs, d.bombs)];
        for (part, (have, max)) in j.refill.iter_mut().zip(slots) {
            *part += max as f32 * load;
            let whole = part.floor();
            *part -= whole;
            *have = (*have + whole as u32).min(max);
        }
        self.refill_tick += DT;
        if self.refill_tick >= 0.12 {
            self.refill_tick = 0.0;
            self.events.push(Event::RefillTick);
        }
        if self.full() {
            self.events.push(Event::Resupplied);
        }
    }

    /// Trades the parked jet for the other one, which comes with the same share
    /// of hull, fuel and ammo. Swapping is never a quicker way to resupply.
    fn swap_jet(&mut self) {
        let (from, to) = (self.kind, self.kind.other());
        let (old, new) = (self.defs.jets.get(from), self.defs.jets.get(to));
        let j = &mut self.jet;
        j.hull = (j.hull * new.hull / old.hull).min(new.hull);
        j.fuel = (j.fuel * new.fuel / old.fuel).min(new.fuel);
        let slots = [
            (&mut j.rounds, old.rounds, new.rounds),
            (&mut j.missiles, old.missiles, new.missiles),
            (&mut j.bombs, old.bombs, new.bombs),
        ];
        // Part rounds are kept, so changing back and forth loses nothing.
        for (part, (have, was, max)) in j.refill.iter_mut().zip(slots) {
            let total = (*have as f32 + *part) * max as f32 / was as f32;
            *have = (total as u32).min(max);
            *part = if *have == max { 0.0 } else { total.fract() };
        }
        self.kind = to;
        self.events.push(Event::JetSwapped { from, to });
    }

    fn take_off(&mut self) {
        let full = self.full();
        let j = &mut self.jet;
        j.state = JetState::Flying;
        j.throttle = 1.0;
        // Fast enough at once that leaving never counts as landing again.
        j.vel = heading_vec(j.heading) * 130.0;
        j.land_timer = 0.0;
        self.events.push(Event::WheelsUp { first: !self.launched, full });
        self.launched = true;
    }

    fn respawn(&mut self, defs: &Defs) {
        let Some(pad) = self.nearest_pad(self.jet.pos) else {
            self.finish(Outcome::Lost);
            return;
        };
        self.fill();
        let pos = self.pads[pad].pos;
        let j = &mut self.jet;
        j.pos = pos;
        j.heading = angle_of(self.level.size() / 2.0 - pos);
        j.vel = heading_vec(j.heading) * 150.0;
        j.turn_vel = 0.0;
        j.throttle = 1.0;
        j.land_timer = 0.0;
        j.shield = defs.jets.flight.spawn_shield;
        j.state = JetState::Flying;
        self.events.push(Event::Respawned);
    }

    fn hurt_player(&mut self, damage: f32, cause: Cause) {
        if !self.flying() || self.jet.shield > 0.0 {
            return;
        }
        self.jet.hull -= damage;
        self.events.push(Event::PlayerHit { pos: self.jet.pos, damage });
        if self.jet.hull <= 0.0 {
            self.down(cause);
        }
    }

    fn down(&mut self, cause: Cause) {
        if !self.flying() {
            return;
        }
        self.jet.hull = self.jet.hull.max(0.0);
        self.jet.state = JetState::Down { timer: self.defs.level.timing.respawn };
        self.jet.vel = Vec2::ZERO;
        self.jet.burner = false;
        self.lock = None;
        self.stats.jets_lost += 1;
        self.events.push(Event::PlayerDown { cause, pos: self.jet.pos, losses: self.stats.jets_lost });
    }

    fn check_player(&mut self) {
        if self.flying() && self.jet.fuel <= 0.0 {
            self.down(Cause::Fuel);
        }
        // Nowhere left to land, but the job is done: the valley is won.
        if self.primaries_down && self.nearest_pad(self.jet.pos).is_none() {
            self.finish(Outcome::Won);
        }
    }

    fn finish(&mut self, outcome: Outcome) {
        if self.outcome == Outcome::Playing {
            self.outcome = outcome;
            self.events.push(if outcome == Outcome::Won { Event::Won } else { Event::Lost });
        }
    }

    // --- the player's weapons ------------------------------------------------

    fn step_weapons(&mut self, defs: &Defs, input: Input) {
        let w = &defs.weapons;
        for cd in [&mut self.jet.gun_cd, &mut self.jet.missile_cd, &mut self.jet.bomb_cd] {
            *cd = (*cd - DT).max(0.0);
        }
        if !self.flying() {
            return;
        }
        self.update_lock(defs);
        let nose = heading_vec(self.jet.heading);

        if input.fire && self.jet.gun_cd <= 0.0 {
            if self.jet.rounds > 0 {
                self.jet.rounds -= 1;
                self.stats.rounds_fired += 1;
                self.jet.gun_cd += 1.0 / w.cannon.rate;
                let side = if self.jet.rounds.is_multiple_of(2) { 4.0 } else { -4.0 };
                let a = self.jet.heading + self.rng.signed() * w.cannon.spread.to_radians();
                let pos = self.jet.pos + nose * 14.0 + nose.perp() * side;
                self.bullets.push(Bullet {
                    pos,
                    vel: heading_vec(a) * w.cannon.speed,
                    life: w.cannon.life,
                    damage: w.cannon.damage,
                    cause: None,
                });
                self.events.push(Event::CannonFired { pos });
            } else if !self.prev.fire {
                self.events.push(Event::EmptyClick);
            }
        }

        if input.missile && self.jet.missile_cd <= 0.0 {
            match self.lock {
                Some((target, full)) if full >= 1.0 && self.jet.missiles > 0 => {
                    self.jet.missiles -= 1;
                    self.jet.missile_cd = w.missile.cooldown;
                    let pos = self.jet.pos + nose * 12.0;
                    self.missiles.push(Missile {
                        pos,
                        vel: nose * w.missile.speed,
                        heading: self.jet.heading,
                        life: w.missile.life,
                        target,
                    });
                    self.events.push(Event::MissileFired { pos });
                }
                _ if !self.prev.missile => self.events.push(Event::EmptyClick),
                _ => {}
            }
        }

        if input.bomb && self.jet.bomb_cd <= 0.0 {
            if self.jet.bombs > 0 {
                self.jet.bombs -= 1;
                self.jet.bomb_cd = w.bomb.cooldown;
                self.bombs.push(Bomb {
                    pos: self.jet.pos,
                    vel: self.jet.vel * w.bomb.carry,
                    timer: w.bomb.fall_time,
                    hostile: false,
                });
                self.events.push(Event::BombDropped);
                if self.jet.bombs == 0 {
                    self.events.push(Event::OutOfBombs);
                }
            } else if !self.prev.bomb {
                self.events.push(Event::EmptyClick);
            }
        }
    }

    fn update_lock(&mut self, defs: &Defs) {
        let m = &defs.weapons.missile;
        let half = (m.cone / 2.0).to_radians();
        let (pos, heading) = (self.jet.pos, self.jet.heading);
        // Near and ahead is best. The current target is favoured, or the lock
        // would keep starting again as planes cross in a cone this wide.
        let current = self.lock.map(|l| l.0);
        let rank = |p: &Plane| {
            let off = angle_diff(heading, angle_of(p.pos - pos)).abs() / half;
            p.pos.distance(pos) * (1.0 + off) * if current == Some(p.id) { 0.6 } else { 1.0 }
        };
        let best = self
            .planes
            .iter()
            .filter(|p| p.pos.distance(pos) < m.range && angle_diff(heading, angle_of(p.pos - pos)).abs() < half)
            // Leave alone what the missiles already in the air will finish.
            .filter(|p| self.missiles.iter().filter(|s| s.target == p.id).count() as f32 * m.damage < p.hull)
            .min_by(|a, b| rank(a).total_cmp(&rank(b)))
            .map(|p| p.id);
        self.lock = best.filter(|_| self.jet.missiles > 0).map(|id| {
            let had = self.lock.filter(|l| l.0 == id).map_or(0.0, |l| l.1);
            let now = (had + DT / m.lock_time).min(1.0);
            if had < 1.0 && now >= 1.0 {
                self.events.push(Event::LockAcquired);
            }
            (id, now)
        });
    }

    // --- enemies -------------------------------------------------------------

    fn spawn_plane(&mut self, defs: &Defs, kind: Kind, bay: usize) -> u32 {
        let pos = self.sites[bay].pos;
        let id = self.next_id;
        self.next_id += 1;
        let heading = PI + self.rng.signed() * 0.5;
        let (hull, speed) = match kind {
            Kind::Mule => (defs.enemies.mule.hull, defs.enemies.mule.speed),
            _ => (defs.enemies.dart.hull, defs.enemies.dart.speed),
        };
        self.planes.push(Plane {
            id,
            kind,
            pos,
            vel: heading_vec(heading) * speed,
            heading,
            hull,
            bay,
            ai: Ai::Patrol,
            target_pad: None,
            start: pos,
            bombs: defs.enemies.mule.bombs,
            burst: 0,
            gun_cd: 0.5,
            crossed: false,
            warned: false,
        });
        id
    }

    /// Seconds between Dart launches from one bay.
    pub fn dart_interval(&self) -> f32 {
        let slow = if self.convoy == Convoy::Destroyed { self.defs.level.score.convoy_dart_slowdown } else { 1.0 };
        self.defs.enemies.bay.dart_every * slow
    }

    fn step_spawns(&mut self, defs: &Defs) {
        if !self.launched || self.primaries_down {
            return;
        }
        let cap = defs.level.dart_cap.iter().filter(|c| self.clock >= c.from).map(|c| c.max).next_back().unwrap_or(0);
        let mut launched = false;
        for i in 0..self.sites.len() {
            if self.sites[i].kind != Kind::Bay || !self.sites[i].alive() {
                continue;
            }
            self.sites[i].cd -= DT;
            if self.sites[i].cd <= 0.0 {
                let mine = self.planes.iter().filter(|p| p.kind == Kind::Dart && p.bay == i).count();
                if mine < cap {
                    self.spawn_plane(defs, Kind::Dart, i);
                    self.sites[i].cd = self.dart_interval();
                    launched = true;
                } else {
                    // Full, so look again shortly. `sweep` restarts the clock on a loss.
                    self.sites[i].cd = 0.25;
                }
            }
        }
        self.launch_mules(defs);
        if launched {
            self.events.push(Event::DartsLaunched);
        }

        if self.convoy == Convoy::Pending && self.clock >= defs.level.timing.convoy {
            self.convoy = Convoy::Rolling;
            let route = &self.level.routes["convoy"];
            for i in 0..4 {
                let along = -(i as f32) * defs.enemies.truck.spacing;
                let (pos, d) = route.at(along);
                self.vehicles.push(Vehicle {
                    kind: Kind::Truck,
                    route: "convoy".into(),
                    along,
                    dir: 1.0,
                    pos: pos + d * along,
                    vel: Vec2::ZERO,
                    heading: angle_of(d),
                    hull: defs.enemies.truck.hull,
                    gun_cd: 0.0,
                });
            }
            self.events.push(Event::ConvoyArrived);
        }
    }

    fn launch_mules(&mut self, defs: &Defs) {
        let m = &defs.level.mules;
        if self.clock >= m.first + self.waves_sent as f32 * m.every {
            let size = m.waves.get(self.waves_sent).or(m.waves.last()).copied().unwrap_or(0);
            self.waves_sent += 1;
            let (mut all, mut up) = (0, vec![]);
            for (i, s) in self.sites.iter().enumerate().filter(|(_, s)| s.kind == Kind::Bay) {
                all += 1;
                if s.alive() {
                    up.push(i);
                }
            }
            // Each bay builds its share, so a wrecked one thins every wave.
            for k in 0..(size * up.len()).div_ceil(all) {
                self.mules_due.push((self.clock + k as f32 * m.gap, up[k % up.len()]));
            }
        }
        while let Some(&(at, bay)) = self.mules_due.first()
            && self.clock >= at
        {
            self.mules_due.remove(0);
            if self.sites[bay].alive() {
                let id = self.spawn_plane(defs, Kind::Mule, bay);
                self.events.push(Event::MuleLaunched { id });
            }
        }
    }

    fn step_planes(&mut self, defs: &Defs) {
        let mut planes = std::mem::take(&mut self.planes);
        let spots: Vec<(u32, Vec2)> = planes.iter().map(|p| (p.id, p.pos)).collect();
        // The mast sends only the nearest few Darts across the map.
        let mut gaps: Vec<f32> =
            planes.iter().filter(|p| p.kind == Kind::Dart).map(|p| p.pos.distance(self.jet.pos)).collect();
        gaps.sort_by(f32::total_cmp);
        let reach = match gaps.get(defs.enemies.dart.hunters) {
            _ if !self.mast_up() => 0.0,
            Some(&gap) => gap,
            None => f32::INFINITY,
        };
        for p in &mut planes {
            match p.kind {
                Kind::Mule => self.fly_mule(defs, p),
                _ => self.fly_dart(defs, p, &spots, reach),
            }
            p.pos += p.vel * DT;
            // The wall holds everything except planes going home for good.
            let leaving = self.primaries_down || (p.kind == Kind::Mule && p.target_pad.is_none());
            let out = leaving && p.pos.x > self.level.size().x - EDGE;
            if !out && bounce(&mut p.pos, &mut p.vel, &mut p.heading, self.level.size()) {
                self.events.push(Event::Bounced { pos: p.pos, player: false });
            }
            if !p.crossed && p.pos.x < self.level.river_x(p.pos.y) {
                p.crossed = true;
                if p.kind == Kind::Dart {
                    self.events.push(Event::RiverCrossed);
                }
            }
        }
        // Retreating planes leave by the edge of the map.
        let size = self.level.size();
        let retreat = self.primaries_down;
        planes.retain(|p| !(p.pos.x > size.x + 60.0 && (retreat || p.kind == Kind::Mule)));
        self.planes = planes;
    }

    fn fly_dart(&mut self, defs: &Defs, p: &mut Plane, spots: &[(u32, Vec2)], reach: f32) {
        let d = &defs.enemies.dart;
        let to = self.jet.pos - p.pos;
        let dist = to.length();
        let sees = self.flying() && !self.primaries_down && dist < reach.max(d.sight);
        p.gun_cd -= DT;

        if !sees {
            p.ai = Ai::Patrol;
        } else if p.ai == Ai::Patrol {
            p.ai = Ai::Attack { time: 0.0, strafed: false };
        }
        let mut want = match &mut p.ai {
            Ai::Patrol if self.primaries_down => 0.0,
            Ai::Patrol => {
                // Orbit the bay it came from, inside the edge of the map.
                let room = p.start.min(self.level.size() - p.start).min_element() - EDGE - 20.0;
                let orbit = room.clamp(130.0, 240.0);
                let out = p.pos - p.start;
                let r = out.length();
                angle_of(out) + PI / 2.0 + ((r - orbit) / 160.0).clamp(-1.2, 1.2)
            }
            Ai::Attack { time, strafed } => {
                if dist < d.gun_range * 1.2 {
                    *time += DT;
                }
                let lead = self.jet.pos + self.jet.vel * (dist / d.bullet_speed).min(0.8);
                let aim = angle_of(lead - p.pos);
                let off = angle_diff(p.heading, aim).abs();
                if dist < d.close_range && off < 0.35 && !*strafed {
                    *strafed = true;
                    p.burst = d.close_burst;
                    p.gun_cd = 0.0;
                }
                let steady = if p.burst > 0 { 0.5 } else { 0.2 };
                if *time > d.attack_time || dist < 30.0 {
                    let dir = self.rng.signed().signum();
                    p.ai = Ai::Break { time: d.break_time, dir };
                    p.burst = 0;
                } else if dist < d.gun_range && p.gun_cd <= 0.0 && off < steady {
                    if p.burst == 0 {
                        p.burst = d.burst;
                    }
                    p.burst -= 1;
                    p.gun_cd = if p.burst == 0 { d.reload } else { d.burst_gap };
                    let a = p.heading + self.rng.signed() * 0.07;
                    let pos = p.pos + heading_vec(p.heading) * 10.0;
                    self.enemy_shot(pos, a, d.bullet_speed, d.gun_range * 1.15, d.damage, Cause::Gunfire);
                    self.events.push(Event::EnemyFired { pos });
                }
                aim
            }
            Ai::Break { time, dir } => {
                *time -= DT;
                let away = angle_of(-to) + *dir * 0.7;
                if *time <= 0.0 {
                    p.ai = Ai::Attack { time: 0.0, strafed: false };
                }
                // Carry on straight through the player before turning away.
                if angle_diff(p.heading, angle_of(to)).abs() < 1.2 { p.heading } else { away }
            }
        };
        // Keep the flight from stacking into one dot.
        for &(id, at) in spots {
            let gap = p.pos - at;
            if id != p.id && gap.length_squared() < 40.0 * 40.0 {
                want += angle_diff(p.heading, angle_of(gap)).clamp(-0.5, 0.5);
            }
        }
        p.heading = turn_towards(p.heading, want, d.turn_rate.to_radians() * DT);
        p.vel = heading_vec(p.heading) * d.speed;
    }

    fn fly_mule(&mut self, defs: &Defs, p: &mut Plane) {
        let d = &defs.enemies.mule;
        p.gun_cd -= DT;
        p.target_pad = if p.bombs > 0 && !self.primaries_down { self.nearest_pad(p.pos) } else { None };
        let want = match p.target_pad {
            Some(i) => {
                let pad = self.pads[i].pos;
                let dist = pad.distance(p.pos);
                if dist < d.warn_range && !p.warned {
                    p.warned = true;
                    self.events.push(Event::MuleNearPad { id: p.id, pad: i });
                }
                if dist < 50.0 && p.gun_cd <= 0.0 {
                    p.bombs -= 1;
                    p.gun_cd = d.bomb_gap;
                    self.bombs.push(Bomb { pos: p.pos, vel: p.vel * 0.5, timer: 0.8, hostile: true });
                }
                angle_of(pad - p.pos)
            }
            None => 0.0,
        };
        p.heading = turn_towards(p.heading, want, d.turn_rate.to_radians() * DT);
        p.vel = heading_vec(p.heading) * d.speed;
    }

    fn enemy_shot(&mut self, pos: Vec2, angle: f32, speed: f32, range: f32, damage: f32, cause: Cause) {
        self.bullets.push(Bullet {
            pos,
            vel: heading_vec(angle) * speed,
            life: range / speed,
            damage,
            cause: Some(cause),
        });
    }

    fn step_vehicles(&mut self, defs: &Defs) {
        let level = self.level.clone();
        let mut vehicles = std::mem::take(&mut self.vehicles);
        let mut escaped = false;
        for v in &mut vehicles {
            let route: &Route = &level.routes[&v.route];
            let speed = if v.kind == Kind::Truck { defs.enemies.truck.speed } else { defs.enemies.buggy.speed };
            v.along += v.dir * speed * DT;
            if v.kind == Kind::Truck {
                escaped |= v.along >= route.length;
            } else if v.along <= 0.0 || v.along >= route.length {
                v.along = v.along.clamp(0.0, route.length);
                v.dir = -v.dir;
            }
            let (pos, dir) = route.at(v.along);
            // Trucks still waiting their turn queue up beyond the map edge.
            v.pos = pos + dir * v.along.min(0.0);
            v.vel = dir * v.dir * speed;
            v.heading = angle_of(v.vel);

            let b = &defs.enemies.buggy;
            v.gun_cd -= DT;
            if v.kind == Kind::Buggy && v.gun_cd <= 0.0 && self.flying() && !self.primaries_down {
                let to = self.jet.pos - v.pos;
                if to.length() < b.gun_range {
                    v.gun_cd = b.reload;
                    let lead = to + self.jet.vel * (to.length() / b.bullet_speed) * 0.7;
                    let a = angle_of(lead) + self.rng.signed() * 0.16;
                    self.enemy_shot(v.pos, a, b.bullet_speed, b.gun_range * 1.3, b.damage, Cause::Gunfire);
                    self.events.push(Event::EnemyFired { pos: v.pos });
                }
            }
        }
        if escaped && self.convoy == Convoy::Rolling {
            self.convoy = Convoy::Escaped;
            self.events.push(Event::ConvoyEscaped);
            vehicles.retain(|v| v.kind != Kind::Truck);
        }
        self.vehicles = vehicles;
    }

    fn step_defences(&mut self, defs: &Defs) {
        let e = &defs.enemies;
        for i in 0..self.sites.len() {
            let s = &mut self.sites[i];
            // Range, traverse, shot speed and how far to lead, 0 to 1.
            let (range, traverse, speed, lead) = match s.kind {
                Kind::Flak | Kind::Battery => (e.flak.range, e.flak.traverse, e.flak.bullet_speed, 0.5),
                Kind::Gun => (e.gun.range, e.gun.traverse, e.gun.bullet_speed, 0.8),
                Kind::Sam => (e.sam.range, e.sam.traverse, e.sam.speed, 0.0),
                _ => continue,
            };
            if !s.alive() {
                continue;
            }
            s.cd -= DT;
            let to = self.jet.pos - s.pos;
            if self.jet.state != JetState::Flying || self.primaries_down || to.length() > range {
                s.burst = 0;
                continue;
            }
            let want = angle_of(to + self.jet.vel * (to.length() / speed) * lead);
            s.aim = turn_towards(s.aim, want, traverse.to_radians() * DT);
            if s.cd > 0.0 || angle_diff(s.aim, want).abs() > 0.3 {
                continue;
            }
            let (kind, pos, aim) = (s.kind, s.pos, s.aim);
            match kind {
                Kind::Gun => {
                    if s.burst == 0 {
                        s.burst = e.gun.burst;
                    }
                    s.burst -= 1;
                    s.cd = if s.burst == 0 { e.gun.reload } else { e.gun.burst_gap };
                    let a = aim + self.rng.signed() * 0.06;
                    self.enemy_shot(pos + heading_vec(a) * 12.0, a, speed, range * 1.1, e.gun.damage, Cause::Gunfire);
                    self.events.push(Event::EnemyFired { pos });
                }
                Kind::Sam => {
                    s.cd = e.sam.reload;
                    let vel = heading_vec(aim) * speed;
                    self.seekers.push(Missile { pos, vel, heading: aim, life: e.sam.life, target: 0 });
                    self.events.push(Event::SamFired { pos });
                }
                _ => {
                    let f = &e.flak;
                    s.cd = f.reload;
                    // The Elder's line for flak is about the bridge.
                    let cause = if kind == Kind::Flak { Cause::Flak } else { Cause::Gunfire };
                    for k in 0..f.shots {
                        let t = k as f32 / (f.shots - 1).max(1) as f32 - 0.5;
                        let a = aim + t * f.spread.to_radians();
                        self.enemy_shot(pos + heading_vec(a) * 14.0, a, speed, range, f.damage, cause);
                    }
                    self.events.push(Event::FlakFired { pos });
                }
            }
        }
    }

    fn step_seekers(&mut self, defs: &Defs) {
        let d = &defs.enemies.sam;
        let mut seekers = std::mem::take(&mut self.seekers);
        seekers.retain_mut(|s| {
            s.life -= DT;
            if self.flying() {
                let want = angle_of(self.jet.pos - s.pos);
                s.heading = turn_towards(s.heading, want, d.turn_rate.to_radians() * DT);
            }
            s.vel = heading_vec(s.heading) * d.speed;
            s.pos += s.vel * DT;
            let hit = self.flying() && s.pos.distance(self.jet.pos) < defs.jets.flight.radius + 5.0;
            if hit {
                self.hurt_player(d.damage, Cause::Gunfire);
            }
            if hit || s.life <= 0.0 {
                self.events.push(Event::SeekerBurst { pos: s.pos });
            }
            !hit && s.life > 0.0
        });
        self.seekers = seekers;
    }

    // --- things in the air ---------------------------------------------------

    fn step_bullets(&mut self, defs: &Defs) {
        let mut bullets = std::mem::take(&mut self.bullets);
        bullets.retain_mut(|b| {
            b.pos += b.vel * DT;
            b.life -= DT;
            if b.life <= 0.0 {
                return false;
            }
            match b.cause {
                Some(cause) => {
                    if self.flying() && b.pos.distance(self.jet.pos) < defs.jets.flight.radius + 2.0 {
                        self.hurt_player(b.damage, cause);
                        return false;
                    }
                    true
                }
                None => !self.bullet_hits(defs, b),
            }
        });
        self.bullets = bullets;
        self.sweep(defs);
    }

    fn bullet_hits(&mut self, defs: &Defs, b: &Bullet) -> bool {
        let gun = &defs.weapons.cannon;
        if let Some(i) = self.seekers.iter().position(|s| s.pos.distance(b.pos) < 11.0) {
            let pos = self.seekers.remove(i).pos;
            self.events.push(Event::SeekerBurst { pos });
            return true;
        }
        let hit = if let Some(p) = self.planes.iter_mut().find(|p| p.pos.distance(b.pos) < plane_radius(defs, p.kind)) {
            p.hull -= b.damage;
            true
        } else if let Some(v) = self.vehicles.iter_mut().find(|v| v.pos.distance(b.pos) < vehicle_radius(defs, v.kind))
        {
            v.hull -= b.damage * gun.ground_factor;
            true
        } else if let Some(i) =
            self.sites.iter().position(|s| s.alive() && s.pos.distance(b.pos) < site_stats(defs, s.kind).1)
        {
            let factor = if self.sites[i].primary() { gun.primary_factor } else { gun.ground_factor };
            self.hurt_site(defs, i, b.damage * factor);
            true
        } else {
            false
        };
        if hit {
            self.events.push(Event::Hit { pos: b.pos });
        }
        hit
    }

    fn hurt_site(&mut self, defs: &Defs, i: usize, damage: f32) {
        self.sites[i].hull -= damage;
        if !self.sites[i].alive() {
            self.site_destroyed(defs, self.sites[i].kind, self.sites[i].pos);
        }
    }

    /// A bomb ruins the one tile it lands on. Bridges are fragile: every span
    /// in the blast goes.
    fn wreck_ground(&mut self, blast: f32, pos: Vec2) {
        let level = self.level.clone();
        if let Some(i) = level.tile_at(pos)
            && !matches!(level.surface(i), Surface::Water | Surface::Bridge)
        {
            self.wrecks.insert(i, Wreck::Crater);
        }
        let n = (blast / level.tile).ceil() as i32;
        for (dx, dy) in (-n..=n).flat_map(|x| (-n..=n).map(move |y| (x, y))) {
            if let Some(i) = level.tile_at(pos + vec2(dx as f32, dy as f32) * level.tile)
                && level.surface(i) == Surface::Bridge
                && level.tile_centre(i).distance(pos) < blast
            {
                self.wrecks.insert(i, Wreck::Collapsed);
            }
        }
    }

    fn step_missiles(&mut self, defs: &Defs) {
        let m = &defs.weapons.missile;
        let mut missiles = std::mem::take(&mut self.missiles);
        missiles.retain_mut(|s| {
            s.life -= DT;
            if let Some(t) = self.planes.iter().find(|p| p.id == s.target) {
                s.heading = turn_towards(s.heading, angle_of(t.pos - s.pos), m.turn_rate.to_radians() * DT);
            }
            s.vel = heading_vec(s.heading) * m.speed;
            s.pos += s.vel * DT;
            if let Some(p) = self.planes.iter_mut().find(|p| p.pos.distance(s.pos) < plane_radius(defs, p.kind) + 5.0) {
                p.hull -= m.damage;
                self.events.push(Event::MissileHit { pos: s.pos });
                return false;
            }
            s.life > 0.0
        });
        self.missiles = missiles;
        self.sweep(defs);
    }

    fn step_bombs(&mut self, defs: &Defs) {
        let w = &defs.weapons.bomb;
        let mut bombs = std::mem::take(&mut self.bombs);
        bombs.retain_mut(|b| {
            b.pos += b.vel * DT;
            b.timer -= DT;
            if b.timer > 0.0 {
                return true;
            }
            self.events.push(Event::BombHit { pos: b.pos });
            self.wreck_ground(w.blast, b.pos);
            if b.hostile {
                self.bomb_pads(defs, b.pos);
            } else {
                for v in &mut self.vehicles {
                    if v.pos.distance(b.pos) < w.blast + vehicle_radius(defs, v.kind) {
                        v.hull -= w.damage;
                    }
                }
                for i in 0..self.sites.len() {
                    let s = &self.sites[i];
                    let r = if s.kind == Kind::Bay { defs.enemies.bay.radius } else { 0.0 };
                    if s.alive() && s.pos.distance(b.pos) < w.blast + r {
                        self.hurt_site(defs, i, w.damage);
                    }
                }
            }
            false
        });
        // Fuel tanks hit in the loop have added their own blasts.
        bombs.append(&mut self.bombs);
        self.bombs = bombs;
        self.sweep(defs);
    }

    /// Removes and scores whatever has run out of hull.
    fn sweep(&mut self, defs: &Defs) {
        let e = &defs.enemies;
        let interval = self.dart_interval();
        let (stats, events) = (&mut self.stats, &mut self.events);
        let mut killed = |kind, pos| {
            stats.kills += 1;
            stats.kill_points += match kind {
                Kind::Dart => e.dart.score,
                Kind::Mule => e.mule.score,
                Kind::Truck => e.truck.score,
                _ => e.buggy.score,
            };
            events.push(Event::Destroyed { kind, pos });
        };
        let sites = &mut self.sites;
        self.planes.retain(|p| {
            if p.hull <= 0.0 {
                killed(p.kind, p.pos);
                // A lost Dart is replaced a full interval later, never instantly.
                if p.kind == Kind::Dart {
                    sites[p.bay].cd = sites[p.bay].cd.max(interval);
                }
            }
            p.hull > 0.0
        });
        self.vehicles.retain(|v| {
            if v.hull <= 0.0 {
                killed(v.kind, v.pos);
            }
            v.hull > 0.0
        });
        if self.convoy == Convoy::Rolling && !self.vehicles.iter().any(|v| v.kind == Kind::Truck) {
            self.convoy = Convoy::Destroyed;
            self.stats.objective_points += defs.level.score.convoy;
            self.events.push(Event::ConvoyDestroyed);
        }
    }

    fn site_destroyed(&mut self, defs: &Defs, kind: Kind, pos: Vec2) {
        self.stats.kills += 1;
        match kind {
            Kind::Bay => self.stats.objective_points += defs.level.score.bay,
            Kind::Mast => self.stats.objective_points += defs.level.score.mast,
            _ => self.stats.kill_points += site_stats(defs, kind).2,
        }
        self.events.push(Event::Destroyed { kind, pos });
        if kind == Kind::Fuel {
            self.bombs.push(Bomb { pos, vel: Vec2::ZERO, timer: 0.15, hostile: false });
        }
        if kind == Kind::Flak && self.alive_count(Kind::Flak) == 0 {
            self.forward_timer = Some(defs.level.timing.forward_pad_delay);
        }
        if !self.primaries_down && !self.sites.iter().any(|s| s.primary() && s.alive()) {
            self.primaries_down = true;
            self.events.push(Event::PrimariesDestroyed);
        }
    }

    // --- pads ----------------------------------------------------------------

    fn step_pads(&mut self) {
        if let Some(t) = &mut self.forward_timer {
            *t -= DT;
            if *t <= 0.0 {
                self.forward_timer = None;
                if let Some(p) = self.pads.iter_mut().find(|p| p.forward && p.state == PadState::Closed) {
                    p.state = PadState::Open;
                    self.events.push(Event::ForwardPadOpened);
                }
            }
        }
    }

    fn bomb_pads(&mut self, defs: &Defs, pos: Vec2) {
        for i in 0..self.pads.len() {
            let p = &mut self.pads[i];
            if p.state != PadState::Open || p.pos.distance(pos) > defs.level.pads.radius {
                continue;
            }
            p.hull -= defs.enemies.mule.bomb_damage;
            if p.hull > 0.0 {
                self.events.push(Event::PadHit { pad: i });
                continue;
            }
            p.hull = 0.0;
            p.state = PadState::Lost;
            self.stats.pads_lost += 1;
            self.events.push(Event::PadLost { pad: i });
            // A jet parked there scrambles with whatever it has on board.
            if self.jet.state == (JetState::Landed { pad: i }) {
                self.take_off();
            }
        }
    }

    // --- score ---------------------------------------------------------------

    pub fn score(&self) -> ScoreSheet {
        let s = &self.defs.level.score;
        let won = self.outcome == Outcome::Won;
        let under = if won { (self.defs.level.par_time - self.clock).max(0.0) as i32 } else { 0 };
        let pads = if won && self.stats.pads_lost == 0 { s.no_pad_lost } else { 0 };
        let rows = vec![
            ("Kills", self.stats.kill_points),
            ("Objectives", self.stats.objective_points),
            ("No pad lost", pads),
            ("Time bonus", under * s.per_second_under_par),
            ("Jets lost", s.jet_lost * self.stats.jets_lost as i32),
        ];
        let total = rows.iter().map(|r| r.1).sum();
        let r = &self.defs.level.ranks;
        let rank = [('S', r.S), ('A', r.A), ('B', r.B), ('C', r.C)]
            .into_iter()
            .find(|&(_, min)| total >= min)
            .map_or('D', |x| x.0);
        ScoreSheet { rows, total, rank }
    }
}

pub fn plane_radius(defs: &Defs, kind: Kind) -> f32 {
    if kind == Kind::Mule { defs.enemies.mule.radius } else { defs.enemies.dart.radius }
}

/// Hull, radius and score of a fixed site. Primaries score as objectives.
fn site_stats(defs: &Defs, kind: Kind) -> (f32, f32, i32) {
    let e = &defs.enemies;
    let plain = |b: &BuildingDef| (b.hull, b.radius, b.score);
    match kind {
        Kind::Bay => (e.bay.hull, e.bay.radius, 0),
        Kind::Mast => (e.mast.hull, e.mast.radius, 0),
        Kind::Gun => (e.gun.hull, e.gun.radius, e.gun.score),
        Kind::Sam => (e.sam.hull, e.sam.radius, e.sam.score),
        Kind::Fuel => plain(&e.fuel),
        Kind::Scrap => plain(&e.scrap),
        Kind::Generator => plain(&e.generator),
        _ => (e.flak.hull, e.flak.radius, e.flak.score),
    }
}

fn vehicle_radius(defs: &Defs, kind: Kind) -> f32 {
    if kind == Kind::Truck { defs.enemies.truck.radius } else { defs.enemies.buggy.radius }
}
