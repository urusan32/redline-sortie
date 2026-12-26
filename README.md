# Redline Sortie

You fly one jet over a hostile valley. Fuel and ammo are always running out, so
every sortie is the same question: how deep can I go and still get home?

Redline Sortie is a single-player, top-down air combat game in pixel art, built
in Rust with [macroquad](https://macroquad.rs/). It targets Linux desktop and
Steam Deck.

![Title screen](docs/title.png)

**Status: early draft.** Level 1, Varn Valley, is playable from briefing to
debrief, and the two final battles can be played from the title menu (they give
away the ending). The art and sound are placeholders, and the balance is
still being tuned from playtesting.

## Play

You need a recent stable [Rust](https://rustup.rs/) and, on Linux, the ALSA and
udev headers:

    sudo apt install libasound2-dev libudev-dev    # Debian and Ubuntu
    cargo run --release

The first build takes a few minutes.

### On a Steam Deck

Nothing needs installing: the game is one file with its data built in.

1. On a Linux PC, run `cargo build --release`.
2. On the Deck, switch to Desktop Mode and copy `target/release/redline-sortie`
   into the home folder. Use a USB stick, or `scp` after `sudo systemctl start sshd`
   on the Deck (set a password with `passwd` first).
3. In Konsole on the Deck, run `chmod +x ~/redline-sortie`.
4. In desktop Steam, choose Games, then Add a Non-Steam Game to My Library, and
   browse to the file.
5. Return to Gaming Mode. It is in the library under Non-Steam. If the controls do
   nothing, pick a Gamepad template in its controller settings.

To update it, copy a new build over the old file.

**Artwork.** Steam shows a blank tile for a non-Steam game until you give it
pictures. Copy the `steam/` folder to the Deck too, then in desktop Steam:

| Picture | Where to set it |
| --- | --- |
| `capsule.png` | Right-click the game's tile in the library grid, Manage, Set custom artwork |
| `wide.png` | The same, on its tile under Recent Games on the library home page, once it has been played |
| `hero.png` | Right-click the banner on the game's page, Set Custom Background |
| `logo.png` | Right-click the banner again, Set Custom Logo |
| `icon.png` | Right-click the game, Properties, and click the icon beside its name |

The file picker may only list some file types; choose All Files if it looks empty.

### Other systems

Windows, macOS and other Linux distributions should work but are untested. Reports
are welcome.

### Controls

| Action | Keyboard | Gamepad |
| --- | --- | --- |
| Turn | A D or Left Right | Left stick or D-pad |
| Throttle up / down | W S or Up Down | Right / left trigger |
| Afterburner (hold) | Shift | A |
| Cannon (hold) | Space | Right bumper |
| Missile | J | X |
| Bomb | K | B |
| Switch jet (while landed) | Q | Y |
| Large map | Tab | View |
| Pause | Esc | Start |
| Fullscreen | F11 | |
| Menus | Arrows or WASD, Enter, Esc | Left stick or D-pad, A, B |

### How to win

Destroy all eight launch bays and the radar mast on the east bank, then land.

- **The jet never stops.** To land, slow to under 120 over a pad and stay over
  it for a second. You refuel, rearm and repair while parked, and can leave
  whenever you like.
- **Try both jets.** Switch between the Kestrel and the Bulwark on any pad. The
  other jet has the same share of fuel, hull and ammo, so it is not a shortcut
  to a full tank.
- **Each weapon has a job.** Missiles only lock aircraft, but
  from far beyond the edge of the screen: put a dot inside the wedge on your
  radar, wait for the chirp and fire. Bombs are for anything
  on the ground: drop when the cross is on the target. The cannon hits both, but
  does half damage to ground targets.
- **Clear the three flak nests at the bridge** and a second pad opens closer to
  the front.
- **One bomb destroys almost anything on the ground.** Only the radar mast needs
  two. Fuel tanks blow up whatever stands next to them.
- **The east bank shoots back.** Flak fires wide fans, guns fire long streams and
  SAM sites launch homing missiles. Turn hard inside a missile or shoot it down.
- **Bring down the radar mast** and enemy fighters lose you at a distance.
- **Planes pass through each other**, so there is no ramming. Fighters fire a
  burst as they close, so do not sit in front of them.
- **The edge of the map is a wall.** You and enemy planes bounce off it unharmed.
- **Watch for bombers.** They come in growing waves, with time between them to
  attack. Every launch bay you destroy thins the waves and the fighters. Lose every pad and your next crash ends the mission.

### The final battles

There are no pads or fuel here, and the cannon never runs dry. Your wingman drops blue
pods with missiles, bombs and repairs: fly through them. Bombs burst in the air, so
drop them as you pass over the enemy. If you go down, the current phase starts again.

Each battle climbs the tower. When the way up opens, follow the enemy through it. In the
shaft the floor rises behind you: it only pushes, but it leaves you no room to wait.
The enemy stays above you there, so keep flying up and dodge to the sides.

![Bombing the flak line at the bridge](docs/flak-line.png)

## Change things

Most of the game can be changed without touching Rust. Run from the source
tree, it reads these files at startup, so restart to see an edit:

| To change | Edit |
| --- | --- |
| Speeds, damage, hull, enemy behaviour | `data/jets.toml`, `weapons.toml`, `enemies.toml` |
| Event timing, scoring, ranks | `data/level1.toml` |
| The final battles | `data/finale.toml` |
| Dialogue (the full script, with when each line plays) | `data/script.toml` |
| The map | `assets/maps/varn.tmx`, in [Tiled](https://www.mapeditor.org/) |
| Art and sound | Save a file of the same name over the one in `assets/` |

Aircraft and vehicles are single square sprites drawn nose up; the game makes
the 32 headings itself. The placeholders come from scripts in `tools/` (Python
with Pillow and NumPy). Running those scripts again overwrites the files they
made, including any you have replaced.

## Develop

    cargo test                   # rules, plus whole missions flown by an autopilot
    cargo run -- --mute          # no sound
    cargo run -- --demo shots    # the autopilot plays; screenshots go to shots/

The simulation in `src/world.rs` knows nothing about graphics or sound and is
fully deterministic. The rest of the code draws it, plays its events and handles
menus. Readable descriptions of the rules are in `features/`. The full
design is in [design.md](design.md), and architecture notes are in
[CLAUDE.md](CLAUDE.md).

![The Elder's map, shown while you respawn](docs/respawn.png)
