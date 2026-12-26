# Movement and animation timing audit

The owner reported that the rewrite looked faster at 144 FPS and faster than
the original client. This audit covers all currently implemented local actions:
idle, paired walking/running, jumping, turning, held input, stopping and focus
changes. Combat, emotes and additional original idle variants are not implemented.

## Corrections

Simulation now uses fixed 10 ms steps, independent of the number of redraws.
Held input and queued jumps are evaluated inside those steps. Position, jump
height and progress within the same action are interpolated for rendering;
different animation actions are not blended together. Footstep event detection
runs on simulation updates, not once per rendered frame.

Movement segment times use Duration rather than repeated floating-point sums.
Ordinary frame stalls up to one second retain their elapsed simulation time.
Larger gaps are treated as suspension; focus loss clears held/queued input and
pauses simulation, and focus gain resets the wall-clock origin. Rendering and
the presentation clock pause together. Startup interpolation time is monotonic.

Walking/running no longer use the inherited hardcoded 3/6-cell-per-second rates.
Each foot action uses its own loaded C3 frame count and Action.dat interval,
including the existing body/weapon/paired-action fallback rules. For the current
body-3 character and dual-blade profile:

| Action | Loaded clip duration | Previous movement duration |
| --- | --- | --- |
| Idle 100 | 1386 ms | Already elapsed-time based |
| Walk 110 / 111 | 525 ms each | About 333 ms per cell |
| Run 120 / 121 | 200 ms each | About 167 ms per cell |
| Jump 130 | 825 ms clip | Projected distance scales the frame interval |

The former mapping compressed walk/run clips into shorter steps: 1.575 times
the walking cadence and 1.2 times the running cadence for this profile. These
values come from the loaded original assets, not an arbitrary global slowdown.
Other appearances use their own selected clips and intervals.

Space now clears held input and queued jumps before finishing the current
segment. Holding the walk/run toggle no longer flips the mode on key repeat.

On December 26 the movement regression run repeated the recorded Twin
City bridge and shoe-height comparisons below, the relative 200-unit
Mystical Castle stair climb and blocked wall crossings in both directions.
The session tests for Space and stun both leave the sent segment intact
and drop the queued route. For the separate attack case, see the
[native turn and paired stop check](actors-combat.md#stopping-an-adjacent-melee-attack-december-21).
These checks combine recorded movement, static evidence and simulated
input. The Archer recording has no synchronized key trace for Space.

The [Options slider](world-ui.md#display-options) selects 30, 60, 70, 90, 120,
144, 165 or 240 FPS. Unlimited removes the software cap and preserves V-Sync.
The title displays the current window's cap, measured FPS and frame time.
Each window schedules its next frame from the previous deadline so that late
timer wake-ups don't accumulate. A delay of two periods resets the schedule.
Unlimited with V-Sync leaves timing to the synchronized swap chain (the default).
With both limits removed the OS and driver can still pace presentation. The cap is a
Rust presentation setting independent of the 10 ms simulation step, authored
action intervals and server packet handling. The GPU, display and scene cost
can still limit throughput.

## Original-client evidence and remaining fidelity work

REA 7.0.0 complete dossiers use the frozen Conquer.exe SHA-256
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`.
Evidence remains in `private-validation/protocol/static-client`.

- 0x4a4082 dispatches native action states to separate handlers.
- 0x4d64a6 alternates native run actions 120/121 during route traversal.
- 0x4d6d5c prepares action 110 and the next movement endpoints.
- 0x4d6669 selects jump action 130 and computes its target/facing.
- 0x4d5660 chooses idle 100 and also contains conditional/random idle variants
  101/102/103 and other state-dependent animations missing from this sandbox.
- 0x4d55fb changes native action/facing and resets relevant movement endpoints.

### December 21 jump calibration

Docker REA 7.2.0 on the same frozen client traced command 0x10 from
0x4a4082 to 0x4d6669. Ordinary jumps use action 130. Function 0x481226
projects the two cells to pixels. For cell displacement (dx, dy), the
length D is the hypotenuse of 32 × (dx − dy) and 16 × (dx + dy).

Function 0x4a39f2 stores the frame count at +0xdc and the interval from
0x4a3891 at +0xe4. For action 130 in the movement group (0x4b4ad5),
instructions 0x4a395a–0x4a39b7 scale the authored millisecond interval
by D/300, add 1 and truncate with a 33 ms minimum. The constants at
0x5358b0 and 0x5352f0 and the x87 multiply at 0x4a3999 matter here.
The decompiler alone omits the multiply. Function 0x4a3d20 uses elapsed
milliseconds over frame count times interval for movement. Its frame
index rounds by half an interval. The rewrite uses the full segment
duration for continuous interpolation. For Cyclone (flag 0x800000),
0x4a3891 shifts the interval right once before timer setup at 0x4a39f2.
Local and remote movement now apply this rounding per frame. A 25-frame
jump at 33 ms takes 825 ms normally and 400 ms at 16 ms under Cyclone.

The ordinary jump draw at 0x4a42e3 calls 0x4a49ff and 0x4a4d1f. On level
ground the unprojected peak is 20 plus the integer part of D/3 (0x5352d0).
Each half follows a sine from its endpoint to the midpoint. The rewrite
uses the map layers for local, offline and remote jumps. The ray at
0x481f9a via 0x482e61 excludes takeoff and includes landing, stepping
along the major axis and rounding ties in the direction of travel.
0x482277 via 0x482200 reads the top layer. The first highest sample
contributes its elevation above the base (0x481f82) to the peak.
Each leg uses its own endpoint's layer offset. Flight action 510 remains
outside this calibration.
The supplied MsgServer 0x45d64a case
0x85 validates and applies the destination without a flight timer.
Only the presentation and local scheduling change.

### Twin City jump projection (December 22)

Rechecked the frozen client and MsgServer hashes against the REA 7.2.0
evidence above. For action 130 without flag 0x08000000, Conquer.exe
0x4a42e3 obtains height H from 0x4a49ff and a second offset S from
0x4a4d1f. On a valid cell S is min(0, top minus base minus H).
With no extra lift, the role draw call at virtual slot +0xc receives
Y minus S minus H and depth S. On flat ground these reduce to Y and
−H. The Rust renderer previously subtracted H directly from screen Y.
The new screen displacement H × √2 is an empirical fit to these frames
and the 45-degree projection. The exact downstream native matrix remains
unverified. See the raised terrain follow-up below for scene layers.
The 1010/133 destination,
server validation and clip timing are unchanged.

Using the [arrival recording numbering](actors-combat.md#twin-city-arrival-and-appearance-samples-december-22),
frames 129–177 cover two jumps. The ground anchor is at y=449. Private
probe `phase4-100/jump.rs` tracked terrain translation by matching green
channel samples between frames. It compared the lowest dark shoe row
against action 130 rendered from a bare lookface 11003 fixture using
the direction of each leg. The fixture approximates the recorded player.

| Route on 1002 | Frame | Recorded shoe y | Model frame 12 shoe offset | Raw peak | Projected peak |
| --- | ---: | ---: | ---: | ---: | ---: |
| (440,390) → (434,383) | 142 | 293 | −31 | 90 | 127.28 |
| (434,383) → (432,379) | 166 | 346 | −21 | 58 | 82.02 |

For a reproducible estimate, let (x,y) be accumulated background shift
from frame 128. Use y/208 for the first leg and (−x−30+y−204)/160
from frame 154. Round 25 times progress to the nearest available pose.
Across 49 samples including duplicate frames, mean absolute shoe error
fell from 19.6 to 2.7 pixels after rounding each prediction to a pixel.
The largest remaining error was 13 pixels.
Frame sampling, camera drift and clothing limit this comparison.

In isolated run100 the moving and observing Windows clients sampled
peaks of 127.277/127.272 and 82.023/82.020 pixels respectively. They
performed the legs separately and both reported idle at (432,379) with
zero height. These are online pose logs, not captured GPU pixels.

### Twin City bridge jump and shadow (December 22)

The supplied `Screen Recording 2026-12-02 205800.mp4` continues from
[GhostMaster](actors-combat.md#guard1-crossing-behind-ghostmaster-december-22)
to the bridge. The HUD advances from (443,443) through (441,434) to
(440,431) before the next jump. The first and last cells predict a
background translation of (−288,+240) pixels. The visible stairway
and deck on this route have no extra DMap layer height on map 1002.
This is a longer flat-ground sample. It does not settle the raised
layer question below.

Use FFmpeg input seeks at the listed times, decoding one grayscale frame
per seek without resizing. From the 12.85 s reference, sample x=602…696
and y=222…284 every two pixels. Find the integer translation minimizing
mean absolute difference with each difference capped at 40. Search ±48
pixels horizontally and ±40 vertically around the nearest quarter of
the predicted displacement. At 14.01 s the match is (−289,+240).

| Seek (s) | Background shift (px) | Shadow center (px) | Mean central darkening |
| ---: | ---: | ---: | ---: |
| 13.31 | −69,+57 | 511,464 | 45% |
| 13.50 | −125,+105 | 511,464 | 47% |
| 13.56 | −138,+114 | 510,465 | 46% |
| 13.82 | −216,+179 | 510,464 | 46% |
| 13.96 | −276,+229 | 510,464 | 46% |

For the shadow, compare each pixel with its background in the reference
using the measured translation. Relative to (513,464), use radius
`hypot(dx, 1.6 * dy)` and omit background values below 50. Average
`1 − current / background` inside radius 12. For the center, weight
pixels through radius 34 by that darkening minus 0.08 clamped to
0…0.75. Round the centroid to whole pixels. Compression, changing
weapon light and texture detail limit precision. The shadow stays
near the ground anchor while the lit weapons move with the body.
This agrees with the [separate shadow draw](actors-combat.md#character-shadow-opacity).
The measured darkening includes texture alpha and is not the draw multiplier.

The asset regression `twin_city_bridge_jump_matches_recorded_terrain_motion`
checks the 25 × 42 ms clip from the timing formula above. It aligns
by horizontal shift and checks the independent vertical shift within
1.1 pixels, then verifies the landing and zero lift. Its 203.2 px
screen lift near the midpoint is a Rust prediction. The recording
does not independently measure the model origin or packet timing.
No new server run or Rust GPU capture was used for this comparison.

### Raised terrain and jump direction (December 22)

The same REA 7.2.0 trace distinguishes the highest point sampled by
0x4a49ff from the cell under the moving role at 0x4a4d1f. The latter
converts the current position with 0x4811ae and reads the top and base
through 0x482277 and 0x481f82. Rust rounds the interpolated tile coordinates
to select that cell. With clearance C = max(0, H − layer offset), the
estimated screen displacement is H − C + C × √2. Previously, one raised
sample disabled depth projection for the entire jump. The new calculation
uses the current layer for local, preview and remote movement. The
projection factor and exact tile boundary timing still need a matched
original recording over a raised scene.

**December 26 live follow-up.** In the isolated journey1226pair lab,
LabDawn stopped a route to (439,431) during a step at (465,335).
It ended idle at (465,336). The online client also landed both recorded
Twin City legs and the (443,443) to (440,431) bridge leg. SQL and fresh
login agreed on the final tile. No live 1010/108 correction was observed.

The first attempt to position the disposable LabBirch on map 1001
ended in death before movement. The bag count fell from 40 to 21 and
silver from 899815 to 759679. These changes followed the earlier trade
and its database check. For the retry only, the signed-out test character
was staged with 1600 HP and the lab's map 1001 spawns were paused.
Jumps between (296,201) and (286,198), then (277,196) and (273,184)
landed in both directions. The attempt from (276,185) to (278,183)
displayed a refusal. Both client and SQL retained (276,185).
All 81 generator limits matched their backup after restoration.
The test character reentered Twin City at (464,329). Screenshots
and logs are in private-validation/social26/round5. This exercises
the terrain rules without measuring original projection error.

Conquer.exe 0x4b4aa9 tests the action at +0xd4 for 130–132, 140 or 510.
At 0x4a42e3 the angle for this group comes from the projected endpoint
delta via atan2. Remote action 130 now uses the same continuous direction
as the local player, returning to the received eight-way facing on landing.
Rust keeps radians without reproducing the original integer degree rounding.

The supplied client and server copies of `map/map/faction-black.DMap`
share SHA-256 `4390008dfcd7bce27f34ae227d9fc0fe2dde4d51cd0f46a2f0c4a03678a0a97f`.
On map 1037 the segment (225,226) ↔ (235,226) crosses a 25-unit scene
layer at x=230–231. With 25 frames at 40 ms, the asset test checks
164 pixels at 250 ms, 25 + 139 × √2 at 500 ms and zero at 1000 ms
in both directions. These are predicted offsets.

The default server has no `cq_map` row for mapdoc 1037. Run101 sent
both logins to Twin City. A minimal isolated row in run101b produced
server exceptions on action 74. Run101d supplied a description and
copied the type from 1002 in a fresh disposable database. Both Windows
clients entered 1037. This does not isolate which change mattered.
The normal server database was untouched.

The observer at (230,224) saw both server-backed jumps. Nearest midpoint
samples from the moving client and observer were 221.33 and 221.57 pixels
outbound, then 221.55 and 221.57 on return. Both reported 1.10715 radians
outbound and −2.03444 on return. Both ended idle at (225,226) with zero
height and facing −2.35619. These are renderer input samples from the
Rust clients. They verify agreement across clients, not original pixels.

### Facing at takeoff and landing (December 22)

On the same hash-checked binaries, Docker REA 7.2.0 shows Conquer.exe
0x4d6669 storing the sector at +0xa0 when it starts action 130.
0x4b47b8 reads the role tile through 0x4cc66f and calls 0x481caa with
that tile and the destination. The sector thresholds are −241, −41,
41 and 241 for a slope scaled by 100. At 0x4a42e3 the path angle
overrides the sector only for the actions selected by 0x4b4aa9.
Preview jumps now return to the tile direction on entering standby.
The online client continues to use the network direction after landing.

Original Twin City frames 178–180 show the landing at (432,379) after
leaving (434,383). The private `phase4-102/jump.rs` probe compared
all 42 frames of action 100 for lookface 11003 at eight directions
and the final airborne angle (2.554 radians). Relative to (514,449),
compare x=−40..39 and y=−72..17, keeping pixels where red exceeds
green by more than 30 and blue by more than 35. Require model alpha
of at least 128. Allow up to three pixels of translation per axis.

| Original frame | Best intersection over union at direction 3 | Best at airborne angle |
| --- | ---: | ---: |
| 178 | 0.799 | 0.613 |
| 179 | 0.798 | 0.600 |
| 180 | 0.816 | 0.593 |

Direction 3 won all three comparisons at idle frame zero and offset
(1,0). This supports the direction change. It does not establish the
idle clock phase or the player's exact equipment.

Extending the same mask comparison through frame 249 with the fixed
(1,0) alignment gave mean overlap 0.8365 at pose zero versus 0.8312
for the least similar pose per image. Across these 72 frames the largest
within-image spread was only 0.00535. The mask cannot resolve the
42-frame idle cycle reliably. The animation clock remains unchanged.

The local run101d log also shows two idle samples facing the new
direction before the outbound jump and one before the return. The
network worker had updated facing while the render clock was still
showing the source tile. Rust now carries the pre-step facing alongside
the source tile for the same 20 ms presentation buffer. This is a
client timing adjustment for walks and jumps. The 1010/133 packet
and MsgServer 0x45d64a destination checks are unchanged.

In isolated run102 two Windows clients observed the jump from (440,390)
to (434,383) and back on map 1002. After warmup, the moving client and
the observer at (436,385) logged the same transitions. Idle facing
−0.78540 radians changed directly to jump 2.98894, idle −π, jump
−0.15265 and idle −2π. Neither trace contained an idle sample facing
the upcoming direction before the jump. The tests also check the
19 ms and 20 ms boundary independently of display cadence.

The original idle
variants, action-specific speed modifiers, turn presentation and heard footstep
alignment still require comparison against the original. Do not describe this
audit as complete animation or original-client parity.

## Verification

Headless timing tests compare 5/30/60/144/240 FPS schedules, mixed held steps,
walk/run switching, jumps, idle transitions, facing and action-instance events.
They also cover frame stalls, suspension, invalid deltas, paired foot durations
and interpolation across action changes. A separate direct-delta test checks
equal travel distance at 30/60/144/240 FPS.

`--check-assets` uses the actual map, collision, character motions and sounds.
It compares walk/run action order and completion ticks, jump landing/peak/ticks
across the five schedules, checks all sixteen supported action poses and prints loaded clip
durations. It does not open a graphics window or certify sound playback.

```powershell
./scripts/windows/run.ps1 -CheckAssets
```

```sh
bash scripts/linux/run.sh --check-assets
```

For interactive comparison, follow the same route at each FPS cap in Options and compare
travel time, foot cycles, short/long jumps, landing, Shift-click turning, Space,
held Ctrl-click, mode switching and focus loss/resume. Keep original-client
speed comparison separate from proving redraw-independent simulation.

The final build passed 94 workspace tests, formatting, Clippy with warnings
denied, the Windows MSVC type check and native Windows executable linking.
All four supported bodies passed the expanded original-asset checks on map
1002, including movement timing, six action poses, jump landing, decoded sounds
and minimap validation. The owner closed the updated test window; it is left
closed. Interactive FPS-cap and exact original-client comparisons are separate
from those headless results.

Online step boundaries hold the completed finite foot/jump pose until the worker
publishes its next step or explicitly clears it. Do not infer an idle action from
redraw time passing the endpoint: that creates a short idle flash between cells.
Finite body/attachment sampling clamps to the last authored frame, not `count -
f32::EPSILON`, which can round back to count and wrap to zero. Network pacing and
authored durations are unchanged; independent idle/effect loops still use time.

The network presentation now keeps one previous step and samples 20ms behind
wall time to hide ordinary socket polling jitter without predicting unsent cells.
Small lateness carries the prior deadline, capped at 50ms or half the clip,
whichever is smaller; long stalls still emit only one new step and reset timing.
A deterministic test crosses 207/416ms polls at constant speed for 200ms clips.
Corrections erase both current and previous presentation history immediately.
Online scene image decoding now uses a bounded worker and nearby prefetch;
GPU uploads remain on the render thread with a small per-frame result budget.
