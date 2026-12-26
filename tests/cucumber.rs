//! Runs `features/*.feature` against the simulation.

use cucumber::{World as _, given, then, when};
use glam::{Vec2, vec2};
use redline_sortie::{
    data::{Defs, JetKind},
    finale::{Act, Event as Beat, Finale, Foe, Phase, Pod, SENSES, Seg},
    level::{Level, Surface},
    world::*,
};
use std::sync::Arc;

#[derive(cucumber::World)]
#[world(init = Self::new)]
struct Game {
    w: World,
    seen: Vec<Event>,
    fell_at: Vec2,
    /// Whether any aircraft has been outside the wall.
    strayed: bool,
    /// Where the last bomb of a scenario fell.
    bombed: Vec2,
    /// The final battle, for the scenarios about it.
    finale: Option<Finale>,
    /// Segments the machine started with, or whether a round was fired last.
    before: usize,
    /// How high the jet was.
    height: f32,
}

impl std::fmt::Debug for Game {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "clock {:.2}, {:?}", self.w.clock, self.w.jet)
    }
}

impl Game {
    fn new() -> Self {
        let w = World::new(Arc::new(Defs::load()), Arc::new(Level::load()), JetKind::Kestrel, 1);
        Self {
            w,
            seen: vec![],
            fell_at: Vec2::ZERO,
            strayed: false,
            bombed: Vec2::ZERO,
            finale: None,
            before: 0,
            height: 0.0,
        }
    }

    fn board(&mut self, name: &str) {
        let kind = if name == "Bulwark" { JetKind::Bulwark } else { JetKind::Kestrel };
        self.w = World::new(self.w.defs.clone(), self.w.level.clone(), kind, 1);
    }

    /// In level flight over empty farmland.
    fn airborne(&mut self, name: &str) {
        self.board(name);
        self.w.launched = true;
        let cruise = self.w.def().cruise;
        let j = &mut self.w.jet;
        j.state = JetState::Flying;
        j.pos = vec2(400.0, 900.0);
        j.heading = 0.0;
        j.vel = vec2(cruise, 0.0);
    }

    fn step(&mut self, seconds: f32, input: Input) {
        for _ in 0..(seconds / DT).round() as usize {
            self.w.step(input);
            self.seen.extend(self.w.events.iter().copied());
            let (low, high) = (Vec2::splat(EDGE), self.w.level.size() - EDGE);
            let inside = |p: Vec2| p.cmpge(low).all() && p.cmple(high).all();
            self.strayed |= !inside(self.w.jet.pos) || !self.w.planes.iter().all(|p| inside(p.pos));
            if let Some(Event::PlayerDown { pos, .. }) =
                self.w.events.iter().find(|e| matches!(e, Event::PlayerDown { .. }))
            {
                self.fell_at = *pos;
            }
        }
    }

    fn hit(&mut self, pos: Vec2, times: usize) {
        for _ in 0..times {
            self.w.bombs.push(Bomb { pos, vel: Vec2::ZERO, timer: 0.0, hostile: false });
        }
        self.step(DT, Input::default());
    }

    fn sites(&self, want: impl Fn(&Site) -> bool) -> Vec<Vec2> {
        self.w.sites.iter().filter(|s| want(s)).map(|s| s.pos).collect()
    }

    /// Has a bay build a Dart, then puts it where the scenario wants it.
    fn dart_at(&mut self, pos: Vec2) {
        self.w.clock = self.w.defs.level.timing.first_darts;
        for s in &mut self.w.sites {
            s.cd = if s.name == "bay_north" { 0.0 } else { 999.0 };
        }
        self.step(DT, Input::default());
        assert_eq!(self.w.planes.len(), 1);
        let p = &mut self.w.planes[0];
        p.pos = pos;
        p.heading = 0.0;
        self.w.step(Input::default());
    }
}

fn controls(name: &str) -> Input {
    match name {
        "minimum throttle" => Input { throttle: -1.0, ..Default::default() },
        "afterburner" => Input { burner: true, ..Default::default() },
        "cruise" | "rest" => Input::default(),
        other => panic!("no setting called {other}"),
    }
}

#[given(regex = r"^a (Kestrel|Bulwark) in flight$")]
fn in_flight(g: &mut Game, name: String) {
    g.airborne(&name);
}

#[given(regex = r"^a (Kestrel|Bulwark) in flight with (\d+) seconds of fuel$")]
fn in_flight_with_fuel(g: &mut Game, name: String, fuel: f32) {
    g.airborne(&name);
    g.w.jet.fuel = fuel;
}

#[given(regex = r"^a (Kestrel|Bulwark) in flight over a home pad at (\d+) units per second$")]
fn over_pad(g: &mut Game, name: String, speed: f32) {
    g.airborne(&name);
    let cruise = g.w.def().cruise;
    g.w.jet.pos = g.w.pads[0].pos - vec2(66.0, 0.0);
    g.w.jet.vel = vec2(speed, 0.0);
    g.w.jet.throttle = speed / cruise;
}

#[given(regex = r"^a (Kestrel|Bulwark) landed on a home pad with nothing left$")]
fn landed_empty(g: &mut Game, name: String) {
    g.board(&name);
    let j = &mut g.w.jet;
    (j.hull, j.fuel, j.rounds, j.missiles, j.bombs) = (1.0, 0.0, 0, 0, 0);
}

#[given("every pad is destroyed")]
fn no_pads(g: &mut Game) {
    g.w.pads.iter_mut().for_each(|p| p.state = PadState::Lost);
}

#[given("a Kestrel in flight facing a flak nest")]
fn facing_nest(g: &mut Game) {
    g.airborne("Kestrel");
    g.w.jet.pos = g.sites(|s| s.kind == Kind::Flak)[0] - vec2(500.0, 0.0);
}

#[given("a Kestrel in flight with a Dart ahead")]
fn dart_ahead(g: &mut Game) {
    g.airborne("Kestrel");
    let at = g.w.jet.pos + vec2(300.0, 0.0);
    g.dart_at(at);
}

#[given(regex = r"^a Kestrel in flight with a Dart (\d+) units away$")]
fn dart_away(g: &mut Game, gap: f32) {
    g.airborne("Kestrel");
    let at = g.w.jet.pos + vec2(gap, 0.0);
    g.dart_at(at);
}

/// Just short of an edge, and the heading that flies into it.
fn at_edge(g: &Game, side: &str) -> (Vec2, f32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let size = g.w.level.size();
    match side {
        "north" => (vec2(1200.0, 90.0), -FRAC_PI_2),
        "south" => (vec2(1200.0, size.y - 90.0), FRAC_PI_2),
        "east" => (vec2(size.x - 90.0, 1300.0), 0.0),
        _ => (vec2(90.0, 1300.0), PI),
    }
}

#[given(regex = r"^a Kestrel flying straight at the (\w+) edge$")]
fn jet_at_edge(g: &mut Game, side: String) {
    g.airborne("Kestrel");
    // The wall is under test, not the defences near it.
    g.w.sites.retain(|s| !s.kind.anti_air());
    let (pos, heading) = at_edge(g, &side);
    let speed = g.w.def().cruise;
    let j = &mut g.w.jet;
    (j.pos, j.heading, j.vel) = (pos, heading, heading_vec(heading) * speed);
}

#[given("a Dart flying straight at the north edge")]
fn dart_at_edge(g: &mut Game) {
    g.airborne("Kestrel");
    let (pos, heading) = at_edge(g, "north");
    g.dart_at(pos);
    let p = &mut g.w.planes[0];
    (p.pos, p.heading) = (pos, heading);
    // Breaking off, with the player behind it.
    g.w.jet.pos = pos + vec2(0.0, 400.0);
    p.ai = Ai::Break { time: 5.0, dir: 0.0 };
}

#[given("a Kestrel in flight with a Dart on top of it")]
fn dart_on_top(g: &mut Game) {
    g.airborne("Kestrel");
    let at = g.w.jet.pos;
    g.dart_at(at);
    g.w.planes[0].pos = g.w.jet.pos;
}

#[given("a Kestrel in flight with a Dart head on")]
fn dart_head_on(g: &mut Game) {
    g.airborne("Kestrel");
    let at = g.w.jet.pos + vec2(400.0, 0.0);
    g.dart_at(at);
    g.w.planes[0].heading = std::f32::consts::PI;
}

#[given("a Kestrel landed on a home pad")]
fn landed_full(g: &mut Game) {
    g.board("Kestrel");
}

#[given("a Kestrel landed on a home pad with half of everything")]
fn landed_half(g: &mut Game) {
    g.board("Kestrel");
    let d = g.w.def().clone();
    let j = &mut g.w.jet;
    (j.hull, j.fuel) = (d.hull / 2.0, d.fuel / 2.0);
    (j.rounds, j.missiles, j.bombs) = (d.rounds / 2, d.missiles / 2, d.bombs / 2);
}

#[given("a player who stays on the pad")]
fn parked(g: &mut Game) {
    g.board("Kestrel");
    g.w.launched = true;
    // Only the timetable matters here, so the pads cannot be lost.
    g.w.pads.iter_mut().for_each(|p| p.hull = f32::INFINITY);
}

#[given("half the launch bays are destroyed")]
fn half_the_bays(g: &mut Game) {
    for at in g.sites(|s| s.kind == Kind::Bay).into_iter().take(4) {
        g.hit(at, 1);
    }
    assert_eq!(g.w.alive_count(Kind::Bay), 4);
}

#[when(regex = r"^(\d+) seconds pass in the mission$")]
fn mission_time(g: &mut Game, seconds: f32) {
    g.step(seconds, Input::default());
}

#[then(regex = r"^(\d+) Mules? ha(?:s|ve) been launched$")]
fn mules(g: &mut Game, n: usize) {
    assert_eq!(g.seen.iter().filter(|e| matches!(e, Event::MuleLaunched { .. })).count(), n);
}

#[when("the player switches jets")]
fn switch(g: &mut Game) {
    // Held for a while: one press is one change.
    g.step(0.1, Input { swap: true, ..Default::default() });
    g.step(DT, Input::default());
}

#[when(regex = r"^the player turns hard for (\d+) seconds$")]
fn turn_hard(g: &mut Game, seconds: f32) {
    g.step(seconds, Input { turn: 1.0, throttle: 1.0, ..Default::default() });
}

#[then(regex = r"^the jet is inside the wall and flying away from the (\w+) edge$")]
fn bounced(g: &mut Game, side: String) {
    let (_, heading) = at_edge(g, &side);
    assert!(!g.strayed, "{g:?}");
    assert!(g.w.jet.vel.dot(heading_vec(heading)) < -200.0, "{g:?}");
    assert!(angle_diff(g.w.jet.heading, heading).abs() > 3.0, "{g:?}");
}

#[then("no damage was done")]
fn unhurt(g: &mut Game) {
    assert_eq!(g.w.jet.hull, g.w.def().hull);
}

#[then("the Dart has bounced")]
fn dart_bounced(g: &mut Game) {
    assert!(g.seen.iter().any(|e| matches!(e, Event::Bounced { player: false, .. })));
}

#[then(regex = r"^the (?:jet|Dart) never left the map$")]
fn stayed(g: &mut Game) {
    assert!(!g.strayed, "{g:?}");
}

#[then("neither aircraft is damaged")]
fn no_ram(g: &mut Game) {
    assert_eq!(g.w.jet.hull, g.w.def().hull);
    assert_eq!(g.w.planes[0].hull, g.w.defs.enemies.dart.hull);
}

#[then("the Dart has hit the player with gunfire")]
fn strafed(g: &mut Game) {
    assert!(g.w.jet.hull < g.w.def().hull);
}

#[then("the Dart is behind the player")]
fn dart_behind(g: &mut Game) {
    let to = g.w.planes[0].pos - g.w.jet.pos;
    assert!(to.dot(heading_vec(g.w.jet.heading)) < 0.0, "{to}");
}

#[then(regex = r"^the player is in a fully supplied (Kestrel|Bulwark)$")]
fn full_jet(g: &mut Game, name: String) {
    assert_eq!(g.w.def().name, name);
    is_full(g);
}

#[then("the player is in a Bulwark with about half of everything")]
fn half_jet(g: &mut Game) {
    let (j, d) = (&g.w.jet, g.w.def());
    assert_eq!(d.name, "Bulwark");
    // A tick or two of resupply has gone by.
    let shares = [
        j.hull / d.hull,
        j.fuel / d.fuel,
        j.rounds as f32 / d.rounds as f32,
        j.missiles as f32 / d.missiles as f32,
        j.bombs as f32 / d.bombs as f32,
    ];
    assert!(shares.iter().all(|s| (0.45..0.55).contains(s)), "{shares:?}");
}

#[then("the player is still in the Kestrel")]
fn same_jet(g: &mut Game) {
    assert_eq!(g.w.kind, JetKind::Kestrel);
}

#[when(regex = r"^the world steps for ([\d.]+) seconds? at (.+)$")]
fn steps(g: &mut Game, seconds: f32, setting: String) {
    g.step(seconds, controls(&setting));
}

#[when("the player throttles up")]
fn throttles_up(g: &mut Game) {
    g.step(DT, Input { throttle: 1.0, ..Default::default() });
}

#[when(regex = r"^(\d+) seconds pass while landed$")]
fn wait_landed(g: &mut Game, seconds: f32) {
    g.w.jet.state = JetState::Landed { pad: 0 };
    g.step(seconds, Input::default());
}

fn kind_of(site: &str) -> Kind {
    match site {
        "launch bay" => Kind::Bay,
        "flak nest" => Kind::Flak,
        "battery" => Kind::Battery,
        "gun" => Kind::Gun,
        "SAM site" => Kind::Sam,
        "fuel tank" => Kind::Fuel,
        "scrap heap" => Kind::Scrap,
        "generator" => Kind::Generator,
        "radar mast" => Kind::Mast,
        other => panic!("no site called {other}"),
    }
}

#[when(regex = r"^a bomb lands on a (.+)$")]
fn bomb_site(g: &mut Game, site: String) {
    let kind = kind_of(&site);
    g.bombed = g.sites(|s| s.kind == kind)[0];
    g.hit(g.bombed, 1);
}

#[then(regex = r"^that (.+) is (destroyed|standing)$")]
fn site_is(g: &mut Game, site: String, how: String) {
    let kind = kind_of(&site);
    let s = g.w.sites.iter().find(|s| s.kind == kind && s.pos == g.bombed).unwrap();
    assert_eq!(s.alive(), how == "standing");
}

#[when("a bomb lands on open ground")]
fn bomb_field(g: &mut Game) {
    g.hit(vec2(1200.0, 900.0), 1);
}

#[when("a bomb lands on the bridge")]
fn bomb_bridge(g: &mut Game) {
    let l = &g.w.level;
    let i = (0..l.ground.len()).filter(|&i| l.surface(i) == Surface::Bridge).nth(2).expect("a bridge");
    g.bombed = l.tile_centre(i);
    g.hit(g.bombed, 1);
}

#[when("a bomb lands in the river")]
fn bomb_river(g: &mut Game) {
    let at = vec2(g.w.level.river_x(700.0), 700.0);
    g.hit(at, 1);
}

#[then(regex = r"^exactly (\d+) tiles? (?:is|are) wrecked$")]
fn wrecked(g: &mut Game, n: usize) {
    assert_eq!(g.w.wrecks.len(), n, "{:?}", g.w.wrecks);
}

#[then("the bridge has collapsed there")]
fn collapsed(g: &mut Game) {
    assert!(g.w.wrecks.values().all(|&w| w == Wreck::Collapsed));
}

#[when("a cannon burst destroys a fuel tank")]
fn shoot_tank(g: &mut Game) {
    let pos = g.sites(|s| s.kind == Kind::Fuel)[0];
    g.bombed = pos;
    let bullet = Bullet { pos, vel: Vec2::ZERO, life: 1.0, damage: 100.0, cause: None };
    g.w.bullets.push(bullet);
    g.step(DT, Input::default());
}

#[then("the tank beside it is destroyed too")]
fn chain(g: &mut Game) {
    let pair: Vec<_> = g.w.sites.iter().filter(|s| s.kind == Kind::Fuel && s.pos.distance(g.bombed) < 40.0).collect();
    assert_eq!(pair.len(), 2);
    assert!(pair.iter().all(|s| !s.alive()));
}

#[given("a Kestrel circling a SAM site")]
fn near_sam(g: &mut Game) {
    g.airborne("Kestrel");
    let at = g.sites(|s| s.kind == Kind::Sam)[0];
    // Only this one site matters.
    g.w.sites.retain(|s| s.pos == at || s.primary());
    g.w.jet.pos = at - vec2(300.0, 0.0);
}

#[then(regex = r"^(\d+) enemy missiles? ha(?:s|ve) been fired$")]
fn sams(g: &mut Game, n: usize) {
    assert_eq!(g.seen.iter().filter(|e| matches!(e, Event::SamFired { .. })).count(), n);
}

#[given("a Kestrel in flight with an enemy missile ahead")]
fn seeker_ahead(g: &mut Game) {
    g.airborne("Kestrel");
    let pos = g.w.jet.pos + vec2(320.0, 0.0);
    let heading = std::f32::consts::PI;
    g.w.seekers.push(Missile { pos, vel: Vec2::ZERO, heading, life: 4.0, target: 0 });
}

#[when("the player holds the trigger for 1 second")]
fn trigger(g: &mut Game) {
    g.step(1.0, Input { fire: true, ..Default::default() });
}

#[then("the enemy missile is gone")]
fn seeker_gone(g: &mut Game) {
    assert!(g.w.seekers.is_empty());
}

#[then(regex = r"^the jet has (\d+) hull left$")]
fn jet_hull(g: &mut Game, hull: f32) {
    assert_eq!(g.w.jet.hull, hull);
}

#[given(regex = r"^a Kestrel in flight far from (\d+) Darts$")]
fn many_darts(g: &mut Game, n: usize) {
    g.airborne("Kestrel");
    let at = g.w.jet.pos + vec2(1500.0, 0.0);
    g.dart_at(at);
    let first = g.w.planes[0].clone();
    for i in 1..n {
        let mut p = first.clone();
        p.id = 1000 + i as u32;
        p.pos.x += 60.0 * i as f32;
        p.ai = Ai::Patrol;
        g.w.planes.push(p);
    }
    g.step(DT, Input::default());
}

#[then(regex = r"^(\d+) Darts are hunting the player$")]
fn hunting(g: &mut Game, n: usize) {
    assert_eq!(g.w.planes.iter().filter(|p| p.ai != Ai::Patrol).count(), n);
}

#[when("every flak nest is destroyed")]
fn bomb_nests(g: &mut Game) {
    for at in g.sites(|s| s.kind == Kind::Flak) {
        g.hit(at, 1);
    }
}

#[when("the radar mast is destroyed")]
fn bomb_mast(g: &mut Game) {
    let at = g.sites(|s| s.kind == Kind::Mast)[0];
    g.hit(at, 2);
    g.step(DT, Input::default());
}

#[when("every primary target is destroyed")]
fn bomb_primaries(g: &mut Game) {
    for at in g.sites(|s| s.primary()) {
        g.hit(at, 4);
    }
}

#[when(regex = r"^a cannon round hits a (.+)$")]
fn shoot_site(g: &mut Game, site: String) {
    let kind = kind_of(&site);
    let pos = g.sites(|s| s.kind == kind)[0];
    let damage = g.w.defs.weapons.cannon.damage;
    g.w.bullets.push(Bullet { pos, vel: Vec2::ZERO, life: 1.0, damage, cause: None });
    g.step(DT, Input::default());
}

#[when(regex = r"^the player holds the missile button for (\d+) seconds?$")]
fn hold_missile(g: &mut Game, seconds: f32) {
    g.step(seconds, Input { missile: true, ..Default::default() });
}

#[when("the convoy is destroyed")]
fn destroy_convoy(g: &mut Game) {
    g.w.clock = g.w.defs.level.timing.convoy;
    g.step(DT, Input::default());
    assert_eq!(g.w.convoy, Convoy::Rolling);
    for at in g.w.vehicles.iter().filter(|v| v.kind == Kind::Truck).map(|v| v.pos).collect::<Vec<_>>() {
        g.hit(at, 1);
    }
}

#[when("the player lands on a pad")]
fn land(g: &mut Game) {
    g.w.jet.pos = g.w.pads[0].pos;
    g.w.jet.vel = vec2(90.0, 0.0);
    g.w.jet.throttle = 0.4;
    g.step(1.3, Input { turn: 1.0, throttle: -1.0, ..Default::default() });
}

#[then("the jet is destroyed")]
fn is_destroyed(g: &mut Game) {
    assert!(matches!(g.w.jet.state, JetState::Down { .. }), "{g:?}");
}

#[then(regex = r"^the player respawns at the nearest supply pad after (\d+) seconds$")]
fn respawns(g: &mut Game, seconds: f32) {
    let pad = g.w.nearest_pad(g.fell_at).expect("a pad");
    let mut waited = 0.0;
    // One second had already passed since the fuel ran out.
    while !g.w.flying() && waited < seconds + 1.0 {
        g.step(DT, Input::default());
        waited += DT;
    }
    assert!((waited - (seconds - 1.0)).abs() < 0.1, "took {waited} more seconds");
    assert!(g.seen.contains(&Event::Respawned));
    assert!(g.w.jet.pos.distance(g.w.pads[pad].pos) < 5.0);
    assert_eq!(g.w.jet.hull, g.w.def().hull);
}

#[then("the jet is landed")]
fn is_landed(g: &mut Game) {
    assert!(matches!(g.w.jet.state, JetState::Landed { .. }), "{g:?}");
}

#[then("the jet is flying")]
fn is_flying(g: &mut Game) {
    assert!(g.w.flying(), "{g:?}");
}

#[then("the jet is fully supplied")]
fn is_full(g: &mut Game) {
    let (j, d) = (&g.w.jet, g.w.def());
    assert_eq!((j.hull, j.fuel, j.rounds, j.missiles, j.bombs), (d.hull, d.fuel, d.rounds, d.missiles, d.bombs));
}

#[then("the guns, missiles and bombs are full")]
fn ammo_is_full(g: &mut Game) {
    let (j, d) = (&g.w.jet, g.w.def());
    assert_eq!((j.rounds, j.missiles, j.bombs), (d.rounds, d.missiles, d.bombs));
}

#[then(regex = r"^the fuel is about (\d+) seconds$")]
fn fuel_is(g: &mut Game, want: f32) {
    assert!((g.w.jet.fuel - want).abs() < 1.5, "{} seconds", g.w.jet.fuel);
}

#[then(regex = r"^(\d+) flak nests are left$")]
fn nests_left(g: &mut Game, n: usize) {
    assert_eq!(g.w.alive_count(Kind::Flak), n);
}

#[then(regex = r"^the forward pad is (open|closed)$")]
fn forward_is(g: &mut Game, state: String) {
    let want = if state == "open" { PadState::Open } else { PadState::Closed };
    assert_eq!(g.w.pads.iter().find(|p| p.forward).unwrap().state, want);
}

#[then("no missile has been fired")]
fn no_missile(g: &mut Game) {
    assert!(g.w.missiles.is_empty());
    assert_eq!(g.w.jet.missiles, g.w.def().missiles);
}

#[then("the Dart is destroyed")]
fn dart_dead(g: &mut Game) {
    assert!(g.seen.iter().any(|e| matches!(e, Event::Destroyed { kind: Kind::Dart, .. })));
}

#[then(regex = r"^the (launch bay|flak nest) has ([\d.]+) hull left$")]
fn site_hull(g: &mut Game, site: String, hull: f32) {
    let kind = kind_of(&site);
    let left = g.w.sites.iter().find(|s| s.kind == kind).unwrap().hull;
    assert!((left - hull).abs() < 0.01, "{left}");
}

#[then("the Dart is hunting the player")]
fn dart_hunts(g: &mut Game) {
    assert_ne!(g.w.planes[0].ai, Ai::Patrol);
}

#[then("the Dart is on patrol")]
fn dart_patrols(g: &mut Game) {
    assert_eq!(g.w.planes[0].ai, Ai::Patrol);
}

#[then(regex = r"^each bay builds a Dart every (\d+) seconds$")]
fn dart_rate(g: &mut Game, seconds: f32) {
    assert_eq!(g.w.dart_interval(), seconds);
}

#[then(regex = r"^the mission is (won|lost|still being played)$")]
fn mission_is(g: &mut Game, how: String) {
    let want = match how.as_str() {
        "won" => Outcome::Won,
        "lost" => Outcome::Lost,
        _ => Outcome::Playing,
    };
    assert_eq!(g.w.outcome, want, "{g:?}");
}

// --- the final battles --------------------------------------------------------

impl Game {
    fn f(&mut self) -> &mut Finale {
        self.finale.as_mut().expect("a final battle")
    }

    fn battle(&mut self, foe: Foe) {
        self.finale = Some(Finale::new(self.w.defs.clone(), JetKind::Kestrel, foe, 1));
    }

    /// Steps the battle with nothing able to hurt the jet.
    fn pass(&mut self, seconds: f32, input: Input) {
        for _ in 0..(seconds / DT).round() as usize {
            self.f().jet.shield = 1.0;
            self.f().step(input);
        }
    }

    fn bomb_at(&mut self, pos: Vec2) {
        self.f().bombs.push(Bomb { pos, vel: Vec2::ZERO, timer: 0.0, hostile: false });
        self.pass(DT, Input::default());
    }
}

fn sense(name: &str) -> usize {
    SENSES.iter().position(|s| format!("{s:?}") == name).expect("a sense")
}

#[given("the machine in flight with its masks on")]
fn machine(g: &mut Game) {
    g.battle(Foe::Serpent);
    while g.f().phase != Phase::Masks {
        g.pass(DT, Input::default());
    }
    g.before = g.f().serpent.segs.len();
}

#[given(regex = r#"^the "(\w+)" mask at half strength$"#)]
fn mask_half(g: &mut Game, name: String) {
    let full = g.w.defs.finale.serpent.mask;
    g.f().serpent.masks[sense(&name)] = full * 0.5;
}

#[when(regex = r#"^the "(\w+)" mask breaks$"#)]
fn mask_breaks(g: &mut Game, name: String) {
    let i = sense(&name);
    g.f().serpent.masks[i] = 1.0;
    // The others are out of the way, so only this one is hit.
    let keep: Vec<f32> = g.f().serpent.masks.to_vec();
    let at = g.f().serpent.segs.iter().find(|s: &&Seg| s.owner == i && s.face).unwrap().pos;
    g.bomb_at(at);
    if g.f().phase == Phase::Masks {
        for k in (0..3).filter(|&k| k != i) {
            g.f().serpent.masks[k] = keep[k];
        }
    }
}

#[then(regex = r"^the machine is (\d+) segments shorter$")]
fn shorter(g: &mut Game, n: usize) {
    assert_eq!(g.before - g.f().serpent.segs.len(), n);
}

#[then(regex = r"^(\d+) masks are left$")]
fn masks_left(g: &mut Game, n: usize) {
    assert_eq!(g.f().serpent.masks.iter().filter(|m| **m > 0.0).count(), n);
}

#[then(regex = r#"^the "(\w+)" mask is at (\d+) percent$"#)]
fn mask_at(g: &mut Game, name: String, percent: f32) {
    let share = g.f().serpent.masks[sense(&name)] / g.w.defs.finale.serpent.mask;
    assert!((share * 100.0 - percent).abs() < 1.0, "{share}");
}

#[when("a strike hits all three masks at their last")]
fn strikes_all(g: &mut Game) {
    let f = g.f();
    f.serpent.masks = [1.0; 3];
    let at = f.jet.pos + vec2(0.0, -300.0);
    f.serpent.segs.iter_mut().filter(|s| s.face).for_each(|s| s.pos = at);
    // It lands before the segments settle back into line.
    f.jet.state = JetState::Down { timer: 1.0 };
    g.bomb_at(at);
}

#[when("the jet follows through the gate")]
fn follows(g: &mut Game) {
    assert_eq!(g.f().phase, Phase::Gate);
    for _ in 0..(20.0 / DT) as usize {
        let Some(exit) = g.f().exit() else { return };
        let j = &mut g.f().jet;
        j.heading = angle_of(exit - j.pos);
        g.pass(DT, Input { throttle: 1.0, ..Default::default() });
    }
    panic!("the gate leads nowhere");
}

#[then(regex = r#"^the battle is in the "(\w+)"$"#)]
fn place_is(g: &mut Game, name: String) {
    assert_eq!(format!("{:?}", g.f().place), name);
}

#[given("Terra in her second stage")]
fn second_stage(g: &mut Game) {
    first_stage(g);
    g.f().terra.hull = 1.0;
    let at = g.f().terra.pos;
    g.bomb_at(at);
    follows(g);
    assert_eq!(g.f().phase, Phase::Fight(1));
}

#[when(regex = r"^the jet flies down for (\d+) seconds$")]
fn flies_down(g: &mut Game, seconds: f32) {
    g.height = g.f().jet.pos.y;
    let full = g.f().jet_def.hull;
    for _ in 0..(seconds / DT) as usize {
        let f = g.f();
        // Out of her way, so that only the platform is tested.
        f.terra.act = Act::Drift { time: 0.0 };
        f.jet.heading = std::f32::consts::FRAC_PI_2;
        (f.jet.shield, f.jet.hull) = (0.0, full);
        f.step(Input::default());
        assert!(!f.events.iter().any(|e| matches!(e, Beat::PlayerHit { .. })));
    }
}

#[then("the jet is higher than it was")]
fn higher(g: &mut Game) {
    let (now, before) = (g.f().jet.pos.y, g.height);
    assert!(now < before, "{now} from {before}");
}

#[when(regex = r"^the jet loiters for (\d+) seconds$")]
fn loiters(g: &mut Game, seconds: f32) {
    g.f().jet.hull = g.f().jet_def.hull;
    for _ in 0..(seconds / DT) as usize {
        g.f().jet.shield = 0.0;
        g.f().step(Input { turn: 1.0, ..Default::default() });
    }
}

#[then("the jet is unharmed")]
fn unharmed(g: &mut Game) {
    assert_eq!(g.f().hull_frac(), 1.0);
}

#[when(regex = r"^a wall of wind reaches a jet (in|outside) its gap$")]
fn wall_of_wind(g: &mut Game, side: String) {
    let time = g.w.defs.finale.terra.gust_charge;
    let f = g.f();
    f.terra.act = Act::Gust { time, gaps: [120.0; 3], caught: 0 };
    f.tumble = 0.0;
    f.jet.shield = 0.0;
    f.jet.heading = -std::f32::consts::FRAC_PI_2;
    f.jet.pos = vec2(if side == "in" { 120.0 } else { -120.0 }, f.terra.pos.y + 150.0);
    for _ in 0..30 {
        f.step(Input::default());
    }
}

#[when(regex = r"^the jet burns straight up for (\d+) seconds$")]
fn burns_up(g: &mut Game, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        let f = g.f();
        (f.jet.heading, f.jet.shield) = (-std::f32::consts::FRAC_PI_2, 1.0);
        f.boost = 1.0;
        f.step(Input { burner: true, throttle: 1.0, ..Default::default() });
        assert!(f.terra.pos.y < f.jet.pos.y - 100.0);
    }
}

#[then("she is still ahead of it")]
fn still_ahead(g: &mut Game) {
    assert!(g.f().terra.pos.y < g.f().jet.pos.y);
}

/// Starts one of Terra's attacks and flies straight up at `x` until it is over.
fn attack_at(g: &mut Game, x: f32, act: Act) {
    let f = g.f();
    f.terra.act = act;
    f.jet.hull = f.jet_def.hull;
    for _ in 0..(1.4 / DT) as usize {
        let f = g.f();
        (f.jet.pos.x, f.jet.heading, f.jet.shield) = (x, -std::f32::consts::FRAC_PI_2, 0.0);
        f.step(Input::default());
        if f.events.iter().any(|e| matches!(e, Beat::Bloomed { .. })) {
            return;
        }
    }
}

#[when(regex = r"^she blooms at a jet that stays (on its side|on the other side)$")]
fn blooms(g: &mut Game, side: String) {
    let c = g.w.defs.finale.climb.bloom_side;
    g.f().terra.bloom.x = c;
    attack_at(g, if side == "on its side" { c } else { -c }, Act::Bloom { time: 0.0 });
}

#[then("the jet is harmed")]
fn harmed(g: &mut Game) {
    assert!(g.f().hull_frac() < 1.0);
}

#[when("a row of petals comes down the shaft")]
fn petals(g: &mut Game) {
    g.f().bullets.clear();
    g.f().terra.bloom.x = 120.0;
    attack_at(g, -120.0, Act::Bloom { time: 0.0 });
}

#[when("the falling light comes down the shaft")]
fn falling_light(g: &mut Game) {
    // Her fourth attack from here, so wait for it.
    for _ in 0..(30.0 / DT) as usize {
        let f = g.f();
        (f.jet.shield, f.jet.heading) = (1.0, -std::f32::consts::FRAC_PI_2);
        f.step(Input::default());
        if matches!(f.terra.act, Act::Stars { .. }) {
            return;
        }
    }
    panic!("the light never fell");
}

#[then("none of it is lost against the walls")]
fn none_lost(g: &mut Game) {
    let half = g.w.defs.finale.climb.half_width;
    let f = g.f();
    assert!(!f.bullets.is_empty() || !f.marks.is_empty());
    for b in f.bullets.iter().filter(|b| b.cause.is_some()) {
        let time = (f.jet.pos.y - b.pos.y) / (b.vel.y + f.rise);
        assert!(time > 0.0 && (b.pos.x + b.vel.x * time).abs() < half, "{b:?}");
    }
    assert!(f.marks.iter().all(|m| m.pos.x.abs() + m.radius <= half + 1.0));
}

#[then("every row has one lane open, next to the last")]
fn lane_open(g: &mut Game) {
    let c = g.w.defs.finale.climb.clone();
    let lanes = (c.half_width / g.w.defs.finale.terra.star_radius) as usize;
    let wide = c.half_width * 2.0 / lanes as f32;
    let marks = &g.f().marks;
    assert_eq!(marks.len(), c.rain_rows * (lanes - 1));
    let open: Vec<usize> = marks
        .chunks(lanes - 1)
        .map(|row| {
            let taken: Vec<usize> = row.iter().map(|m| ((m.pos.x + c.half_width) / wide) as usize).collect();
            (0..lanes).find(|l| !taken.contains(l)).expect("an open lane")
        })
        .collect();
    assert!(open.windows(2).all(|w| w[0].abs_diff(w[1]) == 1), "{open:?}");
}

#[when("the jet recovers")]
fn recovers(g: &mut Game) {
    while g.f().tumble > 0.0 {
        g.f().step(Input::default());
    }
}

#[then("the jet points up the shaft")]
fn points_up(g: &mut Game) {
    let off = angle_diff(-std::f32::consts::FRAC_PI_2, g.f().jet.heading);
    assert!(off.abs() < 0.3, "{off}");
}

#[then(regex = r"^the jet (keeps|loses) control$")]
fn control(g: &mut Game, what: String) {
    assert_eq!(g.f().tumble > 0.0, what == "loses");
}

#[given("she has half of the stage left")]
fn half_left(g: &mut Game) {
    g.f().terra.hull = g.w.defs.finale.terra.hull[1] * 0.5;
}

#[then(regex = r"^she has (\d+) percent of the stage left$")]
fn stage_left(g: &mut Game, percent: f32) {
    let share = g.f().terra.hull / g.w.defs.finale.terra.hull[1];
    assert!((share * 100.0 - percent).abs() < 1.0, "{share}");
}

#[when("the jet is lost and comes back")]
fn lost_and_back(g: &mut Game) {
    g.f().jet.state = JetState::Down { timer: 0.1 };
    comes_back(g);
}

#[when("the jet comes back")]
fn comes_back(g: &mut Game) {
    while !g.f().flying() {
        g.f().step(Input::default());
    }
}

#[then(regex = r#"^the battle phase is "(\w+)"$"#)]
fn phase_is(g: &mut Game, name: String) {
    assert_eq!(format!("{:?}", g.f().phase), name);
}

#[when(regex = r#"^it takes away "(\w+)" while the jet has a target ahead$"#)]
fn takes_away(g: &mut Game, name: String) {
    let f = g.f();
    f.serpent.denial = Some((SENSES[sense(&name)], 6.0));
    f.jet.pos = vec2(0.0, 600.0);
    for _ in 0..60 {
        let f = g.f();
        f.jet.heading = angle_of(f.targets()[0].1 - f.jet.pos);
        g.pass(DT, Input::default());
    }
}

#[then(regex = r"^the jet (can|cannot) lock on$")]
fn locks(g: &mut Game, how: String) {
    assert_eq!(g.f().lock.is_some_and(|l| l.1 >= 1.0), how == "can");
}

#[given("the jet has nothing left")]
fn nothing_left(g: &mut Game) {
    (g.f().jet.missiles, g.f().jet.bombs) = (0, 0);
}

#[when("the jet flies through a pod")]
fn through_pod(g: &mut Game) {
    let pos = g.f().jet.pos;
    g.f().pods.push(Pod { pos, life: 9.0 });
    g.pass(DT, Input::default());
}

#[then(regex = r"^it has (\d+) missiles and (\d+) bombs$")]
fn it_has(g: &mut Game, missiles: u32, bombs: u32) {
    assert_eq!((g.f().jet.missiles, g.f().jet.bombs), (missiles, bombs));
}

#[when(regex = r"^the jet fires for (\d+) seconds$")]
fn fires(g: &mut Game, seconds: f32) {
    g.pass(seconds, Input { fire: true, turn: 1.0, ..Default::default() });
    g.before = 0;
    for _ in 0..30 {
        g.pass(DT, Input { fire: true, ..Default::default() });
        g.before += g.f().events.contains(&Beat::CannonFired) as usize;
    }
}

#[then("rounds are still leaving the gun")]
fn still_firing(g: &mut Game) {
    assert!(g.before > 0);
}

#[given("the platform on its clamps")]
fn on_clamps(g: &mut Game) {
    g.battle(Foe::Terra);
}

#[when(regex = r"^(\d+) seconds pass$")]
fn seconds_pass(g: &mut Game, seconds: f32) {
    g.pass(seconds, Input::default());
}

#[then(regex = r"^(\d+) clamps? (?:is|are) lit$")]
fn clamps_lit(g: &mut Game, n: usize) {
    assert_eq!(g.f().clamps.iter().filter(|c| c.lit && c.hull > 0.0).count(), n);
}

#[when("all five clamps are cut")]
fn cut_all(g: &mut Game) {
    for _ in 0..5 {
        g.pass(8.0, Input::default());
        let at = g.f().clamps.iter().find(|c| c.lit && c.hull > 0.0).expect("a lit clamp").pos;
        g.bomb_at(at);
    }
    g.pass(8.0, Input::default());
}

#[given("Terra in her first stage")]
fn first_stage(g: &mut Game) {
    on_clamps(g);
    cut_all(g);
    while g.f().phase != Phase::Fight(0) {
        g.pass(DT, Input::default());
    }
}

#[when("a missile hits her")]
fn missile_hits(g: &mut Game) {
    let pos = g.f().terra.pos;
    g.f().missiles.push(Missile { pos, vel: Vec2::ZERO, heading: 0.0, life: 1.0, target: 0 });
    g.pass(DT, Input::default());
    assert!(g.f().events.iter().any(|e| matches!(e, Beat::Shrug { .. })));
}

#[then(regex = r"^she has lost less than (\d+) percent of the stage$")]
fn barely_marked(g: &mut Game, percent: f32) {
    let lost = 1.0 - g.f().terra.hull / g.w.defs.finale.terra.hull[0];
    assert!(lost > 0.0 && lost * 100.0 < percent, "{lost}");
}

#[when("the wind passes over the jet")]
fn wind_passes(g: &mut Game) {
    let time = g.w.defs.finale.terra.gale_charge;
    let f = g.f();
    f.jet.shield = 0.0;
    f.jet.pos = f.terra.pos + vec2(300.0, 0.0);
    f.terra.act = Act::Gale { time, angle: 0.0, dir: 1.0, caught: false };
    f.step(Input::default());
}

#[then("the jet is out of control")]
fn out_of_control(g: &mut Game) {
    assert!(g.f().tumble > 0.0);
    let before = g.f().jet.heading;
    g.f().step(Input { turn: -1.0, ..Default::default() });
    assert!(angle_diff(before, g.f().jet.heading) > 0.0, "the stick still works");
}

#[given("the run from the blast")]
fn the_run(g: &mut Game) {
    first_stage(g);
    while g.f().phase != Phase::Escape {
        if g.f().phase == Phase::Gate {
            follows(g);
        }
        g.f().terra.hull = 1.0;
        let at = g.f().terra.pos;
        g.bomb_at(at);
    }
}

#[when("the jet throttles back until it is lost")]
fn dawdles(g: &mut Game) {
    for _ in 0..(30.0 / DT) as usize {
        g.f().step(Input { throttle: -1.0, ..Default::default() });
        if !g.f().flying() {
            return;
        }
    }
    panic!("the blast never caught it");
}

#[then("the jet is at the start of the run")]
fn at_start(g: &mut Game) {
    assert!(g.f().jet.pos.x < 50.0, "{:?}", g.f().jet.pos);
}

fn main() {
    // `cargo test` passes its own flags along; cucumber should not see them.
    futures::executor::block_on(Game::cucumber().with_default_cli().fail_on_skipped().run_and_exit("features"));
}
