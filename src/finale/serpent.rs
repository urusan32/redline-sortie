//! The Combine's three machines, joined nose to tail into one flying serpent.

use super::*;
use crate::data::SerpentDef;
use std::collections::VecDeque;

/// What each mask covers. Each belongs to one of the three sections, and takes
/// that sense from the player while it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// The lights go: only what is near the jet can be seen.
    See,
    /// The radar and the missile warning go.
    Hear,
    /// The radio and the missile lock go.
    Speak,
}

pub const SENSES: [Sense; 3] = [Sense::See, Sense::Hear, Sense::Speak];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// Hunting, side to side.
    Weave {
        time: f32,
    },
    /// Drawn up to strike. The warning before a lunge.
    Rear {
        time: f32,
    },
    Lunge {
        time: f32,
        bitten: bool,
    },
    /// Circling a point, closing in.
    Coil {
        time: f32,
        centre: Vec2,
        dir: f32,
        volley: f32,
    },
}

#[derive(Clone, Debug)]
pub struct Seg {
    pub pos: Vec2,
    pub heading: f32,
    /// Which of the three sections it belongs to, as an index into [`SENSES`].
    pub owner: usize,
    /// The first of its section, which carries the mask.
    pub face: bool,
    /// Distance behind the head. It closes up when others fall away.
    along: f32,
}

#[derive(Clone, Debug)]
pub struct Serpent {
    /// Head first.
    pub segs: Vec<Seg>,
    /// Hull left on each mask.
    pub masks: [f32; 3],
    /// Hull of the whole machine, once the masks are off.
    pub hull: f32,
    pub head: Vec2,
    pub heading: f32,
    pub speed: f32,
    pub state: Move,
    pub denial: Option<(Sense, f32)>,
    next_denial: f32,
    last_denied: usize,
    /// Where the head has been, newest first.
    trail: VecDeque<Vec2>,
    cooldowns: [f32; 3],
    coil_next: bool,
}

pub fn seg_radius(s: &Seg) -> f32 {
    if s.face { 34.0 } else { 22.0 }
}

impl Serpent {
    pub fn new(d: &SerpentDef) -> Self {
        let head = vec2(0.0, -260.0);
        let mut segs = vec![];
        for owner in 0..3 {
            for i in 0..=d.bodies {
                let along = segs.len() as f32 * d.spacing;
                let pos = head - vec2(0.0, along);
                segs.push(Seg { pos, heading: PI / 2.0, owner, face: i == 0, along });
            }
        }
        let n = (segs.len() as f32 * d.spacing / 4.0) as usize + 40;
        Self {
            segs,
            masks: [d.mask; 3],
            hull: d.body,
            head,
            heading: PI / 2.0,
            speed: 0.0,
            state: Move::Weave { time: 0.0 },
            denial: None,
            next_denial: d.denial_every,
            last_denied: 2,
            trail: (0..n).map(|i| head - vec2(0.0, i as f32 * 4.0)).collect(),
            cooldowns: [2.5, 5.0, 7.0],
            coil_next: false,
        }
    }

    /// Mends some of the damage after a loss. Masks already broken stay broken.
    pub(super) fn ready(&mut self, d: &SerpentDef, phase: Phase, again: bool) {
        if phase == Phase::Open && again {
            self.hull = (self.hull + d.body * d.mend).min(d.body);
        }
        for m in self.masks.iter_mut().filter(|m| again && **m > 0.0) {
            *m = (*m + d.mask * d.mend).min(d.mask);
        }
        self.denial = None;
        self.next_denial = d.denial_every;
        self.state = Move::Weave { time: 0.0 };
        self.cooldowns = [2.5, 5.0, 7.0];
        if again {
            // Away from where the new jet arrives.
            *self = Self { masks: self.masks, hull: self.hull, segs: self.segs.clone(), ..Self::new(d) };
        }
    }

    /// Lays the body along the path the head has taken.
    fn follow(&mut self, d: &SerpentDef) {
        let (mut gone, mut at) = (0.0, 0);
        for (i, s) in self.segs.iter_mut().enumerate() {
            let place = i as f32 * d.spacing;
            s.along += (place - s.along).clamp(-150.0 * DT, 150.0 * DT);
            while at + 1 < self.trail.len() {
                let (a, b) = (self.trail[at], self.trail[at + 1]);
                let step = a.distance(b);
                if gone + step >= s.along && step > 0.0 {
                    s.pos = a.lerp(b, (s.along - gone) / step);
                    s.heading = angle_of(a - b);
                    break;
                }
                gone += step;
                at += 1;
            }
        }
    }
}

impl Finale {
    /// How far a section still has to come before it joins the others.
    pub fn joining(&self, owner: usize) -> Vec2 {
        if self.phase != Phase::Join {
            return Vec2::ZERO;
        }
        // They come one after another, each about as its line plays.
        let d = &self.defs.finale.serpent;
        let from = d.join_time * (0.27 + 0.22 * owner as f32);
        let t = ((self.phase_time - from) / (d.join_time * 0.25)).clamp(0.0, 1.0);
        [vec2(-1000.0, -200.0), vec2(1000.0, 100.0), vec2(0.0, -900.0)][owner] * (1.0 - t).powi(2)
    }

    pub(super) fn step_serpent(&mut self, d: &SerpentDef) {
        match self.phase {
            Phase::Join if self.phase_time >= d.join_time => self.enter(Phase::Masks, false),
            Phase::Masks | Phase::Open if self.flying() => {
                self.fly_serpent(d);
                self.serpent.follow(d);
                self.sections(d);
                if self.phase == Phase::Masks {
                    self.deny(d);
                }
            }
            Phase::Dying => {
                // It comes apart from the tail, a segment at a time.
                let left = 1 + ((3.0 - self.phase_time) / 0.22).max(0.0) as usize;
                if self.phase_time > 1.0
                    && self.serpent.segs.len() > left
                    && let Some(s) = self.serpent.segs.pop()
                {
                    self.events.push(Event::SegmentLost { pos: s.pos });
                }
                if self.phase_time > 3.6 {
                    if let Some(s) = self.serpent.segs.pop() {
                        self.events.push(Event::MaskBroken { sense: Sense::See, pos: s.pos });
                    }
                    self.enter(Phase::Clear, false);
                }
            }
            _ => {}
        }
    }

    fn fly_serpent(&mut self, d: &SerpentDef) {
        let angry = self.phase == Phase::Open;
        let hurry = if angry { 1.2 } else { 1.0 };
        let wall = self.defs.finale.arena.radius;
        let jet = self.jet.pos;
        let lead = jet + self.jet.vel * 0.35;
        let time = self.phase_time;
        let turn = d.turn_rate.to_radians();
        let sp = &mut self.serpent;
        let to = jet - sp.head;
        let dist = to.length();
        // Heading, turn rate and speed wanted.
        let (want, turn, speed) = match &mut sp.state {
            Move::Weave { time: left } => {
                *left += DT;
                if *left > d.weave / hurry && dist < 620.0 {
                    sp.state = if sp.coil_next {
                        self.events.push(Event::Coiled);
                        let dir = heading_vec(sp.heading).perp().dot(-to).signum();
                        Move::Coil { time: 0.0, centre: jet, dir, volley: 1.4 }
                    } else {
                        self.events.push(Event::Reared { pos: sp.head });
                        Move::Rear { time: 0.0 }
                    };
                    sp.coil_next = !sp.coil_next;
                }
                // Passes over a jet that is close, rather than sitting on it.
                let aim = if dist < 150.0 { sp.heading } else { angle_of(to) };
                (aim + (time * 2.3).sin() * 0.95, turn, d.speed * hurry)
            }
            Move::Rear { time: left } => {
                *left += DT;
                if *left > d.rear {
                    self.events.push(Event::Lunged { pos: sp.head });
                    sp.state = Move::Lunge { time: 0.0, bitten: false };
                }
                (angle_of(lead - sp.head), turn * 2.4, 70.0)
            }
            Move::Lunge { time: left, bitten } => {
                *left += DT;
                let bite = !*bitten && dist < d.jaw;
                *bitten |= bite;
                if *left > d.lunge_time {
                    sp.state = Move::Weave { time: 0.0 };
                }
                if bite {
                    self.hurt(d.bite);
                }
                (self.serpent.heading, 0.0, d.lunge_speed)
            }
            Move::Coil { time: left, centre, dir, volley } => {
                *left += DT;
                *volley -= DT;
                *centre += (jet - *centre).clamp_length_max(95.0 * DT);
                let radius = d.coil_radius * (1.0 - 0.35 * *left / d.coil_time);
                let out = sp.head - *centre;
                let miss = ((out.length() - radius) / 90.0).clamp(-1.0, 1.0);
                let want = angle_of(out) + *dir * (PI / 2.0 + miss * 1.1);
                let (fire, middle) = (*volley <= 0.0, *centre);
                if fire {
                    *volley = d.coil_every;
                }
                if *left > d.coil_time {
                    sp.state = Move::Weave { time: 0.0 };
                }
                if fire {
                    let from: Vec<Vec2> = self.serpent.segs.iter().skip(1).step_by(4).map(|s| s.pos).collect();
                    for pos in from {
                        self.enemy_shot(pos, angle_of(middle - pos), 190.0, d.coil_damage);
                        self.events.push(Event::EnemyFired { pos });
                    }
                }
                (want, turn * 2.6, d.coil_speed)
            }
        };
        let sp = &mut self.serpent;
        let out = sp.head.length() > wall - 90.0 && heading_vec(sp.heading).dot(sp.head) > 0.0;
        let (want, turn) = if out { (angle_of(-sp.head), turn.max(3.4)) } else { (want, turn) };
        sp.heading = turn_towards(sp.heading, want, turn * DT);
        sp.speed += (speed - sp.speed) * (6.0 * DT).min(1.0);
        sp.head = (sp.head + heading_vec(sp.heading) * sp.speed * DT).clamp_length_max(wall - 30.0);
        sp.trail.push_front(sp.head);
        // Keep the whole length and a little over, however slowly it was laid.
        let need = (sp.segs.last().map_or(0.0, |s| s.along) + d.spacing) * 1.2;
        let mut sum = 0.0;
        let keep = (1..sp.trail.len()).find(|&i| {
            sum += sp.trail[i - 1].distance(sp.trail[i]);
            sum > need
        });
        if let Some(n) = keep {
            sp.trail.truncate(n + 1);
        }
    }

    /// Each section's own weapon, fired from its mask.
    fn sections(&mut self, d: &SerpentDef) {
        let open = self.phase == Phase::Open;
        for (owner, sense) in SENSES.into_iter().enumerate() {
            if !open && self.serpent.masks[owner] <= 0.0 {
                continue;
            }
            self.serpent.cooldowns[owner] -= DT * if open { 1.25 } else { 1.0 };
            if self.serpent.cooldowns[owner] > 0.0 {
                continue;
            }
            let Some(pos) = self.serpent.segs.iter().find(|s| s.owner == owner && s.face).map(|s| s.pos) else {
                continue;
            };
            self.serpent.cooldowns[owner] = match sense {
                Sense::See => {
                    let start = self.rng.unit() * TAU;
                    for i in 0..d.slag_shots {
                        let a = start + i as f32 * TAU / d.slag_shots as f32;
                        self.enemy_shot(pos + heading_vec(a) * 30.0, a, d.slag_speed, d.slag_damage);
                    }
                    self.events.push(Event::EnemyFired { pos });
                    d.slag_every
                }
                Sense::Hear => {
                    let to = angle_of(self.jet.pos - pos);
                    for i in 0..d.seekers {
                        let heading = to + (i as f32 - (d.seekers - 1) as f32 / 2.0) * 0.8;
                        let vel = heading_vec(heading) * d.seeker_speed;
                        self.seekers.push(Missile { pos, vel, heading, life: d.seeker_life, target: 0 });
                    }
                    self.events.push(Event::SeekerFired { pos });
                    d.seekers_every
                }
                Sense::Speak => {
                    self.forecast(d);
                    d.forecast_every
                }
            };
        }
    }

    /// Strikes everywhere the jet will be if the player changes nothing, a held
    /// turn included. Any change of mind beats it.
    fn forecast(&mut self, d: &SerpentDef) {
        let (mut pos, mut heading) = (self.jet.pos, self.jet.heading);
        let speed = self.jet.vel.length();
        let mut t = 0.0;
        for i in 0..d.forecast_marks {
            let at = d.forecast_first + i as f32 * d.forecast_gap;
            while t < at {
                heading += self.jet.turn_vel * DT;
                pos += heading_vec(heading) * speed * DT;
                t += DT;
            }
            let inside = pos.clamp_length_max(self.defs.finale.arena.radius - 20.0);
            self.mark(inside, d.forecast_radius, at, d.forecast_damage);
        }
        self.events.push(Event::Charging);
    }

    fn deny(&mut self, d: &SerpentDef) {
        let sp = &mut self.serpent;
        if let Some((sense, left)) = sp.denial {
            let holds = sp.masks[SENSES.iter().position(|&s| s == sense).unwrap_or(0)] > 0.0;
            sp.denial = (holds && left > DT).then_some((sense, left - DT));
            if sp.denial.is_none() {
                self.events.push(Event::DenialOver);
            }
            return;
        }
        sp.next_denial -= DT;
        if sp.next_denial <= 0.0 {
            sp.next_denial = d.denial_every;
            let next = (1..=3).map(|k| (sp.last_denied + k) % 3).find(|&i| sp.masks[i] > 0.0);
            if let Some(i) = next {
                sp.last_denied = i;
                sp.denial = Some((SENSES[i], d.denial_time));
                self.events.push(Event::Denied(SENSES[i]));
            }
        }
    }

    pub(super) fn strike_serpent(&mut self, pos: Vec2, reach: f32, damage: f32) -> bool {
        let d = self.defs.clone();
        let d = &d.finale.serpent;
        // Each section takes a blast once, at the best place it touched.
        let mut best = [0.0f32; 3];
        for s in self.serpent.segs.iter().filter(|s| s.pos.distance(pos) < seg_radius(s) + reach) {
            best[s.owner] = best[s.owner].max(if s.face { 1.0 } else { d.body_factor });
        }
        if best == [0.0; 3] {
            return false;
        }
        if self.phase == Phase::Open {
            self.serpent.hull -= damage * best.iter().copied().fold(0.0, f32::max);
            if self.serpent.hull <= 0.0 {
                self.serpent.hull = 0.0;
                self.enter(Phase::Dying, false);
            }
            return true;
        }
        for (owner, share) in best.into_iter().enumerate() {
            let mask = &mut self.serpent.masks[owner];
            if share == 0.0 || *mask <= 0.0 {
                continue;
            }
            *mask -= damage * share;
            if *mask <= 0.0 {
                *mask = 0.0;
                self.break_mask(d, owner);
            }
        }
        if self.serpent.masks == [0.0; 3] {
            self.enter(Phase::Open, false);
        }
        true
    }

    fn break_mask(&mut self, d: &SerpentDef, owner: usize) {
        let sp = &mut self.serpent;
        if let Some(face) = sp.segs.iter().find(|s| s.owner == owner && s.face) {
            self.events.push(Event::MaskBroken { sense: SENSES[owner], pos: face.pos });
        }
        for _ in 0..d.shed {
            if let Some(i) = sp.segs.iter().rposition(|s| s.owner == owner && !s.face) {
                self.events.push(Event::SegmentLost { pos: sp.segs.remove(i).pos });
            }
        }
    }
}
