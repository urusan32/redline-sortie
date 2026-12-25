//! Keyboard and gamepad, folded into one snapshot per frame.

use gilrs::{Axis, Button, EventType, Gilrs};
use macroquad::prelude::*;
use redline_sortie::world::Input;

/// How far a stick moves before it steers.
const DEAD: f32 = 0.18;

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

/// What the menu hints call each control on the device in use.
pub struct Hints {
    pub go: &'static str,
    pub back: &'static str,
    pub up_down: &'static str,
    pub sideways: &'static str,
}

impl Hints {
    pub fn new(gamepad: bool) -> Self {
        if gamepad {
            Self { go: "A", back: "B", up_down: "Up Down", sideways: "Left Right" }
        } else {
            Self { go: "Enter", back: "Esc", up_down: "W S", sideways: "A D" }
        }
    }
}

pub struct Devices {
    pads: Option<Gilrs>,
    /// The device last touched, so prompts show the right buttons.
    pub on_gamepad: bool,
    /// Which way the left stick was last pushed, so a push moves a menu once.
    stick: (i32, i32),
    /// Whether a stick is off centre. Only a new push counts as touching the
    /// gamepad, or a stick at rest off centre would hide the keyboard's prompts.
    steering: bool,
}

/// The stick as a menu direction, right and up positive. A push holds its
/// direction until it is mostly let go, so neither a stick resting near the edge
/// nor one held on the diagonal flickers.
fn notch(x: f32, y: f32, was: (i32, i32)) -> (i32, i32) {
    let along = x * was.0 as f32 + y * was.1 as f32;
    if along > 0.35 {
        was
    } else if x.abs().max(y.abs()) < 0.6 {
        (0, 0)
    } else if x.abs() > y.abs() {
        (x.signum() as i32, 0)
    } else {
        (0, y.signum() as i32)
    }
}

impl Devices {
    pub fn new() -> Self {
        let pads = Gilrs::new().map_err(|e| eprintln!("no gamepad support: {e}")).ok();
        Self { pads, on_gamepad: false, stick: (0, 0), steering: false }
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
        let (mut x, mut y) = (0.0f32, 0.0f32);
        for (_, pad) in pads.gamepads() {
            let stick = pad.value(Axis::LeftStickX);
            let tilt = pad.value(Axis::LeftStickY);
            x = if stick.abs() > x.abs() { stick } else { x };
            y = if tilt.abs() > y.abs() { tilt } else { y };
            if stick.abs() > DEAD {
                c.flight.turn += stick.signum() * (stick.abs() - DEAD) / (1.0 - DEAD);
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
        let steering = x.abs() > DEAD;
        self.on_gamepad |= steering && !self.steering;
        self.steering = steering;
        let (was, now) = (self.stick, notch(x, y, self.stick));
        self.stick = now;
        if now != was && now != (0, 0) {
            self.on_gamepad = true;
            c.left |= now.0 < 0;
            c.right |= now.0 > 0;
            c.up |= now.1 > 0;
            c.down |= now.1 < 0;
        }
        c.flight.turn = c.flight.turn.clamp(-1.0, 1.0);
        c.flight.throttle = c.flight.throttle.clamp(-1.0, 1.0);
        c
    }
}

#[cfg(test)]
mod tests {
    use super::notch;

    fn moves(path: &[(f32, f32)]) -> Vec<(i32, i32)> {
        let (mut was, mut out) = ((0, 0), vec![]);
        for &(x, y) in path {
            let now = notch(x, y, was);
            if now != was && now != (0, 0) {
                out.push(now);
            }
            was = now;
        }
        out
    }

    #[test]
    fn a_push_of_the_stick_moves_a_menu_once() {
        // Pushed up, wobbling at the edge, released, then pushed down.
        let path = [0.1, 0.5, 0.7, 0.55, 0.62, 1.0, 0.2, 0.0, -0.5, -0.8].map(|y| (0.0, y));
        assert_eq!(moves(&path), [(0, 1), (0, -1)]);
    }

    #[test]
    fn a_stick_held_on_the_diagonal_does_not_flicker() {
        assert_eq!(moves(&[(0.70, 0.71), (0.71, 0.70), (0.70, 0.71)]), [(0, 1)]);
    }
}
