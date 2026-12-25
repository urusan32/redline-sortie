//! Who speaks when in the final battles. Reads events, never changes them.

use super::{Event, Finale, Foe, Phase, Sense};
use crate::data::{Line, Script};
use crate::radio::read_time;
use crate::world::{DT, JetState};
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Debug)]
pub struct Spoken {
    pub id: &'static str,
    pub line: Line,
    pub time: f32,
    length: f32,
}

pub struct Talk {
    script: Script,
    queue: VecDeque<&'static str>,
    current: Option<Spoken>,
    said: HashSet<&'static str>,
}

impl Talk {
    pub fn new(script: Script) -> Self {
        Self { script, queue: VecDeque::new(), current: None, said: HashSet::new() }
    }

    pub fn current(&self) -> Option<&Spoken> {
        self.current.as_ref()
    }

    pub fn silent(&self) -> bool {
        self.current.is_none() && self.queue.is_empty()
    }

    /// Queues lines that each play at most once.
    fn say(&mut self, ids: &[&'static str]) {
        for &id in ids {
            if self.said.insert(id) {
                self.queue.push_back(id);
            }
        }
    }

    fn play(&mut self, id: &'static str) {
        let line = self.script.get(id).unwrap_or_else(|| panic!("script.toml has no line '{id}'")).clone();
        let length = read_time(&line.text);
        self.current = Some(Spoken { id, line, time: 0.0, length });
    }

    /// Call once per step, straight after it.
    pub fn update(&mut self, f: &Finale) {
        for e in &f.events {
            self.hear(f, *e);
        }
        if let Some(c) = &mut self.current {
            c.time += DT;
            if c.time >= c.length {
                self.current = None;
            }
        }
        // Nothing gets through while the machine holds the radio.
        if f.denied(Sense::Speak) {
            self.current = None;
            return;
        }
        if self.current.is_none()
            && !matches!(f.jet.state, JetState::Down { .. })
            && let Some(id) = self.queue.pop_front()
        {
            self.play(id);
        }
    }

    fn hear(&mut self, f: &Finale, e: Event) {
        match e {
            Event::Phase(p) => {
                self.queue.clear();
                match p {
                    Phase::Join => self.say(&["fs_01", "fs_02", "fs_03", "fs_04"]),
                    Phase::Masks => self.say(&["fs_05", "fs_06"]),
                    // The last mask's line comes first; see `MaskBroken`.
                    Phase::Open => {}
                    Phase::Dying => self.say(&["fs_10"]),
                    Phase::Clamps => self.say(&["ft_01"]),
                    Phase::Arrival => self.say(&["ft_07"]),
                    Phase::Fight(0) => self.say(&["ft_08"]),
                    Phase::Fight(1) => self.say(&["ft_11"]),
                    Phase::Fight(_) => self.say(&["ft_12", "ft_13"]),
                    Phase::Breach => self.say(&["ft_14", "ft_15"]),
                    Phase::Escape => self.say(&["ft_16", "ft_17"]),
                    Phase::Clear if f.foe == Foe::Serpent => self.say(&["fs_11", "fs_12", "fs_13"]),
                    Phase::Clear => self.say(&["ft_18", "ft_19"]),
                }
                if p == Phase::Open {
                    let last = ["fs_see", "fs_hear", "fs_speak"].into_iter().filter(|id| !self.said.contains(id));
                    let last: Vec<_> = last.collect();
                    self.say(&last);
                    self.say(&["fs_09"]);
                }
            }
            Event::MaskBroken { sense, .. } if f.phase == Phase::Masks => self.say(&[match sense {
                Sense::See => "fs_see",
                Sense::Hear => "fs_hear",
                Sense::Speak => "fs_speak",
            }]),
            Event::ClampCut { left, .. } => {
                let lines = ["ft_02", "ft_03", "ft_04", "ft_05", "ft_06"];
                self.say(&lines[(f.clamps.len() - 1 - left).min(4)..][..1]);
            }
            Event::Reared { .. } => self.aside("fs_07"),
            Event::Coiled => self.aside("fs_08"),
            Event::Shrug { .. } => self.aside("ft_09"),
            Event::Caught => self.aside("ft_10"),
            Event::PlayerDown { .. } => {
                self.queue.clear();
                self.play(if f.foe == Foe::Serpent { "fs_die" } else { "ft_die" });
            }
            _ => {}
        }
    }

    /// Only worth saying straight away.
    fn aside(&mut self, id: &'static str) {
        if self.silent() {
            self.say(&[id]);
        }
    }
}
