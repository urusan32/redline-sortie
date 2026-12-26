//! The final battles, flown by a pilot and checked tick by tick.

use redline_sortie::{
    data::{Defs, JetKind},
    finale::{Event, Finale, Foe, Phase, Place, pilot::Pilot, talk::Talk},
    world::{DT, Input, angle_diff},
};
use std::f32::consts::PI;
use std::sync::Arc;

struct Run {
    f: Finale,
    lines: Vec<&'static str>,
    inputs: Vec<Input>,
    /// When each phase began.
    phases: Vec<(Phase, f32)>,
    /// Damage taken in the shaft, and the furthest the nose was from straight up
    /// there with the pilot in control.
    shaft_damage: f32,
    turned: f32,
}

fn fly(kind: JetKind, foe: Foe, seed: u32, care: f32) -> Run {
    let defs = Arc::new(Defs::load());
    let mut f = Finale::new(defs.clone(), kind, foe, seed);
    let mut talk = Talk::new(defs.script.clone());
    let mut pilot = Pilot::new(care, seed);
    let mut r = (vec![], vec![], vec![(f.phase, 0.0)]);
    let (mut shaft_damage, mut turned) = (0.0, 0.0f32);
    talk.update(&f);
    for _ in 0..(25.0 * 60.0 / DT) as usize {
        let input = pilot.fly(&f);
        r.1.push(input);
        f.step(input);
        talk.update(&f);
        if f.place == Place::Shaft && !f.gate_open() && f.flying() {
            for e in &f.events {
                if let Event::PlayerHit { damage, .. } = e {
                    shaft_damage += damage;
                }
            }
            if f.tumble <= 0.0 && f.phase_time > 1.0 {
                turned = turned.max(angle_diff(-PI / 2.0, f.jet.heading).abs().to_degrees());
            }
            // Nothing worth aiming at is ever left behind for long.
            if f.foe == Foe::Terra {
                assert!(f.terra.pos.y < f.jet.pos.y - 100.0, "the jet passed her");
            }
        }
        assert!(f.jet.pos.is_finite() && f.jet.vel.is_finite() && f.jet.heading.is_finite());
        assert!(f.serpent.segs.iter().all(|s| s.pos.is_finite()) && f.terra.pos.is_finite());
        if let Some(c) = talk.current()
            && r.0.last() != Some(&c.id)
        {
            r.0.push(c.id);
        }
        if r.2.last().unwrap().0 != f.phase {
            r.2.push((f.phase, f.clock));
        }
        if f.phase == Phase::Clear && talk.silent() {
            break;
        }
    }
    Run { f, lines: r.0, inputs: r.1, phases: r.2, shaft_damage, turned }
}

fn winnable(kind: JetKind, foe: Foe, care: f32) {
    let runs: Vec<Run> = std::thread::scope(|s| {
        let jobs: Vec<_> = (1..=6).map(|seed| s.spawn(move || fly(kind, foe, seed, care))).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    for r in &runs {
        let at: Vec<String> = r.phases.iter().map(|(p, t)| format!("{p:?} {t:.0}")).collect();
        println!(
            "{kind:?} {foe:?} care {care}: {:.0}s, {} lost, {:.0} damage in the shaft [{}]",
            r.f.clock,
            r.f.losses,
            r.shaft_damage,
            at.join(", ")
        );
        assert!(r.turned < 90.0, "it had to turn round in the shaft: {:.0} degrees", r.turned);
    }
    let wins = runs.iter().filter(|r| r.f.phase == Phase::Clear).count();
    assert!(wins >= 5, "{kind:?} beat {foe:?} only {wins} times in 6");
}

macro_rules! battles {
    ($($name:ident $kind:ident $foe:ident $care:literal),* $(,)?) => {
        $(#[test] fn $name() { winnable(JetKind::$kind, Foe::$foe, $care); })*
    };
}

battles! {
    kestrel_beats_the_serpent Kestrel Serpent 0.9,
    bulwark_beats_the_serpent Bulwark Serpent 0.9,
    kestrel_beats_terra Kestrel Terra 0.9,
    bulwark_beats_terra Bulwark Terra 0.9,
    a_careless_kestrel_beats_the_serpent Kestrel Serpent 0.5,
    a_careless_bulwark_beats_terra Bulwark Terra 0.5,
}

#[test]
fn replaying_the_inputs_gives_the_same_battle() {
    for foe in [Foe::Serpent, Foe::Terra] {
        let run = fly(JetKind::Kestrel, foe, 3, 0.8);
        let mut again = Finale::new(Arc::new(Defs::load()), JetKind::Kestrel, foe, 3);
        run.inputs.iter().for_each(|&i| again.step(i));
        assert_eq!(again.jet.pos, run.f.jet.pos);
        assert_eq!((again.clock, again.losses), (run.f.clock, run.f.losses));
    }
}

#[test]
fn the_story_is_told_in_order_and_to_the_end() {
    for (foe, order) in [
        (Foe::Serpent, vec!["fs_01", "fs_02", "fs_03", "fs_04", "fs_05", "fs_10", "fs_11", "fs_12", "fs_13"]),
        (
            Foe::Terra,
            vec!["ft_01", "ft_02", "ft_03", "ft_04", "ft_05", "ft_06", "ft_07", "ft_14", "ft_15", "ft_18", "ft_19"],
        ),
    ] {
        let run = fly(JetKind::Kestrel, foe, 2, 0.9);
        println!("{:?}", run.lines);
        let at = |id: &&str| run.lines.iter().position(|l| l == id).unwrap_or_else(|| panic!("{id} never played"));
        let found: Vec<_> = order.iter().map(at).collect();
        assert!(found.is_sorted(), "{found:?}");
    }
}
