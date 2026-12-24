//! Draws the world: terrain, units, effects and the two kinds of map.

use crate::art::{Art, H, W, fade, pal};
use crate::hud;
use macroquad::prelude::*;
use redline_sortie::{
    level::{Level, Surface},
    world::{Convoy, Event, JetState, Kind, PadState, World, Wreck, heading_vec, plane_radius},
};
use std::f32::consts::TAU;

struct Particle {
    pos: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    look: Look,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Fire,
    Smoke,
    Spark,
    Ring,
}

struct Scorch {
    pos: Vec2,
    size: f32,
}

/// Everything on screen that the simulation does not care about.
pub struct View {
    /// How far ahead of the jet the camera looks.
    lead: Vec2,
    cam: Vec2,
    shake: f32,
    particles: Vec<Particle>,
    scorches: Vec<Scorch>,
    time: f32,
    seed: u32,
}

impl View {
    pub fn new(w: &World) -> Self {
        Self { lead: Vec2::ZERO, cam: w.jet.pos, shake: 0.0, particles: vec![], scorches: vec![], time: 0.0, seed: 7 }
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }

    fn burst(&mut self, pos: Vec2, n: usize, speed: f32, size: f32, life: f32, look: Look) {
        for _ in 0..n {
            let a = self.rnd() * TAU;
            let v = speed * (0.25 + 0.75 * self.rnd());
            let (life, size) = (life * (0.6 + 0.4 * self.rnd()), size * (0.6 + 0.4 * self.rnd()));
            self.particles.push(Particle { pos, vel: heading_vec(a) * v, age: 0.0, life, size, look });
        }
    }

    fn explosion(&mut self, pos: Vec2, power: f32) {
        let ring = Particle { pos, vel: Vec2::ZERO, age: 0.0, life: 0.3, size: 26.0 * power, look: Look::Ring };
        self.particles.push(ring);
        self.burst(pos, (7.0 * power) as usize, 46.0 * power, 9.0 * power.sqrt(), 0.55, Look::Fire);
        self.burst(pos, (5.0 * power) as usize, 24.0 * power, 10.0 * power.sqrt(), 1.3, Look::Smoke);
        self.burst(pos, (9.0 * power) as usize, 170.0, 1.0, 0.45, Look::Spark);
    }

    fn scorch(&mut self, w: &World, pos: Vec2, size: f32) {
        let wet = |i| w.level.surface(i) == Surface::Water || w.wrecks.get(&i) == Some(&Wreck::Collapsed);
        if w.level.tile_at(pos).is_none_or(wet) {
            return;
        }
        if self.scorches.len() > 400 {
            self.scorches.remove(0);
        }
        self.scorches.push(Scorch { pos, size });
    }

    /// Call once per world step, straight after it.
    pub fn update(&mut self, w: &World, dt: f32) {
        self.time += dt;
        for e in &w.events {
            match *e {
                Event::Hit { pos } => self.burst(pos, 3, 90.0, 1.0, 0.2, Look::Spark),
                Event::PlayerHit { pos, damage } => {
                    self.burst(pos, 5, 110.0, 1.0, 0.3, Look::Spark);
                    self.shake = self.shake.max(1.5 + damage * 0.12);
                }
                Event::MissileHit { pos } => self.explosion(pos, 0.8),
                Event::BombHit { pos } => {
                    self.explosion(pos, 1.7);
                    if pos.distance(w.jet.pos) < 400.0 {
                        self.shake = self.shake.max(2.5);
                    }
                }
                Event::SamFired { pos } => self.burst(pos, 8, 50.0, 6.0, 0.7, Look::Smoke),
                Event::SeekerBurst { pos } => self.explosion(pos, 0.7),
                Event::FlakFired { pos } => self.burst(pos, 4, 60.0, 4.0, 0.4, Look::Smoke),
                Event::Destroyed { kind, pos } => match kind {
                    Kind::Bay | Kind::Mast | Kind::Fuel => {
                        for i in 0..7 {
                            let off = vec2(self.rnd() - 0.5, self.rnd() - 0.5) * 60.0;
                            self.explosion(pos + off, 1.2 + (i % 3) as f32 * 0.4);
                        }
                        self.scorch(w, pos, 42.0);
                        self.shake = self.shake.max(7.0);
                    }
                    Kind::Flak | Kind::Battery | Kind::Gun | Kind::Sam | Kind::Scrap | Kind::Generator => {
                        self.explosion(pos, 1.9);
                        self.scorch(w, pos, 24.0);
                        self.shake = self.shake.max(3.5);
                    }
                    Kind::Mule => {
                        self.explosion(pos, 2.2);
                        self.scorch(w, pos, 18.0);
                        self.shake = self.shake.max(3.0);
                    }
                    Kind::Buggy | Kind::Truck => {
                        self.explosion(pos, 1.3);
                        self.scorch(w, pos, 13.0);
                    }
                    Kind::Dart => self.explosion(pos, 1.2),
                },
                Event::PlayerDown { pos, .. } => {
                    self.explosion(pos, 2.4);
                    self.scorch(w, pos, 20.0);
                    self.shake = 8.0;
                }
                Event::PadLost { pad } => {
                    self.explosion(w.pads[pad].pos, 3.0);
                    self.scorch(w, w.pads[pad].pos, 44.0);
                }
                Event::Respawned => self.lead = Vec2::ZERO,
                Event::Bounced { pos, player } => {
                    self.burst(pos, 8, 130.0, 1.0, 0.35, Look::Spark);
                    self.particles.push(Particle {
                        pos,
                        vel: Vec2::ZERO,
                        age: 0.0,
                        life: 0.25,
                        size: 18.0,
                        look: Look::Ring,
                    });
                    if player {
                        self.shake = self.shake.max(2.0);
                    }
                }
                _ => {}
            }
        }

        // Smoke from damaged jets, exhaust from missiles.
        let tick = (self.time / 0.05) as i32 != ((self.time - dt) / 0.05) as i32;
        if tick {
            let mut puffs = vec![];
            if w.flying() && w.hull_frac() < 0.5 {
                let heavy = if w.hull_frac() < 0.3 { 5.0 } else { 3.0 };
                puffs.push((w.jet.pos - heading_vec(w.jet.heading) * 14.0, heavy, 0.9));
            }
            for p in &w.planes {
                let full = if p.kind == Kind::Mule { w.defs.enemies.mule.hull } else { w.defs.enemies.dart.hull };
                if p.hull < full * 0.6 {
                    puffs.push((p.pos - heading_vec(p.heading) * plane_radius(&w.defs, p.kind), 4.0, 0.8));
                }
            }
            puffs.extend(w.missiles.iter().chain(&w.seekers).map(|m| (m.pos - heading_vec(m.heading) * 8.0, 2.5, 0.5)));
            for (pos, size, life) in puffs {
                self.particles.push(Particle { pos, vel: Vec2::ZERO, age: 0.0, life, size, look: Look::Smoke });
            }
        }
        for p in &mut self.particles {
            p.age += dt;
            p.pos += p.vel * dt;
            p.vel *= 1.0 - 3.0 * dt;
        }
        self.particles.retain(|p| p.age < p.life);

        let lead = if w.jet.vel.length_squared() > 1.0 { w.jet.vel.normalize() * 80.0 } else { Vec2::ZERO };
        if !matches!(w.jet.state, JetState::Down { .. }) {
            // Only the lead eases. A camera that trails the jet makes it feel loose.
            self.lead += (lead - self.lead) * (dt * 4.0).min(1.0);
            self.cam = w.jet.pos + self.lead;
        }
        self.shake = (self.shake - dt * 14.0).max(0.0);
    }

    /// `ahead` is the time since the last step, so motion stays smooth on
    /// displays faster than the simulation.
    pub fn draw(&mut self, art: &Art, w: &World, ahead: f32) {
        let half = vec2(W, H) / 2.0;
        let size = w.level.size();
        let shake = vec2(self.rnd() - 0.5, self.rnd() - 0.5) * 2.0 * self.shake;
        let drift = if w.flying() { w.jet.vel * ahead } else { Vec2::ZERO };
        let origin = ((self.cam + drift).clamp(half, size - half) - half + shake).round();
        let at = |p: Vec2| p - origin;
        let seen = |p: Vec2, r: f32| {
            let s = p - origin;
            s.x > -r && s.y > -r && s.x < W + r && s.y < H + r
        };

        draw_terrain(art, w, origin);
        self.draw_edge(size, origin);
        for s in &self.scorches {
            if seen(s.pos, s.size) {
                let p = at(s.pos).round();
                draw_circle(p.x, p.y, s.size, fade(pal::INK, 0.35));
                draw_circle(p.x + 1.0, p.y, s.size * 0.6, fade(pal::INK, 0.35));
            }
        }

        for p in &w.level.props {
            art.sprite("hangar", at(p.pos), 0.0, WHITE, 1.0);
        }
        for p in &w.pads {
            let name = match (p.state, p.forward) {
                (PadState::Lost, _) => "rubble_pad",
                (PadState::Closed, _) => "pad_closed",
                (_, true) => "pad_forward",
                _ => "pad",
            };
            if p.state == PadState::Closed && w.forward_timer.is_none() {
                continue;
            }
            art.sprite(name, at(p.pos), 0.0, WHITE, 1.0);
            if p.state == PadState::Open {
                let hull = p.hull / w.defs.level.pads.hull;
                if hull < 1.0 {
                    bar(at(p.pos) + vec2(-24.0, 52.0), 48.0, hull, pal::SKY);
                }
                if w.flying() && w.jet.land_timer > 0.0 && p.pos.distance(w.jet.pos) < w.defs.level.pads.radius {
                    let c = at(p.pos);
                    let t = w.jet.land_timer / w.defs.level.timing.land_hold;
                    draw_circle_lines(c.x, c.y, 60.0 - 28.0 * t, 2.0, pal::ICE);
                }
            }
        }
        for s in &w.sites {
            if !seen(s.pos, 40.0) {
                continue;
            }
            let p = at(s.pos);
            match (s.kind, s.alive()) {
                (Kind::Bay, true) => art.sprite("bay", p, 0.0, WHITE, 1.0),
                (Kind::Gun, true) => {
                    art.sprite("gun_base", p, 0.0, WHITE, 1.0);
                    art.sprite("gun_top", p, s.aim, WHITE, 1.0);
                }
                (Kind::Sam, true) => {
                    art.sprite("sam_base", p, 0.0, WHITE, 1.0);
                    art.sprite("sam_top", p, s.aim, WHITE, 1.0);
                }
                (Kind::Fuel, true) => art.sprite("fuel", p, 0.0, WHITE, 1.0),
                (Kind::Scrap, true) => art.sprite("scrap", p, 0.0, WHITE, 1.0),
                (Kind::Generator, true) => art.sprite("generator", p, 0.0, WHITE, 1.0),
                (Kind::Bay, _) => art.sprite("rubble_bay", p, 0.0, WHITE, 1.0),
                (Kind::Mast, true) => {
                    art.sprite("mast", p, 0.0, WHITE, 1.0);
                    let sweep = heading_vec(self.time * 1.6);
                    draw_line(p.x, p.y, p.x + sweep.x * 20.0, p.y + sweep.y * 20.0, 5.0, pal::VIOLET);
                    draw_line(p.x, p.y, p.x + sweep.x * 20.0, p.y + sweep.y * 20.0, 2.0, pal::ORCHID);
                }
                (Kind::Mast, _) => art.sprite("rubble_mast", p, 0.0, WHITE, 1.0),
                (_, true) => {
                    art.sprite("flak_base", p, 0.0, WHITE, 1.0);
                    art.sprite("flak_gun", p, s.aim, WHITE, 1.0);
                }
                // Nothing to stand on: it went into the river with the bridge.
                _ if w.level.tile_at(s.pos).is_some_and(|i| w.wrecks.get(&i) == Some(&Wreck::Collapsed)) => {}
                (Kind::Flak | Kind::Battery, _) => art.sprite("rubble_flak", p, 0.0, WHITE, 1.0),
                _ => art.sprite("rubble_small", p, 0.0, WHITE, 1.0),
            }
            // Only what can outlast a bomb needs a hull bar.
            if s.alive() && s.hull < s.max_hull && s.max_hull > w.defs.weapons.bomb.damage {
                let (wide, below) = if s.kind == Kind::Bay { (48.0, 36.0) } else { (28.0, 24.0) };
                bar(p + vec2(-wide / 2.0, below), wide, s.hull / s.max_hull, pal::RED);
            }
        }
        for v in &w.vehicles {
            let name = if v.kind == Kind::Truck { "truck" } else { "buggy" };
            art.sprite(name, at(v.pos + v.vel * ahead), v.heading, WHITE, 1.0);
        }

        // Falling bombs shrink towards the ground.
        for b in &w.bombs {
            let t = (b.timer / 0.8).clamp(0.0, 1.0);
            let p = at(b.pos + b.vel * ahead);
            art.sprite("bomb", p + vec2(4.0, 6.0) * t, 0.0, fade(BLACK, 0.3), 1.0);
            art.sprite("bomb", p, 0.0, WHITE, 1.0);
        }
        self.draw_particles(origin, false);

        let shadow = vec2(9.0, 13.0);
        for p in &w.planes {
            let name = if p.kind == Kind::Mule { "mule" } else { "dart" };
            let pos = at(p.pos + p.vel * ahead);
            art.sprite(name, pos + shadow, p.heading, fade(BLACK, 0.3), 1.0);
            art.sprite(name, pos, p.heading, WHITE, 1.0);
        }
        for m in &w.missiles {
            art.sprite("missile", at(m.pos + m.vel * ahead), m.heading, WHITE, 1.0);
        }
        for m in &w.seekers {
            art.sprite("seeker", at(m.pos + m.vel * ahead), m.heading, WHITE, 1.0);
        }
        for b in &w.bullets {
            let p = at(b.pos + b.vel * ahead);
            if b.cause.is_none() {
                let tail = p - b.vel.normalize() * 7.0;
                draw_line(tail.x, tail.y, p.x, p.y, 2.0, pal::WHITE);
            } else {
                let p = p.round();
                draw_circle(p.x, p.y, 3.0, pal::RED);
                draw_circle(p.x, p.y, 1.5, pal::YELLOW);
            }
        }
        self.draw_jet(art, w, at(w.jet.pos + w.jet.vel * ahead), shadow);
        self.draw_particles(origin, true);
        self.draw_sights(art, w, origin, ahead);
    }

    fn draw_jet(&self, art: &Art, w: &World, p: Vec2, shadow: Vec2) {
        let j = &w.jet;
        let name = w.def().sprite.as_str();
        match j.state {
            JetState::Down { .. } => {}
            JetState::Landed { .. } => art.sprite(name, p, j.heading, WHITE, 1.0),
            JetState::Flying => {
                art.sprite(name, p + shadow, j.heading, fade(BLACK, 0.3), 1.0);
                let flick = 1.0 + 0.25 * (self.time * 60.0).sin();
                let len = if j.burner { 15.0 } else { 3.0 + 3.0 * j.throttle } * flick;
                let back = -heading_vec(j.heading);
                let from = p + back * 13.0;
                let to = from + back * len;
                draw_line(from.x, from.y, to.x, to.y, 4.0, if j.burner { pal::ORANGE } else { pal::SKY });
                let to = from + back * len * 0.6;
                draw_line(from.x, from.y, to.x, to.y, 2.0, if j.burner { pal::YELLOW } else { pal::ICE });
                // Blink while the respawn shield holds.
                if j.shield <= 0.0 || (self.time * 14.0) as i32 % 2 == 0 {
                    art.sprite(name, p, j.heading, WHITE, 1.0);
                }
            }
        }
    }

    /// The wall round the map: a row of lights running along it.
    fn draw_edge(&self, size: Vec2, origin: Vec2) {
        let (a, b) = (vec2(4.0, 4.0) - origin, size - 4.0 - origin);
        for (p, q) in [(a, vec2(b.x, a.y)), (vec2(b.x, a.y), b), (b, vec2(a.x, b.y)), (vec2(a.x, b.y), a)] {
            draw_line(p.x, p.y, q.x, q.y, 2.0, fade(pal::ICE, 0.35));
            let (dir, len) = ((q - p).normalize(), p.distance(q));
            let mut d = self.time * 40.0 % 48.0;
            while d < len {
                let at = (p + dir * d).round();
                if at.x > -4.0 && at.y > -4.0 && at.x < W + 4.0 && at.y < H + 4.0 {
                    draw_rectangle(at.x - 2.0, at.y - 2.0, 4.0, 4.0, pal::ICE);
                }
                d += 48.0;
            }
        }
    }

    fn draw_sights(&self, art: &Art, w: &World, origin: Vec2, ahead: f32) {
        if !w.flying() {
            return;
        }
        if w.jet.bombs > 0 {
            let sight = w.bomb_sight();
            let blast = w.defs.weapons.bomb.blast;
            let on = w.sites.iter().any(|s| {
                let r = if s.kind == Kind::Bay { w.defs.enemies.bay.radius } else { 0.0 };
                s.alive() && s.pos.distance(sight) < blast + r
            });
            let p = (sight - origin + w.jet.vel * ahead).round();
            let c = if on { pal::YELLOW } else { fade(pal::WHITE, 0.6) };
            for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                draw_line(p.x + d.x * 3.0, p.y + d.y * 3.0, p.x + d.x * 8.0, p.y + d.y * 8.0, 1.0, c);
            }
            if on {
                draw_circle_lines(p.x, p.y, 11.0, 1.0, c);
            }
        }
        if let Some((id, full)) = w.lock
            && let Some(t) = w.planes.iter().find(|p| p.id == id)
        {
            let p = (t.pos + t.vel * ahead - origin).round();
            let r = (plane_radius(&w.defs, t.kind) + 6.0 + (1.0 - full) * 22.0).round();
            let c = hud::lock_colour(full);
            if p.x < 0.0 || p.y < 0.0 || p.x > W || p.y > H {
                // Out of sight: point at it from the edge of the screen.
                let me = w.jet.pos + w.jet.vel * ahead - origin;
                let way = p - me;
                let room = |from: f32, d: f32, low: f32, high: f32| match d {
                    d if d > 0.0 => (high - from).max(0.0) / d,
                    d if d < 0.0 => (low - from).min(0.0) / d,
                    _ => f32::INFINITY,
                };
                let share = room(me.x, way.x, 20.0, W - 20.0).min(room(me.y, way.y, 52.0, H - 60.0));
                let mut tip = me + way * share.clamp(0.0, 1.0);
                let radar = hud::RADAR - hud::RADAR_R - 20.0;
                if tip.x > radar.x && tip.y > radar.y {
                    tip.x = radar.x;
                }
                let (tip, dir) = (tip.round(), way.normalize());
                let (back, side) = (tip - dir * 11.0, dir.perp() * 6.0);
                draw_triangle(tip, back + side, back - side, c);
                let text = tip - dir * 24.0;
                art.centred(&format!("{:.0}", way.length()), text.x, text.y - 4.0, c, 1.0);
                return;
            }
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let (x, y) = (p.x + sx * r, p.y + sy * r);
                draw_line(x, y, x - sx * 6.0, y, 2.0, c);
                draw_line(x, y, x, y - sy * 6.0, 2.0, c);
            }
        }
    }

    fn draw_particles(&self, origin: Vec2, bright: bool) {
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

pub fn bar(at: Vec2, width: f32, full: f32, c: Color) {
    let at = at.round();
    draw_rectangle(at.x - 1.0, at.y - 1.0, width + 2.0, 5.0, pal::INK);
    draw_rectangle(at.x, at.y, (width * full.clamp(0.0, 1.0)).ceil(), 3.0, c);
}

fn draw_terrain(art: &Art, w: &World, origin: Vec2) {
    let level = &w.level;
    let t = level.tile;
    let (x0, y0) = ((origin.x / t).floor() as i32, (origin.y / t).floor() as i32);
    for (top, layer) in [(false, &level.ground), (true, &level.overlay)] {
        for y in y0..=y0 + (H / t) as i32 + 1 {
            for x in x0..=x0 + (W / t) as i32 + 1 {
                if x < 0 || y < 0 || x >= level.width as i32 || y >= level.height as i32 {
                    continue;
                }
                let i = y as usize * level.width + x as usize;
                let Some(id) = layer[i] else { continue };
                if top && w.wrecks.get(&i) == Some(&Wreck::Collapsed) {
                    continue;
                }
                let source = Rect::new((id % 16) as f32 * t, (id / 16) as f32 * t, t, t);
                draw_texture_ex(
                    &art.terrain,
                    x as f32 * t - origin.x,
                    y as f32 * t - origin.y,
                    WHITE,
                    DrawTextureParams { source: Some(source), ..Default::default() },
                );
            }
        }
    }
    for (&i, &wreck) in &w.wrecks {
        let p = level.tile_centre(i) - origin;
        if p.x < -t || p.y < -t || p.x > W + t || p.y > H + t {
            continue;
        }
        let name = match (wreck, level.surface(i)) {
            (Wreck::Collapsed, _) => "bridge_gone",
            (_, Surface::Forest) => "crater_forest",
            (_, Surface::Rock) => "crater_rock",
            (_, Surface::Tarmac) => "crater_tarmac",
            _ => "crater_soil",
        };
        art.sprite(name, p, 0.0, WHITE, 1.0);
    }
}

// --- maps --------------------------------------------------------------------

/// Both maps share this frame, so one can fade into the other.
pub const MAP: Rect = Rect { x: 128.0, y: 24.0, w: 384.0, h: 288.0 };

/// One pixel per tile: the game's own map.
pub fn map_texture(art: &Art, level: &Level) -> Texture2D {
    let sheet = art.terrain.get_texture_data();
    let mean = |id: u32| {
        let (ox, oy) = (id % 16 * 32, id / 16 * 32);
        let mut sum = Vec4::ZERO;
        for (dx, dy) in (0..64).map(|i| (i % 8 * 4 + 2, i / 8 * 4 + 2)) {
            let p = sheet.get_pixel(ox + dx, oy + dy);
            sum += vec4(p.r * p.a, p.g * p.a, p.b * p.a, p.a);
        }
        sum / 64.0
    };
    let mut img = Image::gen_image_color(level.width as u16, level.height as u16, BLACK);
    for i in 0..level.ground.len() {
        let mut c = level.ground[i].map_or(Vec4::ZERO, mean);
        if let Some(o) = level.overlay[i].map(mean)
            && o.w > 0.0
        {
            c = c * (1.0 - o.w) + o;
        }
        img.set_pixel((i % level.width) as u32, (i / level.width) as u32, Color::new(c.x, c.y, c.z, 1.0));
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

fn on_map(level: &Level, p: Vec2) -> Vec2 {
    (vec2(MAP.x, MAP.y) + p / level.size() * vec2(MAP.w, MAP.h)).round()
}

pub fn draw_game_map(level: &Level, tex: &Texture2D, alpha: f32) {
    let size = Some(vec2(MAP.w, MAP.h));
    draw_rectangle(MAP.x - 3.0, MAP.y - 3.0, MAP.w + 6.0, MAP.h + 6.0, fade(pal::INK, alpha));
    draw_texture_ex(tex, MAP.x, MAP.y, fade(WHITE, alpha), DrawTextureParams { dest_size: size, ..Default::default() });
    for w in level.routes["river"].points.windows(2) {
        let (a, b) = (on_map(level, w[0]), on_map(level, w[1]));
        draw_line(a.x, a.y, b.x, b.y, 1.0, fade(pal::ICE, alpha * 0.5));
    }
}

/// Live unit markers, over [`draw_game_map`].
pub fn draw_map_units(art: &Art, w: &World, time: f32) {
    let l = &w.level;
    for &i in w.wrecks.keys() {
        let p = on_map(l, l.tile_centre(i));
        draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, pal::INK);
    }
    let blink = (time * 3.0) as i32 % 2 == 0;
    let dot = |p: Vec2, r: f32, c: Color| {
        let p = on_map(l, p);
        draw_rectangle(p.x - r - 1.0, p.y - r - 1.0, r * 2.0 + 2.0, r * 2.0 + 2.0, pal::INK);
        draw_rectangle(p.x - r, p.y - r, r * 2.0, r * 2.0, c);
    };
    for p in &w.pads {
        match p.state {
            PadState::Open => dot(p.pos, 4.0, pal::SKY),
            PadState::Closed if w.forward_timer.is_some() && blink => dot(p.pos, 4.0, pal::NAVY),
            _ => {}
        }
    }
    for s in w.sites.iter().filter(|s| s.alive()) {
        let c = match s.kind {
            Kind::Bay | Kind::Mast => {
                if blink {
                    pal::ORCHID
                } else {
                    pal::VIOLET
                }
            }
            k if k.anti_air() => pal::RED,
            _ => pal::GREY,
        };
        dot(s.pos, if s.primary() { 4.0 } else { 2.0 }, c);
    }
    for v in &w.vehicles {
        dot(v.pos.min(l.size()), 1.5, if v.kind == Kind::Truck { pal::ORANGE } else { pal::RED });
    }
    for p in &w.planes {
        dot(p.pos.min(l.size()), 1.5, if p.kind == Kind::Mule { pal::ORANGE } else { pal::YELLOW });
    }
    let p = on_map(l, w.jet.pos);
    let n = heading_vec(w.jet.heading) * 7.0;
    draw_line(p.x, p.y, p.x + n.x, p.y + n.y, 2.0, pal::WHITE);
    dot(w.jet.pos, 2.0, pal::WHITE);

    let mark = |done: bool| if done { "[x]" } else { "[ ]" };
    let mut y = MAP.y + 4.0;
    let mut row = |s: String, done: bool| {
        art.label(&s, MAP.x + 6.0, y, if done { pal::GREY } else { pal::WHITE }, 1.0);
        y += 11.0;
    };
    let bays = w.alive_count(Kind::Bay);
    row(format!("{} Launch bays: {bays} left", mark(bays == 0)), bays == 0);
    row(format!("{} Radar mast", mark(!w.mast_up())), !w.mast_up());
    let nests = w.alive_count(Kind::Flak);
    row(format!("{} Flak line: {nests} left", mark(nests == 0)), nests == 0);
    match w.convoy {
        Convoy::Pending => {}
        Convoy::Rolling => row("[ ] Fuel convoy".into(), false),
        Convoy::Destroyed => row("[x] Fuel convoy".into(), true),
        Convoy::Escaped => row("[-] Fuel convoy escaped".into(), true),
    }
}

fn wobble(i: usize, seed: f32) -> Vec2 {
    let h = |k: f32| ((i as f32 * 12.9898 + seed * 78.233 + k).sin() * 43_758.547).fract();
    vec2(h(0.0), h(4.7)) * 1.4
}

/// A pen stroke along world points. `t` is how much of it has been drawn.
fn stroke(level: &Level, pts: &[Vec2], t: f32, width: f32, c: Color, seed: f32) {
    let fine: Vec<Vec2> = pts
        .windows(2)
        .flat_map(|w| {
            let n = (w[0].distance(w[1]) / 90.0).ceil().max(1.0) as usize;
            (0..n).map(|i| w[0].lerp(w[1], i as f32 / n as f32)).collect::<Vec<_>>()
        })
        .chain(pts.last().copied())
        .collect();
    let shown = (fine.len() as f32 * t.clamp(0.0, 1.0)) as usize;
    for i in 1..shown {
        let a = on_map(level, fine[i - 1]) + wobble(i - 1, seed);
        let b = on_map(level, fine[i]) + wobble(i, seed);
        draw_line(a.x, a.y, b.x, b.y, width, c);
    }
}

/// The Elder's map. Ink arrives in the order she remembers it: the river
/// first, then the airbase, then the rest.
pub fn draw_sketch_map(art: &Art, level: &Level, progress: f32, alpha: f32, loss: Option<Vec2>) {
    let ink = fade(pal::LOAM, alpha);
    draw_rectangle(0.0, 0.0, W, H, fade(pal::INK, alpha));
    draw_rectangle(MAP.x - 14.0, MAP.y - 10.0, MAP.w + 28.0, MAP.h + 20.0, fade(pal::SAND, alpha));
    for i in 0..90 {
        let h = |k: f32| ((i as f32 * 91.7 + k).sin() * 9_871.3).fract().abs();
        let (x, y) = (MAP.x - 12.0 + h(1.0) * (MAP.w + 20.0), MAP.y - 8.0 + h(2.0) * (MAP.h + 14.0));
        draw_rectangle(x.round(), y.round(), 1.0 + (h(3.0) * 4.0).round(), 1.0, fade(pal::LOAM, 0.16 * alpha));
    }
    let part = |from: f32, to: f32| ((progress - from) / (to - from)).clamp(0.0, 1.0);

    let river = &level.routes["river"].points;
    for (side, seed) in [(-62.0, 1.0), (62.0, 2.0)] {
        let bank: Vec<Vec2> = river.iter().map(|p| *p + vec2(side, 0.0)).collect();
        stroke(level, &bank, part(0.0, 0.35), 2.0, ink, seed);
    }
    let base = part(0.35, 0.55);
    if base > 0.0 {
        let home: Vec<Vec2> = level.pads.iter().filter(|p| p.name != "forward").map(|p| p.pos).collect();
        for (i, &p) in home.iter().enumerate() {
            let ring: Vec<Vec2> = (0..=12).map(|k| p + heading_vec(k as f32 * TAU / 12.0) * 84.0).collect();
            stroke(level, &ring, base, 2.0, fade(pal::NAVY, alpha), 3.0 + i as f32);
        }
        if base >= 1.0 {
            let p = on_map(level, home[0]);
            art.text("Varn airbase", p.x - 18.0, p.y + 16.0, fade(pal::NAVY, alpha), 1.0);
        }
    }
    let rest = part(0.55, 1.0);
    for name in ["patrol_west", "bridge", "patrol_east", "convoy"] {
        if let Some(r) = level.routes.get(name) {
            stroke(level, &r.points, rest, 1.0, fade(ink, 0.6), 7.0);
        }
    }
    for (i, id) in level.ground.iter().enumerate() {
        // Trees and ridges as pen marks, a few per stand.
        let wood = id.is_some_and(|t| t == 47 || t == 118 || t == 119);
        let ridge = id.is_some_and(|t| t == 79);
        let shown = ((i as f32 * 12.9898).sin() * 43_758.547).fract().abs() < if wood { 0.09 } else { 0.05 };
        if (wood || ridge) && shown && (i as f32 / level.ground.len() as f32) < rest {
            let p = MAP.point() + vec2((i % level.width) as f32, (i / level.width) as f32) * 3.0;
            let h = if wood { 5.0 } else { 3.0 };
            draw_line(p.x, p.y, p.x + 3.0, p.y - h, 1.0, fade(ink, 0.55));
            draw_line(p.x + 3.0, p.y - h, p.x + 6.0, p.y, 1.0, fade(ink, 0.55));
        }
    }
    if rest >= 1.0 {
        let red = fade(pal::RED, alpha);
        for p in level.bays.iter().map(|b| b.pos).chain([level.mast]) {
            let p = on_map(level, p);
            for d in [vec2(5.0, 5.0), vec2(5.0, -5.0)] {
                draw_line(p.x - d.x, p.y - d.y, p.x + d.x, p.y + d.y, 2.0, red);
            }
        }
    }
    if let Some(at) = loss {
        let p = on_map(level, at);
        draw_circle_lines(p.x, p.y, 9.0, 2.0, fade(pal::RED, alpha));
        draw_line(p.x - 5.0, p.y - 5.0, p.x + 5.0, p.y + 5.0, 2.0, fade(pal::RED, alpha));
    }
}
