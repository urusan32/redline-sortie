//! Flying: runs the world, the radio and the mix that follows them.

use crate::art::{Art, H, W, fade, pal};
use crate::audio::{Audio, Loop};
use crate::hud::{self, Learned};
use crate::input::Controls;
use crate::view::{self, View};
use macroquad::prelude::*;
use redline_sortie::{
    data::{Defs, JetKind, Voice},
    level::Level,
    radio::Radio,
    world::{DT, Event, Input, JetState, Kind, Outcome, World},
};
use std::sync::Arc;

pub struct Mission {
    pub world: World,
    pub radio: Radio,
    view: View,
    learned: Learned,
    map_open: bool,
    time: f32,
    /// Real time not yet simulated.
    owed: f32,
    /// Taps held until a step has seen them.
    latched: Input,
    fuel_beep: f32,
    siren: f32,
    alert: f32,
    whine: bool,
    speaking: Option<&'static str>,
    down_at: Vec2,
    /// Runs on a little after the end, so the last moment can be seen.
    pub ended: f32,
}

impl Mission {
    pub fn new(defs: &Arc<Defs>, level: &Arc<Level>, kind: JetKind, seed: u32) -> Self {
        let world = World::new(defs.clone(), level.clone(), kind, seed);
        Self {
            view: View::new(&world),
            radio: Radio::new(defs.script.clone(), seed),
            world,
            learned: Learned::default(),
            map_open: false,
            time: 0.0,
            owed: 0.0,
            latched: Input::default(),
            fuel_beep: 0.0,
            siren: 0.0,
            alert: 0.0,
            whine: false,
            speaking: None,
            down_at: Vec2::ZERO,
            ended: 0.0,
        }
    }

    pub fn update(&mut self, c: &Controls, dt: f32, audio: &mut Audio) {
        self.time += dt;
        if c.map {
            self.map_open = !self.map_open;
        }
        self.latched.missile |= c.flight.missile;
        self.latched.bomb |= c.flight.bomb;
        self.latched.swap |= c.flight.swap;
        self.owed = (self.owed + dt).min(0.1);
        while self.owed >= DT {
            self.owed -= DT;
            let Input { missile, bomb, swap, .. } = self.latched;
            let input = Input { missile, bomb, swap, ..c.flight };
            self.latched = Input::default();
            self.step(input, audio);
        }
        self.mix(dt, audio);
    }

    pub fn step(&mut self, input: Input, audio: &mut Audio) {
        self.world.step(input);
        self.radio.update(&self.world, DT);
        self.view.update(&self.world, DT);
        if self.world.outcome != Outcome::Playing {
            self.ended += DT;
        }
        for i in 0..self.world.events.len() {
            self.sound(self.world.events[i], audio);
        }
    }

    fn sound(&mut self, e: Event, audio: &mut Audio) {
        let ear = self.world.jet.pos;
        let vary = 0.94 + 0.12 * (self.world.stats.rounds_fired as f32 * 0.618).fract();
        match e {
            Event::CannonFired { .. } => audio.play_with("cannon", 0.0, 0.0, vary),
            Event::EnemyFired { pos } => audio.play_at("enemy_gun", pos, ear, vary),
            Event::FlakFired { pos } => {
                audio.play_at("flak", pos, ear, vary);
                audio.duck(0.35);
            }
            Event::MissileFired { .. } => {
                self.learned.missile = true;
                audio.play("missile");
            }
            Event::SamFired { pos } => audio.play_at("missile", pos, ear, 0.7),
            Event::SeekerBurst { pos } => audio.play_at("explosion", pos, ear, 1.4),
            Event::LockAcquired => {
                audio.play("lock_chirp");
                audio.duck(0.3);
            }
            Event::EmptyClick => audio.play("click"),
            Event::BombDropped => self.learned.bomb = true,
            Event::BombHit { pos } => audio.play_at("bomb", pos, ear, vary),
            Event::MissileHit { pos } => audio.play_at("explosion", pos, ear, 1.2),
            Event::Hit { pos } => audio.play_at("hit", pos, ear, 1.5 * vary),
            Event::PlayerHit { .. } => audio.play_with("hit", 5.0, 0.0, 0.8),
            Event::Destroyed { kind: Kind::Bay | Kind::Mast, pos } => {
                audio.play_at("site_destroyed", pos, ear, 1.0);
                audio.duck(1.2);
            }
            Event::Destroyed { pos, .. } => audio.play_at("explosion", pos, ear, vary),
            Event::PlayerDown { pos, .. } => {
                self.down_at = pos;
                audio.play_with("explosion", 4.0, 0.0, 0.7);
            }
            Event::PadHit { pad } | Event::PadLost { pad } => {
                audio.play_at("bomb", self.world.pads[pad].pos, ear, 0.8);
            }
            Event::Landed { .. } => audio.play("landed"),
            Event::JetSwapped { .. } => audio.play("ui_ok"),
            Event::Bounced { player: true, .. } => audio.play_with("landed", 0.0, 0.0, 1.5),
            Event::RefillTick => audio.play_with("refill", 0.0, 0.0, 0.9 + 0.5 * self.world.fuel_frac()),
            Event::Resupplied | Event::ForwardPadOpened => audio.play("resupplied"),
            Event::WheelsUp { .. } | Event::Respawned => audio.play("takeoff"),
            Event::PrimariesDestroyed => {
                audio.play("victory");
                audio.duck(3.5);
            }
            _ => {}
        }
    }

    fn mix(&mut self, dt: f32, audio: &mut Audio) {
        let w = &self.world;
        let line = self.radio.current();
        let id = line.map(|l| l.id);
        if id != self.speaking {
            if line.is_some_and(|l| l.line.who == Voice::Jo) {
                audio.play("radio_open");
            }
            self.speaking = id;
        }

        let lock = w.lock.map_or(0.0, |l| l.1);
        let building = lock > 0.0 && lock < 1.0;
        if building && !self.whine {
            audio.play("lock_whine");
        }
        self.whine = building;

        // The fuel tone speeds up as the tank empties.
        self.fuel_beep -= dt;
        if w.flying() && w.fuel_frac() <= 0.25 && self.fuel_beep <= 0.0 {
            self.fuel_beep = 0.22 + 4.0 * w.fuel_frac();
            audio.play("low_fuel");
        }

        // Quicker as an enemy missile closes in.
        self.alert -= dt;
        let closest = w.seekers.iter().map(|s| s.pos.distance(w.jet.pos)).min_by(f32::total_cmp);
        if let Some(gap) = closest
            && w.flying()
            && self.alert <= 0.0
        {
            self.alert = 0.16 + (gap / 460.0).min(1.0) * 0.4;
            audio.play("missile_alert");
        }

        let inbound = w
            .planes
            .iter()
            .any(|p| p.target_pad.is_some_and(|t| w.pads[t].pos.distance(p.pos) < w.defs.enemies.mule.warn_range));
        self.siren -= dt;
        if inbound && self.siren <= 0.0 {
            self.siren = 2.4;
            audio.play("siren");
            audio.duck(0.6);
        }

        let quiet = line.is_some_and(|l| l.line.quiet);
        let jo = line.is_some_and(|l| l.line.who == Voice::Jo);
        let down = matches!(w.jet.state, JetState::Down { .. });
        // The radio is clearer once the mast has stopped listening.
        let clear = if w.mast_up() { 1.0 } else { 0.45 };
        let hiss = if quiet || down { 0.0 } else { clear * if jo { 0.30 } else { 0.07 } };
        // The Controller's silence has to be total at once, not fade.
        audio.bed(Loop::Hiss, hiss, if quiet { 0.01 } else { 0.15 });
        audio.bed(Loop::Wind, if down { 0.6 } else { 0.0 }, 0.4);

        let air = w.flying() && !quiet;
        let speed = w.jet.vel.length() / w.def().max_speed;
        audio.bed(Loop::Engine, if air { 0.16 + 0.14 * speed } else { 0.0 }, 0.2);
        audio.bed(Loop::Burner, if air && w.jet.burner { 0.45 } else { 0.0 }, 0.12);

        let fight = w.planes.iter().any(|p| p.kind == Kind::Dart && p.pos.distance(w.jet.pos) < 1000.0)
            || w.sites.iter().any(|s| s.alive() && s.kind.anti_air() && s.pos.distance(w.jet.pos) < 420.0);
        let bomber = w.planes.iter().any(|p| p.kind == Kind::Mule && p.target_pad.is_some());
        let landed = matches!(w.jet.state, JetState::Landed { .. });
        let (calm, main, combat, alarm) = match () {
            _ if quiet => (0.0, 0.0, 0.0, 0.0),
            _ if down => (0.12, 0.0, 0.0, 0.0),
            _ if landed || w.primaries_down => (0.8, 0.0, 0.0, 0.0),
            _ => (0.0, 0.8, if fight { 0.7 } else { 0.0 }, if bomber { 0.45 } else { 0.0 }),
        };
        for (id, level) in [(Loop::Calm, calm), (Loop::Main, main), (Loop::Combat, combat), (Loop::Alarm, alarm)] {
            audio.bed(id, level, 0.6);
        }
    }

    pub fn draw(&mut self, art: &Art, map: &Texture2D, gamepad: bool) {
        let w = &self.world;
        self.view.draw(art, w, self.owed);
        hud::draw(art, w, self.time);
        if self.map_open {
            draw_rectangle(0.0, 0.0, W, H, fade(pal::INK, 0.35));
            view::draw_game_map(&w.level, map, 0.92);
            view::draw_map_units(art, w, self.time);
        }
        if let JetState::Down { timer } = w.jet.state {
            // The picture drains to the Elder's map, then comes back.
            let total = w.defs.level.timing.respawn;
            let a = ((total - timer - 0.45) / 0.5).min(timer / 0.35).clamp(0.0, 1.0);
            view::draw_sketch_map(art, &w.level, 1.0, a, Some(self.down_at));
        }
        if let Some(p) = self.radio.current() {
            hud::subtitle(art, &p.line, &p.line.text, p.time, H - 8.0);
        } else if let Some(s) = hud::prompt(w, &self.learned, gamepad) {
            art.centred(&s, W / 2.0, H - 22.0, pal::YELLOW, 1.0);
        }
        if w.flying() && !w.seekers.is_empty() && (self.time * 8.0) as i32 % 2 == 0 {
            art.centred("INCOMING MISSILE", W / 2.0, 52.0, pal::RED, 2.0);
        }
        if w.jet.shield > 0.0 && w.flying() && w.stats.jets_lost > 0 {
            art.centred("RELAUNCHED", W / 2.0, 40.0, pal::ICE, 1.0);
        }
        hud::jet_card(art, w, gamepad);
        if w.nearest_pad(w.jet.pos).is_none() && w.flying() {
            art.centred("NO PADS LEFT", W / 2.0, 40.0, pal::RED, 1.0);
        }
    }

    pub fn lost_at(&self) -> Vec2 {
        self.down_at
    }
}
