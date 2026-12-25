//! Decides who speaks when. Reads world events, never changes the world.

use crate::data::{JetKind, Line, Script, Voice};
use crate::world::{Cause, Convoy, Event, JetState, Kind, PadState, Rng, World};
use std::collections::{HashSet, VecDeque};

/// Reactive lines keep at least this far apart; pad attacks skip the wait.
const REACTIVE_GAP: f32 = 20.0;
/// A story line that has waited this long is about something already past.
const STALE: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Weight {
    Story,
    /// Part of a conversation: never dropped, reordered or cut short.
    Scene,
    Reactive,
    Elder,
}

#[derive(Clone, Debug)]
struct Queued {
    id: &'static str,
    weight: Weight,
    waited: f32,
}

#[derive(Clone, Debug)]
pub struct Playing {
    pub id: &'static str,
    pub line: Line,
    pub time: f32,
    pub length: f32,
    weight: Weight,
}

/// How long a line stays up as a subtitle.
pub fn read_time(text: &str) -> f32 {
    1.3 + text.chars().count() as f32 * 0.052
}

pub struct Radio {
    script: Script,
    queue: VecDeque<Queued>,
    current: Option<Playing>,
    said: HashSet<&'static str>,
    last_reactive: Option<(&'static str, f32)>,
    time: f32,
    rng: Rng,
    first_mule: Option<u32>,
    darts_killed: u32,
    fuel_low: bool,
    fuel_critical: bool,
    hull_low: bool,
    clearer_at: Option<f32>,
    land_at: Option<f32>,
}

impl Radio {
    pub fn new(script: Script, seed: u32) -> Self {
        Self {
            script,
            queue: VecDeque::new(),
            current: None,
            said: HashSet::new(),
            last_reactive: None,
            time: 0.0,
            rng: Rng::new(seed),
            first_mule: None,
            darts_killed: 0,
            fuel_low: false,
            fuel_critical: false,
            hull_low: false,
            clearer_at: None,
            land_at: None,
        }
    }

    pub fn current(&self) -> Option<&Playing> {
        self.current.as_ref()
    }

    pub fn said(&self, id: &str) -> bool {
        self.said.contains(id)
    }

    fn push(&mut self, id: &'static str, weight: Weight) {
        self.queue.push_back(Queued { id, weight, waited: 0.0 });
    }

    /// Queues a line that plays at most once per mission.
    fn once(&mut self, id: &'static str) -> bool {
        let new = self.said.insert(id);
        if new {
            self.push(id, Weight::Story);
        }
        new
    }

    fn react(&mut self, options: &[&'static str], urgent: bool) {
        let waited = self.last_reactive.is_none_or(|(_, at)| self.time - at >= REACTIVE_GAP);
        if !urgent && (!waited || self.current.is_some() || !self.queue.is_empty()) {
            return;
        }
        let last = self.last_reactive.map(|l| l.0);
        let fresh: Vec<_> = options.iter().copied().filter(|&id| Some(id) != last).collect();
        if fresh.is_empty() {
            return;
        }
        let id = fresh[(self.rng.unit() * fresh.len() as f32) as usize % fresh.len()];
        self.last_reactive = Some((id, self.time));
        // Urgent calls go ahead of small talk, but never into the middle of a scene.
        let at = if urgent {
            self.queue.iter().rposition(|q| q.weight == Weight::Scene).map_or(0, |i| i + 1)
        } else {
            self.queue.len()
        };
        self.queue.insert(at, Queued { id, weight: Weight::Reactive, waited: 0.0 });
    }

    /// Call once per world step, straight after it.
    pub fn update(&mut self, w: &World, dt: f32) {
        self.time += dt;
        for e in &w.events {
            self.hear(w, *e);
        }
        self.watch(w);
        self.advance(w, dt);
    }

    fn hear(&mut self, w: &World, e: Event) {
        match e {
            Event::WheelsUp { first: true, .. } => {
                self.once("b1_01");
            }
            Event::WheelsUp { full, .. } => {
                if !self.once("b3_05") && !full {
                    self.react(&["land_c"], false);
                }
            }
            Event::Landed { first: true, .. } => {
                self.once("b3_03");
            }
            Event::Landed { fuel, hull, .. } => {
                if fuel < 0.05 {
                    self.react(&["land_a"], false);
                } else if hull < 0.15 {
                    self.react(&["land_b"], false);
                }
            }
            Event::Resupplied => {
                self.once("b3_04");
            }
            Event::JetSwapped { from, to } => {
                // Jo's jet select lines. She has already given the one for `from`.
                let line = |k| if k == JetKind::Kestrel { "brief_07a" } else { "brief_07b" };
                self.said.insert(line(from));
                self.once(line(to));
            }
            Event::RiverCrossed => {
                self.once("b2_01");
            }
            Event::MissileHit { .. } => {
                if w.events.iter().any(|e| matches!(e, Event::Destroyed { kind: Kind::Dart | Kind::Mule, .. })) {
                    self.once("b2_02");
                }
            }
            Event::SamFired { .. } => {
                self.once("aa_01");
            }
            Event::OutOfBombs => self.react(&["ammo_a"], false),
            Event::MuleLaunched { id } => {
                if self.once("b5_01") {
                    self.first_mule = Some(id);
                }
            }
            Event::MuleNearPad { id, pad } => {
                if w.pads[pad].forward {
                    self.react(&["pad_b"], true);
                } else if Some(id) != self.first_mule {
                    self.react(&["pad_a"], true);
                }
            }
            Event::PadHit { .. } => {
                self.once("b5_04");
            }
            Event::PadLost { pad } => {
                if w.pads[pad].forward {
                    self.react(&["pad_c"], true);
                } else if !w.pads.iter().any(|p| !p.forward && p.state == PadState::Open)
                    && w.pads.iter().any(|p| p.forward && p.state == PadState::Open)
                {
                    self.react(&["pad_d"], true);
                }
            }
            Event::ForwardPadOpened => {
                self.once("b4_04");
            }
            Event::ConvoyDestroyed => {
                self.once("cv_06");
            }
            Event::ConvoyEscaped => {
                if !w.primaries_down {
                    self.once("cv_07");
                }
            }
            Event::PrimariesDestroyed => {
                // Everything still waiting is about a fight that is over.
                self.queue.clear();
                self.clearer_at = None;
                self.once("b7_03");
                self.land_at = Some(self.time + 5.0);
            }
            Event::Destroyed { kind, .. } => match kind {
                Kind::Buggy => {
                    self.once("b1_03");
                }
                Kind::Dart => {
                    self.darts_killed += 1;
                    if self.darts_killed == 2 {
                        self.once("b2_03");
                    }
                }
                Kind::Mule => {
                    self.once("b5_03");
                }
                Kind::Flak if w.alive_count(Kind::Flak) == 0 => {
                    self.once("b4_03");
                }
                Kind::Flak => {
                    self.once("b4_02");
                }
                Kind::Mast if !w.primaries_down => {
                    self.once("b6_02");
                    self.clearer_at = Some(self.time + 10.0);
                }
                Kind::Bay if !w.primaries_down && w.alive_count(Kind::Bay) > 0 => {
                    self.once("b7_02");
                }
                _ => {}
            },
            Event::PlayerDown { cause, losses, .. } => self.elder(w, cause, losses),
            _ => {}
        }
    }

    /// The Elder corrects herself over the respawn, and has it to herself.
    fn elder(&mut self, w: &World, cause: Cause, losses: u32) {
        if w.nearest_pad(w.jet.pos).is_none() {
            // The mission is lost; the failure screen has her line.
            self.queue.clear();
            self.current = None;
            return;
        }
        let id = match (losses, cause) {
            (1, _) => "die_01",
            (3, _) => "die_06",
            (5, _) => "die_07",
            (6.., _) => "die_08",
            (_, Cause::Fuel) => "die_02",
            (_, Cause::Flak) => "die_03",
            (_, Cause::Gunfire) => "die_04",
        };
        // Whatever she cut across gets told again afterwards.
        if let Some(cut) = self.current.take()
            && matches!(cut.weight, Weight::Story | Weight::Scene)
        {
            self.queue.push_front(Queued { id: cut.id, weight: cut.weight, waited: 0.0 });
        }
        self.queue.retain(|q| q.weight != Weight::Reactive);
        self.play(id, Weight::Elder, Some(w.defs.level.timing.respawn));
    }

    /// Triggers that depend on where things are rather than on an event.
    fn watch(&mut self, w: &World) {
        if self.clearer_at.is_some_and(|t| self.time >= t) {
            self.clearer_at = None;
            self.once("b6_03");
        }
        if self.land_at.is_some_and(|t| self.time >= t) && w.flying() {
            self.land_at = None;
            self.once("b7_04");
        }

        let (fuel, hull) = (w.fuel_frac(), w.hull_frac());
        if w.flying() {
            if fuel <= 0.25 && !self.fuel_low {
                self.fuel_low = true;
                if !self.once("b3_01") {
                    self.react(&["fuel_a", "fuel_b"], false);
                }
            }
            if fuel <= 0.10 && !self.fuel_critical {
                self.fuel_critical = true;
                self.react(&["fuel_c"], false);
            }
            if hull < 0.30 && !self.hull_low {
                self.hull_low = true;
                self.react(&["hull_a", "hull_b"], false);
            }
        }
        self.fuel_low &= fuel <= 0.25;
        self.fuel_critical &= fuel <= 0.10;
        self.hull_low &= hull < 0.30;

        if !w.flying() || w.primaries_down {
            return;
        }
        let at = w.jet.pos;
        let near = |kind: Kind, range: f32| {
            w.vehicles.iter().any(|v| v.kind == kind && v.pos.distance(at) < range)
                || w.sites.iter().any(|s| s.kind == kind && s.alive() && s.pos.distance(at) < range)
        };
        if near(Kind::Buggy, 320.0) {
            self.once("b1_02");
        }
        if near(Kind::Flak, 560.0) {
            self.once("b4_01");
        }
        if near(Kind::Mast, 460.0) {
            self.once("b6_01");
        }
        if near(Kind::Bay, 540.0) {
            self.once("b7_01");
        }
        if self.said("b3_01")
            && fuel < 0.5
            && w.jet.vel.length() > w.defs.level.timing.land_speed * 1.25
            && w.nearest_pad(at).is_some_and(|p| w.pads[p].pos.distance(at) < 220.0)
        {
            self.once("b3_02");
        }

        if let Some(id) = self.first_mule
            && let Some(m) = w.planes.iter().find(|p| p.id == id)
            && let Some(pad) = m.target_pad
        {
            let goal = w.pads[pad].pos;
            if m.pos.distance(goal) < m.start.distance(goal) * 0.5 {
                self.once("b5_02");
            }
        }

        if w.clock >= w.defs.level.timing.convoy_call && self.said.insert("cv_01") {
            for id in ["cv_01", "cv_02", "cv_03", "cv_04"] {
                self.said.insert(id);
                self.push(id, Weight::Scene);
            }
        }
        let call_over = self.said("cv_01") && !self.queue.iter().any(|q| q.weight == Weight::Scene);
        if call_over && w.convoy == Convoy::Rolling && near(Kind::Truck, 420.0) {
            self.once("cv_05");
        }
    }

    fn play(&mut self, id: &'static str, weight: Weight, length: Option<f32>) {
        let line = self.script.get(id).unwrap_or_else(|| panic!("script.toml has no line '{id}'")).clone();
        let length = length.unwrap_or_else(|| read_time(&line.text));
        self.current = Some(Playing { id, line, time: 0.0, length, weight });
    }

    fn advance(&mut self, w: &World, dt: f32) {
        if let Some(p) = &mut self.current {
            p.time += dt;
            if p.time >= p.length {
                self.current = None;
            }
        }
        let down = matches!(w.jet.state, JetState::Down { .. });
        if self.current.is_some() || down {
            return;
        }
        for q in &mut self.queue {
            q.waited += dt;
        }
        // A scene ahead in the queue is no reason for a line to go stale, so
        // only what reaches the front too late is dropped.
        while let Some(q) = self.queue.pop_front() {
            if q.weight == Weight::Story && q.waited > STALE {
                continue;
            }
            self.play(q.id, q.weight, None);
            break;
        }
    }
}

/// The debrief, in order, for how this mission went.
pub fn debrief(w: &World, convoy_called: bool) -> Vec<&'static str> {
    let mut ids = vec!["deb_01", "deb_02"];
    ids.push(if w.stats.pads_lost == 0 { "deb_03a" } else { "deb_03b" });
    // A win before the call came in leaves nobody to wonder about.
    if convoy_called {
        ids.push(if w.convoy == Convoy::Destroyed { "deb_04a" } else { "deb_04b" });
        ids.extend(["deb_05", "deb_06", "deb_07"]);
    }
    ids
}

/// The name shown on subtitles. The Controller has not given hers yet.
pub fn speaker(v: Voice) -> &'static str {
    match v {
        Voice::Elder => "ELDER",
        Voice::Jo => "JO",
        Voice::Controller => "???",
        Voice::Terra => "TERRA",
        Voice::Pryce => "PRYCE",
        Voice::Crucible => "CRUCIBLE",
        Voice::Ledger => "LEDGER",
        Voice::Bellwether => "BELLWETHER",
    }
}
