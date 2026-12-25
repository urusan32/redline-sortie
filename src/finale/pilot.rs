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
        let goal = self.goal(f);
        let away = if self.heed { self.danger(f) } else { None };
        let to = away.or(goal.map(|g| g - j.pos)).unwrap_or(-j.pos.perp() - j.pos * 0.3);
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
