//! Bars, ammo, radar, subtitles and control prompts.

use crate::art::{Art, H, W, fade, pal};
use macroquad::prelude::*;
use redline_sortie::{
    data::{Line, Voice},
    radio::speaker,
    world::{Convoy, JetState, Kind, PadState, World, heading_vec},
};

pub const RADAR: Vec2 = vec2(W - 56.0, H - 56.0);
pub const RADAR_R: f32 = 48.0;

/// A named bar at the top left. It turns red at `warn` or less.
pub fn gauge(art: &Art, y: f32, name: &str, full: f32, warn: f32, c: Color, blink: bool) {
    let low = full <= warn;
    art.label(name, 8.0, y, if low && blink { pal::RED } else { pal::WHITE }, 1.0);
    draw_rectangle(37.0, y - 1.0, 102.0, 9.0, pal::INK);
    draw_rectangle(38.0, y, 100.0, 7.0, pal::SLATE);
    draw_rectangle(38.0, y, (100.0 * full).ceil(), 7.0, if low { pal::RED } else { c });
    draw_rectangle(38.0, y, (100.0 * full).ceil(), 1.0, fade(pal::WHITE, 0.4));
}

pub fn draw(art: &Art, w: &World, time: f32) {
    let j = &w.jet;
    let blink = (time * 5.0) as i32 % 2 == 0;

    gauge(art, 8.0, "HULL", w.hull_frac(), 0.30, pal::SKY, blink);
    gauge(art, 20.0, "FUEL", w.fuel_frac(), 0.25, pal::YELLOW, blink);
    draw_line(63.5, 20.0, 63.5, 27.0, 1.0, pal::INK);
    let speed = format!("{:.0}", j.vel.length());
    let slow = w.flying() && j.vel.length() < w.defs.level.timing.land_speed;
    art.label("SPD", 8.0, 32.0, pal::WHITE, 1.0);
    art.label(&speed, 38.0, 32.0, if slow { pal::ICE } else { pal::WHITE }, 1.0);
    if j.burner {
        art.label("BURNER", 62.0, 32.0, pal::ORANGE, 1.0);
    }

    for (i, (name, n)) in [("GUN", j.rounds), ("MISSILE", j.missiles), ("BOMB", j.bombs)].into_iter().enumerate() {
        let y = 8.0 + i as f32 * 12.0;
        let c = if n == 0 { pal::RED } else { pal::WHITE };
        art.right(name, W - 38.0, y, c, 1.0);
        art.right(&n.to_string(), W - 8.0, y, c, 1.0);
    }

    let t = w.clock as i32;
    art.centred(&format!("{:02}:{:02}", t / 60, t % 60), W / 2.0, 8.0, pal::WHITE, 1.0);
    // One pip per primary target.
    let primaries: Vec<_> = w.sites.iter().filter(|s| s.primary()).collect();
    for (i, s) in primaries.iter().enumerate() {
        let x = W / 2.0 - 5.0 * primaries.len() as f32 + i as f32 * 10.0;
        draw_rectangle(x, 19.0, 8.0, 5.0, pal::INK);
        draw_rectangle(x + 1.0, 20.0, 6.0, 3.0, if s.alive() { pal::ORCHID } else { pal::STEEL });
    }
    let bombers = w.planes.iter().filter(|p| p.kind == Kind::Mule && p.target_pad.is_some()).count();
    if bombers > 0 {
        art.centred(&format!("BOMBERS INBOUND: {bombers}"), W / 2.0, 27.0, pal::ORANGE, 1.0);
    }
    draw_radar(w, time);
}

fn draw_radar(w: &World, time: f32) {
    let c = RADAR;
    draw_circle(c.x, c.y, RADAR_R + 3.0, pal::INK);
    draw_circle(c.x, c.y, RADAR_R + 1.0, pal::STEEL);
    draw_circle(c.x, c.y, RADAR_R, Color::from_rgba(16, 26, 34, 255));
    let me = w.jet.pos;
    let range = w.defs.jets.flight.radar_range;
    let place = |p: Vec2| (p - me) / range * RADAR_R;

    // Where the missile seeker is looking.
    if w.flying() && w.jet.missiles > 0 {
        let m = &w.defs.weapons.missile;
        let reach = (m.range / range).min(1.0) * RADAR_R;
        let rim = |t: f32| c + heading_vec(w.jet.heading + t * (m.cone / 2.0).to_radians()) * reach;
        for i in -4..4 {
            draw_triangle(c, rim(i as f32 / 4.0), rim((i + 1) as f32 / 4.0), Color::from_rgba(30, 48, 58, 255));
        }
    }

    // The river, for bearings.
    let mut last: Option<Vec2> = None;
    for i in -10..=10 {
        let y = me.y + i as f32 * range / 10.0;
        let p = place(vec2(w.level.river_x(y), y));
        let on = p.length() < RADAR_R && y >= 0.0 && y <= w.level.size().y;
        if let (Some(a), true) = (last, on) {
            draw_line(c.x + a.x, c.y + a.y, c.x + p.x, c.y + p.y, 2.0, Color::from_rgba(29, 74, 102, 255));
        }
        last = on.then_some(p);
    }

    if w.flying()
        && w.fuel_frac() <= 0.25
        && let Some(pad) = w.nearest_pad(me)
    {
        let p = place(w.pads[pad].pos).clamp_length_max(RADAR_R);
        draw_line(c.x, c.y, c.x + p.x, c.y + p.y, 1.0, pal::ICE);
    }
    // Objectives and pads stick to the rim when out of range; threats drop off.
    let dot = |p: Vec2, r: f32, col: Color, pin: bool| {
        let q = place(p);
        if q.length() > RADAR_R - 2.0 && !pin {
            return;
        }
        let q = (c + q.clamp_length_max(RADAR_R - 2.0)).round();
        draw_rectangle(q.x - r, q.y - r, r * 2.0, r * 2.0, col);
    };
    for p in w.pads.iter().filter(|p| p.state == PadState::Open) {
        dot(p.pos, 2.0, pal::SKY, true);
    }
    let pulse = 2.0 + ((time * 4.0).sin() > 0.0) as i32 as f32;
    for s in w.sites.iter().filter(|s| s.alive()) {
        match s.kind {
            Kind::Bay => dot(s.pos, pulse, pal::ORCHID, true),
            Kind::Mast => dot(s.pos, 2.0, pal::ORCHID, true),
            k if k.anti_air() => dot(s.pos, 1.5, pal::RED, false),
            _ => dot(s.pos, 1.0, pal::GREY, false),
        }
    }
    for v in &w.vehicles {
        let truck = v.kind == Kind::Truck;
        dot(v.pos, if truck { 1.5 } else { 1.0 }, pal::RED, truck && w.convoy == Convoy::Rolling);
    }
    for p in &w.planes {
        let mule = p.kind == Kind::Mule;
        dot(p.pos, if mule { 2.0 } else { 1.0 }, if mule { pal::ORANGE } else { pal::YELLOW }, mule);
    }
    if let Some((id, full)) = w.lock
        && let Some(p) = w.planes.iter().find(|p| p.id == id)
    {
        let q = (c + place(p.pos).clamp_length_max(RADAR_R - 2.0)).round();
        draw_rectangle_lines(q.x - 4.0, q.y - 4.0, 8.0, 8.0, 2.0, lock_colour(full));
    }
    if (time * 8.0) as i32 % 2 == 0 {
        w.seekers.iter().for_each(|s| dot(s.pos, 1.5, pal::WHITE, true));
    }
    let n = heading_vec(w.jet.heading);
    draw_line(c.x - n.x * 2.0, c.y - n.y * 2.0, c.x + n.x * 5.0, c.y + n.y * 5.0, 2.0, pal::WHITE);
}

/// Points from the jet at something off the screen, and says how far it is.
/// False, and nothing drawn, if it is on the screen.
pub fn pointer(art: &Art, me: Vec2, p: Vec2, c: Color) -> bool {
    if p.x >= 0.0 && p.y >= 0.0 && p.x <= W && p.y <= H {
        return false;
    }
    let way = p - me;
    let room = |from: f32, d: f32, low: f32, high: f32| match d {
        d if d > 0.0 => (high - from).max(0.0) / d,
        d if d < 0.0 => (low - from).min(0.0) / d,
        _ => f32::INFINITY,
    };
    let share = room(me.x, way.x, 20.0, W - 20.0).min(room(me.y, way.y, 52.0, H - 60.0));
    let mut tip = me + way * share.clamp(0.0, 1.0);
    let radar = RADAR - RADAR_R - 20.0;
    if tip.x > radar.x && tip.y > radar.y {
        tip.x = radar.x;
    }
    let (tip, dir) = (tip.round(), way.normalize());
    let (back, side) = (tip - dir * 11.0, dir.perp() * 6.0);
    draw_triangle(tip, back + side, back - side, c);
    let text = tip - dir * 24.0;
    art.centred(&format!("{:.0}", way.length()), text.x, text.y - 4.0, c, 1.0);
    true
}

/// The seeker's colour while it builds a lock and once it has one.
pub fn lock_colour(full: f32) -> Color {
    if full >= 1.0 { pal::RED } else { pal::YELLOW }
}

pub fn voice_colour(v: Voice) -> Color {
    match v {
        Voice::Elder => pal::SAND,
        Voice::Jo => pal::SKY,
        Voice::Controller => pal::WHITE,
        Voice::Terra => pal::LEAF,
        Voice::Pryce => pal::ORANGE,
        Voice::Crucible => pal::RED,
        Voice::Ledger => pal::YELLOW,
        Voice::Bellwether => pal::ORCHID,
    }
}

/// A subtitle box. Letters type in quickly; `text` overrides the line's own.
pub fn subtitle(art: &Art, line: &Line, text: &str, time: f32, y: f32) {
    let wide = 390.0;
    let rows = art.wrap(text, wide - 16.0, 1.0);
    let tall = rows.len() as f32 * 11.0 + 18.0;
    let (x, y) = (W / 2.0 - wide / 2.0 - 25.0, y - tall);
    let c = voice_colour(line.who);
    draw_rectangle(x, y, wide, tall, fade(pal::INK, 0.86));
    draw_rectangle(x, y, 2.0, tall, c);
    art.text(speaker(line.who), x + 8.0, y + 4.0, c, 1.0);
    let mut left = (time * 70.0) as usize;
    for (i, row) in rows.iter().enumerate() {
        let shown: String = row.chars().take(left).collect();
        left = left.saturating_sub(row.chars().count());
        art.text(&shown, x + 8.0, y + 15.0 + i as f32 * 11.0, pal::WHITE, 1.0);
    }
}

/// While parked: which jet this is, and how to change it.
pub fn jet_card(art: &Art, w: &World, gamepad: bool) {
    if !matches!(w.jet.state, JetState::Landed { .. }) {
        return;
    }
    let d = w.def();
    draw_rectangle(W / 2.0 - 130.0, 36.0, 260.0, 40.0, fade(pal::INK, 0.8));
    art.centred(&d.name, W / 2.0, 41.0, pal::WHITE, 1.0);
    art.centred(&d.role, W / 2.0, 52.0, pal::SILVER, 1.0);
    let other = &w.defs.jets.get(w.kind.other()).name;
    art.centred(&format!("[{}] Switch to {other}", if gamepad { "Y" } else { "Q" }), W / 2.0, 64.0, pal::YELLOW, 1.0);
}

/// What the player has already done, so prompts stop once they are learned.
#[derive(Default)]
pub struct Learned {
    pub missile: bool,
    pub bomb: bool,
}

pub fn prompt(w: &World, learned: &Learned, gamepad: bool) -> Option<String> {
    let key = |k: &'static str, g: &'static str| if gamepad { g } else { k };
    let j = &w.jet;
    match j.state {
        JetState::Landed { .. } => {
            let go = key("W", "RT");
            return Some(if !w.launched {
                format!("[{go}] Throttle up to launch")
            } else if j.fuel < w.def().fuel || j.hull < w.def().hull {
                format!("Refuelling...  [{go}] Leave early")
            } else {
                format!("[{go}] Launch")
            });
        }
        JetState::Down { .. } => return None,
        JetState::Flying => {}
    }
    if w.primaries_down {
        return Some(format!("Land on any pad: [{}] slow down over it", key("S", "LT")));
    }
    let near_pad = w.nearest_pad(j.pos).is_some_and(|p| w.pads[p].pos.distance(j.pos) < 380.0);
    if near_pad && w.fuel_frac() < 0.3 {
        return Some(format!("[{}] Slow down over the pad to land", key("S", "LT")));
    }
    if !learned.missile && w.lock.is_some_and(|l| l.1 >= 1.0) {
        return Some(format!("Locked!  [{}] Fire missile", key("J", "X")));
    }
    let near_nest = w.sites.iter().any(|s| s.kind == Kind::Flak && s.alive() && s.pos.distance(j.pos) < 480.0);
    if !learned.bomb && near_nest {
        return Some(format!("[{}] Bomb when the cross is on the target", key("K", "B")));
    }
    if w.clock < 9.0 {
        return Some(format!(
            "[{}] Turn   [{}] Throttle   [{}] Afterburner",
            key("A D", "Stick"),
            key("W S", "RT LT"),
            key("Shift", "A")
        ));
    }
    if w.clock < 20.0 {
        return Some(format!("[{}] Cannon   [{}] Large map", key("Space", "RB"), key("Tab", "View")));
    }
    None
}
