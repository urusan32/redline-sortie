//! Keyboard and gamepad, folded into one snapshot per frame.

use gilrs::{Axis, Button, EventType, Gilrs};
use macroquad::prelude::*;
use redline_sortie::world::Input;

/// What was pressed this frame, plus the flight controls being held.
#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub flight: Input,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
    pub pause: bool,
    pub map: bool,
    pub fullscreen: bool,
}

pub struct Devices {
    pads: Option<Gilrs>,
    /// The device last touched, so prompts show the right buttons.
    pub on_gamepad: bool,
}

impl Devices {
    pub fn new() -> Self {
        let pads = Gilrs::new().map_err(|e| eprintln!("no gamepad support: {e}")).ok();
        Self { pads, on_gamepad: false }
    }

    pub fn poll(&mut self) -> Controls {
        let key = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_pressed(k));
        let held = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_down(k));
        let axis = |neg: &[KeyCode], pos: &[KeyCode]| held(pos) as i32 as f32 - held(neg) as i32 as f32;
        if get_last_key_pressed().is_some() {
            self.on_gamepad = false;
        }
        let mut c = Controls {
            flight: Input {
                turn: axis(&[KeyCode::A, KeyCode::Left], &[KeyCode::D, KeyCode::Right]),
                throttle: axis(&[KeyCode::S, KeyCode::Down], &[KeyCode::W, KeyCode::Up]),
                burner: held(&[KeyCode::LeftShift, KeyCode::RightShift]),
                fire: held(&[KeyCode::Space]),
                missile: held(&[KeyCode::J]),
                bomb: held(&[KeyCode::K]),
                swap: key(&[KeyCode::Q]),
            },
            up: key(&[KeyCode::W, KeyCode::Up]),
            down: key(&[KeyCode::S, KeyCode::Down]),
            left: key(&[KeyCode::A, KeyCode::Left]),
            right: key(&[KeyCode::D, KeyCode::Right]),
            confirm: key(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]),
            back: key(&[KeyCode::Escape, KeyCode::Backspace]),
            pause: key(&[KeyCode::Escape]),
            map: key(&[KeyCode::Tab]),
            fullscreen: key(&[KeyCode::F11]),
        };

        let Some(pads) = &mut self.pads else { return c };
        while let Some(e) = pads.next_event() {
            let EventType::ButtonPressed(b, _) = e.event else { continue };
            self.on_gamepad = true;
            match b {
                Button::DPadUp => c.up = true,
                Button::DPadDown => c.down = true,
                Button::DPadLeft => c.left = true,
                Button::DPadRight => c.right = true,
                Button::South => c.confirm = true,
                Button::East => c.back = true,
                Button::Start => c.pause = true,
                Button::Select => c.map = true,
                // Taps shorter than a frame still count.
                Button::West => c.flight.missile = true,
                Button::North => c.flight.swap = true,
                _ => {}
            }
        }
        for (_, pad) in pads.gamepads() {
            let stick = pad.value(Axis::LeftStickX);
            let dead = 0.18;
            if stick.abs() > dead {
                self.on_gamepad = true;
                c.flight.turn += stick.signum() * (stick.abs() - dead) / (1.0 - dead);
            }
            c.flight.turn += pad.is_pressed(Button::DPadRight) as i32 as f32;
            c.flight.turn -= pad.is_pressed(Button::DPadLeft) as i32 as f32;
            let pull = |b| pad.button_data(b).map_or(0.0, |d| d.value());
            c.flight.throttle += pull(Button::RightTrigger2) - pull(Button::LeftTrigger2);
            c.flight.burner |= pad.is_pressed(Button::South);
            c.flight.fire |= pad.is_pressed(Button::RightTrigger);
            c.flight.missile |= pad.is_pressed(Button::West);
            c.flight.bomb |= pad.is_pressed(Button::East);
        }
        c.flight.turn = c.flight.turn.clamp(-1.0, 1.0);
        c.flight.throttle = c.flight.throttle.clamp(-1.0, 1.0);
        c
    }
}
