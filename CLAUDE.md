# Redline Sortie: working notes

Top-down air combat in Rust and macroquad. README.md covers playing and editing
data, design.md is the full design, and this file covers what is not obvious from
the code.

## Where things stand

- **design.md is the design document.** It replaced the original on claude.ai,
  which is out of date. When a rule or number changes, update design.md too; its
  last section records what playtesting changed and why.
- The user's playtesting notes outrank any document. Six rounds are in. They
  call the core loop "pretty fun". Round three asked for harder, round four found
  that too hard for a first level: swamped by Darts. The peak number of Darts was
  fine, the build rate was not. Do not redesign ahead of their notes.
- **The two final battles are standalone missions** on the title menu, to move into the
  story mode later. Round five found them boring: the user dislikes long fights that
  chip at a lot of health. So both sides now hit hard, and each battle climbs through
  three places. Round six: they like Terra's first stage, but her second made them turn
  round, so the shaft was rebuilt for both battles. They have not played that, the
  serpent, or the crown.
- Balance report, three pilots: "can_win" rushes and wins in about 2.5 minutes;
  "steadily" is the closest to a person, at about 8 minutes and 1 to 6 jets
  lost; "from_behind" ignores the targets for 8 minutes and loses 4 to 16.
- Rushing is still easy because few Darts are up early. Ranks were raised with
  the third round, but long missions still score high from kills.
- Collisions are brute force; entity counts are small enough.
- **`data/script.toml` is the script**, with each line's trigger in a comment. The
  user chose this over a separate document. The Level 1 script on claude.ai is
  retired: do not copy from it or update it.
- **The story bible still governs the story.** Read it before writing or changing
  dialogue. It is a private claude.ai artifact; if memory has no link, ask the
  user. It has campaign twists: keep them out of this repo, comments included. The
  final battles necessarily show who is fought at the end; nothing beyond what they
  show belongs here.

## Rules that are easy to break

- **Lock:** missile `range` must stay inside `radar_range` in `jets.toml`, so
  every target shows on the radar. The lock favours its current target, and
  skips planes that missiles in flight will already finish.
- **Lock display:** a wedge on the radar for the cone, a box on the locked dot,
  and an arrow with the distance at the screen edge for off-screen targets.
- **Wall:** `bounce` in `world.rs` mirrors position, velocity and heading. Only
  planes leaving for good (the retreat, or a Mule with nothing left to bomb)
  cross it, going east. Trucks still drive in from beyond it.
- **Switching jets:** the new jet keeps the same share of hull, fuel and ammo.
  It must never become a quicker way to resupply.
- **Mule waves:** keep a lull between waves. A wave is shared among the bays
  still standing: lose half the bays and it halves, rounded up. The first wave is
  a single Mule because Jo's line b5_01 describes one.
- **Bomber warning:** "BOMBERS INBOUND" counts Mules still heading for a pad. The
  siren only sounds within `warn_range` of one.
- **Balance:** if missiles feel too strong, add enemies; do not weaken missiles.
- **One bomb per site** is a rule: keep new sites' hull under `bomb.damage` (60)
  unless they are meant to be hardened. Hull bars appear only above that.
- **`Kind::Flak` is only the three bridge nests**, which the forward pad, Jo's
  lines and the Elder's die_03 depend on. The same gun elsewhere is
  `Kind::Battery`. Use `Kind::anti_air` for anything that shoots.
- **`hunters`** caps how many Darts chase across the map. Without it, a full map
  of bays is unwinnable from behind.
- **Ground damage** is `World::wrecks`, one entry per tile. `Level::surface` reads
  the tileset's layout, so reordering tiles breaks it.
- **Final battles:** no fuel and an endless cannon are only for them. Touching a
  boss is harmless, because bombing means flying over it. Every big attack needs a
  warning. Terra herself must never hurry, though her attacks may. To make a boss
  harder, raise its attack, not its health.
- **Places in the final battles** (`finale/place.rs`): `Finale::outside` is the only test
  of where the walls are. Use it, or `inside`, never a distance from the origin: only the
  floor is centred there. In the shaft everything but the jet is carried up by `lift`, at
  the jet's own pace (`rise`), so give new shots, marks and moves there that velocity
  too. `Phase::Gate` keeps the old `place` until the jet is through.
- **Nobody turns round in the shaft.** Every attack there comes from above, is dodged
  sideways, and must not waste itself on the walls. `tests/finale.rs` fails if the
  autopilot turns more than 90 degrees from straight up, or passes Terra.
- **The Combine's three machines** must differ in outline and material, not just colour.
- **Lines quote the rules**, such as the number of bays. When a rule changes,
  search `script.toml` for lines it makes wrong.
- The Elder's collision line, die_05, is unused but kept in `script.toml`.

## Commands

    cargo test && cargo clippy --all-targets && cargo fmt --check
    cargo test --test playthrough -- --nocapture --test-threads=1   # balance report
    cargo test --test finale -- --nocapture       # balance of the final battles
    xvfb-run -a -s "-screen 0 1280x800x24" cargo run -- --demo shots  # about 20 s

Add `serpent` or `terra` after the folder to film a final battle instead (10 s).

The balance report prints time, losses and score per run. Compare it before and
after any tuning change. The autopilot aims perfectly, so treat its times as a
floor, not as what a person will do.

`--demo` is silent and saves its own screenshots: look at them after any visual
change. Without `xvfb-run` it opens a window on the user's desktop.

## Testing real input and windows

`--demo` bypasses the keyboard, gamepad and audio. To check those, run the game on
a hidden display, never on the user's desktop:

- **Display:** `Xvfb :79 -screen 0 1280x800x24` (the Deck's size), then the game
  with `DISPLAY=:79`. With no window manager this is close to the Deck's Gaming
  Mode, but keys go to whatever is under the pointer, so move it over the game.
- **Sound:** set `ALSA_CONFIG_PATH` to a file holding `pcm.!default { type null }`.
- **Keys:** libXtst's `XTestFakeKeyEvent`, through Python's `ctypes`. Hold each key
  about 0.1 s, or a frame can miss it.
- **Gamepad:** create one through `/dev/uinput` with ids 045e:028e (Xbox 360), so
  gilrs knows its layout, before starting the game. The whole system sees it, Steam
  included, so keep it brief.
- **Screenshots:** `ffmpeg -f x11grab -video_size 1280x800 -i :79 -frames:v 1 x.png`.
- **Focus and fullscreen:** add `dbus-run-session -- muffin --x11` (Cinnamon's
  window manager), start the game by typing into a clicked `xterm`, and read
  `xprop -root _NET_ACTIVE_WINDOW`. Run this one alone: on a busy machine its fixed
  waits run out and the game never starts.
- **Without the source tree:** `bwrap --dev-bind / / --tmpfs "$PWD" --chdir / GAME`,
  with a copy of the game kept outside the tree. It proves the embedded files work.

## Platforms

- **Steam Deck** is the target. The user has one, and the game runs well on it as a
  non-Steam game; README.md has the steps. The build to copy goes in `target/deck/`:
  refresh it after a change they will want to try there.
- **Steam artwork** is in `steam/`, for a non-Steam shortcut. `tools/gen_steam.py`
  draws it from the sprites, so rerun it if the Kestrel, Dart or font changes. It
  overwrites all five pictures. A real store page needs other sizes.
- **Windows, macOS and ARM Linux** pass `cargo check` but nobody has run them. The
  user has no Windows or Mac machine; others may test later. Checking them from
  Linux needs `tiled` without its default `zstd` feature, which compiles C (the map
  is CSV, so nothing else needs it). Windows still opens a console beside the game.
- **glibc:** a build from the user's machine needs 2.34 or newer. For a Steam
  release, build in the Steam Linux Runtime SDK.
- Release builds contain the path of the source tree (`game_file!`), and so the
  user's login name. Deal with that before giving builds to other people.

## Architecture

    input.rs -> Input -> World::step (60 Hz) -> events + state
                                                  |-> radio.rs    who speaks
                                                  |-> view.rs     draws, particles
                                                  `-> mission.rs  sounds and mix

- **The final battles run beside all this:** `finale/` in the library is their `World`
  (`mod.rs` the jet, weapons and pods; `place.rs` the walls and gates; `serpent.rs`; `terra.rs`, with the escape;
  `talk.rs` who speaks; `pilot.rs` the autopilot), `duel.rs` their `mission.rs` and
  HUD, `arena.rs` their `view.rs`. `Jet::steer` in `world.rs` is the flight for both,
  and `fx.rs` the particles.
- The library (`lib.rs`: world, radio, level, data, autopilot, finale) must not depend on
  macroquad, kira or the clock. The binary (`main.rs` and the rest) may.
- `World` is deterministic, and a test replays a mission to prove it. Use its
  `Rng`, never system randomness or time, and never iterate a `HashMap` in it.
- `World::events` is cleared every step. Consumers must read it after each step,
  not each frame.
- `radio.rs` never changes the world. Line text lives in `data/script.toml`,
  triggers in `radio.rs`, or `finale/talk.rs` for the final battles.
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
- **New line:** check it against the story bible, add it to `script.toml` with a
  comment saying when it plays, and trigger it from `hear` (events) or
  `watch` (positions) in `radio.rs`.
- **New enemy:** a `Kind`, a def in `data.rs` and `enemies.toml`, a `step_*` or
  `fly_*` in `world.rs`, then `view.rs`, the radar in `hud.rs`, and `sweep` for
  scoring.
- **New on-screen hint:** never write a key name into it. Take menu keys from
  `Hints` in `input.rs`, or use `key(..)` in `hud::prompt`. They follow whichever
  device was used last.
- **New rule:** add a scenario in `features/`, with steps in `tests/cucumber.rs`.

## Traps

- **`tools/gen_art.py` and `tools/gen_audio.py` with no arguments overwrite every
  asset, including hand-made replacements.** Name the ones you want
  (`gen_art.py kestrel dart`, `gen_audio.py siren`), and check `git status` first.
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
- On X11, focus and fullscreen go through `window.rs`, not miniquad, whose window
  opens unfocused on Cinnamon and cannot leave fullscreen. It finds the window by
  `WM_CLASS`. `--demo` never asks for focus.
- `glam` must stay on the version macroquad uses, or `Vec2` becomes two types.
- `level.rs` finds the map by file name. A second level needs that generalised,
  along with `level1.toml` in `Defs::load`.

## Voice rules for new lines

- Every Elder line must hold up under all of the story bible's endings.
- The Elder never talks over combat. Jo and the Controller have the air.
- Radio lines stay under about 15 words.
- The Controller never says anything false, and suggests rather than orders.
- Lines marked `quiet` cut the radio hiss completely. That silence identifies the
  Controller, so nothing else may use it.
- The Controller is shown as `???` until she introduces herself in mission 2. The
  final battles use the voice `terra` instead.
