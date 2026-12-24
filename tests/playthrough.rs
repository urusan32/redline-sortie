//! Whole missions flown by the autopilot, checked tick by tick.

use redline_sortie::{
    autopilot::Autopilot,
    data::{Defs, JetKind},
    level::Level,
    radio::{Radio, debrief},
    world::{DT, Event, Input, Outcome, World},
};
use std::sync::Arc;

struct Run {
    world: World,
    lines: Vec<(f32, &'static str)>,
    inputs: Vec<Input>,
    called: bool,
}

fn load() -> (Arc<Defs>, Arc<Level>) {
    (Arc::new(Defs::load()), Arc::new(Level::load()))
}

/// `patience` is how long the pilot leaves the primary targets standing.
fn fly(kind: JetKind, seed: u32, minutes: f32, patience: f32) -> Run {
    fly_with(kind, seed, minutes, Autopilot::new(patience))
}

fn fly_with(kind: JetKind, seed: u32, minutes: f32, mut pilot: Autopilot) -> Run {
    let (defs, level) = load();
    let mut world = World::new(defs.clone(), level, kind, seed);
    let mut radio = Radio::new(defs.script.clone(), seed);
    let (mut lines, mut inputs, mut last) = (vec![], vec![], None);
    for _ in 0..(minutes * 60.0 / DT) as usize {
        let input = pilot.fly(&world);
        inputs.push(input);
        world.step(input);
        radio.update(&world, DT);
        let j = &world.jet;
        assert!(j.pos.is_finite() && j.vel.is_finite() && j.heading.is_finite());
        assert!(j.fuel >= 0.0 && j.hull >= 0.0 && j.fuel <= world.def().fuel);
        let now = radio.current().map(|p| p.id);
        if now != last {
            lines.extend(now.map(|id| (world.clock, id)));
            last = now;
        }
        if world.outcome != Outcome::Playing {
            break;
        }
    }
    Run { called: radio.said("cv_01"), world, lines, inputs }
}

fn report(kind: JetKind, r: &Run) {
    let s = r.world.score();
    println!(
        "{kind:?}: {:?} at {:.0}s, {} lost, {} pads lost, {} kills, convoy {:?}, score {} rank {}",
        r.world.outcome,
        r.world.clock,
        r.world.stats.jets_lost,
        r.world.stats.pads_lost,
        r.world.stats.kills,
        r.world.convoy,
        s.total,
        s.rank
    );
}

fn winnable(kind: JetKind, patience: f32) {
    winnable_at(kind, patience, 0.0);
}

fn winnable_at(kind: JetKind, patience: f32, pace: f32) {
    let runs: Vec<Run> = std::thread::scope(|s| {
        let jobs: Vec<_> = (1..=6)
            .map(|seed| s.spawn(move || fly_with(kind, seed, 25.0, Autopilot::steady(patience, pace))))
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    runs.iter().for_each(|r| report(kind, r));
    let wins = runs.iter().filter(|r| r.world.outcome == Outcome::Won).count();
    assert!(wins >= 5, "{kind:?} won only {wins} of 6");
}

#[test]
fn kestrel_can_win() {
    winnable(JetKind::Kestrel, 0.0);
}

#[test]
fn bulwark_can_win() {
    winnable(JetKind::Bulwark, 0.0);
}

/// The nearest thing here to a person playing: a target every 45 seconds.
#[test]
fn kestrel_can_win_steadily() {
    winnable_at(JetKind::Kestrel, 90.0, 45.0);
}

#[test]
fn bulwark_can_win_steadily() {
    winnable_at(JetKind::Bulwark, 90.0, 45.0);
}

/// The late game, with bombers inbound and every bay at its full Dart cap.
#[test]
fn kestrel_can_win_from_behind() {
    winnable(JetKind::Kestrel, 480.0);
}

#[test]
fn bulwark_can_win_from_behind() {
    winnable(JetKind::Bulwark, 480.0);
}

#[test]
fn replaying_the_inputs_gives_the_same_mission() {
    let run = fly(JetKind::Kestrel, 3, 6.0, 480.0);
    let (defs, level) = load();
    let mut again = World::new(defs, level, JetKind::Kestrel, 3);
    run.inputs.iter().for_each(|&i| again.step(i));
    assert_eq!(again.jet.pos, run.world.jet.pos);
    assert_eq!(again.clock, run.world.clock);
    assert_eq!(again.score(), run.world.score());
}

#[test]
fn story_lines_play_in_order_and_once() {
    let run = fly(JetKind::Kestrel, 2, 25.0, 480.0);
    for (t, id) in &run.lines {
        println!("{t:6.1}  {id}");
    }
    let at = |id: &str| run.lines.iter().position(|l| l.1 == id);
    let order = ["b1_01", "cv_01", "cv_02", "cv_03", "cv_04"];
    let found: Vec<_> = order.iter().map(|id| at(id).unwrap_or_else(|| panic!("{id} never played"))).collect();
    assert!(found.is_sorted(), "{found:?}");
    if run.world.outcome == Outcome::Won {
        assert!(at("b7_03").is_some());
    }
}

#[test]
fn every_line_the_debrief_needs_exists() {
    let run = fly(JetKind::Bulwark, 1, 0.5, 0.0);
    for id in debrief(&run.world, true).into_iter().chain(["deb_03b", "deb_04a", "fail_01"]) {
        assert!(run.world.defs.script.contains_key(id), "{id}");
    }
    assert!(!run.called);
    assert_eq!(debrief(&run.world, false).last(), Some(&"deb_03a"));
}

#[test]
fn a_pilot_who_never_flies_home_loses_every_pad_and_the_mission() {
    let (defs, level) = load();
    let mut w = World::new(defs, level, JetKind::Kestrel, 1);
    let mut lost = false;
    for _ in 0..(40.0 * 60.0 / DT) as usize {
        w.step(Input { throttle: 1.0, turn: 1.0, ..Default::default() });
        lost |= w.events.contains(&Event::Lost);
        if w.outcome != Outcome::Playing {
            break;
        }
    }
    assert!(lost, "still {:?} with {} pads lost", w.outcome, w.stats.pads_lost);
}
