//! The two final battles. Like [`crate::world::World`], a [`Finale`] is a pure
//! function of its seed and its inputs. It shares the jet's flight with it, but
//! has its own places, and no pads, fuel or map.

pub mod pilot;
pub mod place;
mod serpent;
pub mod talk;
mod terra;

pub use place::Place;
pub use serpent::{Move, SENSES, Seg, Sense, Serpent};
pub use terra::{Act, Clamp, Debris, Escape, Terra};

use crate::data::{Defs, JetDef, JetKind};
use crate::world::{
    Bomb, Bullet, Cause, DT, Input, Jet, JetState, Missile, Rng, angle_diff, angle_of, heading_vec, turn_towards,
};
use glam::{Vec2, vec2};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

/// Aircraft bounce this far inside the wall.
const INSET: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foe {
    Serpent,
    Terra,
}

/// Losing the jet starts the current phase again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The way on is open, and the enemy has gone through it.
    Gate,
    // The serpent.
    Join,
    /// On the floor until the first mask breaks, then up the shaft.
    Masks,
    Open,
    Dying,
    // Terra.
    Clamps,
    Arrival,
    /// Her three stages, from 0, each in its own [`Place`].
    Fight(usize),
    Breach,
    Escape,
    /// Either battle, won.
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    Cannon,
    Missile,
    Bomb,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Phase(Phase),
    CannonFired,
    MissileFired,
    LockAcquired,
    EmptyClick,
    BombDropped,
    /// A bomb or missile going off.
    Burst {
        pos: Vec2,
        power: f32,
    },
    Hit {
        pos: Vec2,
    },
    /// Terra took a missile and barely noticed.
    Shrug {
        pos: Vec2,
    },
    PlayerHit {
        pos: Vec2,
        damage: f32,
    },
    PlayerDown {
        pos: Vec2,
    },
    Respawned,
    Bounced {
        pos: Vec2,
    },
    PodDropped {
        pos: Vec2,
    },
    PodTaken {
        pos: Vec2,
    },
    EnemyFired {
        pos: Vec2,
    },
    SeekerFired {
        pos: Vec2,
    },
    SeekerBurst {
        pos: Vec2,
    },
    MarkBurst {
        pos: Vec2,
        radius: f32,
    },
    /// A bomb or missile that found the enemy.
    Struck {
        pos: Vec2,
    },
    // The serpent.
    Reared {
        pos: Vec2,
    },
    Lunged {
        pos: Vec2,
    },
    Coiled,
    /// It shakes shot out of its whole length.
    Raked,
    Denied(Sense),
    DenialOver,
    MaskBroken {
        sense: Sense,
        pos: Vec2,
    },
    SegmentLost {
        pos: Vec2,
    },
    // Terra.
    ClampLit,
    ClampCut {
        pos: Vec2,
        left: usize,
    },
    Charging,
    LanceFired,
    Bloomed {
        pos: Vec2,
        radius: f32,
    },
    GaleRose,
    /// The wind has the player.
    Caught,
    DebrisBroken {
        pos: Vec2,
    },
}

/// A strike that lands when its fuse runs out.
#[derive(Clone, Debug)]
pub struct Mark {
    pub pos: Vec2,
    pub radius: f32,
    pub fuse: f32,
    pub total: f32,
    damage: f32,
    /// How fast it comes down the shaft towards the jet. Others stay where they are.
    fall: Option<f32>,
}

impl Mark {
    pub fn vel(&self, f: &Finale) -> Vec2 {
        self.fall.map_or(Vec2::ZERO, |fall| f.lift() + vec2(0.0, fall))
    }
}

#[derive(Clone, Debug)]
pub struct Pod {
    pub pos: Vec2,
    pub life: f32,
}

/// The wingman, who crosses the arena to drop supplies.
#[derive(Clone, Debug)]
pub struct Wing {
    pub pos: Vec2,
    pub heading: f32,
    drop_at: Option<Vec2>,
}

#[derive(Clone)]
pub struct Finale {
    pub defs: Arc<Defs>,
    pub kind: JetKind,
    pub foe: Foe,
    pub jet_def: JetDef,
    /// Seconds since the start, retries included.
    pub clock: f32,
    pub phase: Phase,
    pub phase_time: f32,
    pub place: Place,
    /// The bottom of the shaft, and how fast the fight in it is climbing.
    pub base: f32,
    pub rise: f32,
    /// The middle of the crown.
    pub crown: f32,
    pub jet: Jet,
    /// Afterburner left, 0 to 1.
    pub boost: f32,
    /// Seconds left of being thrown about by the wind.
    pub tumble: f32,
    /// How fast it spins meanwhile.
    spin: f32,
    pub bullets: Vec<Bullet>,
    pub missiles: Vec<Missile>,
    pub seekers: Vec<Missile>,
    pub bombs: Vec<Bomb>,
    pub marks: Vec<Mark>,
    pub pods: Vec<Pod>,
    pub wing: Option<Wing>,
    pub lock: Option<(u32, f32)>,
    pub serpent: Serpent,
    pub terra: Terra,
    pub clamps: Vec<Clamp>,
    pub escape: Escape,
    pub losses: u32,
    pub events: Vec<Event>,
    pod_timer: f32,
    rounds: u32,
    prev: Input,
    rng: Rng,
}

impl Finale {
    pub fn new(defs: Arc<Defs>, kind: JetKind, foe: Foe, seed: u32) -> Self {
        let jet_def = defs.upgraded(kind);
        let mut f = Self {
            jet: Jet::new(&jet_def, Vec2::ZERO, JetState::Flying),
            kind,
            foe,
            jet_def,
            clock: 0.0,
            phase: Phase::Join,
            phase_time: 0.0,
            place: Place::Floor,
            base: 0.0,
            rise: 0.0,
            crown: 0.0,
            boost: 1.0,
            tumble: 0.0,
            spin: 0.0,
            bullets: vec![],
            missiles: vec![],
            seekers: vec![],
            bombs: vec![],
            marks: vec![],
            pods: vec![],
            wing: None,
            lock: None,
            serpent: Serpent::new(&defs.finale.serpent, vec2(0.0, -260.0)),
            terra: Terra::new(&defs.finale.terra),
            clamps: Clamp::ring(&defs.finale.terra),
            escape: Escape::default(),
            losses: 0,
            events: vec![],
            pod_timer: 0.0,
            rounds: 0,
            prev: Input::default(),
            rng: Rng::new(seed),
            defs,
        };
        f.launch();
        f.enter(if foe == Foe::Serpent { Phase::Join } else { Phase::Clamps }, false);
        f
    }

    pub fn flying(&self) -> bool {
        self.jet.state == JetState::Flying
    }

    pub fn hull_frac(&self) -> f32 {
        self.jet.hull / self.jet_def.hull
    }

    /// Parts of a battle where something can hurt the player.
    pub fn fighting(&self) -> bool {
        matches!(self.phase, Phase::Masks | Phase::Open | Phase::Fight(_) | Phase::Escape)
    }

    /// Outside the tower, with the run behind them.
    pub fn clear_of_blast(&self) -> bool {
        self.phase == Phase::Clear && self.foe == Foe::Terra
    }

    /// Whether the machine has taken this sense away for now.
    pub fn denied(&self, sense: Sense) -> bool {
        self.phase == Phase::Masks && self.serpent.denial.is_some_and(|d| d.0 == sense)
    }

    /// Where a bomb would burst, seen from the jet as it flies on.
    pub fn bomb_sight(&self) -> Vec2 {
        let b = &self.defs.weapons.bomb;
        self.jet.pos + self.jet.vel * b.carry * b.fall_time
    }

    /// Everything a missile can lock on to, by id.
    pub fn targets(&self) -> Vec<(u32, Vec2)> {
        match self.phase {
            Phase::Masks | Phase::Open => self
                .serpent
                .segs
                .iter()
                .filter(|s| s.face && (self.phase == Phase::Open || self.serpent.masks[s.owner] > 0.0))
                .map(|s| (s.owner as u32, s.pos))
                .collect(),
            Phase::Fight(_) => vec![(0, self.terra.pos)],
            _ => vec![],
        }
    }

    /// Puts a fresh jet at the start of this place or of the escape.
    fn launch(&mut self) {
        let throttle = self.jet.throttle;
        let (pos, heading) = if self.phase == Phase::Escape { (Vec2::ZERO, 0.0) } else { (self.starts().0, -PI / 2.0) };
        self.jet = Jet::new(&self.jet_def, pos, JetState::Flying);
        self.jet.heading = heading;
        self.jet.throttle = throttle.max(1.0);
        self.jet.vel = heading_vec(heading) * self.jet_def.cruise;
        self.jet.shield = self.defs.jets.flight.spawn_shield;
        self.rise = self.jet_def.cruise;
        (self.boost, self.tumble, self.lock) = (1.0, 0.0, None);
    }

    /// Starts a phase, or starts it `again` after a loss.
    fn enter(&mut self, phase: Phase, again: bool) {
        let defs = self.defs.clone();
        let through = self.gate_open();
        (self.phase, self.phase_time) = (phase, 0.0);
        self.bullets.clear();
        self.seekers.clear();
        self.marks.clear();
        self.missiles.clear();
        self.bombs.clear();
        self.lock = None;
        self.pod_timer = defs.finale.pods.every * 0.3;
        let meet = self.starts().1;
        match phase {
            Phase::Masks | Phase::Open => self.serpent.ready(&defs.finale.serpent, phase, again.then_some(meet)),
            Phase::Fight(stage) => self.terra.ready(&defs.finale.terra, stage, again.then_some(meet)),
            Phase::Escape => {
                self.pods.clear();
                self.wing = None;
                self.escape = Escape::new(&defs.finale.escape, &mut self.rng);
                self.launch();
            }
            _ => {}
        }
        if again {
            self.launch();
            self.events.push(Event::Respawned);
        } else {
            // A breather for getting this far, though not twice for one gate.
            if !through {
                self.jet.hull = (self.jet.hull + self.jet_def.hull * 0.3).min(self.jet_def.hull);
            }
            self.events.push(Event::Phase(phase));
        }
    }

    /// Advances one tick of [`DT`]. `events` then holds what happened in it.
    pub fn step(&mut self, input: Input) {
        self.events.clear();
        let defs = self.defs.clone();
        self.phase_time += DT;
        if self.phase != Phase::Clear {
            self.clock += DT;
        }
        self.step_climb(&defs.finale.climb);
        self.step_jet(&defs, input);
        self.step_weapons(&defs, input);
        match self.foe {
            Foe::Serpent => self.step_serpent(&defs.finale.serpent),
            Foe::Terra => self.step_terra(&defs.finale),
        }
        self.step_pods(&defs);
        self.step_marks();
        self.step_bullets(&defs);
        self.step_missiles(&defs);
        self.step_seekers(&defs);
        self.step_bombs(&defs);
        self.prev = input;
    }

    // --- the player ----------------------------------------------------------

    fn step_jet(&mut self, defs: &Defs, mut input: Input) {
        self.jet.shield = (self.jet.shield - DT).max(0.0);
        if let JetState::Down { timer } = self.jet.state {
            self.jet.state = JetState::Down { timer: timer - DT };
            if timer <= DT {
                self.enter(self.phase, true);
            }
            return;
        }
        if self.clear_of_blast() {
            // The flying is over: hold the course home.
            let turn = (angle_diff(self.jet.heading, 0.0) * 3.0).clamp(-1.0, 1.0);
            input = Input { turn, throttle: 1.0, ..Default::default() };
        }
        let u = &defs.finale.jet;
        // An empty burner has to recover a little before it lights again.
        input.burner &= self.boost > if self.jet.burner { 0.0 } else { 0.12 } && self.tumble <= 0.0;
        let change = if input.burner { -DT / u.boost } else { DT / u.boost_refill };
        self.boost = (self.boost + change).clamp(0.0, 1.0);

        if self.tumble > 0.0 {
            self.tumble -= DT;
            let j = &mut self.jet;
            j.burner = false;
            j.turn_vel = self.spin;
            j.heading = (j.heading + j.turn_vel * DT).rem_euclid(TAU);
            j.vel *= 1.0 - 0.5 * DT;
            j.pos += j.vel * DT;
        } else {
            self.jet.steer(&defs.jets.flight, &self.jet_def, input);
        }
        self.wall(defs);
    }

    fn wall(&mut self, defs: &Defs) {
        let hit = if self.phase == Phase::Escape || self.clear_of_blast() {
            let half = Escape::half_width(&defs.finale.escape, self.jet.pos.x) - INSET;
            let y = self.jet.pos.y;
            vec2(0.0, y.clamp(-half, half) - y)
        } else {
            self.outside(self.jet.pos, INSET).unwrap_or(Vec2::ZERO)
        };
        if hit == Vec2::ZERO {
            return;
        }
        // `hit` points inward, by as much as the jet is outside.
        let (n, j) = (hit.normalize_or_zero(), &mut self.jet);
        j.pos += hit;
        if j.vel.dot(n) >= 0.0 {
            // Already on its way back in: the bottom of the shaft is only pushing.
            return;
        }
        j.pos += hit;
        let mut nose = heading_vec(j.heading);
        for v in [&mut j.vel, &mut nose] {
            let out = v.dot(n).min(0.0);
            *v -= n * out * 2.0;
        }
        j.heading = angle_of(nose);
        let pos = j.pos;
        self.events.push(Event::Bounced { pos });
        if self.tumble > 0.0 {
            self.spin_out(self.tumble.min(0.4));
            self.hurt(defs.finale.terra.wall_damage);
        }
    }

    /// Out of control for `time`. In the shaft the jet comes out of it nose up.
    fn spin_out(&mut self, time: f32) {
        self.tumble = time;
        self.spin = 9.0;
        if self.place == Place::Shaft {
            let left = (-PI / 2.0 - self.jet.heading).rem_euclid(TAU);
            // Close to a full turn, rather than a twitch.
            let left = if left < 1.5 && time > 0.4 { left + TAU } else { left };
            self.spin = left / time.max(DT);
        }
    }

    fn hurt(&mut self, damage: f32) {
        if !self.flying() || self.jet.shield > 0.0 || !self.fighting() {
            return;
        }
        self.jet.hull -= damage;
        self.events.push(Event::PlayerHit { pos: self.jet.pos, damage });
        if self.jet.hull <= 0.0 {
            self.down();
        }
    }

    fn down(&mut self) {
        self.jet.hull = 0.0;
        self.jet.state = JetState::Down { timer: self.defs.finale.arena.respawn };
        self.jet.vel = Vec2::ZERO;
        self.jet.burner = false;
        self.lock = None;
        self.losses += 1;
        self.events.push(Event::PlayerDown { pos: self.jet.pos });
    }

    fn near_player(&self, pos: Vec2, reach: f32) -> bool {
        self.flying() && pos.distance(self.jet.pos) < reach
    }

    // --- the player's weapons ------------------------------------------------

    fn step_weapons(&mut self, defs: &Defs, input: Input) {
        let (w, u) = (&defs.weapons, &defs.finale.jet);
        for cd in [&mut self.jet.gun_cd, &mut self.jet.missile_cd, &mut self.jet.bomb_cd] {
            *cd = (*cd - DT).max(0.0);
        }
        if !self.flying() || self.tumble > 0.0 {
            self.lock = None;
            return;
        }
        self.update_lock(defs);
        let (nose, lift) = (heading_vec(self.jet.heading), self.lift());

        if input.fire && self.jet.gun_cd <= 0.0 {
            self.rounds += 1;
            self.jet.gun_cd += 1.0 / w.cannon.rate;
            let side = if self.rounds.is_multiple_of(2) { 4.0 } else { -4.0 };
            let a = self.jet.heading + self.rng.signed() * w.cannon.spread.to_radians();
            self.bullets.push(Bullet {
                pos: self.jet.pos + nose * 14.0 + nose.perp() * side,
                vel: heading_vec(a) * w.cannon.speed + lift,
                life: w.cannon.life,
                damage: w.cannon.damage * u.cannon,
                cause: None,
            });
            self.events.push(Event::CannonFired);
        }

        if input.missile && self.jet.missile_cd <= 0.0 {
            match self.lock {
                Some((target, full)) if full >= 1.0 && self.jet.missiles > 0 => {
                    self.jet.missiles -= 1;
                    self.jet.missile_cd = w.missile.cooldown;
                    self.missiles.push(Missile {
                        pos: self.jet.pos + nose * 12.0,
                        vel: nose * w.missile.speed,
                        heading: self.jet.heading,
                        life: w.missile.life,
                        target,
                    });
                    self.events.push(Event::MissileFired);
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
                    vel: self.jet.vel * w.bomb.carry + lift,
                    timer: w.bomb.fall_time,
                    hostile: false,
                });
                self.events.push(Event::BombDropped);
            } else if !self.prev.bomb {
                self.events.push(Event::EmptyClick);
            }
        }
    }

    fn update_lock(&mut self, defs: &Defs) {
        let m = &defs.weapons.missile;
        let half = (m.cone / 2.0).to_radians();
        let (pos, heading) = (self.jet.pos, self.jet.heading);
        let current = self.lock.map(|l| l.0);
        let off = |p: Vec2| angle_diff(heading, angle_of(p - pos)).abs();
        let rank = |t: &(u32, Vec2)| {
            t.1.distance(pos) * (1.0 + off(t.1) / half) * if current == Some(t.0) { 0.6 } else { 1.0 }
        };
        let best = self
            .targets()
            .into_iter()
            .filter(|t| t.1.distance(pos) < m.range && off(t.1) < half)
            .min_by(|a, b| rank(a).total_cmp(&rank(b)));
        let able = self.jet.missiles > 0 && !self.denied(Sense::Speak);
        self.lock = best.filter(|_| able).map(|(id, _)| {
            let had = self.lock.filter(|l| l.0 == id).map_or(0.0, |l| l.1);
            let now = (had + DT / m.lock_time).min(1.0);
            if had < 1.0 && now >= 1.0 {
                self.events.push(Event::LockAcquired);
            }
            (id, now)
        });
    }

    /// Damages whatever is within `reach` of a point. True if it hit anything.
    fn strike(&mut self, pos: Vec2, reach: f32, damage: f32, weapon: Weapon) -> bool {
        let hit = match self.phase {
            Phase::Masks | Phase::Open => self.strike_serpent(pos, reach, damage),
            Phase::Clamps => self.strike_clamps(pos, reach, damage),
            Phase::Fight(_) => self.strike_terra(pos, reach, damage, weapon),
            Phase::Escape => self.strike_debris(pos, reach, damage),
            _ => false,
        };
        if hit && weapon != Weapon::Cannon {
            self.events.push(Event::Struck { pos });
        }
        hit
    }

    // --- things in the air ---------------------------------------------------

    fn enemy_shot(&mut self, pos: Vec2, angle: f32, speed: f32, damage: f32) {
        let life = 900.0 / speed;
        let vel = heading_vec(angle) * speed + self.lift();
        self.bullets.push(Bullet { pos, vel, life, damage, cause: Some(Cause::Gunfire) });
    }

    /// Two rows of shot down the shaft, evenly spaced across it where they meet
    /// the jet. The second fills the gaps in the first.
    fn curtain(&mut self, from: Vec2, damage: f32) {
        let c = &self.defs.finale.climb;
        let (n, time, half) = (c.curtain, c.curtain_time, c.half_width - 15.0);
        let down = (self.jet.pos.y - from.y).max(c.closest);
        for row in 0..2 {
            let time = time * (1.0 + 0.45 * row as f32);
            for i in 0..n - row {
                let x = half * (2.0 * (i as f32 + 0.5 + 0.5 * row as f32) / n as f32 - 1.0);
                let vel = vec2(x - from.x, down) / time + self.lift();
                self.bullets.push(Bullet { pos: from, vel, life: 4.0, damage, cause: Some(Cause::Gunfire) });
            }
        }
    }

    fn mark(&mut self, pos: Vec2, radius: f32, fuse: f32, damage: f32) {
        let pos = self.inside(pos, 20.0);
        self.marks.push(Mark { pos, radius, fuse, total: fuse, damage, fall: None });
    }

    fn step_marks(&mut self) {
        let mut marks = std::mem::take(&mut self.marks);
        marks.retain_mut(|m| {
            m.fuse -= DT;
            m.pos += m.vel(self) * DT;
            if m.fuse > 0.0 {
                return true;
            }
            self.events.push(Event::MarkBurst { pos: m.pos, radius: m.radius });
            if self.near_player(m.pos, m.radius) {
                self.hurt(m.damage);
            }
            false
        });
        self.marks = marks;
    }

    fn step_bullets(&mut self, defs: &Defs) {
        let phase = self.phase;
        let reach = defs.jets.flight.radius + 2.0;
        let mut bullets = std::mem::take(&mut self.bullets);
        bullets.retain_mut(|b| {
            b.pos += b.vel * DT;
            b.life -= DT;
            let walled = self.phase != Phase::Escape && self.outside(b.pos, 0.0).is_some();
            if b.life <= 0.0 || walled {
                return false;
            }
            if b.cause.is_some() {
                let hit = self.near_player(b.pos, reach);
                if hit {
                    self.hurt(b.damage);
                }
                return !hit;
            }
            if let Some(i) = self.seekers.iter().position(|s| s.pos.distance(b.pos) < 11.0) {
                let pos = self.seekers.remove(i).pos;
                self.events.push(Event::SeekerBurst { pos });
                return false;
            }
            let hit = self.strike(b.pos, 0.0, b.damage, Weapon::Cannon);
            if hit {
                self.events.push(Event::Hit { pos: b.pos });
            }
            !hit
        });
        // A hit that ends the phase clears the air.
        if self.phase == phase {
            self.bullets = bullets;
        }
    }

    fn step_missiles(&mut self, defs: &Defs) {
        let (m, phase) = (&defs.weapons.missile, self.phase);
        let mut missiles = std::mem::take(&mut self.missiles);
        missiles.retain_mut(|s| {
            s.life -= DT;
            let target = self.targets().into_iter().find(|t| t.0 == s.target).map(|t| t.1);
            if let Some(t) = target {
                s.heading = turn_towards(s.heading, angle_of(t - s.pos), m.turn_rate.to_radians() * DT);
            }
            s.vel = heading_vec(s.heading) * m.speed + self.lift();
            s.pos += s.vel * DT;
            if target.is_some_and(|t| t.distance(s.pos) < 22.0) {
                self.strike(s.pos, 4.0, m.damage * defs.finale.jet.missile, Weapon::Missile);
                self.events.push(Event::Burst { pos: s.pos, power: 0.9 });
                return false;
            }
            s.life > 0.0
        });
        if self.phase == phase {
            self.missiles = missiles;
        }
    }

    fn step_seekers(&mut self, defs: &Defs) {
        let d = &defs.finale.serpent;
        let mut seekers = std::mem::take(&mut self.seekers);
        seekers.retain_mut(|s| {
            s.life -= DT;
            // In the shaft, one that has gone by does not come back from behind.
            let gone = self.place == Place::Shaft && s.pos.y > self.jet.pos.y;
            if self.flying() && !gone {
                let want = angle_of(self.jet.pos - s.pos);
                s.heading = turn_towards(s.heading, want, d.seeker_turn.to_radians() * DT);
            }
            s.vel = heading_vec(s.heading) * d.seeker_speed + self.lift();
            s.pos += s.vel * DT;
            let hit = self.near_player(s.pos, defs.jets.flight.radius + 5.0);
            if hit {
                self.hurt(d.seeker_damage);
            }
            let spent = s.life <= 0.0 || (gone && self.outside(s.pos, 0.0).is_some());
            if hit || spent {
                self.events.push(Event::SeekerBurst { pos: s.pos });
            }
            !hit && !spent
        });
        self.seekers = seekers;
    }

    fn step_bombs(&mut self, defs: &Defs) {
        let (w, phase) = (&defs.weapons.bomb, self.phase);
        let mut bombs = std::mem::take(&mut self.bombs);
        bombs.retain_mut(|b| {
            b.pos += b.vel * DT;
            b.timer -= DT;
            if b.timer <= 0.0 {
                self.events.push(Event::Burst { pos: b.pos, power: 1.7 });
                self.strike(b.pos, w.blast, w.damage * defs.finale.jet.bomb, Weapon::Bomb);
            }
            b.timer > 0.0
        });
        if self.phase == phase {
            self.bombs = bombs;
        }
    }

    // --- supplies ------------------------------------------------------------

    fn step_pods(&mut self, defs: &Defs) {
        let p = &defs.finale.pods;
        if self.phase == Phase::Escape || self.clear_of_blast() {
            // He leads the way out, just ahead.
            let ahead = vec2(self.jet.pos.x + 175.0, (self.clock * 1.3).sin() * 70.0);
            let from = self.wing.as_ref().map_or(ahead, |w| w.pos);
            let pos = from + (ahead - from) * (DT * 4.0).min(1.0);
            self.wing = Some(Wing { pos, heading: 0.0, drop_at: None });
            return;
        }
        let supplied = matches!(self.phase, Phase::Masks | Phase::Open | Phase::Fight(_));
        if supplied && self.wing.is_none() && self.pods.len() < p.most {
            self.pod_timer -= DT;
            if self.pod_timer <= 0.0 {
                self.pod_timer = p.every;
                let jet = self.jet.pos;
                let (from, at) = if self.place == Place::Shaft {
                    // Past the jet from below, to leave it up ahead.
                    let half = defs.finale.climb.half_width - 50.0;
                    let at = vec2(self.rng.signed() * half, jet.y - 230.0 - self.rng.unit() * 90.0);
                    (vec2(self.rng.signed() * half, self.base + 60.0), at)
                } else {
                    let (c, r) = self.round();
                    let near = vec2(self.rng.signed(), self.rng.signed()) * 190.0;
                    let at = c + (jet + near - c).clamp_length_max(r * 0.8);
                    (c + heading_vec(self.rng.unit() * TAU) * (r + 40.0), at)
                };
                self.wing = Some(Wing { pos: from, heading: angle_of(at - from), drop_at: Some(at) });
            }
        }
        let (lift, jet) = (self.lift(), self.jet.pos);
        if let Some(w) = &mut self.wing {
            w.pos += (heading_vec(w.heading) * p.speed + lift) * DT;
            w.drop_at = w.drop_at.map(|at| at + lift * DT);
            if let Some(at) = w.drop_at.filter(|at| (*at - w.pos).dot(heading_vec(w.heading)) <= 0.0) {
                w.drop_at = None;
                self.pods.push(Pod { pos: at, life: p.life });
                self.events.push(Event::PodDropped { pos: at });
            }
            if w.drop_at.is_none() && w.pos.distance(jet) > 700.0 {
                self.wing = None;
            }
        }
        let (flying, at) = (self.flying(), self.jet.pos);
        let base = if self.place == Place::Shaft { self.base } else { f32::INFINITY };
        let (d, j, events) = (&self.jet_def, &mut self.jet, &mut self.events);
        self.pods.retain_mut(|pod| {
            pod.life -= DT;
            // It comes down slowly past the jet, with time to line up on it.
            if base.is_finite() {
                pod.pos += (lift + vec2(0.0, defs.finale.climb.pod_fall)) * DT;
            }
            let taken = flying && pod.pos.distance(at) < p.reach;
            if taken {
                j.missiles = (j.missiles + p.missiles).min(d.missiles);
                j.bombs = (j.bombs + p.bombs).min(d.bombs);
                j.hull = (j.hull + p.hull * d.hull).min(d.hull);
                events.push(Event::PodTaken { pos: pod.pos });
            }
            !taken && pod.life > 0.0 && pod.pos.y < base
        });
    }
}
