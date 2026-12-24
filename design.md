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
launch bay or radar mast destroyed makes the next sortie easier.

Bomber waves set the rhythm on top of that: defend while one is inbound, attack
in the lull after it.

## Controls

| Action | Keyboard | Gamepad |
| --- | --- | --- |
| Turn | A D or Left Right | Left stick |
| Throttle up / down | W S or Up Down | Right / left trigger |
| Afterburner (hold) | Shift | A |
| Cannon (hold) | Space | Right bumper |
| Missile | J | X |
| Bomb | K | B |
| Switch jet (while landed) | Q | Y |
| Large map | Tab | View |
| Pause | Esc | Start |
| Fullscreen | F11 | |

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
| Missiles | 6 | 4 |
| Bombs | 6 | 10 |

The Kestrel suits dogfighting; the Bulwark suits ground strikes and long runs.
Neither should be the obvious choice.

You choose a jet before the mission and can switch on any open pad. The other
jet arrives with the same share of hull, fuel and ammo, so switching is never a
quicker way to resupply.

## Weapons

| Weapon | Hits | Behaviour | Damage |
| --- | --- | --- | --- |
| Twin cannon | Air and ground | Straight shots, small spread, 14 rounds/s | 4 a round, half against ground |
| Seeker missile | Air only | Locks, then homes | 40 |
| Gravity bomb | Ground only | Lands after 0.8 s; 48-unit blast radius | 60 |

Each weapon has a job. Missiles cannot hit ground targets, and the cannon is weak
against them, so bombs are the tool for structures. A cross on the ground shows
where a bomb would land.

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
- **Resupply:** a parked jet refuels, rearms and repairs together, taking about
  6 s from empty. You can leave at any time with what you have.
- **Pads can be bombed.** Each has 250 hull and is not repaired. A Mule carries
  four bombs of 25 damage.
- **Respawn:** 3 s after a loss, a fully supplied jet launches from the nearest
  open pad with 2 s of protection. If no pad is left, the mission is lost.

## Enemies

Six types: three that move and three fixed sites. Each has one clear job, so
that the player learns to read threats by shape and colour.

| Enemy | Hull | Behaviour | Best counter | Radar |
| --- | --- | --- | --- | --- |
| Dart fighter | 20 | Hunts the player | Missile or cannon | Yellow |
| Mule bomber | 60 | Flies slowly to its nearest pad and bombs it | Two missiles, or cannon | Orange |
| Scout buggy | 15 | Patrols roads, fires weak shots | Cannon | Red |
| Flak nest | 50 | Fires a fan of shots within 260 units | One bomb | Red |
| Launch bay | 200 | Builds Darts and Mules | Four bombs | Purple, pulsing |
| Radar mast | 120 | Shows Darts where the player is | Two bombs | Purple |

**Darts** fire three-round bursts from range and a four-round burst as they
close, then fly straight past and come round again. Sitting in front of one
should hurt. Without the radar mast, they lose the player beyond 400 units and
return to patrol near their bay.

**Dart production.** Each bay builds one every 12 s, up to a limit that rises:

| From | 1:00 | 2:00 | 3:30 | 6:00 |
| --- | --- | --- | --- | --- |
| Darts per bay | 1 | 2 | 3 | 4 |

**Mule waves.** Bombers come in waves so that the player is not always
defending. The lull between waves matters as much as the wave.

| Launches at | 2:00 | 3:40 | 5:20 | 7:00 | 8:40, then every 1:40 |
| --- | --- | --- | --- | --- | --- |
| Mules | 1 | 3 | 4 | 5 | 6 |

- A wave takes roughly 20 to 40 s to reach a pad.
- Bays share each wave, so losing one of the two halves it, rounded up.
- "BOMBERS INBOUND" and a count show while any are heading for a pad. A siren
  sounds when one is within 650 units of it.
- The first wave is a single Mule, to introduce the threat.

## Level 1: Varn Valley

**Premise.** A private military force has seized the Varn Valley and built an
airfield to raid the towns downriver. You fly from the last friendly airbase in
the valley. An old woman, the Elder, tells the story years later.

**Map.** 128 × 96 tiles (4,096 × 3,072 units). Farmland and forest lie to the
west, rocky ridge to the east, and a river runs between them. The bridge is the
obvious crossing and the most defended spot. The home airbase has two pads in the
south-west.

### Objectives

| Objective | Type | Reward |
| --- | --- | --- |
| Destroy launch bay North | Primary | 2,000 points |
| Destroy launch bay South | Primary | 2,000 points |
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
8. **The airfield.** Both bays, under pressure until each falls.

Beats 5, 7 and 8 have no set time; the player decides when to attack.

### Winning, losing and score

- **Win:** destroy all three primary targets, then land on any pad. The remaining
  enemies retreat once the last target falls. If the last pad is gone by then,
  the mission is won without landing.
- **Loss:** the jet goes down with no pad left.
- **Kills:** Dart 100, Mule 250, buggy 50, truck 100, flak nest 150.
- **Time bonus:** 5 points for every second under the par time of 12 minutes.
- **Jet lost:** minus 500 each.
- **Ranks:** S from 11,000, A from 9,500, B from 8,000, C from 6,500, otherwise D.

## Story and voices

Story stays in the briefing, radio calls, respawns and debrief. It never stops
play. The player character does not speak.

| Voice | Who | Sounds |
| --- | --- | --- |
| The Elder | Tells the story, years later | Unhurried and dry |
| Jo | Crew chief, on the radio | Quick and practical |
| ??? | An unknown controller who calls in the convoy | Calm and exact |

- The Elder never talks over combat. When the jet goes down, she corrects
  herself and tells that part again.
- Radio lines stay under about 15 words, so they can be read in a turn.
- The unknown controller never says anything false, and suggests rather than
  orders. The radio hiss stops completely while she speaks.
- Reactive lines keep at least 20 s apart, except for attacks on pads.

All lines are in `data/script.toml`.

## Camera, art and HUD

- **Camera:** north-up, looking 80 units ahead of the jet. It never trails the
  jet; only the look-ahead eases. Hits and explosions shake it lightly.
- **Resolution:** 640 × 360, scaled by whole numbers.
- **Sprites:** jets turn in 32 steps, made in code from one sprite. Tiles are
  32 × 32.
- **Colour:** one shared palette. Enemies are warm; friendly sites are cool blue.
- **HUD:** hull, fuel and speed at top left; ammo at top right; time, primary
  targets and the bomber warning at top centre; a round radar with a 1,000-unit
  range at bottom right.
- **On a pad:** a card shows the current jet and how to switch.
- **Effects:** damaged planes trail smoke, scorch marks stay on the ground and
  destroyed sites leave rubble, so the map shows the player's progress.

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

Done: flight, combat, the tether, and Level 1 from briefing to debrief.

**To tune next**

- **Ranks are too generous.** More enemies mean more points: long autopilot
  missions score 15,000 to 18,000. Retune once the enemy numbers settle.
- **Rushing skips the level.** The autopilot can win in about 95 s, before the
  first bombers. If people can too, tougher launch bays are the likely fix.

**Planned, not built**

- Final art, sound and music. The original plan was tracker modules (.xm or .it).
- Control remapping.
- A Steam Deck build, with a HUD strip in the letterbox.

**Out of scope for now:** missions beyond Level 1, more jets, saving, and
multiplayer.

**Settled:** slowing down over a pad is enough to land; one tuned difficulty;
Rust with macroquad.

**Open**

- Is "Redline Sortie" the final title?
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
| Dart production | Every 20 s, 3 per bay | Every 12 s, up to 4 per bay | Answers the stronger missiles |
| Mules | One per bay every 60 s, from 5:00 | Growing waves from 2:00 | Earlier, without constant defending |
