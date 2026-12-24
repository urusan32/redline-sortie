//! A plain but competent pilot. It proves the level can be finished, and
//! flies the game for `--demo` captures.

use crate::world::{Input, JetState, Kind, World, angle_diff, angle_of};
use glam::{Vec2, vec2};

#[derive(Default)]
pub struct Autopilot {
    /// Flying clear of a target to line up another pass.
    extend: f32,
    resupplying: bool,
    /// Leaves the primary targets alone until this mission time, so the later
    /// beats (convoy, bombers, full Dart pressure) get their turn.
    patience: f32,
    /// And then takes at most one primary target in this many seconds.
    pace: f32,
}

impl Autopilot {
    pub fn new(patience: f32) -> Self {
        Self { patience, ..Default::default() }
    }

    /// Works through the primary targets at something like a person's speed.
    pub fn steady(patience: f32, pace: f32) -> Self {
        Self { patience, pace, ..Default::default() }
    }

    pub fn fly(&mut self, w: &World) -> Input {
        let mut out = Input::default();
        let j = &w.jet;
        match j.state {
            JetState::Down { .. } => {
                self.resupplying = false;
                return out;
            }
            JetState::Landed { pad } => {
                self.resupplying = false;
                let next = self.target(w).unwrap_or(w.level.size() / 2.0);
                let err = angle_diff(j.heading, angle_of(next - w.pads[pad].pos));
                out.turn = (err * 3.0).clamp(-1.0, 1.0);
                let d = w.def();
                let full = j.fuel >= d.fuel && j.hull >= d.hull && j.bombs == d.bombs;
                out.throttle = if full && err.abs() < 0.2 { 1.0 } else { 0.0 };
                return out;
            }
            JetState::Flying => {}
        }

        let pad = w.nearest_pad(j.pos);
        let home = pad.map(|i| w.pads[i].pos);
        let reach = home.map_or(0.0, |h| h.distance(j.pos) / w.def().cruise);
        if j.fuel < reach * 1.25 + 14.0 || w.hull_frac() < 0.35 || j.bombs == 0 || w.primaries_down {
            self.resupplying = true;
        }
        if let (true, Some(home)) = (self.resupplying, home) {
            self.steer(w, home, &mut out);
            let dist = home.distance(j.pos);
            out.throttle = if dist < 330.0 { -1.0 } else { 1.0 };
            self.shoot(w, &mut out);
            return out;
        }

        let Some(goal) = self.target(w) else { return out };
        let dist = goal.distance(j.pos);
        let err = angle_diff(j.heading, angle_of(goal - j.pos)).abs();
        self.extend = (self.extend - crate::world::DT).max(0.0);
        if dist < 170.0 && err > 1.0 && self.extend <= 0.0 {
            self.extend = 1.3;
        }
        if self.extend <= 0.0 {
            self.steer(w, goal, &mut out);
        }
        out.throttle = if j.throttle < 1.1 { 1.0 } else { 0.0 };
        let ground = w.sites.iter().any(|s| s.alive() && s.pos == goal);
        out.bomb = ground && w.bomb_sight().distance(goal) < 36.0;
        self.shoot(w, &mut out);
        out
    }

    fn target(&self, w: &World) -> Option<Vec2> {
        let at = w.jet.pos;
        // Bombers closing on a pad come first, then whatever is on our tail.
        let mule = w
            .planes
            .iter()
            .filter(|p| p.kind == Kind::Mule && p.target_pad.is_some())
            .min_by(|a, b| a.pos.distance(at).total_cmp(&b.pos.distance(at)));
        if let Some(m) = mule
            && w.jet.rounds > 60
        {
            return Some(m.pos + m.vel * 0.3);
        }
        if let Some(p) = w.planes.iter().find(|p| p.kind == Kind::Dart && p.pos.distance(at) < 300.0)
            && w.jet.rounds > 60
            && w.jet.bombs < 3
        {
            return Some(p.pos + p.vel * 0.3);
        }
        let nearest = |kind: Kind| {
            w.sites
                .iter()
                .filter(|s| s.kind == kind && s.alive())
                .min_by(|a, b| a.pos.distance(at).total_cmp(&b.pos.distance(at)))
                .map(|s| s.pos)
        };
        let flak = nearest(Kind::Flak);
        let done = w.sites.iter().filter(|s| s.primary() && !s.alive()).count();
        if flak.is_some() || w.clock >= self.patience + self.pace * done as f32 {
            let near = |p: &Vec2| p.distance(at);
            let primary = [nearest(Kind::Mast), nearest(Kind::Bay)].into_iter().flatten();
            return flak.or(primary.min_by(|a, b| near(a).total_cmp(&near(b))));
        }
        // Waiting: trucks, then Darts, then a slow lap over the west bank.
        let truck = w.vehicles.iter().find(|v| v.kind == Kind::Truck && v.along > 0.0).map(|v| v.pos);
        let dart = w.planes.iter().find(|p| p.kind == Kind::Dart).map(|p| p.pos + p.vel * 0.3);
        let a = w.clock * 0.25;
        truck.or(dart).or(Some(vec2(1500.0 + 500.0 * a.cos(), 1700.0 + 500.0 * a.sin())))
    }

    fn steer(&self, w: &World, to: Vec2, out: &mut Input) {
        let err = angle_diff(w.jet.heading, angle_of(to - w.jet.pos));
        out.turn = (err * 4.0).clamp(-1.0, 1.0);
    }

    fn shoot(&self, w: &World, out: &mut Input) {
        let j = &w.jet;
        let trucks = w
            .vehicles
            .iter()
            .filter(|v| v.kind == Kind::Truck)
            .any(|v| v.pos.distance(j.pos) < 330.0 && angle_diff(j.heading, angle_of(v.pos - j.pos)).abs() < 0.06);
        out.fire = trucks
            || w.planes.iter().any(|p| {
                let lead = p.pos + p.vel * (p.pos.distance(j.pos) / w.defs.weapons.cannon.speed);
                lead.distance(j.pos) < 330.0 && angle_diff(j.heading, angle_of(lead - j.pos)).abs() < 0.12
            });
        out.missile = w.lock.is_some_and(|(_, full)| full >= 1.0) && w.missiles.is_empty();
    }
}
