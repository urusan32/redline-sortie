//! The briefing, the debrief and the failure screen.

use crate::art::{Art, H, W, fade, pal};
use crate::audio::{Audio, Loop};
use crate::hud;
use crate::input::{Controls, Hints};
use crate::view;
use macroquad::prelude::*;
use redline_sortie::{
    data::{Defs, JetDef, JetKind, Voice},
    finale::{Finale, Foe},
    level::Level,
    radio::{debrief, read_time},
    world::{ScoreSheet, World},
};

/// Steps through script lines, each held long enough to read.
struct Reel {
    ids: Vec<&'static str>,
    at: usize,
    time: f32,
}

impl Reel {
    fn new(ids: Vec<&'static str>) -> Self {
        Self { ids, at: 0, time: 0.0 }
    }

    fn id(&self) -> Option<&'static str> {
        self.ids.get(self.at).copied()
    }

    /// Returns true on the frame a new line starts.
    fn update(&mut self, defs: &Defs, c: &Controls, dt: f32, pause: f32) -> bool {
        let Some(id) = self.id() else { return false };
        let started = self.time == 0.0;
        self.time += dt;
        let length = read_time(&defs.script[id].text) + pause;
        if self.time >= length || (c.confirm && self.time > 0.15) {
            self.at += 1;
            self.time = 0.0;
        }
        started
    }
}

// --- briefing ----------------------------------------------------------------

pub struct Briefing {
    reel: Reel,
    time: f32,
    sketch: f32,
    sharp: f32,
    picking: bool,
    pick: usize,
    chosen: Option<Reel>,
}

pub enum Next {
    Stay,
    Fly(JetKind),
    Menu,
}

const JETS: [JetKind; 2] = [JetKind::Kestrel, JetKind::Bulwark];

impl Briefing {
    pub fn new() -> Self {
        Self {
            reel: Reel::new(vec!["brief_01", "brief_02", "brief_03", "brief_04", "brief_05", "brief_06"]),
            time: 0.0,
            sketch: 0.0,
            sharp: 0.0,
            picking: false,
            pick: 0,
            chosen: None,
        }
    }

    /// Straight to choosing a jet, for a retry.
    pub fn at_jet_select(pick: JetKind) -> Self {
        let mut b = Self::new();
        b.picking = true;
        (b.sketch, b.sharp) = (1.0, 1.0);
        b.pick = JETS.iter().position(|&j| j == pick).unwrap_or(0);
        b
    }

    pub fn update(&mut self, defs: &Defs, c: &Controls, dt: f32, audio: &mut Audio) -> Next {
        if self.time == 0.0 && !self.picking {
            audio.play("creak");
        }
        self.time += dt;
        if let Some(reel) = &mut self.chosen {
            audio.beds(&[(Loop::Calm, 0.6), (Loop::Hiss, 0.3)], 0.4);
            if reel.update(defs, c, dt, 0.2) {
                audio.play("radio_open");
            }
            return if reel.id().is_none() { Next::Fly(JETS[self.pick]) } else { Next::Stay };
        }
        if self.picking {
            audio.beds(&[(Loop::Calm, 0.6), (Loop::Hiss, 0.08)], 0.6);
            if c.left || c.right {
                self.pick = 1 - self.pick;
                audio.play("ui_move");
            }
            if c.confirm {
                audio.play("ui_ok");
                self.chosen = Some(Reel::new(vec![["brief_07a", "brief_07b"][self.pick]]));
            }
            return if c.back { Next::Menu } else { Next::Stay };
        }

        let line = self.reel.at;
        if line >= 2 {
            self.sketch = (self.sketch + dt / 9.0).min(1.0);
        }
        if line >= 4 {
            self.sketch = 1.0;
            self.sharp = (self.sharp + dt / 2.0).min(1.0);
            audio.beds(&[(Loop::Calm, 0.45), (Loop::Hiss, 0.3)], 1.5);
        } else {
            audio.beds(&[(Loop::Wind, 0.7), (Loop::Hiss, if line == 3 { 0.08 } else { 0.0 })], 1.0);
        }
        if self.reel.update(defs, c, dt, 0.7) && line >= 4 {
            audio.play("radio_open");
        }
        if self.reel.id().is_none() || c.back {
            self.picking = true;
            (self.sketch, self.sharp) = (1.0, 1.0);
        }
        Next::Stay
    }

    pub fn draw(&self, art: &Art, defs: &Defs, level: &Level, map: &Texture2D, hints: &Hints) {
        clear_background(pal::INK);
        if self.sketch > 0.0 {
            view::draw_sketch_map(art, level, self.sketch, (self.sketch * 8.0).min(1.0) * (1.0 - self.sharp), None);
        }
        if self.sharp > 0.0 {
            view::draw_game_map(level, map, self.sharp);
            let blink = (self.time * 3.0) as i32 % 2 == 0;
            for p in level.bays.iter().map(|b| b.pos).chain([level.mast]) {
                let q = vec2(view::MAP.x, view::MAP.y) + p / level.size() * vec2(view::MAP.w, view::MAP.h);
                let c = if blink { pal::ORCHID } else { pal::VIOLET };
                draw_circle_lines(q.x.round(), q.y.round(), 9.0, 2.0, fade(c, self.sharp));
                draw_rectangle(q.x.round() - 2.0, q.y.round() - 2.0, 4.0, 4.0, fade(c, self.sharp));
            }
        }
        if self.picking {
            let jets = JETS.map(|k| defs.jets.get(k));
            draw_jets(art, jets, true, self.pick, self.time, self.chosen.is_none().then_some(hints));
            if let Some(reel) = &self.chosen
                && let Some(id) = reel.id()
            {
                let l = &defs.script[id];
                hud::subtitle(art, l, &l.text, reel.time, H - 8.0);
            }
        } else if let Some(id) = self.reel.id() {
            let l = &defs.script[id];
            hud::subtitle(art, l, &l.text, self.reel.time, H - 8.0);
            art.right(&format!("[{}] Next   [{}] Skip", hints.go, hints.back), W - 6.0, 6.0, pal::STEEL, 1.0);
        }
    }
}

/// The jet select. `jets` are in the order of [`JETS`].
fn draw_jets(art: &Art, jets: [&JetDef; 2], fuel: bool, pick: usize, time: f32, choosing: Option<&Hints>) {
    draw_rectangle(0.0, 0.0, W, H, fade(pal::INK, 0.72));
    art.centred("CHOOSE YOUR JET", W / 2.0, 22.0, pal::WHITE, 2.0);
    for (i, d) in jets.into_iter().enumerate() {
        let on = i == pick;
        let (x, y) = (62.0 + i as f32 * 266.0, 56.0);
        draw_rectangle(x - 2.0, y - 2.0, 254.0, 224.0, if on { pal::YELLOW } else { pal::SLATE });
        draw_rectangle(x, y, 250.0, 220.0, pal::INK);
        draw_rectangle(x, y, 250.0, 84.0, if on { pal::NAVY } else { pal::PLUM });
        let heading = if on { time * 0.8 } else { -std::f32::consts::FRAC_PI_2 };
        art.sprite(&d.sprite, vec2(x + 125.0, y + 42.0), heading, WHITE, 2.0);
        art.text(&d.name, x + 10.0, y + 92.0, pal::WHITE, 2.0);
        art.text(&d.role, x + 10.0, y + 112.0, pal::SILVER, 1.0);
        draw_stats(art, d, jets, fuel, x + 10.0, y + 128.0, on);
    }
    if let Some(hints) = choosing {
        art.centred(&format!("[{}] Choose   [{}] Fly", hints.sideways, hints.go), W / 2.0, H - 40.0, pal::YELLOW, 1.0);
    }
}

fn draw_stats(art: &Art, d: &JetDef, jets: [&JetDef; 2], fuel: bool, x: f32, y: f32, on: bool) {
    // Bars are relative to the better jet of the two.
    let of = |get: fn(&JetDef) -> f32| get(d) / (1.06 * jets.map(get).into_iter().fold(0.0, f32::max));
    let rows = [
        ("Speed", of(|j| j.max_speed), format!("{:.0}", d.max_speed)),
        ("Turning", of(|j| j.turn_rate), format!("{:.0}", d.turn_rate)),
        ("Hull", of(|j| j.hull), format!("{:.0}", d.hull)),
        ("Fuel", of(|j| j.fuel), format!("{:.0}s", d.fuel)),
        ("Missiles", of(|j| j.missiles as f32), d.missiles.to_string()),
        ("Bombs", of(|j| j.bombs as f32), d.bombs.to_string()),
    ];
    for (i, (name, full, value)) in rows.into_iter().filter(|r| fuel || r.0 != "Fuel").enumerate() {
        let y = y + i as f32 * 14.0;
        art.text(name, x, y, pal::SILVER, 1.0);
        view::bar(vec2(x + 56.0, y + 2.0), 136.0, full, if on { pal::SKY } else { pal::STEEL });
        art.text(&value, x + 204.0, y, pal::WHITE, 1.0);
    }
}

// --- the final battles -------------------------------------------------------

/// Choosing a jet, with nobody on the radio to remark on it.
pub struct Hangar {
    pub foe: Foe,
    pick: usize,
    time: f32,
}

impl Hangar {
    pub fn new(foe: Foe, pick: JetKind) -> Self {
        Self { foe, pick: JETS.iter().position(|&j| j == pick).unwrap_or(0), time: 0.0 }
    }

    pub fn update(&mut self, c: &Controls, dt: f32, audio: &mut Audio) -> Next {
        self.time += dt;
        audio.beds(&[(Loop::Calm, 0.4), (Loop::Wind, 0.4)], 0.8);
        if c.left || c.right {
            self.pick = 1 - self.pick;
            audio.play("ui_move");
        }
        if c.confirm {
            audio.play("ui_ok");
            return Next::Fly(JETS[self.pick]);
        }
        if c.back { Next::Menu } else { Next::Stay }
    }

    pub fn draw(&self, art: &Art, defs: &Defs, hints: &Hints) {
        draw_texture(&art.dusk, 0.0, 0.0, WHITE);
        let jets = JETS.map(|k| defs.upgraded(k));
        draw_jets(art, [&jets[0], &jets[1]], false, self.pick, self.time, Some(hints));
        let what = "No pads and no fuel to watch. The cannon never runs dry. Burner recharges.";
        art.centred(what, W / 2.0, H - 58.0, pal::ICE, 1.0);
    }
}

/// How a final battle went.
pub struct Aftermath {
    pub foe: Foe,
    pub kind: JetKind,
    clock: f32,
    losses: u32,
    time: f32,
}

impl Aftermath {
    pub fn new(f: &Finale) -> Self {
        Self { foe: f.foe, kind: f.kind, clock: f.clock, losses: f.losses, time: 0.0 }
    }

    pub fn update(&mut self, c: &Controls, dt: f32, audio: &mut Audio) -> After {
        self.time += dt;
        audio.beds(&[(Loop::Calm, 0.5), (Loop::Wind, 0.5)], 1.5);
        match (self.time > 1.0 && c.confirm, self.time > 1.0 && c.back) {
            (true, _) => After::Again,
            (_, true) => After::Menu,
            _ => After::Stay,
        }
    }

    pub fn draw(&self, art: &Art, hints: &Hints) {
        draw_texture(&art.dusk, 0.0, 0.0, WHITE);
        draw_rectangle(0.0, 0.0, W, H, fade(pal::INK, 0.55));
        let title = if self.foe == Foe::Serpent { "THE MACHINE IS DOWN" } else { "THE PLATFORM IS AWAY" };
        art.centred(title, W / 2.0, 96.0, pal::WHITE, 3.0);
        let t = self.clock as i32;
        art.centred(&format!("Time {:02}:{:02}", t / 60, t % 60), W / 2.0, 154.0, pal::SAND, 2.0);
        art.centred(&format!("Jets lost {}", self.losses), W / 2.0, 178.0, pal::SAND, 2.0);
        let keys = format!("[{}] Fight again   [{}] Menu", hints.go, hints.back);
        art.centred(&keys, W / 2.0, H - 60.0, pal::YELLOW, 1.0);
    }
}

// --- debrief -----------------------------------------------------------------

pub struct Debrief {
    reel: Reel,
    sheet: ScoreSheet,
    rounds: u32,
    tally: f32,
    ticks: i32,
    end: f32,
    pub kind: JetKind,
}

pub enum After {
    Stay,
    Again,
    Menu,
}

impl Debrief {
    pub fn new(w: &World, convoy_called: bool) -> Self {
        Self {
            reel: Reel::new(debrief(w, convoy_called)),
            sheet: w.score(),
            rounds: w.stats.rounds_fired,
            tally: 0.0,
            ticks: 0,
            end: 0.0,
            kind: w.kind,
        }
    }

    fn at_desk(&self) -> bool {
        matches!(self.reel.id(), Some("deb_06" | "deb_07")) || (self.reel.id().is_none() && self.reel.ids.len() > 3)
    }

    pub fn update(&mut self, defs: &Defs, c: &Controls, dt: f32, audio: &mut Audio) -> After {
        if self.reel.id().is_some() {
            let desk = self.at_desk();
            let jo = self.reel.id().is_some_and(|id| defs.script[id].who == Voice::Jo);
            let music = if desk { 0.0 } else { 0.5 };
            audio.beds(&[(Loop::Calm, music), (Loop::Hiss, if jo || desk { 0.3 } else { 0.05 })], 0.8);
            // The score counts up behind the talk.
            self.tally += dt / 2.2;
            let ticks = (self.tally * 12.0) as i32;
            if ticks != self.ticks && self.tally < self.sheet.rows.len() as f32 {
                audio.play("tally");
            }
            self.ticks = ticks;
            if self.reel.update(defs, c, dt, 0.9) && jo {
                audio.play("radio_open");
            }
            if c.back {
                self.reel.at = self.reel.ids.len();
            }
            if self.reel.id().is_none() {
                self.tally = 99.0;
                audio.play("stamp");
                audio.beds(&[], 0.01);
            }
            return After::Stay;
        }
        // Rank down, hiss gone: two seconds of nothing, then black.
        self.end += dt;
        if self.end > 2.6 {
            if c.confirm {
                return After::Again;
            }
            if c.back {
                return After::Menu;
            }
        }
        After::Stay
    }

    pub fn draw(&self, art: &Art, defs: &Defs, hints: &Hints) {
        if self.end > 2.0 {
            clear_background(BLACK);
            if self.end > 2.6 {
                self.draw_sheet(art, W / 2.0 - 100.0, 96.0);
                self.draw_rank(art, vec2(W / 2.0, 226.0), 1.0);
                art.centred(
                    &format!("[{}] Fly again   [{}] Menu", hints.go, hints.back),
                    W / 2.0,
                    H - 36.0,
                    pal::YELLOW,
                    1.0,
                );
            }
            return;
        }
        if self.at_desk() {
            draw_texture(&art.desk, 0.0, 0.0, WHITE);
        } else {
            draw_texture(&art.dusk, 0.0, 0.0, WHITE);
            draw_rectangle(W / 2.0 - 112.0, 22.0, 224.0, 88.0, fade(pal::INK, 0.75));
            self.draw_sheet(art, W / 2.0 - 100.0, 30.0);
        }
        if let Some(id) = self.reel.id() {
            let l = &defs.script[id];
            let text = l.text.replace("{rounds}", &self.rounds.to_string());
            hud::subtitle(art, l, &text, self.reel.time, H - 8.0);
        } else {
            let drop = (1.0 - self.end * 9.0).max(0.0);
            self.draw_rank(art, vec2(W / 2.0, 140.0), 1.0 + drop * 2.0);
        }
    }

    fn draw_sheet(&self, art: &Art, x: f32, y: f32) {
        let mut sum = 0;
        for (i, (name, points)) in self.sheet.rows.iter().enumerate() {
            let t = (self.tally - i as f32).clamp(0.0, 1.0);
            let shown = (*points as f32 * t) as i32;
            sum += shown;
            let y = y + i as f32 * 12.0;
            art.label(name, x, y, pal::SILVER, 1.0);
            art.right(&shown.to_string(), x + 200.0, y, if *points < 0 { pal::RED } else { pal::WHITE }, 1.0);
        }
        let y = y + self.sheet.rows.len() as f32 * 12.0 + 4.0;
        draw_line(x, y - 2.0, x + 200.0, y - 2.0, 1.0, pal::STEEL);
        art.label("Score", x, y + 2.0, pal::YELLOW, 1.0);
        art.right(&sum.to_string(), x + 200.0, y + 2.0, pal::YELLOW, 1.0);
    }

    fn draw_rank(&self, art: &Art, at: Vec2, grow: f32) {
        let r = (34.0 * grow).round();
        draw_circle(at.x, at.y, r, pal::INK);
        draw_circle_lines(at.x, at.y, r - 2.0, 3.0, pal::RED);
        let scale = (5.0 * grow).round();
        let rank = self.sheet.rank.to_string();
        art.text(&rank, at.x - art.width(&rank, scale) / 2.0, at.y - 3.5 * scale, pal::RED, scale);
    }
}

// --- failure -----------------------------------------------------------------

pub struct Failure {
    reel: Reel,
    time: f32,
    at: Vec2,
    pub kind: JetKind,
}

impl Failure {
    pub fn new(at: Vec2, kind: JetKind) -> Self {
        Self { reel: Reel::new(vec!["fail_01"]), time: 0.0, at, kind }
    }

    pub fn update(&mut self, defs: &Defs, c: &Controls, dt: f32, audio: &mut Audio) -> After {
        self.time += dt;
        audio.beds(&[(Loop::Wind, 0.7)], 0.8);
        if self.reel.id().is_some() {
            if self.time > 0.8 {
                self.reel.update(defs, c, dt, 0.8);
            }
            return After::Stay;
        }
        match (c.confirm, c.back) {
            (true, _) => After::Again,
            (_, true) => After::Menu,
            _ => After::Stay,
        }
    }

    pub fn draw(&self, art: &Art, defs: &Defs, level: &Level, hints: &Hints) {
        view::draw_sketch_map(art, level, 1.0, 1.0, Some(self.at));
        if let Some(id) = self.reel.id() {
            if self.time > 0.8 {
                let l = &defs.script[id];
                hud::subtitle(art, l, &l.text, self.reel.time, H - 8.0);
            }
        } else {
            art.centred(
                &format!("[{}] Tell it again   [{}] Menu", hints.go, hints.back),
                W / 2.0,
                H - 24.0,
                pal::YELLOW,
                1.0,
            );
        }
    }
}
