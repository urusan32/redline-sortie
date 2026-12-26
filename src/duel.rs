//! Runs a final battle: the simulation, its voices, its sounds and its HUD.

use crate::arena::Arena;
use crate::art::{Art, H, W, fade, pal};
use crate::audio::{Audio, Loop};
use crate::hud;
use crate::input::Controls;
use macroquad::prelude::*;
use redline_sortie::{
    data::{Defs, JetKind, Voice},
    finale::{Act, Event, Finale, Foe, Phase, Place, Sense, place::chord, talk::Talk},
    world::{DT, Input, JetState, heading_vec},
};
use std::sync::Arc;

pub struct Duel {
    pub fight: Finale,
    talk: Talk,
    arena: Arena,
    time: f32,
    owed: f32,
    latched: Input,
    speaking: Option<&'static str>,
    alert: f32,
    whine: bool,
    pods_taken: u32,
    bombed: bool,
    /// The health bars, a moment behind, so each hit shows as a piece taken off.
    recent: [f32; 3],
}

impl Duel {
    pub fn new(defs: &Arc<Defs>, foe: Foe, kind: JetKind, seed: u32) -> Self {
        let fight = Finale::new(defs.clone(), kind, foe, seed);
        let mut talk = Talk::new(defs.script.clone());
        // The opening phase is announced before the first step.
        talk.update(&fight);
        Self {
            arena: Arena::new(&fight),
            fight,
            talk,
            time: 0.0,
            owed: 0.0,
            latched: Input::default(),
            speaking: None,
            alert: 0.0,
            whine: false,
            pods_taken: 0,
            bombed: false,
            recent: [1.0; 3],
        }
    }

    /// Won, and everyone has finished talking.
    pub fn over(&self) -> bool {
        self.fight.phase == Phase::Clear && self.fight.phase_time > 5.0 && self.talk.silent()
    }

    pub fn update(&mut self, c: &Controls, dt: f32, audio: &mut Audio) {
        self.time += dt;
        self.latched.missile |= c.flight.missile;
        self.latched.bomb |= c.flight.bomb;
        self.owed = (self.owed + dt).min(0.1);
        while self.owed >= DT {
            self.owed -= DT;
            let Input { missile, bomb, .. } = self.latched;
            let input = Input { missile, bomb, ..c.flight };
            self.latched = Input::default();
            self.fight.step(input);
            self.talk.update(&self.fight);
            self.arena.update(&self.fight, DT);
            for i in 0..self.fight.events.len() {
                self.sound(self.fight.events[i], audio);
            }
        }
        let health = self.health();
        for (shown, now) in self.recent.iter_mut().zip(health) {
            *shown = (*shown - dt * 0.28).max(now);
        }
        self.mix(dt, audio);
    }

    /// What is left of the enemy, bar by bar.
    fn health(&self) -> [f32; 3] {
        let (f, d) = (&self.fight, &self.fight.defs.finale);
        match f.phase {
            Phase::Masks => f.serpent.masks.map(|m| m / d.serpent.mask),
            Phase::Open => [f.serpent.hull / d.serpent.body, 0.0, 0.0],
            Phase::Fight(stage) => std::array::from_fn(|i| match i {
                i if i + stage > 2 => 0.0,
                i if i + stage == 2 => f.terra.hull / d.terra.hull[stage],
                _ => 1.0,
            }),
            // Full again by the time the next bars are shown.
            _ => self.recent.map(|r| r.max(0.0)),
        }
    }

    fn sound(&mut self, e: Event, audio: &mut Audio) {
        let ear = self.fight.jet.pos;
        let vary = 0.94 + 0.12 * (self.time * 7.3).fract();
        match e {
            Event::CannonFired => audio.play_with("cannon", 0.0, 0.0, vary),
            Event::MissileFired => audio.play("missile"),
            Event::BombDropped => self.bombed = true,
            Event::LockAcquired => audio.play("lock_chirp"),
            Event::EmptyClick => audio.play("click"),
            Event::Burst { pos, power } if power > 1.0 => audio.play_at("bomb", pos, ear, vary),
            Event::Burst { pos, .. } => audio.play_at("explosion", pos, ear, 1.2),
            Event::Hit { pos } => audio.play_at("hit", pos, ear, 1.5 * vary),
            Event::Shrug { pos } => audio.play_at("refill", pos, ear, 0.6),
            Event::PlayerHit { .. } => audio.play_with("hit", 5.0, 0.0, 0.8),
            Event::PlayerDown { .. } => audio.play_with("explosion", 4.0, 0.0, 0.7),
            Event::Respawned => audio.play("takeoff"),
            Event::Bounced { .. } => audio.play_with("landed", 0.0, 0.0, 1.5),
            Event::PodDropped { pos } => audio.play_at("radio_open", pos, ear, 0.8),
            Event::PodTaken { .. } => {
                self.pods_taken += 1;
                audio.play("pod");
            }
            Event::EnemyFired { pos } => audio.play_at("flak", pos, ear, 1.3 * vary),
            Event::SeekerFired { pos } => audio.play_at("missile", pos, ear, 0.7),
            Event::SeekerBurst { pos } => audio.play_at("explosion", pos, ear, 1.4),
            Event::MarkBurst { pos, .. } => audio.play_at("explosion", pos, ear, 0.8),
            Event::Reared { .. } | Event::Coiled | Event::Raked => {
                audio.play("roar");
                audio.duck(1.2);
            }
            Event::Lunged { .. } => audio.play_with("roar", 2.0, 0.0, 1.5),
            Event::Denied(_) => {
                audio.play("denied");
                audio.duck(1.0);
            }
            Event::DenialOver => audio.play("resupplied"),
            Event::MaskBroken { .. } => {
                audio.play("site_destroyed");
                audio.duck(1.5);
            }
            Event::SegmentLost { pos } => audio.play_at("explosion", pos, ear, 0.6),
            Event::ClampLit => audio.play("lock_chirp"),
            Event::ClampCut { .. } => audio.play("site_destroyed"),
            Event::Charging => audio.play("charge"),
            Event::LanceFired => audio.play("beam"),
            Event::Bloomed { .. } => audio.play("bloom"),
            Event::GaleRose => audio.play("gale"),
            Event::Caught => audio.play_with("gale", 2.0, 0.0, 1.6),
            Event::DebrisBroken { pos } => audio.play_at("explosion", pos, ear, 1.3),
            // Bombing works differently in the shaft, so its hint shows again.
            Event::Phase(Phase::Fight(1)) => self.bombed = false,
            Event::Phase(Phase::Gate) => audio.play("site_destroyed"),
            Event::Phase(Phase::Escape) => audio.play("antimatter"),
            Event::Phase(Phase::Clear) => match self.fight.foe {
                Foe::Serpent => audio.play("victory"),
                Foe::Terra => audio.play("antimatter"),
            },
            _ => {}
        }
    }

    fn mix(&mut self, dt: f32, audio: &mut Audio) {
        let f = &self.fight;
        let line = self.talk.current();
        let id = line.map(|l| l.id);
        if id != self.speaking {
            if line.is_some_and(|l| !l.line.quiet && l.line.who != Voice::Elder) {
                audio.play("radio_open");
            }
            self.speaking = id;
        }
        let lock = f.lock.map_or(0.0, |l| l.1);
        let building = lock > 0.0 && lock < 1.0;
        if building && !self.whine {
            audio.play("lock_whine");
        }
        self.whine = building;

        self.alert -= dt;
        let closest = f.seekers.iter().map(|s| s.pos.distance(f.jet.pos)).min_by(f32::total_cmp);
        if let Some(gap) = closest
            && f.flying()
            && !f.denied(Sense::Hear)
            && self.alert <= 0.0
        {
            self.alert = 0.16 + (gap / 460.0).min(1.0) * 0.4;
            audio.play("missile_alert");
        }

        let quiet = line.is_some_and(|l| l.line.quiet);
        let down = matches!(f.jet.state, JetState::Down { .. });
        let talking = line.is_some() && !quiet && !down;
        let hiss = if quiet || down || f.denied(Sense::Speak) { 0.0 } else { 0.07 };
        audio.bed(Loop::Hiss, if talking { 0.30 } else { hiss }, if quiet { 0.01 } else { 0.15 });
        let wind =
            matches!(f.phase, Phase::Arrival | Phase::Breach) || (f.foe == Foe::Terra && f.phase == Phase::Clear);
        audio.bed(Loop::Wind, if down || wind { 0.6 } else { 0.0 }, 0.4);

        let air = f.flying() && !quiet;
        let speed = f.jet.vel.length() / f.jet_def.max_speed;
        audio.bed(Loop::Engine, if air { 0.16 + 0.14 * speed } else { 0.0 }, 0.2);
        audio.bed(Loop::Burner, if air && f.jet.burner { 0.45 } else { 0.0 }, 0.12);

        // Hearing goes along with the radar.
        let muffled = if f.denied(Sense::Hear) { 0.1 } else { 1.0 };
        let (calm, main, combat, alarm) = match f.phase {
            _ if down => (0.12, 0.0, 0.0, 0.0),
            Phase::Clamps => (if quiet { 0.0 } else { 0.35 }, 0.0, 0.0, 0.0),
            Phase::Join => (0.0, 0.0, 0.0, 0.35),
            Phase::Arrival | Phase::Breach | Phase::Dying | Phase::Clear => (0.0, 0.0, 0.0, 0.0),
            Phase::Masks | Phase::Fight(0) => (0.0, 0.8, 0.5, 0.0),
            Phase::Fight(1) => (0.0, 0.8, 0.75, 0.0),
            Phase::Escape => (0.0, 0.5, 0.8, 0.5),
            Phase::Open | Phase::Fight(_) => (0.0, 0.8, 0.8, 0.3),
            Phase::Gate => (0.0, 0.8, 0.3, 0.3),
        };
        for (id, level) in [(Loop::Calm, calm), (Loop::Main, main), (Loop::Combat, combat), (Loop::Alarm, alarm)] {
            audio.bed(id, level * muffled, 0.5);
        }
    }

    // --- drawing -------------------------------------------------------------

    pub fn draw(&mut self, art: &Art, gamepad: bool) {
        self.arena.draw(art, &self.fight, self.owed);
        let f = &self.fight;
        self.draw_status(art);
        self.draw_foe(art);
        self.draw_radar();
        let on = (self.time * 8.0) as i32 % 2 == 0;
        if f.flying() && !f.seekers.is_empty() && !f.denied(Sense::Hear) && on {
            art.centred("INCOMING MISSILE", W / 2.0, 62.0, pal::RED, 2.0);
        }
        if let JetState::Down { timer } = f.jet.state {
            let a = ((f.defs.finale.arena.respawn - timer - 0.8) / 0.5).min(timer / 0.35).clamp(0.0, 1.0);
            draw_rectangle(0.0, 0.0, W, H, fade(pal::INK, a));
        }
        if let Some(l) = self.talk.current() {
            hud::subtitle(art, &l.line, &l.line.text, l.time, H - 8.0);
        } else if let Some(s) = self.prompt(gamepad) {
            art.centred(&s, W / 2.0, H - 22.0, pal::YELLOW, 1.0);
        }
    }

    fn draw_status(&self, art: &Art) {
        let f = &self.fight;
        let blink = (self.time * 5.0) as i32 % 2 == 0;
        hud::gauge(art, 8.0, "HULL", f.hull_frac(), 0.30, pal::SKY, blink);
        hud::gauge(art, 20.0, "BURN", f.boost, 0.12, pal::ORANGE, blink);
        art.label("SPD", 8.0, 32.0, pal::WHITE, 1.0);
        art.label(&format!("{:.0}", f.jet.vel.length()), 38.0, 32.0, pal::WHITE, 1.0);
        for (i, (name, n)) in [("MISSILE", f.jet.missiles), ("BOMB", f.jet.bombs)].into_iter().enumerate() {
            let y = 8.0 + i as f32 * 12.0;
            let c = if n == 0 { pal::RED } else { pal::WHITE };
            art.right(name, W - 38.0, y, c, 1.0);
            art.right(&n.to_string(), W - 8.0, y, c, 1.0);
        }
    }

    /// The enemy's name and what is left of it, at the top.
    fn draw_foe(&self, art: &Art) {
        let f = &self.fight;
        let d = &f.defs.finale;
        let health = self.health();
        let bar = |x: f32, wide: f32, i: usize, c: Color| {
            let share = |full: f32| (wide * full.clamp(0.0, 1.0)).ceil();
            draw_rectangle(x - 1.0, 19.0, wide + 2.0, 8.0, pal::INK);
            draw_rectangle(x, 20.0, wide, 6.0, pal::SLATE);
            draw_rectangle(x, 20.0, share(self.recent[i]), 6.0, pal::WHITE);
            draw_rectangle(x, 20.0, share(health[i]), 6.0, c);
        };
        match f.phase {
            Phase::Masks => {
                art.centred("THE COMBINE", W / 2.0, 8.0, pal::WHITE, 1.0);
                for (i, (name, c)) in
                    [("SEE", pal::RED), ("HEAR", pal::YELLOW), ("SPEAK", pal::ORCHID)].into_iter().enumerate()
                {
                    let x = W / 2.0 - 154.0 + i as f32 * 104.0;
                    let left = f.serpent.masks[i];
                    bar(x, 100.0, i, c);
                    art.centred(name, x + 50.0, 30.0, if left > 0.0 { c } else { pal::STEEL }, 1.0);
                }
            }
            Phase::Open => {
                art.centred("THE COMBINE", W / 2.0, 8.0, pal::WHITE, 1.0);
                bar(W / 2.0 - 154.0, 308.0, 0, pal::RED);
            }
            Phase::Fight(_) => {
                art.centred("TERRA", W / 2.0, 8.0, pal::WHITE, 1.0);
                for i in 0..3 {
                    bar(W / 2.0 - 154.0 + i as f32 * 104.0, 100.0, i, pal::LEAF);
                }
            }
            Phase::Gate => {
                let way = if f.place == Place::Floor { "THE WAY UP IS OPEN" } else { "MAKE FOR THE TOP" };
                art.centred(way, W / 2.0, 8.0, pal::YELLOW, 2.0);
            }
            Phase::Clamps => {
                let left = f.clamps.iter().filter(|c| c.hull > 0.0).count();
                art.centred(&format!("CLAMPS HOLDING: {left}"), W / 2.0, 8.0, pal::YELLOW, 1.0);
            }
            Phase::Escape => {
                let done = f.jet.pos.x / d.escape.length;
                art.centred("GET CLEAR", W / 2.0, 8.0, pal::RED, 2.0);
                draw_rectangle(W / 2.0 - 101.0, 27.0, 202.0, 8.0, pal::INK);
                draw_rectangle(W / 2.0 - 100.0, 28.0, 200.0, 6.0, pal::SLATE);
                draw_rectangle(W / 2.0 - 100.0, 28.0, (200.0 * done.clamp(0.0, 1.0)).ceil(), 6.0, pal::ICE);
                let front = (200.0 * (f.escape.front / d.escape.length).clamp(0.0, 1.0)).ceil();
                draw_rectangle(W / 2.0 - 100.0, 28.0, front, 6.0, pal::RED);
            }
            _ => {}
        }
        if f.phase == Phase::Masks
            && let Some((sense, _)) = f.serpent.denial
        {
            let (what, cost) = match sense {
                Sense::See => ("SEE NO EVIL", "Lights out. Fly by the radar."),
                Sense::Hear => ("HEAR NO EVIL", "Radar and missile warning out."),
                Sense::Speak => ("SPEAK NO EVIL", "Radio and missile lock out."),
            };
            art.centred(what, W / 2.0, 44.0, pal::WHITE, 2.0);
            art.centred(cost, W / 2.0, 80.0, pal::SILVER, 1.0);
        }
    }

    fn draw_radar(&self) {
        let f = &self.fight;
        if f.phase == Phase::Escape || f.clear_of_blast() {
            return;
        }
        let (c, r) = (hud::RADAR, hud::RADAR_R);
        draw_circle(c.x, c.y, r + 3.0, pal::INK);
        draw_circle(c.x, c.y, r + 1.0, pal::STEEL);
        draw_circle(c.x, c.y, r, Color::from_rgba(16, 26, 34, 255));
        if f.denied(Sense::Hear) {
            for i in 0..90 {
                let h = |k: f32| ((i as f32 * 12.99 + k + (self.time * 20.0).floor()).sin() * 43_758.5).fract();
                let p = (c + vec2(h(1.0), h(2.0)) * r * 0.7).round();
                draw_rectangle(p.x, p.y, 2.0, 1.0, pal::GREY);
            }
            return;
        }
        let me = f.jet.pos;
        let range = f.defs.jets.flight.radar_range;
        let place = |p: Vec2| (p - me) / range * r;
        if f.flying() && f.jet.missiles > 0 && !f.denied(Sense::Speak) {
            let m = &f.defs.weapons.missile;
            let rim = |t: f32| c + heading_vec(f.jet.heading + t * (m.cone / 2.0).to_radians()) * r * m.range / range;
            for i in -4..4 {
                draw_triangle(c, rim(i as f32 / 4.0), rim((i + 1) as f32 / 4.0), Color::from_rgba(30, 48, 58, 255));
            }
        }
        // The wall, where it is in range.
        let rim = |p: Vec2| {
            let p = place(p);
            if p.length() < r - 1.0 {
                draw_rectangle((c.x + p.x).round(), (c.y + p.y).round(), 2.0, 2.0, pal::STEEL);
            }
        };
        let half = f.defs.finale.climb.half_width;
        let (middle, wide) = f.round();
        if f.has_round() {
            let way_in = |p: Vec2| (p.y < middle.y) == (f.place == Place::Floor) && (p.x - middle.x).abs() < half;
            let round = (0..120).map(|i| middle + heading_vec(i as f32 * 0.05236) * wide);
            round.filter(|p| !f.gate_open() || !way_in(*p)).for_each(rim);
        }
        if f.has_shaft() {
            let (top, bottom) = match (f.place, f.gate_open()) {
                (Place::Floor, _) => (f32::NEG_INFINITY, -chord(wide, half)),
                (_, true) => (middle.y + chord(wide, half), f.base),
                _ => (f32::NEG_INFINITY, f.base),
            };
            let up = (0..56).map(|i| ((me.y / 40.0).floor() + i as f32 - 28.0) * 40.0);
            up.filter(|y| (top..bottom).contains(y)).for_each(|y| [-half, half].iter().for_each(|&x| rim(vec2(x, y))));
            if f.place == Place::Shaft {
                (-6..=6).for_each(|i| rim(vec2(i as f32 / 6.0 * half, f.base)));
            }
        }
        let dot = |p: Vec2, size: f32, col: Color, pin: bool| {
            let q = place(p);
            if q.length() > r - 2.0 && !pin {
                return;
            }
            let q = (c + q.clamp_length_max(r - 2.0)).round();
            draw_rectangle(q.x - size, q.y - size, size * 2.0, size * 2.0, col);
        };
        f.pods.iter().for_each(|p| dot(p.pos, 2.0, pal::SKY, true));
        match f.phase {
            Phase::Join | Phase::Masks | Phase::Open | Phase::Dying | Phase::Gate if f.foe == Foe::Serpent => {
                let colours = [pal::RED, pal::YELLOW, pal::ORCHID];
                for s in f.serpent.segs.iter().rev() {
                    let c = colours[s.owner];
                    dot(s.pos + f.joining(s.owner), if s.face { 2.5 } else { 1.0 }, c, false);
                }
            }
            Phase::Clamps => {
                f.clamps.iter().filter(|c| c.hull > 0.0).for_each(|c| {
                    dot(c.pos, if c.lit { 2.5 } else { 1.0 }, if c.lit { pal::YELLOW } else { pal::GREY }, c.lit)
                });
            }
            Phase::Arrival | Phase::Fight(_) | Phase::Breach | Phase::Gate => dot(f.terra.pos, 3.0, pal::LEAF, true),
            _ => {}
        }
        if (self.time * 8.0) as i32 % 2 == 0 {
            f.seekers.iter().for_each(|s| dot(s.pos, 1.5, pal::WHITE, true));
        }
        let n = heading_vec(f.jet.heading);
        draw_line(c.x - n.x * 2.0, c.y - n.y * 2.0, c.x + n.x * 5.0, c.y + n.y * 5.0, 2.0, pal::WHITE);
    }

    fn prompt(&self, gamepad: bool) -> Option<String> {
        let key = |k: &'static str, g: &'static str| if gamepad { g } else { k };
        let f = &self.fight;
        if !f.flying() {
            return None;
        }
        match f.phase {
            Phase::Clamps if f.clamps.iter().any(|c| c.lit && c.hull > 0.0) => {
                Some(format!("[{}] Shoot the lit clamp", key("Space", "RB")))
            }
            Phase::Gate => Some(format!("[{}] Afterburner: follow it up", key("Shift", "A"))),
            Phase::Escape => {
                Some(format!("[{}] Afterburner   [{}] Shoot the wreckage", key("Shift", "A"), key("Space", "RB")))
            }
            Phase::Masks | Phase::Open | Phase::Fight(_) => {
                if !f.pods.is_empty() && self.pods_taken == 0 {
                    return Some("Fly through a blue pod for missiles, bombs and repairs".into());
                }
                match f.terra.act {
                    Act::Gale { .. } if f.foe == Foe::Terra && f.terra.stage == 0 => {
                        Some("Keep out of the wind: turn the way it turns, or get far away".into())
                    }
                    Act::Gust { .. } => Some("Fly through the gap in each wall of wind".into()),
                    _ if !self.bombed && f.jet.bombs > 0 => {
                        let (burn, bomb) = (key("Shift", "A"), key("K", "B"));
                        Some(if f.foe == Foe::Terra && f.place == Place::Shaft {
                            format!("[{burn}] Afterburner: close in   [{bomb}] Bombs land just ahead of you")
                        } else {
                            format!("[{bomb}] Bombs burst in the air: drop them as you pass over")
                        })
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}
