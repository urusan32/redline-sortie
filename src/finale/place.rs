//! Where the final battles are fought: the floor of the tower, the shaft above
//! it, and the crown at the top. North is up, in both senses.

use super::*;
use crate::data::ClimbDef;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The round arena at the foot of the tower.
    Floor,
    /// A corridor with no top. Its bottom end rises, so the only way is up.
    Shaft,
    /// A smaller round arena, open to the sky.
    Crown,
}

/// How far the way in or out of a round place is from its middle.
pub fn chord(radius: f32, half: f32) -> f32 {
    (radius * radius - half * half).sqrt()
}

impl Finale {
    /// The middle and radius of the round place in use. While a gate is open,
    /// this is the round place at its end of the shaft.
    pub fn round(&self) -> (Vec2, f32) {
        let f = &self.defs.finale;
        match self.place {
            Place::Floor => (Vec2::ZERO, f.arena.radius),
            _ => (vec2(0.0, self.crown), f.climb.crown_radius),
        }
    }

    /// A way out is open, and the enemy has taken it.
    pub fn gate_open(&self) -> bool {
        self.phase == Phase::Gate
    }

    /// Whether the shaft, and a round place, are there to be flown in.
    pub fn has_shaft(&self) -> bool {
        self.place == Place::Shaft || self.gate_open()
    }

    pub fn has_round(&self) -> bool {
        self.place != Place::Shaft || self.gate_open()
    }

    /// Where the player should head for while a gate is open.
    pub fn exit(&self) -> Option<Vec2> {
        let r = self.defs.finale.arena.radius;
        self.gate_open().then(|| if self.place == Place::Floor { vec2(0.0, -r - 260.0) } else { self.round().0 })
    }

    /// The shortest way back inside for something `margin` from the wall, or
    /// `None` if it is inside already.
    pub fn outside(&self, p: Vec2, margin: f32) -> Option<Vec2> {
        let mut back: Option<Vec2> = None;
        if self.has_round() {
            let (c, r) = self.round();
            let (off, edge) = (p - c, r - margin);
            if off.length() <= edge {
                return None;
            }
            back = Some(off.normalize_or_zero() * edge - off);
        }
        if self.has_shaft() {
            let half = self.defs.finale.climb.half_width - margin;
            let bottom = if self.place == Place::Shaft { self.base - margin } else { 0.0 };
            let way = vec2(p.x.clamp(-half, half), p.y.min(bottom)) - p;
            // The shaft leaves the floor by its top, and enters the crown by its bottom.
            let along = !self.gate_open() || if self.place == Place::Floor { p.y < 0.0 } else { p.y > self.crown };
            if along {
                if way == Vec2::ZERO {
                    return None;
                }
                back = back.filter(|b| b.length() < way.length()).or(Some(way));
            }
        }
        back
    }

    pub(super) fn inside(&self, p: Vec2, margin: f32) -> Vec2 {
        p + self.outside(p, margin).unwrap_or(Vec2::ZERO)
    }

    /// Where a fresh jet starts, and an enemy to meet it.
    pub(super) fn starts(&self) -> (Vec2, Vec2) {
        if self.place == Place::Shaft {
            return (vec2(0.0, self.base - 170.0), vec2(0.0, self.base - 560.0));
        }
        let (c, r) = self.round();
        (c + vec2(0.0, r * 0.6), c + vec2(0.0, -r * 0.3))
    }

    /// In the shaft everything is carried up at the jet's own pace, so the fight
    /// stays ahead of it and there is never a reason to turn round.
    pub(super) fn lift(&self) -> Vec2 {
        if self.place == Place::Shaft { vec2(0.0, -self.rise) } else { Vec2::ZERO }
    }

    /// Opens the way on. The enemy goes first.
    pub(super) fn open_gate(&mut self) {
        if self.place == Place::Shaft {
            let d = &self.defs.finale.climb;
            self.crown = self.jet.pos.y - d.crown_gap - d.crown_radius;
        }
        self.enter(Phase::Gate, false);
    }

    /// Follows the jet through a gate, and says once it has arrived.
    pub(super) fn step_gate(&mut self) -> bool {
        let (at, d) = (self.jet.pos, &self.defs.finale);
        let (c, r) = self.round();
        let through = match self.place {
            Place::Floor => at.y < -d.arena.radius - 200.0,
            _ => at.distance(c) < r - 110.0,
        };
        if !through || !self.flying() {
            return false;
        }
        if self.place == Place::Floor {
            self.place = Place::Shaft;
            self.base = at.y + 250.0;
            self.rise = self.pace();
        } else {
            self.place = Place::Crown;
        }
        self.pods.retain(|p| p.pos.distance(at) < 500.0);
        true
    }

    /// How fast the jet is climbing. Only the afterburner outruns this.
    fn pace(&self) -> f32 {
        (-self.jet.vel.y).clamp(self.defs.finale.climb.rate, self.jet_def.max_speed)
    }

    pub(super) fn step_climb(&mut self, d: &ClimbDef) {
        if self.place != Place::Shaft || !self.flying() {
            return;
        }
        self.rise += (self.pace() - self.rise) * (5.0 * DT).min(1.0);
        // It rises steadily, and keeps up with a jet that is quicker.
        let mut to = (self.base - d.rate * DT).min(self.jet.pos.y + d.leash);
        if self.gate_open() {
            to = to.max(self.crown + chord(d.crown_radius, d.half_width));
        }
        self.base = self.base.min(to);
    }
}
