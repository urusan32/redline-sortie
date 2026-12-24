# Redline Sortie: working notes

Top-down air combat in Rust and macroquad. README.md covers playing and editing
data; this file covers what is not obvious from the code.

## Where things stand

- The first draft (menu and Level 1) matched the design document. The user found
  it worked to spec but was not much fun, so **their playtesting notes outrank
  the document**. Do not redesign ahead of those notes.
- First round of notes, done. Keep these unless the user says otherwise:
  - Flight is tight, not floaty: high `grip` and `turn_response`, and a camera
    that never trails the jet (only its look-ahead eases).
  - Missiles lock well past the screen edge, in a wide cone. `range` in
    `weapons.toml` stays inside `radar_range` in `jets.toml`.
  - No mid-air collisions. Darts fire a burst as they close, then fly past.
  - The map edge is a wall that player and enemy planes bounce off. Only planes
    leaving for good (retreat, or a Mule that is done) cross it, going east.
    Trucks still drive in from beyond it.
  - Kestrel has 6 bombs, up from 4, because the Bulwark was far better.
  - Jets can be switched on any pad, keeping the same share of supplies.
- Second round, done: strong missiles are answered with more enemies, not weaker
  missiles. Darts build every 12 s, up to 4 per bay. Mules come in growing waves
  from 2:00 (`[mules]` in `level1.toml`); keep a lull between waves, because
  constant bombers would mean constant defending.
- Suspected pacing problem: with the document's hull values, the autopilot wins
  in about 1.6 minutes, before the first bombers (2:00) and the convoy (4:00). Par is
  12 minutes.
- Settled: slowing down over a pad is enough to land; one difficulty; macroquad.
- Chosen here, not in the document: pad hull, kill points, rank thresholds, the
  stepped `dart_cap`, fuel drain above cruise.
- In the document but not built: tracker music, control remapping, a Steam Deck
  build, a HUD strip in the letterbox. Collisions are brute force, not a spatial
  hash; entity counts are small enough.
- The story bible, script and design document are private claude.ai artifacts.
  If memory has no links, ask the user. The bible has campaign twists: keep
  spoilers out of the README and other public text.

## Commands

    cargo test && cargo clippy --all-targets && cargo fmt --check
    cargo test --test playthrough -- --nocapture --test-threads=1   # balance report
    cargo run -- --demo shots                                       # about 30 s

The balance report prints time, losses and score per run. Compare it before and
after any tuning change. The autopilot aims perfectly, so treat its times as a
floor, not as what a person will do.

`--demo` opens a window on the user's display and is silent. Look at the
screenshots after any visual change. It bypasses real input and audio; to check
those without disturbing the desktop, run the game under `Xephyr :77` with
`ALSA_CONFIG_PATH` pointing at a file containing `pcm.!default { type null }`,
send keys through libXtst, and capture with ffmpeg's `x11grab`.

## Architecture

    input.rs -> Input -> World::step (60 Hz) -> events + state
                                                  |-> radio.rs    who speaks
                                                  |-> view.rs     draws, particles
                                                  `-> mission.rs  sounds and mix

- The library (`lib.rs`: world, radio, level, data, autopilot) must not depend on
  macroquad, kira or the clock. The binary (`main.rs` and the rest) may.
- `World` is deterministic, and a test replays a mission to prove it. Use its
  `Rng`, never system randomness or time, and never iterate a `HashMap` in it.
- `World::events` is cleared every step. Consumers must read it after each step,
  not each frame.
- `radio.rs` never changes the world. Line text lives in `data/script.toml`,
  triggers in `radio.rs`.
- `main.rs` holds the `Scene` enum and menus; `story.rs` has the briefing, jet
  select, debrief and failure screens.
- Everything draws to a 640x360 canvas, scaled by whole numbers. One world unit
  is one canvas pixel; y points down; heading 0 is east.

## Recipes

- **New tuning value:** add the TOML key and the field in `data.rs`. A missing
  key panics at startup with the file and line.
- **New sprite:** add the PNG to `assets/sprites/` and its name to `sprites!` in
  `art.rs`; also to `TURNING` if it points somewhere (square, nose up).
- **New sound:** add the WAV and a line in `effects!` in `audio.rs` (loudness in
  dB, maximum voices).
- **New line:** add it to `script.toml` and trigger it from `hear` (events) or
  `watch` (positions) in `radio.rs`.
- **New enemy:** a `Kind`, a def in `data.rs` and `enemies.toml`, a `step_*` or
  `fly_*` in `world.rs`, then `view.rs`, the radar in `hud.rs`, and `sweep` for
  scoring.
- **New rule:** add a scenario in `features/`, with steps in `tests/cucumber.rs`.

## Traps

- **`tools/gen_art.py` with no arguments and `tools/gen_audio.py` overwrite every
  asset, including hand-made replacements.** Name the sprites you want
  (`gen_art.py kestrel dart`), and check `git status` first.
- `gen_map.py --force` discards edits made in Tiled.
- Assets load through `game_file!`, which reads the source tree the binary was
  built from and falls back to the embedded copy. A missing file therefore fails
  the build, not the run.
- Some tuning is still in code: radio trigger distances (`watch`), launch speeds
  (`take_off`, `respawn`), Mule bomb release (`fly_mule`), the wall's inset (`EDGE`).
- Scenarios quote real numbers (hull left, fuel used), and playthrough tests need
  5 wins in 6. A tuning change can fail them legitimately: update the numbers,
  but find out why if the autopilot stops winning.
- `draw_sketch_map` in `view.rs` hard-codes the forest and ridge tile ids, so
  reordering the tileset breaks it. Each tileset row is one 16-tile set, in the
  order given in `gen_art.py`.
- `glam` must stay on the version macroquad uses, or `Vec2` becomes two types.
- `level.rs` finds the map by file name. A second level needs that generalised,
  along with `level1.toml` in `Defs::load`.

## Voice rules for new lines

- The Elder never talks over combat. Jo and the Controller have the air.
- Radio lines stay under about 15 words.
- The Controller never says anything false, and suggests rather than orders.
- Lines marked `quiet` cut the radio hiss completely. That silence identifies the
  Controller, so nothing else may use it.
- The Controller is shown as `???` until she introduces herself in mission 2.
