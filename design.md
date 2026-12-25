# Redline Sortie: design document

This describes the game as it is built and where it is meant to go. It replaces
the original design document, which was written before anyone had played the game.
[What playtesting changed](#what-playtesting-changed) lists the differences.

Numbers here are for reading. The files in `data/` are what the game uses, so if
the two disagree, the data is right and this document needs an update. Distances
are in world units (1 unit is 1 pixel, 1 tile is 32 units) and times are in
seconds unless marked.

## Overview

Redline Sortie is a single-player, top-down, free-roaming air combat game. You
fly one jet over a large map, destroy ground and air targets, and keep returning
to a friendly pad for fuel, ammo and repairs. The first milestone is one
complete, polished level.

**Player fantasy:** a lone pilot cutting a path through a fortified valley, one
strike run at a time.

### Design pillars

1. **Responsive flight.** The jet never stops, so positioning matters, but it
   goes where its nose points. It should never feel floaty.
2. **The tether.** Fuel and ammo pull you back to base, so every sortie is a
   plan: how deep can I go and still get home?
3. **Dismantle the machine.** Enemies keep coming until you destroy the sites
   that produce them. Picking targets is the strategy layer.
4. **Readable chaos.** Dense action stays legible through a clear radar, strong
   silhouettes and a distinct sound for each threat.

When realism and fun disagree, fun wins. Planes pass through each other and the
map has a bouncy wall for that reason.

## Core loop

Launch, strike, run low, return. A sortie is meant to last 2 to 3 minutes, and
the level is won by repeating it until every primary target is destroyed. Each
launch bay or radar mast destroyed makes the next sortie easier. No jet carries
enough bombs to finish the job in one.

Bomber waves set the rhythm on top of that: defend while one is inbound, attack
in the lull after it.

## Controls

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

On-screen hints name the keys or buttons of whichever device was used last. A stick
resting off centre does not count as use; a new push does.

There is no strafing, so lining up a shot means turning early.

## Flight

- The flight path closely follows the nose: about 14° behind it in a hard
  Kestrel turn. Turning and throttle respond almost at once.
- The throttle stays where it is set, from 40% of cruise up to maximum speed.
- **The edge of the map is a wall.** The player and enemy planes bounce off it
  like a mirror, without damage. It is drawn as a row of moving lights. Two
  things cross it: planes leaving the battle for good, and the fuel convoy
  driving in.
- **Planes pass through each other.** There are no mid-air collisions.

## Jets

| | Kestrel (agile) | Bulwark (heavy) |
| --- | --- | --- |
| Cruise / maximum speed | 220 / 300 | 180 / 250 |
| Afterburner speed | 420 | 360 |
| Turn rate (degrees/s) | 200 | 140 |
| Hull | 100 | 160 |
| Fuel (seconds at cruise) | 150 | 190 |
| Cannon rounds | 600 | 800 |
| Missiles | 12 | 8 |
| Bombs | 6 | 10 |

The Kestrel suits dogfighting; the Bulwark suits ground strikes and long runs.
Neither should be the obvious choice.

You choose a jet before the mission and can switch on any open pad. The other
jet arrives with the same share of hull, fuel and ammo, so switching is never a
quicker way to resupply.

## Weapons

| Weapon | Hits | Behaviour | Damage |
| --- | --- | --- | --- |
| Twin cannon | Air and ground | Straight shots, small spread, 14 rounds/s | 4 a round; half against ground, a fifth against bays and the mast |
| Seeker missile | Air only | Locks, then homes | 40 |
| Gravity bomb | Ground only | Lands after 0.8 s; 48-unit blast radius | 60 |

Each weapon has a job. Missiles cannot hit ground targets, and the cannon is weak
against them, so bombs are the tool for structures. A cross on the ground shows
where a bomb would land.

**Bombs mark the ground**

- One bomb destroys almost any site. The blast radius is for sites and vehicles;
  the ground is only cratered on the one tile the bomb hits.
- Craters suit the ground: soil, rock, broken tarmac or flattened forest. They
  last all mission and show on the large map. Water keeps no mark.
- Bridges are fragile. Every span inside the blast falls into the river, along
  with anything standing on it.
- Enemy bombs crater the ground too. Damage to the ground is only for show:
  vehicles still drive over it.

**Missile lock**

- The seeker sees 900 units ahead in an 80° cone. The side of the screen is only
  about 320 units from its centre, so most locks happen out of sight.
- A lock takes 0.4 s. It prefers targets that are near and straight ahead, and
  holds on to its current one so that crossing planes do not reset it.
- It skips planes that missiles already in the air will finish off.
- The radar shows the cone as a wedge and boxes the locked dot. If the target is
  off-screen, an arrow at the screen edge points to it and gives the distance.

Missiles are meant to be strong. If they make the game too easy, add enemies
rather than weakening them.

## Fuel, damage and pads

- **Fuel** drains by 1 a second at cruise, 0.5 at minimum throttle, 1.5 at
  maximum and 3 on afterburner. At 25% a warning tone starts and the radar draws
  a line to the nearest pad. At zero the jet goes down.
- **Hull** drops from enemy fire and never regenerates in flight.
- **An empty weapon** clicks when fired.
- **Landing:** slow to under 120 over an open pad and stay over it for 1 s. There
  is no manual approach.
- **Resupply:** a parked jet refuels, rearms and repairs at once. Ammo takes about
  3 s from empty, fuel and hull about 6 s, so a quick stop during a raid is worth
  it. You can leave at any time with what you have.
- **Pads can be bombed.** Each has 250 hull and is not repaired. A Mule carries
  four bombs of 25 damage.
- **Respawn:** 3 s after a loss, a fully supplied jet launches from the nearest
  open pad with 2 s of protection. If no pad is left, the mission is lost.

## Enemies

Each type has one clear job, so that the player learns to read threats by shape
and colour. The west bank has only buggies and one flak nest; the east bank is
full of defences.

| Enemy | Hull | Behaviour | Best counter | Radar |
| --- | --- | --- | --- | --- |
| Dart fighter | 20 | Hunts the player | Missile or cannon | Yellow |
| Mule bomber | 60 | Flies slowly to its nearest pad and bombs it | Two missiles, or cannon | Orange |
| Scout buggy | 15 | Patrols roads, fires weak shots | Cannon | Red |
| Flak nest or battery | 50 | Fires a wide fan within 260 units; slow to turn | One bomb | Red |
| Gun | 40 | Fires seven-round streams within 300 units | One bomb, or cannon | Red |
| SAM site | 40 | Launches a homing missile within 460 units, every 6.5 s | One bomb, or cannon | Red |
| Launch bay | 50 | Builds Darts and Mules | One bomb | Purple, pulsing |
| Radar mast | 120 | Sends Darts after the player | Two bombs | Purple |

**Buildings** do not fight. Fuel tanks (20 hull) stand in pairs and blow up like
a bomb, taking their neighbours along. Scrap heaps and generators (40 hull) are
there to be bombed. All show as grey dots.

**Hardened sites.** Only things that outlast a bomb show a hull bar: the radar
mast and the player's own pads. Keep that list short.

**Enemy missiles** do 22 damage and fly for about 4 s. They are faster than
either jet without its afterburner, but turn at half the Kestrel's rate, so a
hard turn beats them. The cannon can shoot them down. A warning flashes and beeps
faster as one closes in, and it blinks white on the radar.

**Darts** fire three-round bursts from range and a four-round burst as they
close, then fly straight past and come round again. Sitting in front of one
should hurt.

While the radar mast stands, it sends the nearest eight Darts after the player
anywhere on the map. The rest guard their bays and attack within 400 units.
Without the mast, none of them hunt.

**Dart production.** Each bay builds one every 16 s, up to a limit that rises. The
first two bays start at 1:00 and another two every 15 s, so with every bay
standing there can be 8 Darts, then 16, then 24.

| From | 1:00 | 3:30 | 9:00 |
| --- | --- | --- | --- |
| Darts per bay | 1 | 2 | 3 |

**Mule waves.** Bombers come in waves so that the player is not always
defending. The lull between waves matters as much as the wave.

| Launches at | 2:00 | 3:40 | 5:20 | 7:00 | 8:40, then every 1:40 |
| --- | --- | --- | --- | --- | --- |
| Mules | 1 | 3 | 4 | 5 | 6 |

- A wave takes roughly 20 to 40 s to reach a pad.
- Waves shrink with the share of bays destroyed: half the bays, half the wave,
  rounded up.
- "BOMBERS INBOUND" and a count show while any are heading for a pad. A siren
  sounds when one is within 650 units of it.
- The first wave is a single Mule, to introduce the threat.

## Level 1: Varn Valley

**Premise.** A private military force has seized the Varn Valley and built
airfields to raid the towns downriver. You fly from the last friendly airbase in
the valley. An old woman, the Elder, tells the story years later.

**Map.** 128 × 96 tiles (4,096 × 3,072 units). Farmland and forest lie to the
west, rocky ridge to the east, and a river runs between them. The bridge is the
obvious crossing and the most defended spot. The home airbase has two pads in the
south-west.

**The east bank** has five airfields with eight launch bays between them, the
radar mast, 8 flak batteries, 12 guns, 5 SAM sites and about 40 buildings. Each
airfield has its own defences, and the rest are scattered.

### Objectives

| Objective | Type | Reward |
| --- | --- | --- |
| Destroy the 8 launch bays | Primary | 750 points each |
| Destroy the radar mast | Primary | 1,500 points |
| Clear the flak line (3 nests) | Secondary | Opens the forward pad a minute later |
| Stop the fuel convoy (4 trucks, from 4:00) | Optional | 1,000 points; Darts take 50% longer to build |
| Lose no pad | Optional | 1,000 points |

### Intended flow

Each beat introduces one idea.

1. **Takeoff (0:00).** Only buggies on the west bank. Turning, throttle, cannon.
2. **First dogfight (1:00).** Two Darts cross the river. Missiles.
3. **First bomber (2:00).** One Mule heads for a pad. Defending.
4. **First low fuel (about 2:30).** The radar line points home. Landing.
5. **The flak line.** Bombs, and a forward pad that shortens later sorties.
6. **Bombers or convoy (3:40 to about 5:15).** A wave of three launches just
   before the convoy appears, so the player has to choose or hurry.
7. **The radar mast.** Without it, Darts lose track of the player.
8. **The airfields.** Five of them, in any order, through anti-air fire. Each bay
   destroyed thins the sky.

Beats 5, 7 and 8 have no set time; the player decides when to attack.

### Winning, losing and score

- **Win:** destroy every launch bay and the radar mast, then land on any pad. The remaining
  enemies retreat once the last target falls. If the last pad is gone by then,
  the mission is won without landing.
- **Loss:** the jet goes down with no pad left.
- **Kills:** Dart 100, Mule 250, buggy 50, truck 100, flak nest 150, gun
  120, SAM site 200, fuel tank 75, generator 75, scrap heap 50.
- **Time bonus:** 5 points for every second under the par time of 12 minutes.
- **Jet lost:** minus 500 each.
- **Ranks:** S from 17,000, A from 14,500, B from 12,000, C from 9,000, otherwise D.

## Final battles

Two boss fights, each a standalone mission on the title menu for now. They will
move into the story later. Numbers are in `data/finale.toml`.

**The place.** A round arena, 1,800 units across, inside a launch tower. The
Combine's battle platform is clamped to its floor.

**The jet** is an upgraded Kestrel or Bulwark. There is no pad in range, so the
fuel tether is replaced for these missions only:

- There is no fuel gauge. The afterburner has a 3 s charge that refills in 7 s.
- The cannon never runs dry, so there is always something to do.
- The wingman, Pryce, crosses the arena about every 11 s and drops a pod with 5
  missiles, 4 bombs and some repairs. Fetching it means leaving a good position,
  which is the old supply decision made smaller. Stocks do not refill by
  themselves: waiting would then be the best tactic.
- Bombs burst in the air on whatever is below, so a pass over the boss is the
  strongest attack and the most dangerous.
- When the jet is lost, the current phase starts again. The serpent's masks mend
  by 40%, and those already broken stay broken.

### The Combine's machine

Three machines join into one serpent, about 960 units long. Each section has a
mask, a weapon, and a sense that it takes from the player for 6 s at a time.

| Mask | Takes away | Weapon |
| --- | --- | --- |
| See No Evil | The lights, except near the jet | Rings of molten shot |
| Hear No Evil | Radar and missile warning | Homing missiles |
| Speak No Evil | Radio and missile lock | Strikes on where the jet is heading; any change of course beats them |

- It weaves after the player, then either rears up and lunges or coils round
  them, firing inward. Both have a warning. Only the lunge bites: touching the
  body is harmless, as with every other plane.
- Hits on a mask count in full, and hits on its body for 35%.
- Breaking a mask ends its power, uncovers the face and sheds five segments. With
  all three off, the whole machine shares one hull and fights faster.

### Terra

1. **The clamps.** The player cuts five clamps, one at a time, while she talks.
2. **Three stages.** Her attacks are slow, plainly marked and very damaging. She
   takes 45% of a missile's damage and half of the cannon's.

| Attack | Warning | How to avoid it |
| --- | --- | --- |
| Sunbeams, one more each stage | A line follows the jet, then holds still and blinks | Move once it holds |
| Bloom, a burst all round her | A growing circle | Get outside it |
| Wind, sweeping most of a circle | A pale wedge with arrows | Turn the way it turns, or get far away |
| Falling light | Circles on the floor | Fly between them |

   The wind throws the jet out of control for 1.3 s. Hitting the wall then hurts.
3. **The run.** Her body holds twelve grams of antimatter, about half a megaton.
   The player flies down a 9,200-unit shaft and out into open sky with the blast
   behind, shooting or dodging the wreckage.

## Story and voices

Story stays in the briefing, radio calls, respawns and debrief. It never stops
play. The player character does not speak.

| Voice | Who | Sounds |
| --- | --- | --- |
| The Elder | Tells the story, years later | Unhurried and dry |
| Jo | Crew chief, on the radio | Quick and practical |
| ??? | An unknown controller who calls in the convoy | Calm and exact |

The final battles add Terra, Pryce, and the Combine's three machines: Crucible,
Ledger and Bellwether.

- The Elder never talks over combat. When the jet goes down, she corrects
  herself and tells that part again.
- Radio lines stay under about 15 words, so they can be read in a turn.
- The unknown controller never says anything false, and suggests rather than
  orders. The radio hiss stops completely while she speaks.
- Reactive lines keep at least 20 s apart, except for attacks on pads.

The script is `data/script.toml`: every line, with a note on when it plays. There
is no separate script document. The wider story is kept in a private story bible,
which new dialogue must follow.

## Camera, art and HUD

- **Camera:** north-up, looking 80 units ahead of the jet. It never trails the
  jet; only the look-ahead eases. Hits and explosions shake it lightly.
- **Resolution:** 640 × 360, scaled by whole numbers.
- **Sprites:** jets turn in 32 steps, made in code from one sprite. Tiles are
  32 × 32.
- **Colour:** one shared palette. Enemies are warm; friendly sites are cool blue.
- **HUD:** hull, fuel and speed at top left; ammo at top right; time, primary
  targets and the warnings at top centre; a round radar with a 1,000-unit
  range at bottom right.
- **On a pad:** a card shows the current jet and how to switch.
- **Effects:** damaged planes trail smoke, scorch marks stay on the ground and
  destroyed sites leave rubble and craters, so the map shows the player's progress.

The current art is placeholder, made by the scripts in `tools/`. The plan is to
generate sprites and tiles with Solstice 62M and clean them up by hand. Any other
asset must be original or under an open licence (CC0 or CC-BY) and credited.

## Sound and music

Sound is core to how the game feels. Threats are never masked: missile lock, flak
and the bomber siren duck the music. Sounds pan and fade with distance, and each
has a voice limit so that long bursts do not turn into noise.

| Game state | Music |
| --- | --- |
| Title, briefing, landed | Calm |
| Free flight | Main riff |
| Darts or live flak nearby | Adds the combat layer |
| Bombers heading for a pad | Adds the alarm layer |
| Last primary destroyed | Victory sting, then calm |

| Sound | Goal |
| --- | --- |
| Cannon | Tight and rhythmic, with slight pitch changes |
| Missile lock | A rising whine, then a distinct chirp |
| Bomb | A deep thump you feel more than hear |
| Site destroyed | The biggest sound in the game |
| Flak | A dull thud that reads as danger without looking |
| Low fuel | A tone that speeds up as the tank empties |
| Resupply | Satisfying ticks, like a fuel pump |

The current sound and music are placeholders too.

## Technical approach

- **Stack:** Rust with macroquad, gilrs for gamepads, kira for audio, and Tiled
  maps. Targets are Linux desktop and Steam Deck.
- **Simulation is separate from presentation.** A pure `World` steps at a fixed
  60 Hz from an input snapshot. Drawing and sound only read its state and events.
- **Deterministic.** The same inputs give the same mission, so replays and
  reproducible bug reports are possible.
- **Data-driven.** Jets, weapons, enemies, level timing and dialogue are TOML
  files, so tuning needs no code.
- **Tested.** Rules are Gherkin scenarios in `features/`. An autopilot flies
  whole missions to prove that the level can be won.

[CLAUDE.md](CLAUDE.md) has the code structure, recipes and known traps.

## Status and roadmap

Done: flight, combat, the tether, Level 1 from briefing to debrief, and the two
final battles as standalone missions.
It has been played on a Steam Deck, as a non-Steam game.

**To tune next**

- **The final battles.** Nobody has played them yet. An autopilot beats the serpent
  in 3 to 4.5 minutes, losing 0 to 5 jets, and Terra in 4 to 5.5 minutes, losing 0
  to 5. It aims perfectly but does not dodge ordinary shots.

- **Difficulty.** An autopilot taking one primary target every 45 s wins in about
  8 minutes and loses 1 to 6 jets. It never dodges, so a person may do better.
- **Rushing.** An autopilot that goes straight for the targets still wins in about
  2.5 minutes, because few Darts are up that early.
- **Long missions score high.** Kills keep adding points, so a slow, costly win
  can still earn an S.

**Planned, not built**

- Final art, sound and music. The original plan was tracker modules (.xm or .it).
- Control remapping, once the list of actions has settled. Key names are now written
  out in four places: `poll` and `Hints` in `input.rs`, `prompt` in `hud.rs` and the
  Controls screen in `main.rs`. Replace them with one table of actions, so that
  every hint follows a change. It also needs a screen with a reset, a rule for two
  actions on one key, and a settings file (volume is not saved yet either).
  Steam's own remapping works meanwhile, but the hints still name the old button.
- A HUD strip in the Steam Deck's letterbox.
- A packaged Steam release.

**Out of scope for now:** missions between Level 1 and the final battles, more jets, saving, and
multiplayer.

**Settled:** slowing down over a pad is enough to land; one tuned difficulty;
Rust with macroquad.

**Open**

- Is "Redline Sortie" the final title? The user is considering "Guns Over Varn".
- Who writes the music, or is it licensed?
- Full voice acting, or text over radio static?

## What playtesting changed

| Rule | Original design | Now | Why |
| --- | --- | --- | --- |
| Flight | Momentum and inertia | Path follows the nose closely | Felt floaty |
| Camera | Leads by 80 units | Same, but never trails the jet | The first build's lag added to the float |
| Missile lock | 30° cone | 80° cone, 900 units | Too hard to use |
| Mid-air collisions | Damage the player | None; Darts strafe and fly past | Darts acted as kamikazes |
| Map edge | Not specified | A wall that planes bounce off | Enemies could leave, the player could not |
| Kestrel bombs | 4 | 6 | The Bulwark was far better |
| Jet choice | Before the mission | Also on any open pad | To try both jets |
| Dart production | Every 20 s, 3 per bay | Every 16 s, up to 3 per bay, from four times the bays | More fighters wanted, but at 12 s they swamped the player even with 3 bays down |
| Missiles carried | 6 and 4 | 12 and 8 | Ran out before the sky was clear; too hard for a first level |
| Rearming | With fuel and hull, 6 s | 3 s; fuel and hull still 6 s | Helps defend the home base |
| Launch bays | 2, four bombs each | 8 in five airfields, one bomb each | More targets, each more fragile |
| Dart hunting | All of them, while the mast stands | The nearest eight; the rest guard bays | With this many, all at once was a pile-on |
| Anti-air | 3 flak nests at the bridge | Also batteries, guns and SAM sites across the east bank | Not difficult enough |
| Other buildings | None | Fuel tanks, scrap heaps, generators | More to bomb |
| Bombed ground | Scorch marks | Craters by tile; bridges collapse | Bombing should damage the ground |
| Cannon against bays and the mast | Half damage | A fifth | Keeps bombs the right tool |
| Mules | One per bay every 60 s, from 5:00 | Growing waves from 2:00 | Earlier, without constant defending |
