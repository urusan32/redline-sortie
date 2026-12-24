//! `--demo DIR`: the autopilot plays the whole game at high speed and saves
//! screenshots. For checking the look of every screen without playing.

use crate::{App, Panel, Scene, input::Controls, present, story::Failure};
use macroquad::prelude::*;
use redline_sortie::{
    autopilot::Autopilot,
    data::JetKind,
    world::{DT, Input, JetState},
};
use std::path::Path;

/// Game seconds that pass between rendered frames.
const STRIDE: f32 = 0.5;

pub async fn run(mut app: App, camera: &Camera2D, canvas: &RenderTarget, dir: &Path) {
    std::fs::create_dir_all(dir).expect("the demo folder should be writable");
    let press = |confirm| Controls { confirm, ..Default::default() };
    let mut pilot = Autopilot::new(470.0);
    let mut shot = 0;
    let mut last_scene = "";
    let mut in_scene = 0.0;
    for panel in [None, Some((Panel::Settings, 1)), Some((Panel::Controls, 0))] {
        app.panel = panel;
        set_camera(camera);
        app.draw();
        present(canvas);
        save(canvas, dir, &mut shot, "menu", 0.0);
        next_frame().await;
    }
    app.panel = None;
    app.update(&press(true), DT);

    loop {
        let mut fly = Controls::default();
        for _ in 0..(STRIDE / DT) as usize {
            fly.flight = match &app.scene {
                Scene::Flying(m) => pilot.fly(&m.world),
                _ => Input::default(),
            };
            // Choose a jet once the briefing has had time to finish.
            fly.confirm = matches!(app.scene, Scene::Briefing(_)) && in_scene > 58.0;
            app.update(&fly, DT);
            in_scene += DT;
            if matches!(app.scene, Scene::Flying(_)) && fly.confirm {
                break;
            }
        }
        let (name, every) = match &app.scene {
            Scene::Title => return,
            Scene::Briefing(_) => ("briefing", 6.0),
            Scene::Flying(_) => ("flight", 15.0),
            Scene::Debrief(_) => ("debrief", 4.0),
            Scene::Failure(_) => ("failure", 3.0),
        };
        if name != last_scene {
            (last_scene, in_scene) = (name, 0.0);
        }
        // A look at the large map, part way through.
        if name == "flight" && (in_scene == 0.0 || (100.0..101.0).contains(&in_scene)) {
            app.update(&Controls { map: in_scene > 0.0, ..Default::default() }, 0.0);
        }
        set_camera(camera);
        app.draw();
        present(canvas);
        let busy = matches!(&app.scene, Scene::Flying(m) if m.world.bullets.len() + 4 * m.world.bombs.len() > 7);
        let map = name == "flight" && (100.0..101.0).contains(&in_scene);
        let down = matches!(&app.scene, Scene::Flying(m) if matches!(m.world.jet.state, JetState::Down { .. }));
        if in_scene % every < STRIDE || busy || map || (down && in_scene % 1.0 < STRIDE) {
            save(canvas, dir, &mut shot, name, in_scene);
        }
        if name == "debrief" && in_scene > 62.0 {
            app.scene = Scene::Failure(Failure::new(vec2(2600.0, 1650.0), JetKind::Kestrel));
        }
        if (name == "failure" && in_scene > 12.0) || in_scene > 1500.0 {
            return;
        }
        next_frame().await;
    }
}

fn save(canvas: &RenderTarget, dir: &Path, n: &mut u32, name: &str, at: f32) {
    *n += 1;
    let file = dir.join(format!("{n:03}_{name}_{at:04.0}.png"));
    // Queued draws have to reach the canvas before it is read back.
    unsafe { get_internal_gl().flush() };
    let mut image = canvas.texture.get_texture_data();
    // The canvas keeps the alpha of whatever was drawn last; the window ignores it.
    image.bytes.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    image.export_png(&file.to_string_lossy());
}
