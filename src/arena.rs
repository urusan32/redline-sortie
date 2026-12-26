//! Draws the final battles: the tower's three places, the serpent, Terra and
//! the run.

use crate::art::{Art, H, W, fade, pal};
use crate::fx::{Fx, Look, Particle};
use crate::hud;
use crate::view::brackets;
use macroquad::prelude::*;
use redline_sortie::{
    finale::{Act, Escape, Event, Finale, Foe, Move, Phase, Place, SENSES, Sense, place::chord},
    world::{JetState, heading_vec},
};
use std::f32::consts::TAU;

/// How far a jet can see once the lights are out.
const TORCH: f32 = 96.0;
const SEGMENTS: usize = 96;

pub struct Arena {
    lead: Vec2,
    /// How far something other than the jet has drawn the camera away.
    pull: Vec2,
    cam: Vec2,
    shake: f32,
    fx: Fx,
    time: f32,
    /// A white-out, fading.
    flash: f32,
    /// How dark it is, 0 to 1.
    dark: f32,
}

fn pie(c: Vec2, r: f32, from: f32, to: f32, colour: Color) {
    let n = 14;
    let rim = |i: i32| c + heading_vec(from + (to - from) * i as f32 / n as f32) * r;
    (0..n).for_each(|i| draw_triangle(c, rim(i), rim(i + 1), colour));
}

/// A filled ring.
fn band(c: Vec2, inner: f32, outer: f32, colour: Color) {
    let rim = |i: usize, r: f32| c + heading_vec(i as f32 * TAU / SEGMENTS as f32) * r;
    for i in 0..SEGMENTS {
        let (a, b, x, y) = (rim(i, inner), rim(i + 1, inner), rim(i, outer), rim(i + 1, outer));
        draw_triangle(a, x, y, colour);
        draw_triangle(a, y, b, colour);
    }
}

/// Part of a filled ring, between two angles.
fn arc(c: Vec2, (inner, outer): (f32, f32), (from, to): (f32, f32), colour: Color) {
    let n = ((to - from) / TAU * 160.0).ceil().max(1.0) as usize;
    let rim = |i: usize, r: f32| c + heading_vec(from + (to - from) * i as f32 / n as f32) * r;
    for i in 0..n {
        let (a, b, x, y) = (rim(i, inner), rim(i + 1, inner), rim(i, outer), rim(i + 1, outer));
        draw_triangle(a, x, y, colour);
        draw_triangle(a, y, b, colour);
    }
}

fn beam(from: Vec2, dir: Vec2, width: f32, colour: Color) {
    let to = from + dir * 2200.0;
    draw_line(from.x, from.y, to.x, to.y, width, colour);
}

impl Arena {
    pub fn new(f: &Finale) -> Self {
        let cam = f.jet.pos;
        Self { lead: Vec2::ZERO, pull: Vec2::ZERO, cam, shake: 0.0, fx: Fx::new(), time: 0.0, flash: 0.0, dark: 0.0 }
    }

    fn jolt(&mut self, by: f32) {
        self.shake = self.shake.max(by);
    }

    fn ring(&mut self, pos: Vec2, size: f32, life: f32) {
        self.fx.push(Particle { pos, vel: Vec2::ZERO, age: 0.0, life, size, look: Look::Ring });
    }

    /// Call once per step, straight after it.
    pub fn update(&mut self, f: &Finale, dt: f32) {
        self.time += dt;
        for e in &f.events {
            match *e {
                Event::Hit { pos } => self.fx.burst(pos, 3, 90.0, 1.0, 0.2, Look::Spark),
                Event::Shrug { pos } => {
                    self.fx.burst(pos, 12, 190.0, 1.0, 0.4, Look::Spark);
                    self.ring(f.terra.pos, 34.0, 0.4);
                }
                Event::Burst { pos, power } => self.fx.explosion(pos, power),
                Event::SeekerBurst { pos } => self.fx.explosion(pos, 0.7),
                Event::PlayerHit { pos, damage } => {
                    self.fx.burst(pos, 5, 110.0, 1.0, 0.3, Look::Spark);
                    self.jolt((1.5 + damage * 0.12).min(8.0));
                }
                Event::PlayerDown { pos } => {
                    self.fx.explosion(pos, 2.4);
                    self.jolt(8.0);
                }
                Event::Respawned => self.lead = Vec2::ZERO,
                Event::Bounced { pos } => {
                    self.fx.burst(pos, 8, 130.0, 1.0, 0.35, Look::Spark);
                    self.ring(pos, 18.0, 0.25);
                    self.jolt(2.0);
                }
                Event::PodDropped { pos } => self.ring(pos, 40.0, 0.6),
                Event::PodTaken { pos } => {
                    self.ring(pos, 30.0, 0.4);
                    self.fx.burst(pos, 10, 120.0, 1.0, 0.4, Look::Spark);
                }
                Event::MarkBurst { pos, radius } => {
                    self.ring(pos, radius * 0.75, 0.4);
                    self.fx.burst(pos, 7, radius * 1.4, radius * 0.24, 0.45, Look::Fire);
                    self.jolt(2.0);
                }
                Event::SegmentLost { pos } => {
                    self.fx.explosion(pos, 2.0);
                    self.jolt(4.0);
                }
                Event::MaskBroken { pos, .. } => {
                    for i in 0..7 {
                        let off = vec2(self.fx.rnd() - 0.5, self.fx.rnd() - 0.5) * 80.0;
                        self.fx.explosion(pos + off, 1.4 + (i % 3) as f32 * 0.5);
                    }
                    self.jolt(9.0);
                }
                Event::Struck { pos } => {
                    // The player's big weapons should look as if they hurt.
                    self.fx.burst(pos, 14, 210.0, 9.0, 0.5, Look::Fire);
                    self.fx.burst(pos, 16, 330.0, 1.0, 0.5, Look::Spark);
                    self.jolt(3.0);
                }
                Event::Phase(Phase::Gate) => self.jolt(8.0),
                Event::Reared { .. } | Event::GaleRose => self.jolt(2.0),
                Event::Lunged { .. } | Event::LanceFired => self.jolt(4.0),
                Event::ClampCut { pos, .. } => {
                    self.fx.explosion(pos, 2.4);
                    self.jolt(5.0);
                }
                Event::Bloomed { pos, radius } => {
                    self.ring(pos, radius * 0.72, 0.5);
                    self.ring(pos, radius * 0.5, 0.6);
                    self.fx.burst(pos, 60, radius * 3.4, 6.0, 0.6, Look::Fire);
                    self.jolt(6.0);
                }
                Event::DebrisBroken { pos } => self.fx.explosion(pos, 1.1),
                Event::Phase(Phase::Escape) => (self.flash, self.shake) = (1.0, 10.0),
                Event::Phase(Phase::Clear) if f.foe == Foe::Terra => (self.flash, self.shake) = (1.6, 12.0),
                _ => {}
            }
        }
        let tick = (self.time / 0.05) as i32 != ((self.time - dt) / 0.05) as i32;
        if tick {
            self.trails(f);
        }
        self.fx.update(dt);
        self.flash = (self.flash - dt * 0.7).max(0.0);
        let dark = if f.denied(Sense::See) { 1.0 } else { 0.0 };
        self.dark += (dark - self.dark) * (dt * 5.0).min(1.0);

        let run = f.phase == Phase::Escape || f.clear_of_blast();
        if !matches!(f.jet.state, JetState::Down { .. }) {
            // Thrown about by the wind, the camera stays with the jet.
            let ahead = if f.tumble > 0.0 { 0.0 } else { 80.0 };
            let lead = f.jet.vel.normalize_or_zero() * ahead;
            self.lead += (lead - self.lead) * (dt * 4.0).min(1.0);
            // Something worth seeing pulls the camera. Nothing can hurt the jet
            // at such times, so it may leave the screen for Terra.
            let (look, leash) = match f.phase {
                Phase::Join => {
                    let gap = |i: usize| f.joining(i).length();
                    let coming = (0..3).find(|&i| (60.0..890.0).contains(&gap(i))).unwrap_or(0);
                    let face = f.serpent.segs.iter().find(|s| s.owner == coming && s.face);
                    let near = face.filter(|_| gap(coming) < 890.0);
                    (near.map(|s| s.pos + f.joining(coming)), vec2(250.0, 110.0))
                }
                Phase::Arrival if f.phase_time < f.defs.finale.terra.arrival - 1.2 => (Some(f.terra.pos), Vec2::MAX),
                Phase::Breach => (Some(f.terra.pos), vec2(250.0, 110.0)),
                _ => (None, Vec2::ZERO),
            };
            let pull = look.map_or(Vec2::ZERO, |p| (p - f.jet.pos - self.lead).clamp(-leash, leash));
            self.pull += (pull - self.pull) * (dt * 2.5).min(1.0);
            self.cam = f.jet.pos + self.lead + self.pull;
            if f.place == Place::Shaft {
                // The whole width of the shaft fits the screen.
                self.cam.x *= 0.25;
                self.cam.y -= 30.0;
            }
            if run {
                self.cam = vec2(f.jet.pos.x + 50.0, f.jet.pos.y * 0.35);
            }
        }
        if f.phase == Phase::Breach {
            self.jolt(1.0 + 3.0 * f.phase_time / f.defs.finale.terra.breach);
        }
        self.shake = (self.shake - dt * 14.0).max(0.0);
    }

    fn trails(&mut self, f: &Finale) {
        let mut puffs = vec![];
        if f.flying() && f.hull_frac() < 0.5 {
            puffs.push((f.jet.pos - heading_vec(f.jet.heading) * 14.0, 4.0, 0.9));
        }
        for (i, s) in f.serpent.segs.iter().enumerate().filter(|_| f.foe == Foe::Serpent) {
            // Bare faces smoke, and the whole body does once it is nearly gone.
            let bare = s.face && f.serpent.masks[s.owner] <= 0.0;
            let dying = f.phase == Phase::Open && f.serpent.hull < f.defs.finale.serpent.body * 0.4 && i % 3 == 0;
            if bare || dying {
                puffs.push((s.pos, 7.0, 1.0));
            }
        }
        // Crucible drips molten metal as it goes.
        if f.foe == Foe::Serpent && matches!(f.phase, Phase::Masks | Phase::Open | Phase::Gate) {
            let hot: Vec<Vec2> = f.serpent.segs.iter().filter(|s| s.owner == 0).step_by(3).map(|s| s.pos).collect();
            hot.into_iter().for_each(|p| self.fx.burst(p, 1, 40.0, 1.0, 0.7, Look::Spark));
        }
        puffs.extend(f.missiles.iter().chain(&f.seekers).map(|m| (m.pos - heading_vec(m.heading) * 8.0, 2.5, 0.5)));
        for (pos, size, life) in puffs {
            self.fx.push(Particle { pos, vel: Vec2::ZERO, age: 0.0, life, size, look: Look::Smoke });
        }
        if let Some(wind) = f.terra.wind(&f.defs.finale.terra) {
            let half = f.defs.finale.terra.gale_width.to_radians() / 2.0;
            for _ in 0..7 {
                let a = wind + (self.fx.rnd() * 2.0 - 1.0) * half;
                let r = 60.0 + self.fx.rnd() * (f.defs.finale.terra.gale_reach - 90.0);
                let pos = f.terra.pos + heading_vec(a) * r;
                let vel = heading_vec(a).perp() * 260.0;
                self.fx.push(Particle { pos, vel, age: 0.0, life: 0.5, size: 1.0, look: Look::Spark });
            }
        }
        if f.phase == Phase::Breach {
            self.fx.burst(f.terra.pos, 4, 260.0, 1.0, 0.8, Look::Spark);
        }
    }

    pub fn draw(&mut self, art: &Art, f: &Finale, ahead: f32) {
        let shake = vec2(self.fx.rnd() - 0.5, self.fx.rnd() - 0.5) * 2.0 * self.shake;
        let drift = if f.flying() { f.jet.vel * ahead } else { Vec2::ZERO };
        let origin = (self.cam + drift - vec2(W, H) / 2.0 + shake).round();
        let run = f.phase == Phase::Escape || f.clear_of_blast();
        clear_background(pal::INK);
        if run {
            self.draw_shaft(art, f, origin);
        } else {
            self.draw_tower(art, f, origin);
        }
        for m in &f.marks {
            let p = (m.pos + m.vel(f) * ahead - origin).round();
            let t = 1.0 - m.fuse / m.total;
            let c = if f.foe == Foe::Terra { pal::YELLOW } else { pal::ORCHID };
            draw_circle(p.x, p.y, m.radius * t, fade(c, 0.25));
            draw_circle_lines(p.x, p.y, m.radius, 2.0, fade(c, 0.5 + 0.5 * t));
        }
        for pod in &f.pods {
            // The last seconds of a pod blink.
            if pod.life > 4.0 || (self.time * 6.0) as i32 % 2 == 0 {
                let p = pod.pos - origin;
                draw_circle_lines(p.x, p.y, 20.0 + 3.0 * (self.time * 4.0).sin(), 2.0, pal::ICE);
                art.sprite("pod", p, 0.0, WHITE, 1.0);
            }
        }
        for b in &f.bombs {
            let t = (b.timer / f.defs.weapons.bomb.fall_time).clamp(0.0, 1.0);
            let p = b.pos + b.vel * ahead - origin;
            art.sprite("bomb", p + vec2(4.0, 6.0) * t, 0.0, fade(BLACK, 0.3), 1.0);
            art.sprite("bomb", p, 0.0, WHITE, 1.0);
        }
        self.fx.draw(origin, false);
        match f.foe {
            Foe::Serpent => self.draw_serpent(art, f, origin),
            Foe::Terra if !run => self.draw_terra(art, f, origin),
            Foe::Terra => {}
        }
        let shadow = vec2(9.0, 13.0);
        if let Some(w) = &f.wing {
            let p = w.pos - origin;
            art.sprite("talon", p + shadow, w.heading, fade(BLACK, 0.3), 1.0);
            let back = p - heading_vec(w.heading) * 24.0;
            draw_line(p.x, p.y, back.x, back.y, 3.0, pal::ORANGE);
            art.sprite("talon", p, w.heading, WHITE, 1.0);
        }
        for (list, name) in [(&f.missiles, "missile"), (&f.seekers, "seeker")] {
            for m in list {
                art.sprite(name, m.pos + m.vel * ahead - origin, m.heading, WHITE, 1.0);
            }
        }
        for b in &f.bullets {
            let p = b.pos + b.vel * ahead - origin;
            if b.cause.is_none() {
                let tail = p - b.vel.normalize() * 7.0;
                draw_line(tail.x, tail.y, p.x, p.y, 2.0, pal::WHITE);
            } else {
                let p = p.round();
                let (rim, core) = if f.foe == Foe::Terra { (pal::LEAF, pal::YELLOW) } else { (pal::RED, pal::YELLOW) };
                draw_circle(p.x, p.y, 5.0, pal::INK);
                draw_circle(p.x, p.y, 4.0, rim);
                draw_circle(p.x, p.y, 2.0, core);
            }
        }
        self.draw_jet(art, f, f.jet.pos + drift - origin, shadow);
        self.fx.draw(origin, true);
        if run {
            self.draw_front(f, origin);
        }
        if self.dark > 0.02 {
            let c = f.jet.pos + drift - origin;
            band(c, TORCH, TORCH + 22.0, fade(BLACK, 0.55 * self.dark));
            band(c, TORCH + 22.0, 900.0, fade(BLACK, 0.96 * self.dark));
        }
        self.draw_sights(art, f, origin, ahead);
        if self.flash > 0.0 {
            draw_rectangle(0.0, 0.0, W, H, fade(pal::WHITE, self.flash.min(1.0)));
        }
    }

    // --- places --------------------------------------------------------------

    fn draw_deck(art: &Art, name: &str, origin: Vec2, shown: impl Fn(Vec2) -> bool) {
        let (x0, y0) = ((origin.x / 64.0).floor(), (origin.y / 64.0).floor());
        for i in 0..=(W / 64.0) as i32 + 1 {
            for k in 0..=(H / 64.0) as i32 + 1 {
                let at = (vec2(x0 + i as f32, y0 + k as f32) + 0.5) * 64.0;
                if shown(at) {
                    art.sprite(name, at - origin, 0.0, WHITE, 1.0);
                }
            }
        }
    }

    fn draw_tower(&self, art: &Art, f: &Finale, origin: Vec2) {
        let climb = &f.defs.finale.climb;
        let (c, r) = f.round();
        if f.place == Place::Crown || (f.place == Place::Shaft && f.gate_open()) {
            self.draw_sky(origin, c.y);
        }
        if f.has_shaft() {
            // From the floor's edge up, or up to the crown.
            let reach = chord(r, climb.half_width);
            let (top, bottom) = match (f.place, f.gate_open()) {
                (Place::Floor, _) => (f32::NEG_INFINITY, -reach),
                (_, true) => (c.y + reach, f.base),
                _ => (f32::NEG_INFINITY, f.base),
            };
            self.draw_climb(art, f, origin, top, bottom);
        }
        if f.has_round() {
            if f.place == Place::Floor {
                self.draw_floor(art, f, origin);
            } else {
                self.draw_crown(art, f, origin);
            }
        }
    }

    /// The round wall, with a way through it at angle `at` if a gate is open.
    fn draw_wall(&self, f: &Finale, origin: Vec2, at: f32, bands: &[(f32, f32, Color)]) {
        let (c, r) = f.round();
        let c = c - origin;
        let half = if f.gate_open() { (f.defs.finale.climb.half_width / r).asin() } else { 0.0 };
        let span = (at + half, at + TAU - half);
        for &(inner, outer, colour) in bands {
            arc(c, (r + inner, r + outer), span, colour);
        }
        for i in 0..72 {
            let a = span.0 + (span.1 - span.0) * (i as f32 + (self.time * 0.6).fract()) / 72.0;
            let p = (c + heading_vec(a) * (r + 5.0)).round();
            draw_rectangle(p.x - 2.0, p.y - 2.0, 4.0, 4.0, pal::ICE);
        }
    }

    fn draw_floor(&self, art: &Art, f: &Finale, origin: Vec2) {
        let r = f.defs.finale.arena.radius;
        Self::draw_deck(art, "deck", origin, |p| p.length() < r + 60.0);
        let c = -origin;
        for ring in [250.0, 480.0, 700.0] {
            band(c, ring, ring + 3.0, fade(pal::STEEL, 0.6));
        }
        if f.platform_down() {
            art.sprite("platform", c + vec2(10.0, 14.0), 0.0, fade(BLACK, 0.4), 1.0);
            art.sprite("platform", c, 0.0, WHITE, 1.0);
        } else {
            // Off its clamps, and starting to rise.
            let up = (f.phase_time / 5.0).min(1.0);
            band(c, 0.0, 150.0, fade(BLACK, 0.5));
            art.sprite("platform", c + vec2(10.0, 14.0) * (1.0 + 3.0 * up), 0.0, fade(BLACK, 0.35), 1.0);
            art.sprite("platform", c, 0.0, WHITE, 1.0 + 0.25 * up);
        }
        for k in &f.clamps {
            let p = k.pos - origin;
            let cut = k.hull <= 0.0;
            if f.foe == Foe::Terra && !cut {
                let hub = c + (k.pos.normalize() * 180.0);
                draw_line(p.x, p.y, hub.x, hub.y, 8.0, pal::INK);
                draw_line(p.x, p.y, hub.x, hub.y, 4.0, pal::STEEL);
            }
            if f.foe == Foe::Terra {
                art.sprite("clamp", p, 0.0, if cut { Color::new(0.35, 0.3, 0.3, 1.0) } else { WHITE }, 1.0);
                if k.lit && !cut {
                    let beat = 0.5 + 0.5 * (self.time * 5.0).sin();
                    draw_circle(p.x, p.y, 6.0, pal::RED);
                    draw_circle_lines(p.x, p.y, 24.0 + 6.0 * beat, 2.0, pal::YELLOW);
                }
            }
        }
        let bands = [(0.0, 10.0, pal::STEEL), (10.0, 34.0, pal::CRAG), (34.0, 1000.0, pal::INK)];
        self.draw_wall(f, origin, -TAU / 4.0, &bands);
        if f.gate_open() {
            self.draw_chevrons(origin, -r + 40.0, f.defs.finale.climb.half_width);
        }
    }

    /// Lights running the way the player should go.
    fn draw_chevrons(&self, origin: Vec2, from: f32, half: f32) {
        for k in 0..5 {
            let y = from - k as f32 * 46.0 - origin.y;
            let on = (self.time * 9.0) as i32 % 5 == k;
            for x in [-half * 0.5, 0.0, half * 0.5] {
                let x = x - origin.x;
                let c = fade(pal::YELLOW, if on { 0.95 } else { 0.35 });
                draw_triangle(vec2(x, y - 14.0), vec2(x - 20.0, y + 8.0), vec2(x, y - 2.0), c);
                draw_triangle(vec2(x, y - 14.0), vec2(x + 20.0, y + 8.0), vec2(x, y - 2.0), c);
            }
        }
    }

    /// The shaft, between two heights.
    fn draw_climb(&self, art: &Art, f: &Finale, origin: Vec2, top: f32, bottom: f32) {
        let half = f.defs.finale.climb.half_width;
        let (left, right) = (-half - origin.x, half - origin.x);
        let (y0, y1) = ((top - origin.y).max(-40.0), (bottom - origin.y).min(H + 40.0));
        if y1 <= y0 {
            return;
        }
        Self::draw_deck(art, "shaft", origin, |p| p.x.abs() < half + 32.0 && p.y > top - 32.0 && p.y < bottom + 32.0);
        // Ribs across it, and the height on the wall beside every fourth.
        const RIB: f32 = 160.0;
        let first = ((origin.y + y0) / RIB).floor() as i32;
        for k in first..=((origin.y + y1) / RIB).ceil() as i32 {
            let y = (k as f32 * RIB - origin.y).round();
            if y < y0 || y > y1 {
                continue;
            }
            draw_rectangle(left, y, half * 2.0, 10.0, fade(pal::INK, 0.75));
            draw_rectangle(left, y, half * 2.0, 2.0, pal::STEEL);
        }
        for (x, w) in [(left - 700.0, 700.0), (right, 700.0)] {
            draw_rectangle(x, y0, w, y1 - y0, pal::INK);
        }
        for (x, side) in [(left, -1.0f32), (right, 1.0)] {
            let put =
                |off: f32, w: f32, c| draw_rectangle(if side < 0.0 { x - off - w } else { x + off }, y0, w, y1 - y0, c);
            put(0.0, 4.0, pal::STEEL);
            put(4.0, 20.0, pal::CRAG);
            put(24.0, 3.0, pal::WINE);
        }
        for k in first..=((origin.y + y1) / RIB).ceil() as i32 {
            let y = (k as f32 * RIB - origin.y).round();
            if y < y0 || y > y1 {
                continue;
            }
            // Lamps, lit in turn on the way up.
            let on = (self.time * 6.0) as i32 + k;
            let c = if on.rem_euclid(4) == 0 { pal::YELLOW } else { pal::RED };
            draw_rectangle(left - 17.0, y - 3.0, 8.0, 14.0, c);
            draw_rectangle(right + 9.0, y - 3.0, 8.0, 14.0, c);
            if k % 4 == 0 {
                let metres = -k * RIB as i32 / 10;
                art.label(&format!("{metres}"), left - 62.0, y, pal::GREY, 1.0);
            }
        }
        if f.place == Place::Shaft && y1 < H + 40.0 {
            self.draw_bottom(art, f, origin);
        }
    }

    /// What is coming up behind: the platform, or doors closing after the serpent.
    fn draw_bottom(&self, art: &Art, f: &Finale, origin: Vec2) {
        let half = f.defs.finale.climb.half_width;
        let (left, y) = (-half - origin.x, (f.base - origin.y).round());
        draw_rectangle(left, y, half * 2.0, 700.0, pal::INK);
        if f.foe == Foe::Terra {
            art.sprite("platform", vec2(-origin.x, y + 186.0), 0.0, WHITE, 1.0);
            let glow = 0.5 + 0.3 * (self.time * 12.0).sin();
            draw_rectangle(left, y, half * 2.0, 4.0, pal::ORANGE);
            draw_rectangle(left, y - 6.0, half * 2.0, 6.0, fade(pal::YELLOW, glow * 0.5));
        } else {
            draw_rectangle(left, y, half * 2.0, 40.0, pal::CRAG);
            draw_rectangle(left, y, half * 2.0, 3.0, pal::SILVER);
            for i in 0..12 {
                let x = left + i as f32 * 40.0;
                let c = if i % 2 == 0 { pal::YELLOW } else { pal::INK };
                draw_triangle(vec2(x, y + 24.0), vec2(x + 40.0, y + 24.0), vec2(x + 20.0, y + 8.0), c);
            }
        }
    }

    /// Open sky, a long way up, drifting by.
    fn draw_sky(&self, origin: Vec2, seed: f32) {
        clear_background(pal::NAVY);
        for i in 0..26 {
            let h = |k: f32| ((i as f32 * 53.3 + k).sin() * 7_919.7).fract().abs();
            // Far below, so it moves less than the tower does.
            let x = (h(1.0) * 1200.0 - origin.x * 0.3 + self.time * 14.0).rem_euclid(1000.0) - 180.0;
            let y = (h(2.0) * 900.0 - (origin.y - seed) * 0.3).rem_euclid(620.0) - 130.0;
            let r = 18.0 + h(3.0) * 34.0;
            for (dx, dy, k) in [(0.0, 0.0, 1.0), (1.0, 0.25, 0.8), (-1.0, 0.3, 0.7), (2.0, 0.4, 0.5)] {
                draw_circle(x + dx * r, y + dy * r, r * k, fade(pal::SKY, 0.32));
            }
        }
    }

    fn draw_crown(&self, art: &Art, f: &Finale, origin: Vec2) {
        let (middle, r) = f.round();
        let c = middle - origin;
        // A broad ring of pale deck round the mouth of the shaft.
        Self::draw_deck(art, "crown", origin, |p| p.distance(middle) < r + 46.0);
        // The corners of the tiles that stick out over the edge.
        if f.place == Place::Crown {
            band(c, r + 34.0, r + 96.0, pal::NAVY);
        }
        for ring in [260.0, 440.0] {
            band(c, ring, ring + 3.0, fade(pal::LOAM, 0.8));
        }
        let mouth = 196.0;
        band(c, mouth, mouth + 14.0, pal::CRAG);
        band(c, mouth, mouth + 3.0, pal::INK);
        band(c, 0.0, mouth, pal::INK);
        if f.foe == Foe::Terra {
            // The platform comes up out of it and away past the camera.
            let up = if f.place == Place::Crown && !matches!(f.phase, Phase::Fight(_)) {
                1.0
            } else if f.place == Place::Crown {
                (f.phase_time / 6.0).min(1.0)
            } else {
                0.0
            };
            let size = 0.8 + 2.4 * up * up;
            if up < 1.0 {
                art.sprite("platform", c + vec2(14.0, 20.0) * up * 5.0, 0.0, fade(BLACK, 0.3 * (1.0 - up)), size);
                art.sprite("platform", c, 0.0, fade(WHITE, 1.0 - up * up), size);
            }
        } else {
            // Shut tight: this one is going nowhere.
            band(c, 0.0, mouth - 4.0, pal::WINE);
            for i in 0..6 {
                let (a, b) = (heading_vec(i as f32 * TAU / 6.0), heading_vec(i as f32 * TAU / 6.0 + 1.4));
                let (p, q) = (c + a * (mouth - 4.0), c + b * 40.0);
                draw_line(p.x, p.y, q.x, q.y, 5.0, pal::INK);
            }
            draw_circle(c.x, c.y, 26.0, pal::INK);
            let beat = 0.5 + 0.5 * (self.time * 5.0).sin();
            draw_circle(c.x, c.y, 18.0, fade(pal::RED, 0.4 + 0.6 * beat));
        }
        self.draw_wall(f, origin, TAU / 4.0, &[(0.0, 10.0, pal::SILVER), (10.0, 34.0, pal::CRAG)]);
        if f.gate_open() {
            let from = middle.y + chord(r, f.defs.finale.climb.half_width) + 200.0;
            self.draw_chevrons(origin, from, f.defs.finale.climb.half_width);
        }
    }

    /// The way out: decking, then a ragged hole, then sky.
    fn draw_shaft(&self, art: &Art, f: &Finale, origin: Vec2) {
        let d = &f.defs.finale.escape;
        clear_background(pal::NAVY);
        for i in 0..60 {
            let h = |k: f32| ((i as f32 * 91.7 + k).sin() * 9_871.3).fract().abs();
            let x = d.outside - 200.0 + h(1.0) * 6000.0 - origin.x;
            let y = (h(2.0) - 0.5) * 900.0 - origin.y;
            if x > -120.0 && x < W + 120.0 {
                let r = 16.0 + h(3.0) * 30.0;
                draw_circle(x, y, r, fade(pal::SKY, 0.30));
                draw_circle(x + r, y + 5.0, r * 0.8, fade(pal::SKY, 0.30));
                draw_circle(x - r, y + 6.0, r * 0.7, fade(pal::SKY, 0.30));
            }
        }
        Self::draw_deck(art, "deck", origin, |p| p.x < d.outside && p.y.abs() < d.half_width + 40.0);
        let mut x = (origin.x / 32.0).floor() * 32.0;
        while x < origin.x + W + 32.0 && x < d.outside + 90.0 {
            let jag = if x > d.outside - 260.0 { ((x * 0.37).sin() * 43.0).abs() } else { 0.0 };
            let half = Escape::half_width(d, x) + jag;
            for side in [-1.0f32, 1.0] {
                let (a, y) = (x - origin.x, half * side - origin.y);
                let (top, tall) = if side < 0.0 { (y - 600.0, 600.0) } else { (y, 600.0) };
                draw_rectangle(a, top, 32.0, tall, pal::INK);
                draw_rectangle(a, if side < 0.0 { y - 12.0 } else { y }, 32.0, 12.0, pal::CRAG);
                draw_rectangle(a, if side < 0.0 { y - 3.0 } else { y }, 32.0, 3.0, pal::STEEL);
                if (x / 32.0) as i32 % 3 == 0 {
                    draw_rectangle(a + 4.0, y - 6.0 * side - 2.0, 8.0, 4.0, pal::RED);
                }
            }
            x += 32.0;
        }
        for b in &f.escape.debris {
            let p = b.pos - origin;
            if p.x > -40.0 && p.x < W + 40.0 {
                let name = ["debris_a", "debris_b"][b.look];
                art.sprite(name, p + vec2(8.0, 11.0), 0.0, fade(BLACK, 0.35), 1.0);
                art.sprite(name, p, 0.0, WHITE, 1.0);
            }
        }
    }

    /// The blast, rolling up from behind.
    fn draw_front(&self, f: &Finale, origin: Vec2) {
        // Past the end it thins out and falls behind.
        let spent = if f.phase == Phase::Clear { f.phase_time } else { 0.0 };
        let x = f.escape.front - origin.x + spent * f.jet_def.max_speed * 0.4;
        let a = (1.0 - spent / 7.0).max(0.0);
        let mut y = 0.0;
        while y < H {
            let wave = 22.0 * (y * 0.045 + self.time * 7.0).sin() + 12.0 * (y * 0.11 - self.time * 11.0).sin();
            for (back, c) in [(0.0, pal::RED), (26.0, pal::ORANGE), (58.0, pal::YELLOW), (96.0, pal::WHITE)] {
                draw_rectangle(-10.0, y, (x + wave - back + 10.0).max(0.0), 6.0, fade(c, a));
            }
            y += 6.0;
        }
    }

    // --- units ---------------------------------------------------------------

    fn draw_serpent(&self, art: &Art, f: &Finale, origin: Vec2) {
        let sp = &f.serpent;
        let names = ["see", "hear", "speak"];
        let place = |i: usize| sp.segs[i].pos + f.joining(sp.segs[i].owner) - origin;
        // Tail first, so each piece overlaps the one behind it.
        for pass in 0..2 {
            for i in (0..sp.segs.len()).rev() {
                let (s, p) = (&sp.segs[i], place(i));
                let name = if !s.face {
                    format!("serpent_body_{}", names[s.owner])
                } else if sp.masks[s.owner] > 0.0 {
                    format!("serpent_{}", names[s.owner])
                } else {
                    format!("serpent_{}_open", names[s.owner])
                };
                if pass == 0 {
                    art.sprite(&name, p + vec2(16.0, 22.0), s.heading, fade(BLACK, 0.3), 1.0);
                    continue;
                }
                if i + 1 < sp.segs.len() {
                    let q = place(i + 1);
                    if p.distance(q) < 90.0 {
                        draw_line(p.x, p.y, q.x, q.y, 14.0, pal::INK);
                        draw_line(p.x, p.y, q.x, q.y, 8.0, [pal::ORANGE, pal::SAND, pal::ICE][s.owner]);
                    }
                }
                art.sprite(&name, p, s.heading, WHITE, 1.0);
                // A mask that is losing its sense's fight glows while it holds it.
                if s.face && f.denied(SENSES[s.owner]) {
                    draw_circle_lines(p.x, p.y, 46.0 + 4.0 * (self.time * 9.0).sin(), 3.0, pal::WHITE);
                }
            }
        }
        if let Move::Rear { time, wait, .. } = sp.state
            && matches!(f.phase, Phase::Masks | Phase::Open)
        {
            let p = sp.head - origin;
            let dir = heading_vec(sp.heading);
            let t = time / wait;
            for k in 0..9 {
                let q = p + dir * (70.0 + k as f32 * 62.0);
                let side = dir.perp() * 16.0;
                let lit = (t * 12.0) as i32 % 9 >= k;
                draw_triangle(q + dir * 16.0, q + side, q - side, fade(pal::RED, if lit { 0.8 } else { 0.25 }));
            }
        }
    }

    fn draw_terra(&self, art: &Art, f: &Finale, origin: Vec2) {
        if matches!(f.phase, Phase::Clamps) {
            return;
        }
        let d = &f.defs.finale.terra;
        let t = &f.terra;
        let p = t.pos - origin + vec2(0.0, (self.time * 1.7).sin() * 3.0);
        let fighting = matches!(f.phase, Phase::Fight(_));
        let mut pose = if (self.time * 1.4) as i32 % 2 == 0 { "terra" } else { "terra_sway" };
        if fighting {
            match t.act {
                Act::Bloom { time } => {
                    pose = "terra_cast";
                    let (r, k) = (d.bloom_radius[t.stage], time / d.bloom_charge);
                    let c = t.bloom - origin;
                    band(c, 0.0, r, fade(pal::LEAF, 0.10 + 0.14 * k));
                    band(c, r - 2.0, r, pal::LEAF);
                    band(c, (r * k - 3.0).max(0.0), r * k, pal::YELLOW);
                }
                Act::Gale { time, angle, dir, .. } => {
                    pose = "terra_sweep";
                    let half = d.gale_width.to_radians() / 2.0;
                    if let Some(w) = t.wind(d) {
                        pie(p, d.gale_reach, w - half, w + half, fade(pal::ICE, 0.22));
                        for k in 1..7 {
                            let r = d.gale_reach * k as f32 / 6.5;
                            let sway = (self.time * 9.0 + k as f32).sin() * 0.07;
                            for i in -3..3 {
                                let at = |i: i32| p + heading_vec(w + sway + i as f32 * half / 3.0) * r;
                                let (a, b) = (at(i), at(i + 1));
                                draw_line(a.x, a.y, b.x, b.y, 2.0, fade(pal::WHITE, 0.55));
                            }
                        }
                    } else {
                        // Where it starts, and which way it will turn.
                        let k = time / d.gale_charge;
                        pie(p, d.gale_reach, angle - half, angle + half, fade(pal::ICE, 0.08 + 0.10 * k));
                        for i in 0..8 {
                            let a = angle + dir * (half + i as f32 * 0.14);
                            let q = p + heading_vec(a) * 150.0;
                            let (fwd, out) = (heading_vec(a).perp() * dir, heading_vec(a));
                            let lit = (k * 16.0) as i32 % 8 >= i;
                            let c = fade(pal::ICE, if lit { 0.9 } else { 0.3 });
                            draw_triangle(q + fwd * 9.0, q + out * 6.0, q - out * 6.0, c);
                        }
                    }
                }
                Act::Lance { time, .. } => {
                    pose = "terra_cast";
                    let (beams, lit) = t.lances(d);
                    for a in beams {
                        let dir = heading_vec(a);
                        if lit {
                            let w = d.lance_width * 2.0 * (1.0 + 0.08 * (self.time * 50.0).sin());
                            beam(p, dir, w, fade(pal::ORANGE, 0.55));
                            beam(p, dir, w * 0.7, pal::YELLOW);
                            beam(p, dir, w * 0.35, pal::WHITE);
                        } else {
                            // Held still, it blinks: the last chance to move.
                            let held = time > d.lance_aim;
                            let on = !held || (self.time * 14.0) as i32 % 2 == 0;
                            beam(p, dir, d.lance_width * 2.0, fade(pal::YELLOW, if on && held { 0.35 } else { 0.10 }));
                            beam(p, dir, 1.0, pal::YELLOW);
                        }
                    }
                }
                Act::Gust { time, .. } => {
                    pose = "terra_sweep";
                    let half = f.defs.finale.climb.half_width;
                    let left = -half - origin.x;
                    for (far, gap) in t.gusts(d) {
                        let (a, b) = (gap - d.gust_gap - origin.x, gap + d.gust_gap - origin.x);
                        let y = t.pos.y + far.max(46.0) - origin.y;
                        // Waiting to go, it shows its gap. Then it falls.
                        let k = if far > 0.0 { 1.0 } else { 0.35 * (time / d.gust_charge).min(1.0) };
                        if far < -d.gust_speed * d.gust_every {
                            continue;
                        }
                        for (x, w) in [(left, a - left), (b, left + half * 2.0 - b)] {
                            draw_rectangle(x, y - 16.0, w, 32.0, fade(pal::ICE, 0.45 * k));
                            draw_rectangle(x, y + 14.0, w, 3.0, fade(pal::WHITE, k));
                        }
                        for x in [a, b] {
                            draw_rectangle(x - 2.0, y - 20.0, 4.0, 40.0, fade(pal::YELLOW, k.max(0.6)));
                        }
                    }
                }
                Act::Stars { .. } => pose = "terra_cast",
                Act::Drift { .. } => {}
            }
        }
        art.sprite(pose, p + vec2(14.0, 26.0), 0.0, fade(BLACK, 0.3), 1.0);
        if f.phase == Phase::Breach {
            let k = f.phase_time / d.breach;
            for i in 0..4 {
                let r = (20.0 + 90.0 * k) * (1.0 + i as f32 * 0.35) * (1.0 + 0.08 * (self.time * 20.0).sin());
                band(p, 0.0, r, fade([pal::WHITE, pal::YELLOW, pal::ORANGE, pal::RED][i], 0.32));
            }
        }
        art.sprite(pose, p, 0.0, WHITE, 1.0);
        // The sun on her belt is where the light comes from.
        let glow = if f.phase == Phase::Breach { 5.0 } else { 2.0 + (self.time * 3.0).sin() };
        draw_circle(p.x, p.y, glow, fade(pal::WHITE, 0.6));
    }

    fn draw_jet(&self, art: &Art, f: &Finale, p: Vec2, shadow: Vec2) {
        let j = &f.jet;
        if !f.flying() {
            return;
        }
        let name = f.jet_def.sprite.as_str();
        art.sprite(name, p + shadow, j.heading, fade(BLACK, 0.3), 1.0);
        let flick = 1.0 + 0.25 * (self.time * 60.0).sin();
        let len = if j.burner { 19.0 } else { 3.0 + 3.0 * j.throttle } * flick;
        let from = p - heading_vec(j.heading) * 13.0;
        if f.tumble <= 0.0 {
            for (part, wide, c) in [
                (1.0, 4.0, if j.burner { pal::ORANGE } else { pal::SKY }),
                (0.6, 2.0, if j.burner { pal::YELLOW } else { pal::ICE }),
            ] {
                let to = from - heading_vec(j.heading) * len * part;
                draw_line(from.x, from.y, to.x, to.y, wide, c);
            }
        }
        if j.shield <= 0.0 || (self.time * 14.0) as i32 % 2 == 0 {
            art.sprite(name, p, j.heading, WHITE, 1.0);
        }
    }

    fn draw_sights(&self, art: &Art, f: &Finale, origin: Vec2, ahead: f32) {
        if !f.flying() || f.tumble > 0.0 {
            return;
        }
        let me = f.jet.pos + f.jet.vel * ahead - origin;
        if f.jet.bombs > 0 && matches!(f.phase, Phase::Masks | Phase::Open | Phase::Fight(_)) {
            let p = (f.bomb_sight() + f.jet.vel * ahead - origin).round();
            for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let (a, b) = (p + d * 3.0, p + d * 8.0);
                draw_line(a.x, a.y, b.x, b.y, 1.0, fade(pal::WHITE, 0.7));
            }
        }
        if let Some(p) = f.exit() {
            hud::pointer(art, me, p - origin, pal::YELLOW);
        }
        if let Some(c) = f.clamps.iter().find(|c| c.lit && c.hull > 0.0 && f.phase == Phase::Clamps) {
            hud::pointer(art, me, c.pos - origin, pal::YELLOW);
        }
        let targets = f.targets();
        let locked = f.lock.and_then(|(id, full)| targets.iter().find(|t| t.0 == id).map(|t| (t.1, full)));
        if let Some((pos, full)) = locked {
            let (p, c) = ((pos - origin).round(), hud::lock_colour(full));
            if !hud::pointer(art, me, p, c) {
                let near = if f.foe == Foe::Terra { 34.0 } else { 52.0 };
                brackets(p, (near + (1.0 - full) * 22.0).round(), c);
            }
        } else if let Some(t) =
            targets.iter().min_by(|a, b| a.1.distance(f.jet.pos).total_cmp(&b.1.distance(f.jet.pos)))
            && !f.denied(Sense::See)
        {
            // Never lose sight of something this large.
            hud::pointer(art, me, t.1 - origin, pal::SILVER);
        }
    }
}
