//! A pilot for the final battles: proves they can be won, and flies the demo.
//! It sees every warning at once, so a person will find them harder.

use super::*;

/// `care` is how often it reacts to a warning, 0 to 1.
pub struct Pilot {
    care: f32,
    extend: f32,
    rng: Rng,
    heed: bool,
    think: f32,
}

impl Pilot {
    pub fn new(care: f32, seed: u32) -> Self {
        Self { care, extend: 0.0, rng: Rng::new(seed ^ 0x5bd1), heed: true, think: 0.0 }
    }

    pub fn fly(&mut self, f: &Finale) -> Input {
        let mut out = Input { throttle: 1.0, ..Default::default() };
        if !f.flying() {
            return out;
        }
        self.think -= DT;
        if self.think <= 0.0 {
            self.think = 1.2;
            self.heed = self.rng.unit() < self.care;
        }
        let j = &f.jet;
        if f.phase == Phase::Escape {
            return self.run(f, out);
        }
        if f.place == Place::Shaft && !f.gate_open() {
            return self.climb(f, out);
        }
        let goal = self.goal(f);
        let away = if self.heed { self.danger(f) } else { None };
        let to = away.or(goal.map(|g| g - j.pos)).unwrap_or_else(|| {
            let off = j.pos - f.round().0;
            -off.perp() - off * 0.3
        });
        let dist = to.length();
        let err = angle_diff(j.heading, angle_of(to));
        self.extend -= DT;
        if away.is_none() && dist < 170.0 && err.abs() > 1.1 && self.extend <= 0.0 {
            self.extend = 1.1;
        }
        if away.is_some() || self.extend <= 0.0 {
            out.turn = (err * 4.0).clamp(-1.0, 1.0);
        }
        out.burner = away.is_some();
        let sight = f.bomb_sight();
        out.fire = self.aimed(f);
        out.missile = f.lock.is_some_and(|l| l.1 >= 1.0) && f.missiles.is_empty();
        out.bomb = f.targets().iter().any(|t| t.1.distance(sight) < 40.0);
        out
    }

    fn aimed(&self, f: &Finale) -> bool {
        let clamps = f.clamps.iter().filter(|c| c.lit && c.hull > 0.0 && f.phase == Phase::Clamps).map(|c| c.pos);
        f.targets().into_iter().map(|t| t.1).chain(clamps).any(|p| {
            let to = p - f.jet.pos;
            to.length() < 390.0 && angle_diff(f.jet.heading, angle_of(to)).abs() < 0.12
        })
    }

    fn goal(&self, f: &Finale) -> Option<Vec2> {
        let j = &f.jet;
        let short = j.missiles < 4 || j.bombs < 3 || f.hull_frac() < 0.6;
        let near = |a: &Vec2, b: &Vec2| a.distance(j.pos).total_cmp(&b.distance(j.pos));
        if short && let Some(p) = f.pods.iter().map(|p| p.pos).min_by(near) {
            return Some(p);
        }
        if f.gate_open() {
            return f.exit();
        }
        if f.phase == Phase::Clamps {
            return f.clamps.iter().find(|c| c.lit && c.hull > 0.0).map(|c| c.pos);
        }
        f.targets().into_iter().map(|t| t.1).min_by(near)
    }

    /// Which way to go, if staying would hurt.
    fn danger(&self, f: &Finale) -> Option<Vec2> {
        let (j, d) = (&f.jet, &f.defs.finale);
        for m in f.marks.iter().filter(|m| m.fuse < 1.0) {
            let then = j.pos + j.vel * m.fuse;
            if then.distance(m.pos) < m.radius + 14.0 {
                let side = j.vel.perp() * if (m.pos - j.pos).dot(j.vel.perp()) > 0.0 { -1.0 } else { 1.0 };
                return Some(side);
            }
        }
        if let Phase::Fight(stage) = f.phase {
            let to = j.pos - f.terra.pos;
            match f.terra.act {
                Act::Bloom { .. } if to.length() < d.terra.bloom_radius[stage] + 50.0 => return Some(to),
                Act::Lance { time, .. } if time > d.terra.lance_aim => {
                    for a in f.terra.lances(&d.terra).0 {
                        let (dir, off) = (heading_vec(a), to.perp_dot(heading_vec(a)));
                        if to.dot(dir) > 0.0 && off.abs() < d.terra.lance_width + 40.0 {
                            return Some(-dir.perp() * off.signum() * 1.0 + dir * 0.2);
                        }
                    }
                }
                Act::Gale { time, dir, .. } if to.length() < d.terra.gale_reach + 30.0 && time > 0.5 => {
                    // Outrun it if it is close to the edge of its reach, else circle ahead of it.
                    return Some(if to.length() > 360.0 { to } else { to.perp() * dir + to * 0.5 });
                }
                _ => {}
            }
        } else {
            let s = &f.serpent;
            if let Move::Rear { .. } | Move::Lunge { .. } = s.state {
                let (to, dir) = (j.pos - s.head, heading_vec(s.heading));
                let off = to.perp_dot(dir);
                if to.dot(dir) > 0.0 && off.abs() < 110.0 {
                    return Some(-dir.perp() * off.signum());
                }
            }
        }
        None
    }

    /// Flies up the shaft, only ever moving from side to side: what a person
    /// should be able to do there. Never more than 65 degrees from straight up.
    fn climb(&self, f: &Finale, mut out: Input) -> Input {
        let (j, half) = (&f.jet, f.defs.finale.climb.half_width - 26.0);
        let near = |a: &Vec2, b: &Vec2| (a.x - j.pos.x).abs().total_cmp(&(b.x - j.pos.x).abs());
        let above = |p: &Vec2| p.y < j.pos.y - 20.0;
        let short = j.missiles < 4 || j.bombs < 3 || f.hull_frac() < 0.6;
        let pod = f.pods.iter().map(|p| p.pos).filter(above).min_by(near).filter(|_| short);
        let target = f.targets().into_iter().map(|t| t.1).filter(above).min_by(near);
        let want = pod.or(target).map_or(0.0, |p| p.x);
        let cost = |x: f32| {
            let hazard = if self.heed { self.hazard(f, x) } else { 0.0 };
            hazard * 1000.0 + (x - want).abs() + (x - j.pos.x).abs() * 0.4
        };
        let x =
            (-14..=14).map(|i| i as f32 / 14.0 * half).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(j.pos.x);
        let lean = ((x - j.pos.x) / 70.0).clamp(-1.0, 1.0) * f32::to_radians(65.0);
        out.turn = (angle_diff(j.heading, lean - PI / 2.0) * 4.0).clamp(-1.0, 1.0);
        let calm = !self.heed || self.hazard(f, j.pos.x) <= 0.0;
        let sight = f.bomb_sight();
        out.bomb = f.targets().iter().any(|t| t.1.distance(sight) < 60.0);
        out.burner = !calm || (f.foe == Foe::Terra && j.bombs > 0 && f.boost > if j.burner { 0.0 } else { 0.7 });
        out.fire = self.aimed(f);
        out.missile = f.lock.is_some_and(|l| l.1 >= 1.0) && f.missiles.is_empty();
        out
    }

    /// How bad it would be to be this far across the shaft.
    fn hazard(&self, f: &Finale, x: f32) -> f32 {
        let (j, d, t) = (&f.jet, &f.defs.finale.terra, &f.terra);
        let mut sum = 0.0;
        // Falling light: whatever is next to land.
        let level = |m: &&Mark| (m.pos.y + (m.vel(f).y + f.rise) * m.fuse - j.pos.y).abs() < m.radius + 20.0;
        let next = f.marks.iter().filter(level).map(|m| m.fuse).fold(f32::INFINITY, f32::min);
        for m in f.marks.iter().filter(level).filter(|m| m.fuse < next + 0.2) {
            sum += ((m.radius + 8.0 - (m.pos.x - x).abs()) / m.radius).max(0.0);
        }
        for b in f.bullets.iter().filter(|b| b.cause.is_some() && b.pos.y < j.pos.y) {
            let time = (j.pos.y - b.pos.y) / (b.vel.y + f.rise).max(1.0);
            if time < 0.6 {
                sum += (1.0 - (b.pos.x + b.vel.x * time - x).abs() / 24.0).max(0.0);
            }
        }
        if f.foe == Foe::Serpent {
            let s = &f.serpent;
            let dir = heading_vec(s.heading);
            if matches!(s.state, Move::Rear { .. } | Move::Lunge { .. }) && dir.y > 0.1 && s.head.y < j.pos.y {
                let at = s.head.x + dir.x / dir.y * (j.pos.y - s.head.y);
                sum += (1.0 - (at - x).abs() / 90.0).max(0.0);
            }
            return sum;
        }
        let down = j.pos.y - t.pos.y;
        match t.act {
            Act::Bloom { .. } => sum += (1.0 - (x - t.bloom.x).abs() / (d.bloom_radius[t.stage] + 20.0)).max(0.0) * 2.0,
            Act::Lance { time, .. } if time > d.lance_aim => {
                for a in t.lances(d).0.into_iter().filter(|a| a.sin() > 0.1) {
                    let at = t.pos.x + down * a.cos() / a.sin();
                    sum += (1.0 - (at - x).abs() / (d.lance_width / a.sin() + 24.0)).max(0.0) * 3.0;
                }
            }
            Act::Gust { .. } => {
                if let Some((_, gap)) = t.gusts(d).into_iter().find(|g| g.0 < down + 16.0) {
                    sum += ((x - gap).abs() - d.gust_gap * 0.7).max(0.0) / d.gust_gap;
                }
            }
            _ => {}
        }
        sum
    }

    /// Keeps to the clearest line down the shaft.
    fn run(&self, f: &Finale, mut out: Input) -> Input {
        let j = &f.jet;
        let half = Escape::half_width(&f.defs.finale.escape, j.pos.x) - 34.0;
        let ahead: Vec<Vec2> =
            f.escape.debris.iter().map(|b| b.pos).filter(|p| p.x > j.pos.x - 10.0 && p.x < j.pos.x + 330.0).collect();
        let cost = |y: f32| {
            let near = ahead.iter().map(|p| (52.0 - (p.y - y).abs()).max(0.0) / (p.x - j.pos.x + 60.0)).sum::<f32>();
            near * 60.0 + (y - j.pos.y).abs() * 0.02
        };
        let y = (-7..=7).map(|i| i as f32 / 7.0 * half).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(0.0);
        let err = angle_diff(j.heading, angle_of(vec2(150.0, y - j.pos.y)));
        out.turn = (err * 4.0).clamp(-1.0, 1.0);
        out.burner = true;
        out.fire = ahead.iter().any(|p| (p.y - j.pos.y).abs() < 30.0);
        out
    }
}
