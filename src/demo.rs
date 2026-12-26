//! `--demo DIR`: the autopilot plays the whole game at high speed and saves
//! screenshots. For checking the look of every screen without playing.

use crate::{
    App, Panel, Scene,
    input::Controls,
    present,
    story::{Failure, Hangar},
};
use macroquad::prelude::*;
use redline_sortie::{
    autopilot::Autopilot,
    data::JetKind,
    finale::{Event, Foe, pilot::Pilot},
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
            Scene::Title | Scene::Hangar(_) | Scene::Duel(_) | Scene::Aftermath(_) => return,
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

/// `--demo DIR serpent` or `terra`: one final battle, from its menu to its end.
pub async fn battle(mut app: App, camera: &Camera2D, canvas: &RenderTarget, dir: &Path, foe: Foe) {
    std::fs::create_dir_all(dir).expect("the demo folder should be writable");
    let mut pilot = Pilot::new(0.7, 5);
    let (mut shot, mut frame) = (0, 0);
    app.scene = Scene::Hangar(Hangar::new(foe, JetKind::Kestrel));
    loop {
        // Straight after a big moment is when there is most to see.
        let mut busy = false;
        for _ in 0..12 {
            let mut c = Controls::default();
            if let Scene::Duel(d) = &app.scene {
                c.flight = pilot.fly(&d.fight);
            }
            c.confirm = frame == 2 && matches!(app.scene, Scene::Hangar(_));
            app.update(&c, DT);
            busy |= matches!(&app.scene, Scene::Duel(d) if d.fight.events.iter().any(|e| matches!(e,
                Event::Phase(_) | Event::Denied(_) | Event::MaskBroken { .. } | Event::Lunged { .. }
                | Event::LanceFired | Event::Raked | Event::GaleRose | Event::Bloomed { .. } | Event::Caught | Event::PlayerDown { .. })));
        }
        set_camera(camera);
        app.draw();
        present(canvas);
        let (name, at) = match &app.scene {
            Scene::Duel(d) => (format!("{:?}", d.fight.phase).replace(['(', ')'], ""), d.fight.clock),
            Scene::Aftermath(_) => ("Aftermath".into(), 0.0),
            _ => ("Hangar".into(), 0.0),
        };
        if frame % 25 == 1 || busy || name == "Aftermath" {
            save(canvas, dir, &mut shot, &name, at);
        }
        frame += 1;
        if name == "Aftermath" || frame > 6000 {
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
