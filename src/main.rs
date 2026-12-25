//! Redline Sortie: window, menus and the flow between screens.

mod arena;
mod art;
mod audio;
mod demo;
mod duel;
mod fx;
mod hud;
mod input;
mod mission;
mod story;
mod view;
mod window;

use art::{Art, H, W, fade, pal};
use audio::{Audio, Loop};
use duel::Duel;
use input::{Controls, Devices, Hints};
use macroquad::prelude::*;
use mission::Mission;
use redline_sortie::{
    data::{Defs, JetKind},
    finale::Foe,
    level::Level,
    world::Outcome,
};
use std::sync::Arc;
use story::{After, Aftermath, Briefing, Debrief, Failure, Hangar, Next};

const MENU: [&str; 6] =
    ["Start mission", "Final battle: the Combine", "Final battle: Terra", "Settings", "Controls", "Quit"];
const PAUSE: [&str; 5] = ["Resume", "Restart mission", "Settings", "Controls", "Quit to menu"];

enum Scene {
    Title,
    Briefing(Briefing),
    Flying(Box<Mission>),
    Debrief(Debrief),
    Failure(Failure),
    Hangar(Hangar),
    Duel(Box<Duel>),
    Aftermath(Aftermath),
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Settings,
    Controls,
}

struct App {
    defs: Arc<Defs>,
    level: Arc<Level>,
    art: Art,
    map: Texture2D,
    audio: Audio,
    scene: Scene,
    cursor: usize,
    paused: bool,
    /// A panel over the title or the pause menu, with its own cursor.
    panel: Option<(Panel, usize)>,
    fullscreen: bool,
    gamepad: bool,
    time: f32,
    seed: u32,
    quit: bool,
}

/// Moves a menu cursor, wrapping at the ends.
fn move_cursor(at: &mut usize, len: usize, c: &Controls, audio: &mut Audio) {
    let step = c.down as usize + (len - 1) * c.up as usize;
    if !step.is_multiple_of(len) {
        *at = (*at + step) % len;
        audio.play("ui_move");
    }
}

impl App {
    fn new(muted: bool, seed: u32) -> Self {
        let level = Arc::new(Level::load());
        let art = Art::load();
        let map = view::map_texture(&art, &level);
        Self {
            defs: Arc::new(Defs::load()),
            level,
            art,
            map,
            audio: Audio::new(muted),
            scene: Scene::Title,
            cursor: 0,
            paused: false,
            panel: None,
            fullscreen: false,
            gamepad: false,
            time: 0.0,
            seed,
            quit: false,
        }
    }

    fn launch(&mut self, kind: JetKind) {
        self.seed = self.seed.wrapping_add(1);
        self.scene = Scene::Flying(Box::new(Mission::new(&self.defs, &self.level, kind, self.seed)));
        self.audio.beds(&[], 0.3);
    }

    fn open_title(&mut self) {
        self.scene = Scene::Title;
        self.cursor = 0;
        self.paused = false;
    }

    fn update(&mut self, c: &Controls, dt: f32) {
        self.time += dt;
        self.audio.update(dt);
        if c.fullscreen {
            self.toggle_fullscreen();
        }
        if self.panel.is_some() {
            self.update_panel(c);
            return;
        }
        match &mut self.scene {
            Scene::Title => {
                self.audio.beds(&[(Loop::Calm, 0.7), (Loop::Wind, 0.25)], 1.0);
                move_cursor(&mut self.cursor, MENU.len(), c, &mut self.audio);
                if c.confirm {
                    self.audio.play("ui_ok");
                    match self.cursor {
                        0 => self.scene = Scene::Briefing(Briefing::new()),
                        1 => self.scene = Scene::Hangar(Hangar::new(Foe::Serpent, JetKind::Kestrel)),
                        2 => self.scene = Scene::Hangar(Hangar::new(Foe::Terra, JetKind::Kestrel)),
                        3 => self.panel = Some((Panel::Settings, 0)),
                        4 => self.panel = Some((Panel::Controls, 0)),
                        _ => self.quit = true,
                    }
                }
            }
            Scene::Briefing(b) => match b.update(&self.defs, c, dt, &mut self.audio) {
                Next::Stay => {}
                Next::Fly(kind) => self.launch(kind),
                Next::Menu => self.open_title(),
            },
            Scene::Flying(_) | Scene::Duel(_) if self.paused || c.pause => self.update_pause(c),
            Scene::Flying(m) => {
                m.update(c, dt, &mut self.audio);
                if m.ended > 0.0 {
                    m.ended += dt;
                }
                match m.world.outcome {
                    Outcome::Won if m.ended > 1.6 => {
                        self.scene = Scene::Debrief(Debrief::new(&m.world, m.radio.said("cv_01")));
                    }
                    Outcome::Lost => self.scene = Scene::Failure(Failure::new(m.lost_at(), m.world.kind)),
                    _ => {}
                }
            }
            Scene::Debrief(d) => {
                let kind = d.kind;
                match d.update(&self.defs, c, dt, &mut self.audio) {
                    After::Stay => {}
                    After::Again => self.scene = Scene::Briefing(Briefing::at_jet_select(kind)),
                    After::Menu => self.open_title(),
                }
            }
            Scene::Failure(f) => {
                let kind = f.kind;
                match f.update(&self.defs, c, dt, &mut self.audio) {
                    After::Stay => {}
                    After::Again => self.scene = Scene::Briefing(Briefing::at_jet_select(kind)),
                    After::Menu => self.open_title(),
                }
            }
            Scene::Hangar(h) => {
                let foe = h.foe;
                match h.update(c, dt, &mut self.audio) {
                    Next::Stay => {}
                    Next::Fly(kind) => self.duel(foe, kind),
                    Next::Menu => self.open_title(),
                }
            }
            Scene::Duel(d) => {
                d.update(c, dt, &mut self.audio);
                if d.over() {
                    self.scene = Scene::Aftermath(Aftermath::new(&d.fight));
                }
            }
            Scene::Aftermath(a) => {
                let (foe, kind) = (a.foe, a.kind);
                match a.update(c, dt, &mut self.audio) {
                    After::Stay => {}
                    After::Again => self.scene = Scene::Hangar(Hangar::new(foe, kind)),
                    After::Menu => self.open_title(),
                }
            }
        }
    }

    /// Pausing, and the pause menu over either kind of mission.
    fn update_pause(&mut self, c: &Controls) {
        if !self.paused {
            self.paused = true;
            self.cursor = 0;
            self.audio.beds(&[(Loop::Calm, 0.4)], 0.2);
            return;
        }
        move_cursor(&mut self.cursor, PAUSE.len(), c, &mut self.audio);
        if c.pause || c.back {
            self.paused = false;
        } else if c.confirm {
            self.audio.play("ui_ok");
            match self.cursor {
                0 => self.paused = false,
                1 => {
                    self.paused = false;
                    match &self.scene {
                        Scene::Flying(m) => self.launch(m.world.kind),
                        Scene::Duel(d) => self.duel(d.fight.foe, d.fight.kind),
                        _ => {}
                    }
                }
                2 => self.panel = Some((Panel::Settings, 0)),
                3 => self.panel = Some((Panel::Controls, 0)),
                _ => self.open_title(),
            }
        }
    }

    fn duel(&mut self, foe: Foe, kind: JetKind) {
        self.seed = self.seed.wrapping_add(1);
        self.scene = Scene::Duel(Box::new(Duel::new(&self.defs, foe, kind, self.seed)));
        self.audio.beds(&[], 0.3);
    }

    fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
        window::set_fullscreen(self.fullscreen);
    }

    fn update_panel(&mut self, c: &Controls) {
        let Some((panel, mut at)) = self.panel else { return };
        if c.back || c.pause || (panel == Panel::Controls && c.confirm) {
            self.audio.play("ui_ok");
            self.panel = None;
            return;
        }
        if panel == Panel::Settings {
            move_cursor(&mut at, 5, c, &mut self.audio);
            self.panel = Some((panel, at));
            let mut v = self.audio.volumes();
            let part = match at {
                0 => Some(&mut v.master),
                1 => Some(&mut v.music),
                2 => Some(&mut v.effects),
                _ => None,
            };
            if let (Some(part), true) = (part, c.left || c.right) {
                *part = (*part + c.right as u8).saturating_sub(c.left as u8).min(10);
                self.audio.set_volumes(v);
                self.audio.play("ui_move");
            }
            if at == 3 && (c.confirm || c.left || c.right) {
                self.toggle_fullscreen();
            }
            if at == 4 && c.confirm {
                self.audio.play("ui_ok");
                self.panel = None;
            }
        }
    }

    fn draw(&mut self) {
        let hints = &Hints::new(self.gamepad);
        let mut draw_pause = false;
        match &mut self.scene {
            Scene::Title => {
                draw_texture(&self.art.title, 0.0, 0.0, WHITE);
                if self.panel.is_none() {
                    self.art.label("REDLINE", 40.0, 44.0, pal::WHITE, 6.0);
                    self.art.label("SORTIE", 40.0, 98.0, pal::YELLOW, 6.0);
                    self.art.label("Level 1: Varn Valley", 42.0, 152.0, pal::SAND, 1.0);
                    draw_menu(&self.art, &MENU, self.cursor, 42.0, 184.0);
                }
            }
            Scene::Briefing(b) => b.draw(&self.art, &self.defs, &self.level, &self.map, hints),
            Scene::Flying(m) => {
                m.draw(&self.art, &self.map, self.gamepad);
                draw_pause = self.paused;
            }
            Scene::Debrief(d) => d.draw(&self.art, &self.defs, hints),
            Scene::Failure(f) => f.draw(&self.art, &self.defs, &self.level, hints),
            Scene::Hangar(h) => h.draw(&self.art, &self.defs, hints),
            Scene::Duel(d) => {
                d.draw(&self.art, self.gamepad);
                draw_pause = self.paused;
            }
            Scene::Aftermath(a) => a.draw(&self.art, hints),
        }
        if draw_pause {
            draw_rectangle(0.0, 0.0, W, H, fade(pal::INK, 0.7));
            if self.panel.is_none() {
                self.art.centred("PAUSED", W / 2.0, 80.0, pal::WHITE, 3.0);
                draw_menu(&self.art, &PAUSE, self.cursor, W / 2.0 - 60.0, 136.0);
            }
        }
        if let Some((panel, at)) = self.panel {
            draw_rectangle(90.0, 40.0, 460.0, 280.0, pal::STEEL);
            draw_rectangle(92.0, 42.0, 456.0, 276.0, pal::INK);
            match panel {
                Panel::Settings => self.draw_settings(at, hints),
                Panel::Controls => self.draw_controls(hints),
            }
        }
    }

    fn draw_settings(&self, at: usize, hints: &Hints) {
        let art = &self.art;
        art.centred("SETTINGS", W / 2.0, 58.0, pal::WHITE, 2.0);
        let v = self.audio.volumes();
        for (i, (name, n)) in [("Volume", v.master), ("Music", v.music), ("Effects", v.effects)].into_iter().enumerate()
        {
            let y = 104.0 + i as f32 * 26.0;
            let c = if i == at { pal::YELLOW } else { pal::SILVER };
            art.text(name, 160.0, y, c, 1.0);
            for k in 0..10 {
                let lit = k < n;
                draw_rectangle(270.0 + k as f32 * 18.0, y - 2.0, 14.0, 11.0, if lit { c } else { pal::SLATE });
            }
        }
        for (i, name) in [if self.fullscreen { "Fullscreen: on" } else { "Fullscreen: off" }, "Back"].iter().enumerate()
        {
            let c = if i + 3 == at { pal::YELLOW } else { pal::SILVER };
            art.text(name, 160.0, 184.0 + i as f32 * 24.0, c, 1.0);
        }
        let Hints { back, up_down, sideways, .. } = hints;
        art.centred(
            &format!("[{up_down}] Move   [{sideways}] Change   [{back}] Back"),
            W / 2.0,
            296.0,
            pal::STEEL,
            1.0,
        );
    }

    fn draw_controls(&self, hints: &Hints) {
        let art = &self.art;
        art.centred("CONTROLS", W / 2.0, 58.0, pal::WHITE, 2.0);
        let rows = [
            ("", "Keyboard", "Gamepad"),
            ("Turn", "A D / Left Right", "Left stick"),
            ("Throttle up / down", "W S / Up Down", "Right / left trigger"),
            ("Afterburner (hold)", "Shift", "A"),
            ("Cannon (hold)", "Space", "Right bumper"),
            ("Missile", "J", "X"),
            ("Bomb", "K", "B"),
            ("Switch jet (landed)", "Q", "Y"),
            ("Large map", "Tab", "View"),
            ("Pause", "Esc", "Start"),
            ("Fullscreen", "F11", ""),
        ];
        for (i, (what, key, pad)) in rows.into_iter().enumerate() {
            let y = 90.0 + i as f32 * 16.0;
            art.text(what, 116.0, y, pal::SILVER, 1.0);
            art.text(key, 262.0, y, if i == 0 { pal::STEEL } else { pal::WHITE }, 1.0);
            art.text(pad, 400.0, y, if i == 0 { pal::STEEL } else { pal::WHITE }, 1.0);
        }
        art.centred("The jet never stops. To land, slow below 120 over a pad.", W / 2.0, 272.0, pal::ICE, 1.0);
        art.centred(&format!("[{}] Back", hints.back), W / 2.0, 296.0, pal::STEEL, 1.0);
    }
}

fn draw_menu(art: &Art, items: &[&str], at: usize, x: f32, y: f32) {
    for (i, item) in items.iter().enumerate() {
        let y = y + i as f32 * 22.0;
        if i == at {
            art.label(">", x, y, pal::YELLOW, 2.0);
        }
        art.label(item, x + 16.0, y, if i == at { pal::YELLOW } else { pal::WHITE }, 2.0);
    }
}

/// Copies the canvas to the window at the largest whole-number scale.
fn present(canvas: &RenderTarget) {
    set_default_camera();
    clear_background(BLACK);
    let fit = (screen_width() / W).min(screen_height() / H);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let size = vec2(W, H) * scale;
    let at = ((vec2(screen_width(), screen_height()) - size) / 2.0).floor();
    draw_texture_ex(
        &canvas.texture,
        at.x,
        at.y,
        WHITE,
        DrawTextureParams { dest_size: Some(size), flip_y: true, ..Default::default() },
    );
}

fn config() -> Conf {
    Conf {
        window_title: "Redline Sortie".into(),
        window_width: W as i32 * 2,
        window_height: H as i32 * 2,
        window_resizable: true,
        platform: miniquad::conf::Platform { linux_wm_class: window::WM_CLASS, ..Default::default() },
        ..Default::default()
    }
}

#[macroquad::main(config)]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let muted = args.iter().any(|a| a == "--mute");
    let canvas = render_target(W as u32, H as u32);
    canvas.texture.set_filter(FilterMode::Nearest);
    let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, W, H));
    camera.render_target = Some(canvas.clone());

    if let Some(i) = args.iter().position(|a| a == "--demo") {
        let dir = args.get(i + 1).cloned().unwrap_or_else(|| "demo".into());
        let app = App::new(true, 1);
        match args.get(i + 2).map(String::as_str) {
            Some("serpent") => demo::battle(app, &camera, &canvas, dir.as_ref(), Foe::Serpent).await,
            Some("terra") => demo::battle(app, &camera, &canvas, dir.as_ref(), Foe::Terra).await,
            _ => demo::run(app, &camera, &canvas, dir.as_ref()).await,
        }
        return;
    }

    window::focus();
    let mut app = App::new(muted, (miniquad::date::now() * 1000.0) as u64 as u32);
    let mut devices = Devices::new();
    show_mouse(false);
    while !app.quit {
        let controls = devices.poll();
        app.gamepad = devices.on_gamepad;
        app.update(&controls, get_frame_time().min(0.1));
        set_camera(&camera);
        app.draw();
        present(&canvas);
        next_frame().await;
    }
}
