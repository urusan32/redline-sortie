//! Particles: fire, smoke, sparks and rings. Only for show.

use crate::art::{fade, pal};
use macroquad::prelude::*;
use redline_sortie::world::heading_vec;
use std::f32::consts::TAU;

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    pub look: Look,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Fire,
    Smoke,
    Spark,
    Ring,
}

pub struct Fx {
    particles: Vec<Particle>,
    seed: u32,
}

impl Fx {
    pub fn new() -> Self {
        Self { particles: vec![], seed: 7 }
    }

    pub fn push(&mut self, p: Particle) {
        self.particles.push(p);
    }

    pub fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }

    pub fn burst(&mut self, pos: Vec2, n: usize, speed: f32, size: f32, life: f32, look: Look) {
        for _ in 0..n {
            let a = self.rnd() * TAU;
            let v = speed * (0.25 + 0.75 * self.rnd());
            let (life, size) = (life * (0.6 + 0.4 * self.rnd()), size * (0.6 + 0.4 * self.rnd()));
            self.particles.push(Particle { pos, vel: heading_vec(a) * v, age: 0.0, life, size, look });
        }
    }

    pub fn explosion(&mut self, pos: Vec2, power: f32) {
        let ring = Particle { pos, vel: Vec2::ZERO, age: 0.0, life: 0.3, size: 26.0 * power, look: Look::Ring };
        self.particles.push(ring);
        self.burst(pos, (7.0 * power) as usize, 46.0 * power, 9.0 * power.sqrt(), 0.55, Look::Fire);
        self.burst(pos, (5.0 * power) as usize, 24.0 * power, 10.0 * power.sqrt(), 1.3, Look::Smoke);
        self.burst(pos, (9.0 * power) as usize, 170.0, 1.0, 0.45, Look::Spark);
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.age += dt;
            p.pos += p.vel * dt;
            p.vel *= 1.0 - 3.0 * dt;
        }
        self.particles.retain(|p| p.age < p.life);
    }

    pub fn draw(&self, origin: Vec2, bright: bool) {
        for p in &self.particles {
            if (p.look == Look::Smoke) == bright {
                continue;
            }
            let t = p.age / p.life;
            let at = (p.pos - origin).round();
            match p.look {
                Look::Fire => {
                    // Stepped through the palette, not blended.
                    let c = [pal::WHITE, pal::YELLOW, pal::ORANGE, pal::RED, pal::WINE][(t * 5.0) as usize % 5];
                    draw_circle(at.x, at.y, (p.size * (1.0 - t * 0.6)).round(), c);
                }
                Look::Smoke => {
                    let c = if t < 0.4 { pal::SLATE } else { pal::STEEL };
                    draw_circle(at.x, at.y, (p.size * (0.6 + t * 0.6)).round(), fade(c, 0.6 * (1.0 - t)));
                }
                Look::Spark => {
                    let c = if t < 0.5 { pal::YELLOW } else { pal::ORANGE };
                    draw_rectangle(at.x, at.y, 2.0, 2.0, c);
                }
                Look::Ring => draw_circle_lines(at.x, at.y, p.size * (0.4 + t), 2.0, fade(pal::WHITE, 1.0 - t)),
            }
        }
    }
}
