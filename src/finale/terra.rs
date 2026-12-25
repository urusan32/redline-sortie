//! Terra, in the one body she ever built for herself, and the run from what
//! was inside it.

use super::*;
use crate::data::{EscapeDef, FinaleDef, TerraDef};

/// What she is doing. Everything has a long, plain warning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Drift {
        time: f32,
    },
    /// Beams of sunlight, one for each stage. `angle` is the first one's.
    Lance {
        time: f32,
        angle: f32,
    },
    /// A burst all round her.
    Bloom {
        time: f32,
    },
    /// A wall of wind, turning about her. `angle` is where it starts.
    Gale {
        time: f32,
        angle: f32,
        dir: f32,
        caught: bool,
    },
    /// Light falling round the player.
    Stars {
        time: f32,
    },
}

#[derive(Clone, Debug)]
pub struct Terra {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Hull left in this stage.
    pub hull: f32,
    pub act: Act,
    pub stage: usize,
    turn: usize,
    stars: f32,
}

#[derive(Clone, Debug)]
pub struct Clamp {
    pub pos: Vec2,
    pub hull: f32,
    pub lit: bool,
}

#[derive(Clone, Debug)]
pub struct Debris {
    pub pos: Vec2,
    pub vel: Vec2,
    pub hull: f32,
    pub look: usize,
}

/// The way out: a long shaft, then open sky, with the blast behind.
#[derive(Clone, Debug, Default)]
pub struct Escape {
    /// How far the blast has come.
    pub front: f32,
    pub debris: Vec<Debris>,
}

impl Terra {
    pub fn new(d: &TerraDef) -> Self {
        let pos = vec2(0.0, -900.0);
        Self { pos, vel: Vec2::ZERO, hull: d.hull, act: Act::Drift { time: 0.0 }, stage: 0, turn: 0, stars: 0.0 }
    }

    pub(super) fn ready(&mut self, d: &TerraDef, stage: usize) {
        (self.hull, self.stage, self.turn) = (d.hull, stage, stage);
        self.act = Act::Drift { time: 0.0 };
        self.stars = d.stars_every;
    }

    /// Where the wind is now, if it is blowing: its middle, as an angle.
    pub fn wind(&self, d: &TerraDef) -> Option<f32> {
        match self.act {
            Act::Gale { time, angle, dir, .. } if time >= d.gale_charge => {
                Some(angle + dir * d.gale_sweep.to_radians() * (time - d.gale_charge) / d.gale_time)
            }
            _ => None,
        }
    }

    /// The beams, as angles, and whether they are burning yet.
    pub fn lances(&self, d: &TerraDef) -> (Vec<f32>, bool) {
        let Act::Lance { time, angle } = self.act else { return (vec![], false) };
        let n = self.stage + 1;
        let beams = (0..n).map(|i| angle + i as f32 * TAU / n as f32).collect();
        (beams, time >= d.lance_aim + d.lance_hold)
    }
}

impl Clamp {
    pub(super) fn ring(d: &TerraDef) -> Vec<Self> {
        (0..d.clamps)
            .map(|i| {
                // Every other one, so each is a flight across the platform.
                let a = PI / 2.0 + (i * 2 % d.clamps) as f32 * TAU / d.clamps as f32;
                Self { pos: heading_vec(a) * d.clamp_radius, hull: d.clamp_hull, lit: false }
            })
            .collect()
    }
}

impl Escape {
    pub(super) fn new(d: &EscapeDef, rng: &mut Rng) -> Self {
        let n = ((d.length - 1600.0) / d.debris_gap) as usize;
        let debris = (0..n)
            .map(|i| {
                let x = 900.0 + i as f32 * d.debris_gap;
                let half = Self::half_width(d, x);
                Debris {
                    pos: vec2(x + rng.signed() * 30.0, rng.signed() * (half - 25.0)),
                    vel: vec2(0.0, rng.signed() * 24.0),
                    hull: d.debris_hull,
                    look: i % 2,
                }
            })
            .collect();
        Self { front: -d.front_start, debris }
    }

    pub fn half_width(d: &EscapeDef, x: f32) -> f32 {
        // The hole in the wall is ragged, not a step.
        let t = ((x - d.outside) / 160.0).clamp(0.0, 1.0);
        d.half_width + (d.half_width_outside - d.half_width) * t
    }
}

impl Finale {
    /// Whether the platform is still on its clamps.
    pub fn platform_down(&self) -> bool {
        self.foe == Foe::Serpent
            || !matches!(self.phase, Phase::Fight(2) | Phase::Breach | Phase::Escape | Phase::Clear)
    }

    pub(super) fn step_terra(&mut self, f: &FinaleDef) {
        let d = &f.terra;
        match self.phase {
            Phase::Clamps => self.step_clamps(d),
            Phase::Arrival => {
                let t = (self.phase_time / (d.arrival * 0.7)).min(1.0);
                self.terra.pos = vec2(0.0, -900.0 + 650.0 * (1.0 - (1.0 - t).powi(2)));
                if self.phase_time >= d.arrival {
                    self.enter(Phase::Fight(0), false);
                }
            }
            Phase::Fight(_) if self.flying() => self.fight_terra(d),
            Phase::Breach if self.phase_time >= d.breach => self.enter(Phase::Escape, false),
            Phase::Escape if self.flying() => self.step_escape(&f.escape),
            _ => {}
        }
    }

    fn step_clamps(&mut self, d: &TerraDef) {
        // One lights at a time, once there has been time to talk.
        if !self.clamps.iter().any(|c| c.lit && c.hull > 0.0) && self.phase_time >= d.clamp_delay {
            if let Some(c) = self.clamps.iter_mut().find(|c| c.hull > 0.0) {
                c.lit = true;
                self.events.push(Event::ClampLit);
            } else {
                self.enter(Phase::Arrival, false);
            }
        }
    }

    pub(super) fn strike_clamps(&mut self, pos: Vec2, reach: f32, damage: f32) -> bool {
        let Some(c) = self.clamps.iter_mut().find(|c| c.hull > 0.0 && c.pos.distance(pos) < 24.0 + reach) else {
            return false;
        };
        if c.lit {
            c.hull -= damage;
        }
        if c.hull <= 0.0 {
            c.hull = 0.0;
            let pos = c.pos;
            self.phase_time = 0.0;
            let left = self.clamps.iter().filter(|c| c.hull > 0.0).count();
            self.events.push(Event::ClampCut { pos, left });
        }
        true
    }

    pub(super) fn strike_terra(&mut self, pos: Vec2, reach: f32, damage: f32, weapon: Weapon) -> bool {
        let defs = self.defs.clone();
        let d = &defs.finale.terra;
        if self.terra.pos.distance(pos) > d.radius + reach {
            return false;
        }
        let share = match weapon {
            Weapon::Cannon => d.cannon_factor,
            Weapon::Missile => d.missile_factor,
            Weapon::Bomb => 1.0,
        };
        if weapon == Weapon::Missile {
            self.events.push(Event::Shrug { pos });
        }
        self.terra.hull -= damage * share;
        if self.terra.hull <= 0.0 {
            self.terra.hull = 0.0;
            let next = if self.terra.stage < 2 { Phase::Fight(self.terra.stage + 1) } else { Phase::Breach };
            self.enter(next, false);
        }
        true
    }

    fn fight_terra(&mut self, d: &TerraDef) {
        let wall = self.defs.finale.arena.radius;
        let (stage, jet) = (self.terra.stage, self.jet.pos);
        let to = jet - self.terra.pos;
        // Never hurried: she drifts towards the middle distance.
        let drift = to.normalize_or_zero() * if to.length() > 250.0 { d.speed } else { -d.speed * 0.4 };
        let still = !matches!(self.terra.act, Act::Drift { .. } | Act::Stars { .. });
        let want = if still { Vec2::ZERO } else { drift };
        let t = &mut self.terra;
        t.vel += (want - t.vel) * (1.5 * DT).min(1.0);
        t.pos = (t.pos + t.vel * DT).clamp_length_max(wall - 160.0);

        if stage == 2 {
            self.terra.stars -= DT;
            if self.terra.stars <= 0.0 {
                self.terra.stars = d.stars_every;
                self.fall(d, d.stars[stage] / 2);
            }
        }
        let act = self.terra.act;
        self.terra.act = match act {
            Act::Drift { time } if time < d.rest[stage] => Act::Drift { time: time + DT },
            Act::Drift { .. } => self.next_act(d, to),
            Act::Lance { time, angle } => self.lance(d, time, angle),
            Act::Bloom { time } => {
                let now = time + DT;
                if now >= d.bloom_charge {
                    self.bloom(d);
                    Act::Drift { time: 0.0 }
                } else {
                    Act::Bloom { time: now }
                }
            }
            Act::Gale { time, angle, dir, caught } => self.gale(d, time, angle, dir, caught),
            Act::Stars { time } => {
                let now = time + DT;
                if time < 1.0 && now >= 1.0 {
                    self.fall(d, d.stars[stage]);
                }
                if now >= 2.2 { Act::Drift { time: 0.0 } } else { Act::Stars { time: now } }
            }
        };
    }

    fn next_act(&mut self, d: &TerraDef, to: Vec2) -> Act {
        self.events.push(Event::Charging);
        self.terra.turn += 1;
        // Anyone hugging her gets the bloom. Otherwise she goes round in order.
        if to.length() < 170.0 && self.terra.turn.is_multiple_of(2) {
            return Act::Bloom { time: 0.0 };
        }
        match self.terra.turn % 4 {
            1 => Act::Lance { time: 0.0, angle: angle_of(to) },
            2 => {
                let dir = self.rng.signed().signum();
                // It starts behind the player and turns through where they are.
                Act::Gale { time: 0.0, angle: angle_of(to) - dir * d.gale_sweep.to_radians() * 0.5, dir, caught: false }
            }
            3 => {
                self.fall(d, d.stars[self.terra.stage]);
                Act::Stars { time: 0.0 }
            }
            _ => Act::Bloom { time: 0.0 },
        }
    }

    fn fall(&mut self, d: &TerraDef, n: usize) {
        let wall = self.defs.finale.arena.radius;
        let aim = self.jet.pos + self.jet.vel * d.star_fuse;
        for i in 0..n {
            // The first two are where the jet is going. The rest hem it in.
            let far = if i < 2 { 40.0 } else { d.star_scatter };
            let at = aim + vec2(self.rng.signed(), self.rng.signed()) * far;
            self.mark(at.clamp_length_max(wall - 20.0), d.star_radius, d.star_fuse + i as f32 * 0.07, d.star_damage);
        }
    }

    fn lance(&mut self, d: &TerraDef, time: f32, angle: f32) -> Act {
        let now = time + DT;
        let (hold, fire) = (d.lance_aim, d.lance_aim + d.lance_hold);
        let to = self.jet.pos - self.terra.pos;
        let turn = match now {
            t if t < hold => 80.0,
            t if t < fire => 0.0,
            _ => d.lance_turn,
        };
        // Once lit, the beams turn after the player by way of the nearest one.
        let n = (self.terra.stage + 1) as f32;
        let off = angle_diff(angle * n, angle_of(to) * n) / n;
        let off = if now < hold { angle_diff(angle, angle_of(to)) } else { off };
        let max = f32::to_radians(turn) * DT;
        let angle = angle + off.clamp(-max, max);
        if time < fire && now >= fire {
            self.events.push(Event::LanceFired);
        }
        let act = Act::Lance { time: now, angle };
        if now >= fire {
            self.terra.act = act;
            let (beams, _) = self.terra.lances(d);
            let reach = d.lance_width + self.defs.jets.flight.radius * 0.5;
            let burnt = beams.iter().any(|&a| {
                let dir = heading_vec(a);
                to.dot(dir) > 0.0 && to.perp_dot(dir).abs() < reach
            });
            if burnt {
                self.hurt(d.lance_damage * DT);
            }
        }
        if now >= fire + d.lance_fire { Act::Drift { time: 0.0 } } else { act }
    }

    fn bloom(&mut self, d: &TerraDef) {
        let (pos, radius) = (self.terra.pos, d.bloom_radius[self.terra.stage]);
        self.events.push(Event::Bloomed { pos, radius });
        if self.near_player(pos, radius) {
            self.hurt(d.bloom_damage);
        }
        let start = self.rng.unit() * TAU;
        for i in 0..d.petals {
            let a = start + i as f32 * TAU / d.petals as f32;
            self.enemy_shot(pos + heading_vec(a) * radius, a, d.petal_speed, d.petal_damage);
        }
    }

    fn gale(&mut self, d: &TerraDef, time: f32, angle: f32, dir: f32, mut caught: bool) -> Act {
        let now = time + DT;
        if time < d.gale_charge && now >= d.gale_charge {
            self.events.push(Event::GaleRose);
        }
        self.terra.act = Act::Gale { time: now, angle, dir, caught };
        if let Some(wind) = self.terra.wind(d) {
            let to = self.jet.pos - self.terra.pos;
            let inside =
                to.length() < d.gale_reach && angle_diff(wind, angle_of(to)).abs() < d.gale_width.to_radians() / 2.0;
            if inside && !caught && self.flying() && self.jet.shield <= 0.0 {
                caught = true;
                let out = to.normalize_or_zero();
                self.jet.vel = (out.perp() * dir + out * 0.55).normalize_or_zero() * d.gale_throw;
                self.tumble = d.gale_tumble;
                self.events.push(Event::Caught);
                self.hurt(d.gale_damage);
            }
        }
        if now >= d.gale_charge + d.gale_time {
            Act::Drift { time: 0.0 }
        } else {
            Act::Gale { time: now, angle, dir, caught }
        }
    }

    // --- the run -------------------------------------------------------------

    fn step_escape(&mut self, d: &EscapeDef) {
        let (at, reach) = (self.jet.pos, d.debris_radius + self.defs.jets.flight.radius * 0.6);
        let e = &mut self.escape;
        e.front = (e.front + self.jet_def.max_speed * d.front_speed * DT).max(at.x - d.front_leash);
        for b in &mut e.debris {
            b.pos += b.vel * DT;
            if b.pos.y.abs() > Escape::half_width(d, b.pos.x) - 20.0 {
                b.vel.y = -b.pos.y.signum() * b.vel.y.abs();
            }
        }
        if let Some(i) = e.debris.iter().position(|b| b.pos.distance(at) < reach) {
            let pos = e.debris.remove(i).pos;
            self.events.push(Event::DebrisBroken { pos });
            self.jet.vel *= 0.55;
            self.hurt(d.debris_damage);
        }
        if !self.flying() {
            return;
        }
        if at.x < self.escape.front {
            self.events.push(Event::PlayerHit { pos: at, damage: 100.0 });
            self.down();
        } else if at.x >= d.length {
            self.enter(Phase::Clear, false);
        }
    }

    pub(super) fn strike_debris(&mut self, pos: Vec2, reach: f32, damage: f32) -> bool {
        let r = self.defs.finale.escape.debris_radius + reach;
        let debris = &mut self.escape.debris;
        let Some(i) = debris.iter().position(|b| b.pos.distance(pos) < r) else { return false };
        debris[i].hull -= damage;
        if debris[i].hull <= 0.0 {
            let pos = debris.remove(i).pos;
            self.events.push(Event::DebrisBroken { pos });
        }
        true
    }
}
