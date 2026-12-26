# Moving actors and combat

## Actor labels and transparency (December 26)

Rechecked SHA-256 against the [frozen pair](protocol-packets.md) before
Docker REA 7.2.0 analysis. Conquer.exe 0x4b5962 tests status 0x400000
and writes alpha 0x66 before 0x4a42e3 multiplies the role alpha by the
corpse fade and divides by 255. The latter uses elapsed milliseconds
from +0x3d4, set by 0x4b7305 for 0x800. MsgServer 0x4790f1 separately
broadcasts removal 1010/132. The [paired Invisibility observation](#team-casts-and-buffed-death)
is recorded below under skill 1075 and target 4983959. The Rust body now
uses 40% opacity while the server supplies the bit. Ghost rendering
retains its existing separate treatment. No local expiry or change to
target eligibility follows from visual transparency.

Xrefs to 0x4b5d53 give three calls. The ordinary path at 0x4b5a32
excludes IDs 400001–499999 with either 0x20 or 0x800. The alternate
branch at 0x4b6511 excludes dead IDs below a million. The local call
at 0x4a8b11 checks 0x20. Rust uses hover for the alternate branch.
The separate detailed player layout in 0x4b64f3 has additional rules.

For an ordinary name, 0x4b5d53 subtracts the integer role percentage
at +0xa8 times 90 divided by 100, or 130 for action 130, then the font
height (0x45fe4d, `ini/info.ini` FontSize 12). It projects that point
with 0x482427 before subtracting motion height via 0x4a4d89. The
ordinary creature bar at 0x4b5a69 always uses 90 and starts one pixel
below that point. The four-row bar scales with the scene. The name
has its own quad so neither the bar nor the weapon mesh sets its Y.
The Rust motion height remains an approximation during Fly descent.

### Guard behind GhostMaster on the Windows GPU

The Windows GNU debug build replayed two offline variants of the
December 26 server snapshot with the player at (443,443). The staged
1014 records set guard 403950 to (437,446) facing 0 and (436,444)
facing 6. See `private-validation/phase4-1226/gpu-437.png` and
`gpu-436.png`. These are static poses. The town preview also adds
background guards. Compare [original samples 1 and 12](#guard1-crossing-behind-ghostmaster-december-22)
after shifting by (+170,−80). In the second view the robe covers the
guard and the green name overlaps the helmet. The blade angle differs.

The Rust bar covers x=370–419, y=247–250 and x=402–451, y=199–202
respectively, both 50×4. On the original 4×3 crop sheet, average R−G
over the middle 41 pixels of each bar. The first sample peaks at
offsets −90 and −89 with weaker edges at −92…−91 and −88…−87.
The last has four strong rows at −90…−87. Rust gives −89…−86 in
both. The original feet positions are estimates. Retain the verified
+1 anchor pending synchronized moving frames.

## Twin City pose replay (December 26)

The isolated Phase 4 creation lab imported a fresh SQL baseline and admitted
only disposable account 65126. RustAuditArcher (4983956) entered map 1010
at (60,108). A 15-second session there returned no actors. After disconnect
and an occupancy check, the fixture was staged at (443,443) on map 1002
for a 25-second session. The original server returned four Pheasants
(look 104), two Guard1 actors (900), and exactly the three [NPC looks and
positions](#twin-city-npc-names-at-the-original-camera-center-december-22)
from the original camera comparison. Both guards ended at (436,436).
The original saved tile was restored and read back after disconnect.

The private `phase4-1226/town.json` contains the live observations.
`mixed.json` appends seven **synthetic** 1014 records using a single
identity, looks 11001–11004, 2070011003, 2670011003 and 31003, hair 810,
armor 131009 (color 2), main 420239 and off 480239. These exercise
human equipment, two [DivineHare forms](#online-transformation-sample-december-22)
and a return to a human model. They do not represent the archer's gear
or an observed cast. The replay deduplicates by appearance. Previously
the second distinct look of a single identity failed directory creation.

The Docker replay in `phase4-1226/verified` checked 51 actions per
appearance and exported 576 samples across nine sheets. All seven player
and form PNGs matched the uncached run byte for byte. All 20 standalone
effects had visible samples, including all eight Super gems. This test
does not activate a gem on the server or check its depth in a crowd.
After adding 540 and 530 the Windows replay in `windows53` checked
53 action slots on each of the nine appearances and all 20 effects.
An optional slot can use a fallback and does not prove a unique motion.

The original recording crops were rechecked at the offsets documented
for [the gate](#twin-city-gate-and-weapon-light-december-22) and
[the guard](#guard1-crossing-behind-ghostmaster-december-22). In gate
samples 3–5 the light and blade are partly visible while stone hides the
torso. In guard samples 10–12 the green name overlays the helmet and the
blade extends beyond the robe. See private `gate.png` and `guard.png`.
The server session supplied no rendered frames. Software pose samples
omit scenery, labels, shadows, jump displacement and attack trails.
Matched original and Rust footage is still needed for moving actors,
transform and death timing, and effect visibility in crowds.

## Airborne archers (December 22)

Docker REA 7.2.0 on the [verified binaries](protocol-packets.md) shows
Conquer.exe 0x4b6f22 checking role status via 0x4b4c34. Bit 0x08000000
sets target height +0x238 to 100 via 0x4a5014. Otherwise it sets zero.
At 0x4b7140–0x4b7180 current height +0x234 approaches the target by six
pixels per update, clamped at the target. 0x4a500d reads that height.
0x4d5660 selects airborne standby when elevated. With the bit set,
0x4a39f2 changes the action before submitting it to the role view.

| Ground action | Airborne clip |
| --- | --- |
| Idle 100, default including miss 310 | 501 |
| Combat standby 300 | 502 |
| Movement 110, 115, 120, 121, 130 | 510 |
| Swing 401–404 | 520 |
| Hit 320 | 560 |

For example, 3dmotion.ini key 0003500520 maps body 3 with bow 500
to `c3/0003/500/520.c3`. The other four clips use the same directory.
Rust treats both halves of a walk as movement and uses the swing mapping
for Rapid Fire. Motion and attack progress retain their existing clocks.
Only live human bodies 1–4 receive these poses. Death uses the separate
sequence below. Ghost and transform transitions keep their own handling.

MsgServer sort 6 dispatch runs through 0x470f91, 0x48ce9f, 0x48cf2e
and 0x490294 with timed status attachment via 0x424141. For Fly 8003,
the supplied cq_magictype rows require bow 500 and 100 stamina, with
40/60 seconds at levels 0/1. The data field 4194304 is distinct from
the observed role bit. Rust uses spawn 1014 and attribute 26 of 1017
for state and never schedules expiry from the skill definition.

On isolated run92 map 1038, PlayAlpha equipped 500009 and 1050001,
sat until stamina reached 100 and cast level 0 Fly at second 14.
Stamina dropped to zero. Both Windows clients reported 0x08000000
and height 100 at second 15. PlayBeta observed 501 followed by 520
on kind 25 shots at a WaterLord. At second 55 the mask and height
were zero and ground swings continued. Private logs and screenshots
are under `private-validation/ui-review/fps92`. In the follow-up
run 92c, observer frame `2665080132.jpg` shows the descending arrow
near (800,150) between the raised archer and the WaterLord. This was
a single shot. See [bow skill traces](#bow-skill-traces-december-22)
for the separate spell checks.

The 33 ms presentation tick is a compatibility estimate independent
of render FPS. The exact native cadence and frame comparisons remain open.

### Standby during descent (December 22)

The original client uses two different checks during landing. Docker
REA 7.2.0 on Conquer.exe `97ccc3276d46` shows 0x4d5660 checking current
height +0x234 for standby. At nonzero height it selects 501 or, within
the 0x4b4b46 combat window, 502. At zero the corresponding actions are
100 and 300. The separate role-view remap at 0x4a39f2 checks the Fly bit.
Consequently, once attribute 26 clears that bit, a new shot uses its
ground clip even if the archer is still descending. Both views now keep
idle and combat standby elevated until the final height step. The local
renderer samples action and height at the same instant.

For a jump (130), 0x4a42e3 reads the jump offsets via 0x4a49ff and
0x4a4d1f only with Fly clear, then adds current height. Rust suppresses
the jump arc while flying and adds any remaining lift during descent.
The regression checks a jump at 88 pixels of residual height and both
standby variants at 560 and 561 ms of a full descent.

Dispatcher 0x4a4082 also routes commands 12 and 13 to 0x4d670c and
0x4d6760. They set action 540 and target height 100, or action 530 and
target height zero, respectively. For bodies 1–4, 3dmotion.ini maps
the bow keys to `c3/000N/500/540.c3` and `c3/000N/500/530.c3`.

**December 26 update.** Docker REA 7.2.0 on the same hash found the
command source. Conquer.exe 0x4b7305 compares old and incoming Fly
status before 0x4b4c25 stores it. It posts 12 on entry and 13 on
exit through virtual slot +0x5c. Dispatcher 0x4a4082 selects standby
for state 6. Both handlers enter that state and 0x4d6760 requires
state zero. 0x4a39f2 preserves both clip IDs, starts at frame zero and
uses the action interval from 0x4a3891.

Rust samples one authored clip on the status edge for an already
visible human in standby. It keeps the lift clock independent, never
starts a clip from a cast request and gives combat, motion and death
precedence. Standby approximates the original command queue. Exact
interruption and landing timing still require paired frames. The
following run96 observations predate this change.

Run96 on the isolated original server used PlayAlpha (bow 500009)
and PlayBeta on map 1038. PlayAlpha cast level 0 Fly at second 18
and moved from (47,64) to (48,65). Both Windows traces recorded FlyMove
and FlyIdle. After natural expiry both recorded FlyIdle at every
height from 100 to 4 in steps of six and Idle at zero. To reproduce,
read LOCAL and REMOTE rows in private `ui-review/fps92/attacker96.err`
and `observer96.err` respectively, starting when flags return from
8000000 to 0. Keep the first sample at each new height. Combat standby
and overlapping jump arcs were covered by regression tests only.

### Death while elevated (December 22)

Docker REA 7.2.0 on Conquer.exe `97ccc3276d46` shows 0x4d687a selecting
death type 6 when current height +0x234 is nonzero. This includes descent
after Fly clears. At 0x4d69f0 state 0 sets target height +0x238 to zero,
copies facing +0x138 to +0xa0 and selects action 550. State 3 selects
331 and advances to state 2, then state 5. Each update sets the movement
origin and destination to current XY (+0xb4/+0xb8). There is no lateral
throw. For bow 500 the four human body keys 0001500550 through 0004500550
in 3dmotion.ini select the corresponding `c3/000N/500/550.c3` files.

The December 22 equipment check found a missing file behind one of
those keys. The private phase4-109 probe opened bow actions 501, 502,
510, 520, 530, 540 and 550 on bodies 1–4. Only body 2's 550 was absent.
Bodies 1, 3 and 4 have 36, 36 and 20 frames for that action. To avoid
rejecting the entire body on load, the Rust client uses the next
catalog candidate (body 1, key 0001500550) if the body 2 file is
absent from both loose files and archives. This compatibility fallback
does not replace an installed file or hide a malformed clip. Original
body 2 fall timing remains unknown.

Rust keeps the initial fall choice after the height reaches zero. The
server still owns death and revival. An observed 1022 kind 14 can mark
a remote victim dead before attribute 26 changes. Duplicate status updates
must not restart the descent. Ghost, revival and a new visibility interval
discard the old fall. The asset regression samples the player and observer
at the start and after the clip, including a kill followed by dead status.

On isolated run95 map 1038, PlayAlpha cast Fly with bow 500009.
PlayBeta equipped 500009 and 1050001, selected PK mode 0 and fired at
second 27. Both Windows render traces showed 0x08000000 with FlyIdle,
0x20 with FlyDead then Corpse, and 0x420 with the ghost model. Each
recorded all heights from 100 through 4 in steps of six, then zero.
FlyDead had 122 local and 125 remote samples. Both switched to Corpse
at zero height. The private logs are `ui-review/fps92/attacker95.err`
(victim, LOCAL) and `observer95.err` (shooter, REMOTE). These are Rust
render samples against the original server, not native frame timings.

## Repeated player attacks (December 22)

Docker REA 7.2.0 on the [verified binaries](protocol-packets.md) shows
Conquer.exe 0x4d5cf4 storing the current action at role +0x3dc and
the start tick at +0x3d8. With no prior swing or an elapsed time of
at least 10,000 ms (0x4b4b46), the next action is 401. Otherwise
the cycle advances through 402, 403, 404 and back to 401.

At 0x4be685 the kind 2 receiver looks up the attacker and target
(1022 offsets +8 and +12, kind at +20). For a remote attacker it
posts command 0x14 through slot +0x5c. For the local attacker it
checks 0x4b4b91 before posting 401 through 0x4d755b. Command 7
also uses the cycle via 0x4d59d1. MsgServer 0x476bd8 handles the
request. Its independent auto-attack path at 0x41d5e2 can deliver
more results through 0x41e013 without a new request.

The Rust worker records each written attack and each remote player's
observed attack once. A local kind 2 result after a configured swing
has finished can start another presentation. It cannot send a request
or extend the worker's movement lock. A reply during a swing uses the
current action without restarting it. The worker uses the committed
clip and speed flags for this check. A delayed reply and a server
repeat have no unique request ID to distinguish them. The comparison
does not track every intervening spell animation. Bow results keep
their separate [projectile timing](#normal-and-scatter-arrow-correction).

For unarmed body 3, `3DMotion.ini` keys 0003000401 through 0003000404
map to `c3/0003/000/` files 401, 402, 403 and 401 respectively.
The clips measured 1023, 990, 1023 and 1023 ms. The ordinary chase
retains its first-clip request interval. Movement gating uses the
selected clip. The fourth action keeps its own catalog ID even when
the motion is shared. `ActionSound.ini` supplies `boxing_m01.wav`
through `boxing_m03.wav` for the first three and no fourth entry.
Likewise, the [kill delay](#kill-delay-diedelay-december-12) for an adjacent victim uses
300 ms on the first three swings and the 200 ms fallback on 404.

In the isolated run91 Windows check on map 1038, PlayAlpha pursued
a passive Pheasant with 60,000 fixture HP while PlayBeta observed.
The initial fixed-tile probe lost its target when the bird moved.
The pursuit retry recorded six written cues (401, 402, 403, 404, 401,
then 401 after a pause) and nine kind 2 results. The observer showed
401, 402, 403, 404, 401, 402, 403, then 401 and 402. This exposed
the extra server results before the local repeat fix. See private
`ui-review/fps91/attacker91b.err` and `observer91b.err`.

After the fix, `attacker91c.err` and `observer91c.err` show the
first three swings against 415145, a kind 14 death and a new first
swing against 420928 after the timeout. On the attacker, written
cue 10 selected 402. Result 11 retained 402 without starting a new
swing. Result 12 started 403 without another write. Observer samples
41 and 42 show 402 and 403 at 667 and 758 ms into their respective
clips. Sample 43 shows combat idle. The logged local selections and
observer poses agree for this repeat. These muted sessions did not
test audible playback, airborne actions or the full magic combo policy.

## Unarmed counterattack frames (December 22)

In the [original diagonal recordings](#full-diagonal-flights-observed-on-the-windows-host)
the observer sees the unarmed player at (73,75) swing toward (74,76).
In repeat54, frames 2–4 best match hit action 320 at authored frames
8, 9 and 11 of 17. Frame 5 matches the start of 401. The attack is
already visible before the hit clip would have finished. Near the
end of flight54 the Pheasant returns. Frame 336 shows another reaction,
so the idle comparison ends at frame 327.

Docker REA 7.2.0 on the verified Conquer.exe shows the remote kind 2
branch of 0x4be685 posting command 0x14 through slot +0x5c. At table
0x535b88 that slot is 0x4b6b29. Its 0x13–0x1a branch processes queued
commands, clears the queue and installs the new command via 0x4a3854
at role +0x124. Dispatcher 0x4a4082 routes 0x14 to 0x4d5cf4. The
[server's repeat path](#repeated-player-attacks-december-22) sends
1022 results with actor +8, target +12, kind +20 and value +24.
Rust now stops an earlier remote physical hit or miss from covering a
newer swing. For a delayed arrow it compares the estimated impact time
to the swing start. Later impacts can still play. No combat requests,
damage, spell stuns or local movement gates change.

### Recorded pose comparison

The private Docker probe `phase4-99/attack.rs` renders the Rust model
for lookface 11003, unarmed and facing 7. It samples every integer frame
of 100, 300, 310, 320, 401, 402 and 403. Body 3 maps these keys through
3dmotion.ini to `c3/0003/000/<action>.c3`. Action 404 shares 401's
asset and cannot be distinguished by silhouette alone. The first-swing
rule favors 401 here.

| Original range (inclusive) | Samples | Best matching clip | Mean mask intersection over union |
| --- | ---: | ---: | ---: |
| flight54 7–30 | 24 | 401 | 0.743 |
| repeat54 5–27 | 23 | 401 | 0.663 |
| flight54 31–233 | 85 | 300 | 0.799 |
| repeat54 28–140 | 53 | 300 | 0.795 |
| flight54 234–327 | 36 | 100 | 0.775 |

Use frames 0–50, every third frame thereafter, and all of 229–239.
Within each saved PNG use columns 94–221 and rows 20–165. Project at
(159,142) in that PNG, fixed after an initial alignment sweep. Compare
pixels with R−B > 32 and R−G > 14, requiring rendered alpha ≥ 128.
Exclude rows 43–54, B−R > 25 and pixels with all channels above 225.
For capture midpoints below 1200 ms also exclude rows 109–126 and
columns 147–169 below row 100. Take the highest overlap per image.
Effects still obscure some frames, especially repeat54 14–18.
These scores measure pose similarity and cannot establish exact timing.

The installed-asset regression checks the left and right extents of
the colored upper body in rows 55–108 within two pixels of repeat54
frame 10, flight54 frames 15 and 27, raised fists at 233 and idle at
234. The matching Rust frames are 401 at 7, 10 and 26, 300 at 0
and 100 at 5.

### Two-client check

On isolated run99, PlayBeta at (74,76) struck PlayAlpha at (73,75)
for 40. PlayBeta's Windows trace last sampled the hit on PlayAlpha
at age 316 ms, progress 0.564. The next result showed PlayAlpha's
counterattack at age 6 ms, progress 0.006. A later hit still played
through a sample at 403 ms, followed by action 402 at age 9 ms.
Both counterattacks missed. These ages are measured from each local
event, not from input or the other client's clock. See VIEW sequences
2–5 in private `ui-review/fps92/observer99.err`.

## Player stance after a swing (December 22)

In the [original flight54 recording](#full-diagonal-flights-observed-on-the-windows-host)
the unarmed attacker faces the camera at (73,75). He begins with his
arms down, swings, then stands side-on with raised fists. Frame 233
(10,519–10,533 ms) still shows the fighting stance. Frame 234
(10,551–10,575 ms) shows ordinary idle again. Capture time includes
the lead-in before the swing.

Docker REA 7.2.0 on Conquer.exe `97ccc327` shows dispatcher 0x4a4082
routing commands 0x14 and 0x16 to 0x4d5cf4. That handler selects
401–404, enters state 6 and stores timeGetTime at role +0x3d8.
Standby 0x4d5660 calls 0x4b4b46. When +0x234 is zero and the unsigned
elapsed time is below 10,000 ms, standby uses action 300. The other
branch selects 502 instead of 501 and remains outside this ground
sample. Body 3 without weapons maps key 0003000300 in
`ini/3dmotion.ini` to `c3/0003/000/300.c3`.

Rust uses the local written attack cue and the observed 1022 kind
2 or 25 for a remote player. The server still owns the hit, damage
and death. Kind 14 on the victim leaves the attacker's clock alone.
For base player forms the renderer selects action 300 during idle
after the swing. Steps and reactions take priority. A remote step
preserves the last swing time, while death and a fresh spawn clear
it. The local cue comes from the bounded combat history and can be
evicted during heavy activity. The renderer checks expiry each draw.
The native check occurs on standby selection, so the exact last
frame may differ. Missing stance clips fall back to idle.

Run90 used two disposable Windows clients on the isolated original
server at the same map 1038 tiles as flight54. The first attempt saw
no Pheasant. In the second, PlayAlpha at (73,75) attacked Pheasant
415134 at (74,76) and PlayBeta watched from (69,80). The observer
received attack kind 2. In private `ui-review/fps90/observer90b.err`
the displayed action is attack at 0.540 s, combat idle from the
1.551 s sample through 9.553 s and ordinary idle at 10.604 s.
The observer JPEGs in `fps90/frames/` are 2661752433 before the
attack, 2661757264 during it, 2661761355 with fists raised and
2661767537 after expiry. Hair, damage and resolution differed from
flight54. This run verifies the remote stance sequence. Local timing,
movement, repeat attacks and the subsequent action-zero refresh fix
are covered by Rust tests.

## Twin City NPC idle timing (December 22)

In the [contact recording](#npc-turns-on-contact-december-22), GhostMaster
continues to move with a short repeat period while the dialogue is open.
The period is consistent with standby both before and after the camera
moves. Conductress and TCCaptain have shorter cycles.

| NPC and facing | StandByMotion | C3 frames | Rust loop | Video frames | Sample rectangle (x, y, width, height) | Observed repeat lags |
| --- | --- | ---: | ---: | --- | --- | --- |
| GhostMaster 7 | 999267100 | 31 | 1023 ms | 48–140 | 213,149,26,68 | 31, 62 |
| GhostMaster 7 | 999267100 | 31 | 1023 ms | 190–391 | 53,197,26,68 | 31, 62, 93 |
| Conductress 6 | 999006100 | 21 | 693 ms | 190–240 | 116,116,26,57 | 21 |
| TCCaptain 6 | 999009100 | 20 | 660 ms | 247–360 | 176,55,36,81 | 20, 40, 60 |

For reproduction, decode the first 14 seconds at the original 30 fps
with FFmpeg's `crop=320:320:224:112` and passthrough timestamps. Number
the PNGs from 1 as in private `phase4-87/`. Coordinates start at zero
inside the crop. For each lag compare all frame pairs that far apart
inside the inclusive range. Average the absolute difference of the RGB
sums divided by three over the rectangle and pairs. Look for local
minima. For example, GhostMaster in the second range scores 7.88 at
lag 16 and 2.79 at lag 31. Comparing two-frame changes instead of raw
brightness also gives minima at 31 and 62 for that range and 21 for
Conductress. TCCaptain's changes give nearby minima at 21, 40 and 59.
The dialogue and nearby actors affect the measurements.

The client catalog maps these `npc.ini` entries through `3dmotion.ini`
to `c3/npc/<motion>.c3`. None has an exact `Action.dat` interval entry.
The existing 33 ms fallback agrees with these samples within recording
precision. The asset regression in `tests/npc.rs` compares projected
vertices one loop apart at four phases and checks for movement. The
recording cannot establish the exact native clock, starting phase or
rest/blaze triggers. No new server action or contact reply is assumed.

## NPC turns on contact (December 22)

The supplied `Screen Recording 2026-12-02 205800.mp4` shows the player
at (442,447) talking to GhostMaster (437,444) in Twin City. GhostMaster
faces toward the viewer. At (443,443) later in the clip the visible pose
still faces the original direction. In the earlier run82 comparison the
Rust client had used facing 6 directly from lookface 76 without a contact.

Docker REA 7.2.0 on the [verified client and server](protocol-packets.md)
shows the local turn at Conquer.exe 0x4cbb39. After constructing 2031
with 0x4e065c and sending via 0x4ba628, the client finds the clicked
identity at 0x4c95e5. It skips kinds 9, 10, 14 and 21–23. For other
eligible targets it calls 0x4b47f4 with the player, then sets property
0x14 on the target's view. 0x4b47b8 reads the NPC tile at +0x23c and
+0x300, calls 0x481caa and adds one modulo eight. This cancels the
quantizer's final rotation. The signed slope boundaries are −241, −41,
41 and 241 per hundred. Zero displacement selects direction 4.
MsgServer 0x482f8e validates the contact and 0x48a06f selects tasks.
The local turn does not require a 2032 reply or a changed 2030 look.

Rust applies a presentation override only after successful contact
enqueue. The pose cache uses the displayed facing. Fixed-direction
models keep direction zero. The authoritative record and pick identity
remain unchanged. The rewrite retains the turn across unrelated snapshots
and discards it on a changed record, removal or map reset. The exact
original reset behavior has not been established.

For a diagnostic comparison, the private `phase4-82/npc84.rs` probe
sampled eight directions with the standby, rest and blaze C3 tracks
listed by `npc.ini` for appearances 7, 28 and 174. At 12.5 s GhostMaster's
standby sample matched direction 7 better than 6, while the other two
favored 6. Several actions share similar poses. This comparison does
not identify an action change or justify playing a new clip on contact.

Run86 used a disposable Windows client on the isolated original server.
At (442,447), contact with UID 968 changed the visible facing from 6
to 7 and the server supplied the market dialogue. No choice was sent.
The private `ui-review/fps78/observer86.err` samples retain lookface 76
before and after contact. To compare captures, sample the supplied clip
at two frames per second starting at zero. Use frame 4 in `phase4-86/`
and the JPEGs under `ui-review/fps78/frames/`. Take the mean absolute
RGB channel difference over x offsets −18…18 and y offsets −80…5 from
GhostMaster's ground anchor (449,336) in the original and (619,256) in
Rust. Before contact, 2658738325 scored 58.1. Afterward 2658742404 and
2658746323 scored 34.8 and 33.2. These measurements include background,
compression and differences in animation phase.

## Twin City NPC names at the original camera center (December 22)

The supplied `Screen Recording 2026-12-02 205800.mp4` shows the hero at
(443,443) on map 1002. Decode one second from 12 s at 30 fps without
resizing. Frames 1, 16 and 30 in private `phase4-82/` show all three
names. The game occupies 1024×768 inside the VM capture, centered at
(513,464). Run82 used a disposable Rust observer on the original server
at the same map coordinates, centered at (683,384) in a 1366×768 window.
The shift between the two images is (+170,−80). Guard positions, player
gear, idle frames and fonts differ.

MsgServer 0x482ce2 and 0x482d7c supply [2030 NPC data](protocol-packets.md#nearby-static-npcs-2030).
Run82 SQL confirmed the coordinates and looks. The look divided by ten
selects the `ini/npc.ini` section. The units digit gives direction 6.

| Name | UID | Tile | Look | StandByMotion | Original projected ground | Rust projected ground |
| --- | ---: | --- | ---: | ---: | --- | --- |
| GhostMaster | 968 | 437,444 | 76 | 999267100 | 289,384 | 459,304 |
| Conductress | 10080 | 435,440 | 286 | 999006100 | 353,288 | 523,208 |
| TCCaptain | 2001 | 435,438 | 1746 | 999009100 | 417,256 | 587,176 |

For each projected ground point scan x offsets −31 through 31 and y
offsets −125 through −88 for G > 100 and G − max(R,B) > 44. The first
and last selected rows, relative to ground, were as follows.

| Name | Original, all three frames | Rust before, first frame | Rust after, all three frames |
| --- | --- | --- | --- |
| GhostMaster | −102…−93 | −118…−110 | −101…−93 |
| Conductress | −102…−93 | −117…−109 | −101…−93 |
| TCCaptain | −102…−93 | −118…−107 | −101…−90 |

The private `ui-review/fps78/frames/` captures before the change are
2657653649, 2657666706 and 2657680565. The updated JPEGs are 2657950538,
2657963950 and 2657977157. In both clients GhostMaster appears in front
of the noticeboard. The original recording includes a guard partly
behind GhostMaster. The Rust guard was elsewhere during the comparison.

The renderer places the 18-pixel label quad at −104 logical pixels and
uses RGB (0,255,0) for these three appearances. The previous mesh-top
anchor moved with the idle pose. The glyphs still differ, including the
descender in TCCaptain. Booth, health-bar and label-only paths keep their
previous placement. Docker REA 7.2.0 on the hash-checked Conquer.exe
identified 0x49c592 as a bitmap outline draw and 0x4b64f3 as actor text.
Neither established a general static NPC placement formula. The offset
and color are a compatibility adjustment based on the measured frames.

## Guard1 crossing behind GhostMaster (December 22)

Use the supplied `Screen Recording 2026-12-02 205800.mp4` at native
resolution. Starting at 9.75 s, sample three seconds at 4 fps and crop
264×220 at (90,252). Count samples from one. The camera stays fixed at
[the run82 comparison position](#twin-city-npc-names-at-the-original-camera-center-december-22).

* Sample 1 shows Guard1 in front of the board, to the left of GhostMaster.
  The guard's feet are near (225,416) in the full image.
* Samples 7–8 show the guard turning toward the NPC. The blade passes
  behind the NPC's sleeve.
* Samples 10–12 show the sleeve covering part of the guard while the
  blade extends past the other side of the robe. The green NPC name
  overlaps the guard's helmet. At 12.42 s the board is visible behind
  both figures. The guard's feet are near (257,368).

The asset test `twin_city_guard_crosses_behind_ghostmaster_in_front_of_the_noticeboard`
loads map 1002 and checks the resolved `capital54.dds` footprint. With
screen center (513,464) and player tile (443,443), the two guard foot
positions correspond to (437,446) and (436,444). Those are estimates
from the recording. The server-confirmed NPC tile (437,444) projects
to (289,384). The [native ordering rules](#scenery-and-crowded-tiles-december-22)
put the board first at both positions. Guard1 sorts after GhostMaster
at the first position and before him at the second. Only the latter
pair overlaps enough to see the occlusion directly.

This checks projected positions and draw order. It does not compare
the pixels of a Rust GPU capture, establish the original guard packet
coordinates or test an active gem. The original recording remains under
`references/recordings` and the crops can be regenerated in memory.

## Twin City gate and weapon light (December 22)

The supplied `Screen Recording 2026-12-05 014523.mp4` shows a dual-wielding
player jumping through Twin City's gate onto the wooden bridge. Use the
1018×772 source at its original size. Seek to 9.2 s, sample at 10 fps
and compare the first eight frames. Read the HUD from the top left and
inspect the 240×224 crop at (392,176).

At sample 1 the wall covers the player. At sample 3 the white name
appears over the stone and part of the gold weapon light is visible
on the right. At sample 5 a blade is visible through the arch on the
left while the wall covers the torso. At sample 6 the torso enters
the opening. By sample 8 the player is passing out onto the bridge.
The footage shows continuing weapon light. It does not identify a gem
activation or the equipped item IDs.

The asset regression `twin_city_arch_masks_the_player_and_weapons_together`
loads map 1002 and applies the [world ordering rules](#scenery-and-crowded-tiles-december-22)
to the player and nearby map objects. It reads the first texture of
each sprite in front of the player, starting with the frontmost one.
For this diagnostic, a texel with alpha above 128 counts as cover.
The paths below are relative to `data/map/mapobj/newplain/city/`.

| HUD tile | Two offsets from projected feet | Frontmost cover at those points |
| --- | --- | --- |
| 439,419 | (−48,−96), (+16,−96) | ct080.dds, ct080.dds |
| 439,421 | (−48,−144), (+16,−144) | ct085.dds, clear |
| 439,423 | (−56,−64), (0,−64) | clear, ct084.dds |
| 439,425 | (0,−80), (+56,−80) | clear, ct084.dds |
| 439,427 | (0,−80), (+56,−80) | clear, clear |

The renderer groups the hero meshes and weapon effects before ordering
the world objects. The name is a later overlay. The test samples the
cover over that group at integer cells, without rendering weapons or
labels. It does not establish a pixel match at the fractional position
in each original frame. The [jump request](movement-timing.md#december-21-jump-calibration)
has no fields for sprite coverage. This comparison uses the original
recording and local assets only.

## Player idle entry and recurrence (December 22)

In the original flight54 sequence, use the unarmed body 3 upper torso
at x=132…185, y=56…107. Compare RGB bytes exactly within each action.
Collapse consecutive duplicate crops and take the difference between
the capture midpoints of successive appearances of each identical crop.
The private Docker probe is `phase4-110/jump.rs`. Occlusion and dropped
frames prevent matching every pose. To isolate single loops, the table
reports only intervals within the indicated windows around the authored
period. This tests consistency with the clip length, not exact frame phase.

| Frames | Action | Authored period | Window | Intervals | Median | Range |
| --- | --- | --- | --- | ---: | ---: | --- |
| 31–233 | 300 | 21 × 33 ms | 500–900 ms | 56 | 699 ms | 644–777 ms |
| 234–327 | 100 | 42 × 33 ms | 1150–1650 ms | 17 | 1432 ms | 1333–1484 ms |

Docker REA 7.2.0 on Conquer.exe `97ccc3276d46` shows 0x4d5660 selecting
standby, 0x4a39f2 clearing frame +0xd8 and storing the action start at
+0xe0, and 0x4a3d20 advancing from that start using interval +0xe4.
Previously an ended swing or step could join the global animation clock
partway through action 100. Rust starts the player's ground idle on its
first presented frame and retains the clock across subsequent draws of
the same body and visit. A skipped presentation cannot commit a new
clock. Effects keep their independent time. The first presented draw
approximates the original action start. Native half-frame rounding and
continuous Rust interpolation remain distinct.

The [server attack path](#repeated-player-attacks-december-22) supplies
1022 kind 2, with no field for this frame number. On disposable run111
(map 1038), the two Windows probes logged the progress supplied to the
renderer before presentation. In `ui-review/fps92/*113.err` the normal
four-clip chase request produced one swing. Relative to each client's
own preceding PRESENT timestamp, PlayAlpha entered attack at 6.065 s
and idle at 16.064 s. PlayBeta saw Alpha enter attack at 7.833 s and
idle at 17.825 s. Both logged idle progress zero. The two captures have
independent origins. Probe 112 also returned to zero on both clients.
Probe 111 used a raw request without configuring the repeat clip lengths,
so its asymmetric repeat animations cannot establish normal input behavior.
Probe 113 did not exercise multiple repeats. See the earlier repeat test.

## Two players beside the Twin City steps (December 22)

In the [original observer return](dec16-online-transactions.md#original-observer-at-twin-city-re-entry-december-22)
sample 11, both names are white with dark outlines. The observer's
guild line overlaps the remote player's shirt. Both figures obscure
the stone steps and the weapon light appears beside the observer's
hand. At 285.8 s the separated remote figure has a dark translucent
shadow with pavement visible beneath it. The nearby gold King title
crosses the pavement above the observer. This is separate from the
light on the weapons. No gem activation can be identified in this sample.

The Rust observer at the [noticeboard](#online-twin-city-noticeboard-check-december-22)
also keeps white names visible over overlapping meshes. The steps and
noticeboard have different geometry and cameras. A paired crowd capture
with the same attachment and gem frames is still needed.

## Online Twin City noticeboard check (December 22)

Two Windows Rust clients on the isolated run78 original server used
map 1002 at 1366×768. PlayBeta stayed at (439,446). PlayAlpha started at
(436,443), crossed to (428,440) at 10 seconds and returned at 20 seconds.
The network movement snapshots reached the requested tiles by seconds
12 and 22. No user accounts or standard server ports were used.

The private evidence is under `private-validation/ui-review/fps78/frames/`.
Compare these observer captures from the same camera.

* `2656929409.jpg` shows GhostMaster in front of the noticeboard before
  the second player enters.
* `2656943731.jpg` shows PlayAlpha between GhostMaster and the board.
  The two white player names and green NPC name remain visible over
  the overlapping meshes. A tree partly covers the Pheasant on the left.
* `2657060980.jpg` shows PlayAlpha on the far side of the board during
  the capped repeat. The roof and leaves overlap the feet. The second
  camera in `2656959167.jpg` shows the same destination in the first run.

These are server-backed Rust observations. The supplied original client
was left alone. An original recording from the same camera is still
needed for the frame comparison.

### Frame times near the board

The private debug build used muted audio, V-Sync off, a reported 144 Hz
monitor and separate profiles from normal play. It logged elapsed
microseconds after successful draws. Each cell gives **observer / walker**
FPS from intervals between the first and last samples within each window.
The windows start at walker seconds 6, 10 and 20 and end before seconds
10, 14 and 25. These include the short walks and time standing at the
destination. Capture requests at walker seconds 5 and 18 were outside
the windows. Observer times were aligned approximately using screenshot
timestamps, with offsets of 29.85, 3.85 and 14 seconds respectively.

| Log suffix and settings | Before walking | Outbound | Return |
| --- | ---: | ---: | ---: |
| No suffix, unlimited | 134 / 137 | 79 / 71 | 127 / 118 |
| 79, 144 cap | 135 / 137 | 132 / 134 | 135 / 136 |
| 81, 144 cap, no live polling | 106 / 111 | 91 / 95 | 100 / 102 |

In run 79 both windows reached 144 successful draws in individual seconds.
Slow periods often affected both windows together and changed between
runs. The walker had 95th-percentile outbound frame intervals of 25.6,
11.4 and 16.4 ms. In run 81 the observer logged 66.2 and 52.8 ms in
submit/present near seconds 49.8 and 50.2, after the walker exited.
These isolated stalls do not explain all the variation. Per-frame logging,
other host activity and different nearby actor populations limit comparisons.
The captures measure application throughput, not monitor scanout or VRR.

Exclude run 80. The walker received the character and prepared the CPU
map, then reported Windows I/O error 997 before world entry. The test
window was closed. The next staggered login completed. The failed call
was not identified, so the transport retry policy remains unchanged.

## Scenery and crowded tiles (December 22)

Docker REA 7.2.0 on Conquer.exe (SHA-256
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`)
shows 0x48b224 advancing from index zero with 0x4c2003. A non-terrain
object goes to the first type-2 part satisfying 0x4908a3. That test
includes the anchor and excludes the lower edges at x−width and y−height.
0x49070d inserts before the first child in front. With overlapping X
footprints it compares Y, with only Y overlap it compares X, and otherwise
it compares X+Y. Only the outer layer extends the insertion search over
equal-depth neighbors. The original server supplies positions and map
identities. These comparisons run locally and change no packet fields.

The renderer rounds each ordering key to a cell once, keeping projected
vertices continuous. At the Twin City noticeboard (435,446), a moving
actor at (435.49,443) stays behind the board. At (435.5,443) it sorts on
the same side as GhostMaster. The half-cell transition is a test of the
rewrite's conversion to native integer cells, pending a matched video.

The asset regression uses the adjacent 7×9 `bridge06.msk` parts anchored
at (152,548) and (159,548) on map 1002. It checks stable order for 64
objects on either side of x=152.5. A separate synthetic case exercises
overlapping parts. The static scene footprints examined on 1002, 1038,
1011, 1015 and 1020 had no shared in-bounds cells. Dynamic furniture
was outside that scan.

The outer insertion now scans the equal-depth run only for the final
lower bound. In the private `phase4-74/depth76.rs` Docker probe, 5,000
generated layouts of 32 integer-position objects without terrain parents
matched the previous ordering. Median times over 15 optimized sorts of
objects **all on one tile**, excluding input cloning, were as follows.

| Objects | Previous | Updated |
| ---: | ---: | ---: |
| 64 | 34 µs | 4 µs |
| 128 | 355 µs | 18 µs |
| 256 | 2,254 µs | 59 µs |
| 512 | 16,629 µs | 189 µs |

These synthetic CPU samples exclude GPU work, network activity, animation
and presentation. They cannot predict normal gameplay FPS or establish
visual parity in a live crowd.

## Twin City arrival and appearance samples (December 22)

The supplied `Recording 2026-11-30 041437.mp4` is 30 fps. Decode from
242 s without frame conversion and number the frames starting at 1.
Private evidence is in `private-validation/phase4-74/`. Frame 95 still
shows the previous map. Frame 96 (245.167 s) shows Twin City (440,390),
the local player with red hair and clothes, and two guard shadows.
Frame 97 still lacks the guards. Frame 98 shows the guards, including
their shields, about 67 ms after the first shadows in the recording.
These are capture samples. The loading time is not a fixed delay.

For a repeatable check at 1026×876, count pixels with R > 110, R−G > 60
and R−B > 35 in the inclusive rectangles below.

| Frame | Hair (510,350)–(529,367) | Clothing (501,396)–(525,422) | Lower guard (450,489)–(519,599) |
| --- | ---: | ---: | ---: |
| 95 | 0 | 0 | 0 |
| 96 | 174 | 416 | 0 |
| 97 | 174 | 416 | 0 |
| 98 | 201 | 507 | 172 |

Following the [simple shadow draw](#character-shadow-opacity), the Rust
renderer allows live nonhuman creatures with a prepared model to draw
their simple shadow during texture loading. Only the shadow enters world
order. The actor cannot be picked and has no label during that interval.
This generalizes the guard observation. Full shadows require mesh geometry.
Human actors retain the [first appearance gate](dec16-online-transactions.md#shared-armor-and-different-heads).
The recording shows a local transfer and cannot establish the timing of
another player's cold appearance from a second client's perspective.

The asset tests now sample NPC types 1, 2, 7, 605, 992 and 993 from
`ini/npc.ini` in eight directions at 0, 375 and 1250 ms. Guard1, Pheasant,
WaterLord and player forms 242, 273 and [367](content-coverage.md#transform-367-motion-family)
exercise idle, both run halves, attack and dead poses at start, middle
and end in eight directions. These checks cover texture decoding and
finite geometry, including fallback clips. They do not compare pixels
with the original animations.

## Online transformation sample (December 22)

Run61 used two disposable casters on map 1038 and a third online Rust
observer. For DivineHare 1350 levels 0 and 4, both casters reported stamina
100 → 0. The initial lookface 11003 became 2070011003 and 2670011003
after 104 and 106 ms. They reported 11003 again at 40.165 and 80.155 s
from the cast. The observer saw both models together, gray and orange,
with a single part each at scales 1.0 and 1.1. The first caster jumped
from (47,64) to (50,67) and reverted with armor 131009. The second caster's
expiry was recorded locally. Exact frame alignment with native playback
remains open.

The frozen MsgServer (SHA-256 prefix `38c676e1`) dispatches sort 19 at
`0x48cf2e` to `0x492637`, which calls `0x477592` and `0x42483b`.
`0x416dd7` combines the base look with 10,000,000 times the form ID.
The two cq_magictype rows use powers 2020/2024 and step_secs 40/80,
mapping through cq_monstertype to appearances 207/267. Conquer.exe
(`97ccc327`) extracts the form at `0x4ea441` and applies it at `0x4a4e6f`.
GameData.dll (`f9201b40`) reads Transform.ini at `0x10002127`.
Both forms permit jumping, with scales 100/110. Their armor.ini keys
207000000 and 267000000 share Mesh0 207000000 (`c3/monster/207/100.c3`)
and use their respective numbered DDS files under `c3/texture`.

The installed-asset regression in `tests/character.rs` reconstructs both
outfits, applies each server look and restores the original human look.
It checks the texture, scale and head visibility and samples the first,
middle and last poses of idle, both run steps, jump, attack and death for
nonempty finite geometry. This exercises the renderer's pose inputs.
It does not establish which actions the server permits while transformed
or whether their timing matches an original recording.

## Transformation controls and timer (December 26)

Docker REA 7.2.0, frozen Conquer.exe SHA-256 prefix `97ccc3276d46`
and MsgServer.exe `38c676e1db7e`. Raw results stay in private-validation/rea.

- Client 0x4c4444 checks the hero form at +0x4c (0x4aa0ae) and
  clears ordinary skill availability. The exception at 0x4c442d is
  magic object +0x10 equal to 19 (MagicType.dat sort at +4).
  Equipment and other eligibility checks still apply. The cast paths
  0x4c48e8 and 0x4c4c9e mark +0x1df8 for sort 19.
  Rust applies the form gate at selection, queue and write, retaining
  the selected skill. Basic attacks and ghost controls remain separate.
  This is client behavior. Server validation at 0x471634 and dispatch
  through 0x470f91 do not establish an identical blanket server ban.
- Local 1105 (caster +4, skill +12, level +14) at 0x4e6e34 calls
  0x4aa0b7. Sort 19 records set hero +0x1e04 to receipt time and
  +0x1e08 to MagicType +60 seconds times 1000. For example Golem
  1270 levels 0–7 use 35–70 seconds, WaterElf 1280 level 0 uses 30,
  DivineHare 1350 levels 0 and 4 use 40 and 80, and NightDevil 1360
  starts at 60. All installed sort-19 records follow this lookup.
  0x4aa3e1 uses whole remaining seconds at (width − 200, height − 220),
  at least two digits for durations through 100 seconds, three above,
  yellow until fewer than ten seconds remain, then red. Rust uses
  tinted CountB glyphs as an approximation of native 0x4e08f6.
- 0x45fbfa uses Magic.Ani XpSkillType3 in a 68×50 window at
  (width − 68, height − 173), widened to 118 with the vending button.
  Rust uses the visible 50×50 slot. 0x46eab4 references StrRes 10379
  (Restore Appearance). Calls at 0x45f552 and 0x45f5e0 lead to
  0x4c558e sending 1010 subtype 118 (+22), hero ID +8 and zero
  data, coordinates and facing. MsgServer 0x45d64a case 0x76 checks
  the active object at +0x604 through 0x45fd28. 0x4249e3 releases
  it and 0x424a8f broadcasts 1017 appearance 12, maximum HP 1 and HP 0.
  0x42483b stores the form, duration and start at +0x604/608/60c.
- Follow-up with Docker REA 7.2.0 on the same hashes found the visibility
  gate at Conquer 0x4aa500. The form must be active, neither 0x400 nor
  0x20 may be set, and elapsed time from +0x1e04 must reach **30,000 ms**.
  The transition at +0x1e0c posts 0x433 or 0x434 to 0x4751c5, which calls
  0x45fbfa. This fixed gate applies even to a 35-second Golem. Rust
  refreshes the cached tray at the threshold and checks it again at
  queue and write alongside identity, epoch and form.
- MsgServer 0x492637 calls 0x477592, which declines to build 1105 for
  a zero caster or target. The form path still reaches 0x42483b.
  Golem has target flags 2 and normally targets self. A missing packet
  in the reported session is unconfirmed. Rust now keeps only sort-19
  local 1105 records, including same-form renewals and late replies.
  As a compatibility fallback a successful sort-19 write can supply
  the skill and level if a changed 1017 appearance arrives within five
  seconds without 1105. In that case the clock starts at appearance.
  An unknown newly observed form starts only the button delay. No
  countdown changes appearance.

Live Golem 1270, level zero, on December 26. In the instrumented Rust
client against the supplied MsgServer, log `priority26/a/log.txt` tracks
milliseconds from handoff. Form 214 and self 1105 were visible at
296053. The early Restore request at 300289 left the form active.
In `a/ScreenShot`, 2988632417.jpg shows yellow 30 without the button.
The first eligible sample at 326061 was 30.008 seconds after appearance.
2988659448.jpg shows red 03 and the button. Restore at 328260 cleared
the form and timer by 328598, and HP returned from 48025 to 7002.
This run exercised manual exit with 1105. Natural Golem expiry and
the missing-1105 fallback were not exercised online.

### Hits while sitting or casting Bless (December 26)

Docker REA 7.2.0, same frozen binaries as above. MsgServer 0x452254
calls attacker slot +0x16c (0x417996), then target +0x170 (0x417c66).
For pose 250, 0x417df0 checks the pose and calls +0xf4 (0x425fb9)
with 100. The instructions following the call shift the unsigned word
at target interface +0x7c2 right once and pass attribute 9 to 0x4151f4.
There is no full-bar exemption in this branch. The server owns the
stamina update. This branch can also run after reflection reduces the
result to zero. A zero on the wire alone cannot distinguish a miss.

Conquer 0x4be685 selects 320 for damage and 310 for misses. 0x4921e2
uses positive spell results for sorts 1, 3, 4 and 5. Rust retires Sit
on positive non-self 1022 kinds 2/25 (target +12, value +24) and
these 1105 targets (+20, value +24, stride 12), on both local and
observer views. A miss leaves the pose intact.

Bless 9876 is sort 6, action 903. MsgServer 0x4224a6 maps internal
0x02000000 to caster 0x40000000 and 0x04000000 to recipient 0x80000000.
0x415afa removes those statuses and updates attribute 29. Its callers
include 0x41596e and the attacking player's battle loop 0x41e013.
The incoming target handler 0x417c66 explicitly removes 0x20000,
a different mask. No direct incoming-hit cancellation of server Bless
was established. As a presentation choice, confirmed damage interrupts
the caster's LuckDiffuse until status clears or a new Bless arrives.
LuckAbsorb, status flags and Lucky Time remain server-controlled.
See the effect mappings below.

### Paired Thunder and Bless (December 26)

Two instrumented Windows clients on the isolated original server, map
1038. Logs and native screenshots are in `private-validation/priority26`.
Times are milliseconds from each client's own world handoff.

* On a, level-zero Thunder 1105 dealt 16 at 120089 and 131532.
  Seated stamina went from 100 to 50 and 68 to 34. Sit cleared on both
  hits. On d the target was Idle at 109919 and again at 119012.
* On a, Bless 9876 at 151149 consumed 100 stamina. Thunder at 153870
  dealt 16 with stamina still 3. Compare 2988484662.jpg and
  2988487567.jpg. The caster's blue effect disappeared while the red
  Stigma effect remained. The 0x40000000 bit persisted through another
  hit at 239432. The test establishes visual interruption only.
* On d, selection 1000 survived a session cast and the 1105 hit at
  216477. At 217838 the UI observer pressed [947.5,746] in the
  1366×768 footer, dragged to scene center and released. It recorded
  active drag, no command, no selection and no remaining capture.
  This used scripted UI calls. Unfocused right-click attempts produced
  no cast and do not establish physical portrait behavior.

## Target selection and projectile impact, December 16

Binary hashes are recorded in [the December evidence](inventory-settings-guild.md).
REA 7.1.0 for Conquer 0x478bb2, 0x4c4423 and 0x4c96c1 shows that
MagicType.dat record +36 equal to zero falls through to actor selection.
The picker includes dead roles for 1050 and 1100 and uses record +24
to distinguish attack preference from friendly preference. In the
supplied table Thunder, Fire and Tornado use zero. Cure uses 1 and
allows clicking the caster. Bit 4 retains ground precedence, bit 2
targets self and passive bit 8 remains disabled. The rewrite filters
offensive targets through its PK rules and limits revival to fallen
players. Exact overlap priority, team portrait targeting and support
for other special targets still need comparison.

Sort 1/6 uses target coordinates. Other targeted spells retain the
cursor tile subject to the existing Hercules rule. No change to
MsgServer 0x476bd8 action 21 validation or 1105 authority. The new
selection paths reuse the worker's original cast submission.

For playback 2, damage numbers and impact sound +1184 now use the
same flight time as the target effect and reaction (0x492b93).
The flight cadence remains estimated at 33 ms. The caster cue +856
is immediate. Playback zero and record byte +75 bit 0x10 suppress
numbers and sound as well as poses and effects (0x491e6e, 0x4e6e34).
RapidFire keeps its split schedule. Synthetic target and timing tests
do not establish live casting, projectile timing or visual parity.

## Lifetimes, XP countdown and Status-page corrections

REA/rea-agents 7.0.0 checked the frozen Conquer.exe SHA-256
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
and MsgServer.exe SHA-256
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
Receipts are ignored `private-validation/rea-ui-state/lifetime-*`, `xp-*` and
`proficiency-native-rank-*`. Failed undefined-function lookups are retained;
the subsequent Decompile receipts are the usable evidence where applicable.

| Original path | Verified behavior |
| --- | --- |
| Client 0x4dcfac, 0x486cac | Native 20-byte 1101 action 1 adds floor identity; action 2 removes it; action 3 is pickup presentation, not an independent removal. |
| Server 0x4875c1 | Generated floor equipment gets lifetime 180 seconds, monotonic seconds anchor at object +0x74, lifetime at +0x70. |
| Server 0x487720 | Dropped existing items use catalog field 12 / 8 + 60 seconds, capped at 180; missing catalog uses 180. This is the server's assignment, not time since a new observer first sees it. |
| Server 0x487828 | Unowned silver uses amount / 8 + 60 seconds, capped at 180; owned silver uses 180. Nonzero owner also gets a separate 30-second protection clock; protection is not disappearance. |
| Server 0x487525 | Floor destructor unregisters it from the map and broadcasts 1101/action 2. |
| Server 0x47ae4c, 0x4790f1 | Creature removal path records a 10-second interval/seconds anchor; explicit removal broadcasts 1010/132. The complete scheduler/AI transition into that removal remains outside this static slice. |
| Client 0x4b7305 | Status mask 0x800 stores the actor's fade start at +0x3d4. |
| Client 0x4a42e3 | Mesh alpha decreases by approximately 0.00026666667 per millisecond, reaching zero after 3.75 seconds. This is distinct from the death-animation clock. |
| Client 0x4a8a52, 0x4db40c | XP-ready mask 0x10 draws a 20,000ms countdown, x=100 through screen width-10, y=height-85, height=10. Its left edge advances and its color changes green/yellow/red. |
| Client 0x4a8d8e; server 0x45d64a / 0x41e806 | XP-ready expiry sends 1010/93 with zero data/coordinates. The server clears XP-start state; the separate nonzero diagnostic sentinel is not used. |
| Client 0x46636e / 0x4663bd | Level 20 uses its centered emblem. Other stock levels divide into level/5 large symbols and level%5 stars; large spacing 26px, star spacing 14px in two rows, and star origin after large symbols uses 24px per large symbol. |

The existing floor receiver already removes action-2 identities and publishes a
new ground snapshot to the renderer. Its regression covers add, pickup indication
and removal. No automatic local floor TTL or query packet was added: that would
hide server-owned items early when entering an area containing older drops.
The [two-client lifetime check](#two-client-floor-drop-lifetime-check) below
records a server removal after continuous observation.

Actors now retain dead/fade spawn state and received status 26, render a monotonic
3.75-second fade, and stop drawing/picking after it reaches zero. Server despawns
still remove the authoritative record; new live spawns reset the visual clock.
Names and particles follow mesh opacity. Simple shadows use their own curve
from the same status timestamp. A kill alone does not start either clock.

### Character shadow opacity

Docker REA 7.2.0 on the same frozen binaries confirmed the simple shadow
draw in Conquer.exe 0x4a42e3. Mode 1 selects frame 0 of `[SimpleShadow]`
in `ani/common.ani`, mapped to `data/pic/Shadow/simpleShadow.dds`.
At 0x4a451e–0x4a4551 the client reads the status timestamp at +0x3d4
and subtracts one alpha unit per 20 whole milliseconds from 255, clamped
at zero. At 0x4a4607–0x4a4637 it multiplies by the float 0.7 at 0x5358d8
and converts to an integer for the bitmap draw. Rust uses the truncated
byte divided by 255. At 3,750 ms the mesh is invisible but the simple
shadow multiplier is still 47/255. The last nonzero byte disappears at
5,080 ms if the actor is still present. Full shadows instead use 0.35
times mesh opacity. Ghosts cast neither shadow.

MsgServer.exe 0x47ae4c stores the ten-second interval and seconds anchor
at +0x84/+0x88. Its 0x4790f1 removal path broadcasts 1010/132. Removal
ends drawing immediately even if the shadow still has nonzero alpha.
No shadow can be picked or keep a despawned actor alive. The tests cover
fade onset, repeated status, selection through a lingering shadow and
revive. Pixel-level agreement with the original lighting remains unverified.

XP timing starts on the network-owned ready transition, survives map changes,
and clears on a fresh initialization. At expiry the worker sends action 93 once
and closes the presentation window without falsifying received attribute bits.
Rejections, subsequent readiness and real skill casts remain server-owned. The
bar uses a single uploaded palette and a changing GPU rectangle; no per-frame
HUD image composition/upload is needed. Headless countdown images are explicitly
synthetic; they do not establish a live XP-selection/timeout round trip.

Skills/proficiency pages now retain the shared battle-power badge and selected
Status tab. Proficiency categories use native Button90/91/92 artwork and the
native rank-symbol arrangement above, within GUI134's Dialog9 background.
Footer Skill and its right-edge tray icons/page controls keep the normal cursor,
per the owner's latest instruction; skill tooltips remain. These are local
presentation changes; the existing native 1025/1103 records remain their server
data source. Neither a new server command nor a local skill grant is required.

Validation: 279 workspace tests and Clippy with warnings denied passed, as did
Windows GNU/Linux builds and the MSVC check. Logs use the
`private-validation/rea-ui-state/lifecycle-ui-*-final.log` prefix. Native Windows
headless UI replay exited successfully into `private-validation/ui-review/lifecycle-ui-01`;
proficiency and midpoint XP-countdown images were visually inspected. Synthetic
countdowns cover 0/10/19.5 seconds. No live login, XP cast, floor drop, player-data
mutation, or server restart was performed for this follow-up. Interactive native
XP timing and the original reported session remain unverified. The
[later corpse check](#two-client-corpse-fade-and-respawn) covers a
Pheasant in the Rust clients.

### Two-client floor drop lifetime check

🟢 **PASSED** — Two instrumented Rust clients stayed within view of an
uncollected Pheasant drop on map 1038. The isolated server used a temporary
spawn and two disposable level 1 characters with raised strength and health.
Neither client changed maps, picked up the drop or signed out during the
observation. Both recorded floor ID 2, type 2100097 at (75,75).

| Client | 1101 action 1 at (s) | 1101 action 2 at (s) | Elapsed (s) |
| --- | ---: | ---: | ---: |
| Attacker | 97.771 | 280.613 | 182.842 |
| Observer | 95.685 | 278.527 | 182.842 |

Times use each client's own trace clock. Both ground lists contained the
item before removal and were empty on two subsequent checks. Neither trace
contained a pickup action. REA 7.2.0 on the binaries above confirmed that
client 0x4dcfac reads the action at +18 and calls 0x486ccd with the floor
ID at +4 for action 2. Server 0x487525 sends that action during removal.
The measured interval includes server scheduling and packet delivery.
It does not establish a fixed client timer.

Both traces also showed death (1022), status 26 changing from 0x20 to
0x820 (1017), then despawn (1010/132) for two Pheasants. The attacker
received the fade flag 5.881 seconds after each death and the despawn
packets after 9.858 and 9.942 seconds respectively. These are packet timings.

### Two-client corpse fade and respawn

🟢 **PASSED** — Two disposable level 1 characters with raised strength
and health took turns killing a Pheasant on map 1038. Both Rust clients
recorded the following intervals from the server's 1022 death message.

| Victim ID | 1017 flags 0x820 | 1010/132 despawn | Next live ID |
| --- | ---: | ---: | ---: |
| 415152 | 5.654 s | 9.803 s | 417552 |
| 417552 | 5.856 s | 10.300 s | 418274 |

The first capture sequence shows a fallen body with a name, then a
partially transparent body and name, then clear paving in both views.
The second corpse was partly obscured by chat. Both clients still
reported ID 417552 as dead during the fade and later showed 418274
alive at the same spawn tile. The second kill's loot remained visible.
The capture harness sampled frames around the packet events. These
samples do not measure the precise fade duration or establish parity
with every original death animation.

The paired screenshots and packet traces are in ignored
`private-validation/server-lab/team43/fade47/{c,d}/`. The first kill
uses the prefix `a`, the second `b`. Compare `still`, `middle`, `late`
and `gone` for each sequence.

### Visual check of an uncollected weapon

🟢 **PASSED** — A separate two-client run on map 1038 produced a
BronzeDagger (type 490004, floor ID 2) at (75,77). After the players
settled at (69,75) and (75,70), the harness captured both views every
20 seconds and again after both clients received 1101 action 2.
The interval from action 1 to action 2 was 182.995 seconds for the
attacker and 182.996 seconds for the observer. Neither picked it up.

The final pre-removal frames show the dagger and yellow name in both
views. The post-removal frames show bare paving at the same location
and both ground lists are empty. The paired captures are in the ignored
`private-validation/server-lab/team43/visual46/{c,d}/` directories as
`view6.png` and `removed.png`, alongside each client's packet trace.
Neither run reproduced indefinite retention. The original reported
session has no matching trace.

## Current December 5 follow-up

Shared C3 `SHAP`/`SMOT` support reconstructs bounded, elapsed-time ribbon geometry.
This fixes goldendragon's omitted tail layer through the common effect loader.
Docker/REA 7.0.0 checked C3_CORE_DLL.dll SHA-256
`16ea2e1027ffb989abec4786dbd0975e8a98cb80a0f51f56bdf4261d8ccbfbb5`:
Shape_Load 0x10013640 reads name, polygon point arrays, texture and segment count;
SMotion_Load 0x10013420 reads frame count and 64-byte matrices. Shape_Draw
0x10013ae0 builds endpoint-history strips with 0.95 texture-U span. Reconstruction
uses authored history, independent of redraw rate. Exact world/attachment history
during movement and native visual comparison remain separate from format coverage.

The read-only audit examined 6,865 original item records, registered inventory/
floor images including dye variants, and 1,828 distinct effect C3 files. 353 files
contain supported ribbons; their generated geometry passed. 46 registered effect
files are absent and one separate particle profile fails finite-value validation.
Keep these failures visible; do not invent effects or relax the particle validator.
Named-effect replay checks Super gems, Aegis4, Hercules and Cyclone resources.
Goldendragon has sixteen mesh layers, including eight formerly omitted ribbons.
The complete audit is private-validation/rea-ui-state/combat-assets-all-05.json;
named replay is private-validation/ui-review/combat-effects-08. Earlier failed
or partial reports are retained as diagnostics and are not successful evidence.

Confirmed 1105 results now drive native sender/target effects and sounds.
Conquer.exe 0x4921e2 reads sender effect/sound at raw MagicType offsets 792/856,
target delay/effect at 1116/1120 and impact sound at 1184 after the additional
1580 delay. Learned profiles prefetch on bounded workers. Audio waits briefly
for decoding; map/session changes discard pending cues. This adds ordinary role
effects, not full projectile, ground-spell or persistent-status visual parity.
Hercules requires two matching weapon types; club plus sword cannot activate it.
A sent request still does not prove a successful cast.

Attack presentation cues follow successful socket writes, separately from damage
results. This avoids starting another swing from a delayed hit/kill receipt.
Animation and ActionSound.ini share those cues. Dying creatures use their own
body sound bank, with a bounded short cache when death and removal coalesce.
Native dispatcher 0x4dfe12 and attack handler 0x4d5cf4 distinguish presentation
from hit results. See [repeated attacks](#repeated-player-attacks-december-22)
for the 401–404 cycle. The body-3 club/sword 401 clip has 31 frames at the 33ms fallback interval
(1.023 seconds). No arbitrary faster repeat timer was added. Facing follows the
target without requiring approach movement. New locomotion/jumps wait for the
committed attack's configured authored duration on the worker. Cancellation stops
future requests, preserving the current animation. Live timing/audibility remain
owner acceptance checks.

Native 0x474f7f immediately casts self-targeting XP choices (flag 2), retaining
the regular footer selection. Other choices select the footer and close trays.
0x4c4444 excludes passive flag 8 and verifies equipment/status. Disabled icons
and silent rejection apply to both trays and status. Server removal or new
equipment/resource/death restrictions clear an unusable footer selection.
0x4c06dd confirms owned 1010/109 magic and 1010/110 proficiency removal, using
the ID at wire 12 and identity at wire 8.

Weapon proficiency is now received from the server. MsgServer 0x47d891 constructs
1025 with a twelve-byte payload (sixteen bytes including header): ID u32 at 4,
level u16 at 8, reserved bytes 10..12, EXP u32 at 12. Keep bounded rows and raw
reserved bytes. Status uses original Control.Ani Weapon*/Weaponlevel* art and
WeaponSkillName.ini / WeaponSkillLevelExp.ini. Grouping follows native 0x4ca80b.
Synthetic proficiency captures test layout, not live awards or progression.

The lab items are types 2100096/2100097 (large/small CP cards), rather than the
extra-zero IDs in the report. Native SQL names/zero requirements were read only.
English itemtype.dat, both ANI catalogs and all four expected archive paths lack
their art. Readable compatibility names are supplied; icons remain unsupported
pending source artwork. The owner is unsure whether the original English client
displays them. BurningBlade 410318's stock floor filename contains an extra digit
(4102585 instead of 410285). BlueCrane 723466 has missing floor art but intact
inventory art. Corrections are outside the frozen corpus; using BlueCrane's
inventory bitmap on the floor is a compatibility treatment, not a native mapping.

No working-account login, grants, swaps, VM interaction or database mutation
was performed. Offline captures do not establish complete online combat,
native round trips or audible playback parity.

Acceptance checks passed 274 workspace tests, Clippy with warnings denied,
Windows GNU/Linux builds and the MSVC cross-check. The 7,780-file reference
manifest remains unchanged. Recorded world-UI replay passed enabled/disabled
selection and tray/cursor picking, selection removal and synthetic proficiency
layouts. Actor/named-effect replay decoded native Pheasant attack/death WAVs and
all fourteen requested gem/Aegis/Hercules/Cyclone profiles without opening a sound
device. Pointer/focus transitions now invalidate the local OS cursor cache;
this winit delivery repair has no server-side protocol requirement. Live cursor,
timing, cast confirmation and audible playback still require interactive review.

This work adds real online actor and combat paths. It is in progress: native
spawn/skill reception and captured actor assets have passed; a sent spell is not
treated as a successful spell. No opponents, damage, drops or skill grants are
generated locally. The working VM/database and repository SQL baseline are not
used for gameplay experiments.

## Monster Battle Power on hover, December 21

Docker REA 7.2.0, Conquer and MsgServer hashes below rechecked.
GameData.dll SHA256
`f9201b407c2b278b4210d2323418e00be058df9ad0f524424814bdccfb09d4d2`
loads Monster.dat at 0x10002310. BattleLev and ExtraExp occupy +0x6c
and +0x70 relative to the record copied at 0x10002d4a. Use the section
matching the spawn name. The existing MsgServer 0x46e2bc / 0x46e39c
1014 spawn supplies identity and names (table at wire 90). Hover sends
no request and changes neither server EXP nor damage.

Conquer 0x4b59b4 and 0x4c9abd call the expanded label routine 0x4b64f3.
The ordinary name path clears the effect at 0x4b7fca. Bit 0x20 excludes
dead creatures. IDs 400001–499999 exclude names containing StrRes
100028 (Guard, case-sensitive via 0x4a504b). IDs 500001–599999 have
no such exclusion. At 0x4b7d4f the local 0x4b78f8 total minus BattleLev
selects StrRes 100161–100165. Nonnegative differences give white EXP
text with integer bonus (difference × ExtraExp) / 100. Deficits of
1–4, 5–9 and 10+ show black damage text with 10%, 5% and 1%.
Missing or malformed catalog fields suppress the comparison.

Positive BattleLev adds the star count and looping battlelevstar
(0x4b7fda, 0x4b7fb3, 0x4b7f52). 3DEffect.ini specifies layers 5440
and 5441, blends 5/6 and 5/2, 33 ms and offset (5,14). 3DEffectObj.ini
and 3dtexture.ini map them to C3/effect/battlelevstar/1 and 2.
The rewrite places the comparison above the rendered name using mesh
bounds. This approximates native role height and font offsets. The
headless synthetic-monster-power.png exercises all five text variants.

Windows GPU checks at 1366×768 used the OS pointer over the recorded
Pheasant (412241). With power 270 and catalog values 0/100, the client
displayed EXP +270% above the name without a star. In a separate synthetic
copy the same spawn retained its Pheasant model and used WaterLord's name
to exercise the catalog's 200/100 row. The star changed between frames,
the line read 200 Star and EXP +70%, and both cleared on pointer exit.
Opt-in CONQUER_NET_TRACE records hover changes and comparison uploads.
The separate loopback warm-up at 430,380 had two guards in view and
power 282. It verified world entry only. Posted cursor messages did not
reliably sustain hover.

🟢 **PASSED** — The subsequent Windows GPU session on the isolated
visual20 server at (444,453) used the OS pointer over live Pheasant
403148. The trace recorded selection at (587,355) and a comparison
centered at x=587 with top y=273. The label showed EXP +282% above
the name with no star. The live report confirmed Battle Power 282
including 12 nobility points. Moving the pointer away cleared the
selection and label. The client completed 708 frames with no movement
or grants. See the private monster21-10 report and frames 6 and 11.
This verifies the zero-star display.

🟢 **PASSED** — A separate disposable server loaded the verified SQL
baseline into temporary storage. For the hover check only, type 8500
(WaterLord, lookface 273) was passive with a generator at (440,456)
on map 1002. The regular generator is on 1212. The test character
entered at its saved (444,453). The first session selected a Pheasant.
After WaterLord spawned, the Windows pointer at (459,334) selected
actor 415153. Battle Power 282 and catalog values 200/100 produced
200 Star and EXP +82% above the name. The animated star changed across
frames 4–8 and the star and text cleared in frame 9. The private
monster21-12 report recorded 715 frames with no movement or grants.
These checks cover hover presentation. They did not measure EXP awards,
damage, or natural spawning on map 1212.

🟢 **PASSED** — A fresh disposable database used the same passive
WaterLord setup and varied the test copy's level between disconnected
sessions. The prepared server files stayed read-only. At 1366×768 the
Windows pointer selected actor 415150 in all three runs. Frame 6 of
each private capture shows the warning above WaterLord. The trace
records selection clearing when the pointer left.

| Private capture | Test level | Reported Battle Power | Deficit | Displayed damage |
| --- | ---: | ---: | ---: | ---: |
| monster21-16 | 44 | 196 | 4 | 10% |
| monster21-17 | 43 | 195 | 5 | 5% |
| monster21-18 | 38 | 190 | 10 | 1% |

Each total includes 12 nobility points. The native black warning text
had less contrast on grass than on paving. The checks sent no movement
or grants and did not exercise combat.

### WaterLord damage verification

Docker REA 7.2.0 on the hash-checked binaries below confirms the three
warning bands at client `0x4b7d4f` agree with the supplied MsgServer.
The ordinary 1022 attack path runs through `0x476bd8`, `0x41e013`
and `0x452254`. After hit testing at `0x452aa0`, attacker slot
`+0x16c` (table `0x4d847c`) leads to `0x417996`. Both damage
paths through `0x452c4d` and `0x472f96` call `0x43baa4`.
For a player attacking a nonplayer with monster interface `0x1002`
and a positive field `0x2b`, helper `0x43beb3` subtracts the player's
power (`0x42842a`, sum of fields `+0x8d8` and `+0x20`) from
`cq_monstertype.extra_battlelev`. WaterLord row 8500 has 200 here,
matching the client's Monster.dat BattleLev. The separate
`extra_damage` field at index `0x2d` belongs to the reverse direction.

A deficit of zero or less leaves damage unchanged. Positive deficits
of 1–4, 5–9 and 10 or more select 10, 5 and 1 respectively in
`MulDiv(damage, rate, 100)`. This scales an intermediate amount.
The ordinary path can still reduce it and floors the result at one.
The client should continue using server damage for individual hits.

A headless Rust session against an isolated original MsgServer
(`damage21`, fresh temporary database) attacked passive WaterLord
415145 in Twin City. Only the test character's level varied between
logins. The table shows the first positive 1022 kind 2 value per run
with full effect logging, in run order.

| Level | Battle Power | Rate | Melee hit | Other damage | Target HP before → after |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 44 | 196 | 10% | 320 | 0 | 53653 → 53333 |
| 43 | 195 | 5% | 146 | 0 | 53333 → 53187 |
| 38 | 190 | 1% | 30 | 35 (1105 skill 5030) | 53187 → 53122 |
| 48 | 200 | 100% | 3039 | 0 | 53122 → 50083 |

An earlier equal-power run recorded 2732 melee damage and 6347 HP
lost before effect logging was enabled. The remainder is unattributed.
Attack rolls vary, so the exact rates come from the binary analysis.
The live checks confirm the damage bands and HP accounting.

### WaterLord EXP display and awards

The supplied 5065 client and server disagree on WaterLord's EXP bonus.
Conquer `0x4b7d4f` uses Monster.dat `BattleLev=200` and `ExtraExp=100`.
MsgServer uses `cq_monstertype` row 8500 with `extra_battlelev=200`
and `extra_exp=7000`. Keep the original catalog value for hover text.
The EXP gauge reads the server's character attribute 5. Never apply
the hover percentage to that balance.

Docker REA 7.2.0 on the same verified MsgServer found the ordinary
attack call at `0x4526e1` inside `0x452254`. Helper `0x43bf36` checks
the player and monster interfaces, then subtracts field `0x2b` from
the player's `0x42842a` total. A negative difference returns zero.
Otherwise the helper returns `MulDiv(difference, field_0x2c, 100)`.
The caller adds this percentage to the equipment contribution from
`0x4175c6` (slots 1 through 9), applies the combined percentage to
base EXP, then passes the result through `0x43bfb3` for level and
status adjustments before calling the attacker's slot `+0x118`.

The private `exp21` headless sessions used a fresh isolated original
server, passive WaterLord 415153 in Twin City and unchanged equipment.
The test character's level changed between disconnected sessions.
Each row uses a single nonlethal 1022 kind 2 hit. The hover column is
calculated from the client catalog. EXP totals came from live snapshots.

| Level | Power | Hover | Damage | Character EXP before → after | EXP per damage | Relative to power 200 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 48 | 200 | +0% | 3177 | 0 → 4956 | 1.560 | 1.00× |
| 49 | 201 | +1% | 2976 | 15811 → 23702 | 2.652 | 1.70× |
| 50 | 202 | +2% | 3375 | 23702 → 36338 | 3.744 | 2.40× |

An intervening skill 5030 hit raised EXP from 4956 to 15811 and was
excluded from the melee comparison. WaterLord moved out of range
before a repeat at power 200. These samples corroborate the server
formula for this row and equipment. Other monsters can have different
catalog and database values.

### Catalog coverage across server baselines

The December 21 offline audit compared all 477 monster types and
1,746 generator references per dump with the 418 sections in the
supplied English Monster.dat (SHA256
`cb2e8d80c2cf4d7fc545610339b4dde392e63cbaccef48148bb537f225180c44`).
It used the rewrite's first ASCII case-insensitive section match by
spawn name. Duplicate matching sections agreed on both power fields.
Counts are by monster type before hover eligibility checks. A generator
reference does not establish that an actor was visible in a live session.

| SQL source | Matched types | No section | Matched types with generators | Matched generator references | Matched types with different BattleLev |
| --- | ---: | ---: | ---: | ---: | ---: |
| `server/baseline` | 358 | 119 | 302 | 1638 | 1 |
| `baseline-character-ready`, `baseline-market`, `baseline-market-final` and the creation-pair-01 lab, each | 299 | 178 | 295 | 1626 | 0 |

Every matched type had client ExtraExp 100 and server extra_exp 7000,
including Pheasant. Only WaterLord had positive BattleLev in the client
catalog. The 59 additional matches in the main baseline came from name
changes. Per-type generator counts and server power fields were identical
across the dumps. For ordinary monster identities the case-sensitive
Guard exclusion leaves 350 matched names by type in the main baseline
and 294 in each other dump.

Type 3035 has server BattleLev 150 and generators 1150–1155 on maps
1730–1735. The main baseline names it Cuckoo. Its client section has
BattleLev 0, so a player below 150 can see an EXP line while the server
reduces damage. The other dumps name it Guard12, which has no matching
section and also meets the ordinary Guard exclusion. The [name audit](monster-names.md)
left the original identity unresolved. The evidence does not establish
a replacement name or justify changing combat stats.

### Cuckoo threshold check

The isolated `cuckoo21` fixture loaded the main baseline SQL with
SHA256 `6fe819625ce1649b89674bfc9aea304c6673f469e739fa30f3befe4ab9ac18c5`.
For the test, type 3035 was passive with restricted sight and slower
movement. A temporary generator put it beside the character in Twin City.
The server retained lookface 900, 5000 HP, BattleLev 150 and extra_exp
7000. Three equipped items moved to inventory in the disposable copy.
Both headless Rust sessions used the same weapons and equipment.

| Level | Power | Target | 1022 kind 2 damage | HP before → after |
| ---: | ---: | ---: | ---: | ---: |
| 57 | 149 | 415153 | 2421 | 5000 → 2579 |
| 58 | 150 | 415153 | 21099 | 2579 → 0 |

The second attack also produced 1022 kind 14. The reported attack value
can exceed remaining HP. These independent rolls support the threshold
at MsgServer `0x43beb3`. They do not establish the exact rate by division.

🟢 **PASSED** — After restoring level 57 in the disconnected test copy,
the owner logged in with the original Windows 5065 client on the host
and hovered a respawned Cuckoo. At (444,453) the 1024×768 capture
shows a white `[Battle Power Bonus: EXP +149%]` line above Cuckoo,
with no star or low-power warning. The prepared Monster.dat hash matched
the catalog audit. The private capture is
`private-validation/server-lab/cuckoo21/hover.png`.
This confirms the original UI discrepancy on the main baseline.
The damage samples above came from separate Rust sessions.

### Creature health bar width and color

Docker REA 7.2.0 on the verified Conquer binary traces `0x4b64f3`
through `0x4b5d53` to `0x4b5a69`. The ordinary creature branch uses
current HP from `0x4b7cb4` and the maximum from virtual slot `+0x90`.
The 1014 spawn supplies current HP at wire offset 48. Client `0x4ea441`
uses the matching Monster.dat MaxLife for capacity. For positive values
the client draws a centered 50×4 track (ARGB `557F7F7F`) with red fill
(`FFB80303`) of integer width `50 * HP / MaxLife` before scaling.
The separate multi-row branch for role type 10 is outside this check.

With 5000 HP and MaxLife 799, the original Cuckoo capture spans
x=423–734 at y=295–298, consistent with 312 pixels. In the main
baseline, 349 of 358 name-matched types agree on HP. Four exceed
the first matching catalog maximum (59, 3035, 7005 and 8317) and
five fall below it. These are static comparisons of type data.

The rewrite uses the native track, fill and integer truncation for
ordinary creatures. It deliberately retains the observed HP lower bound
on capacity and caps the fill at 50 logical pixels to avoid covering
nearby labels. Unknown capacities keep the existing full living bar.
Pixel tests cover two scales, zero HP, mismatched and oversized values.
The Windows GPU replay in `private-validation/rea-bar21/bar.png` used
a synthetic Cuckoo spawn with 5000 HP at (440,464) in a recorded scene.
It verifies the bounded fill offline. No server health values changed.

🟢 **PASSED** — Live Windows GPU checks on the isolated Cuckoo server
at (445,451), map 1002, used level 57 and Battle Power 149. The first
run showed a fallen Cuckoo without a bar. In the second run the living
creature had a 50-pixel fill but fractional pose height blended its
edges, leaving only three fully red rows. The renderer now aligns the
creature label origin to physical pixels after accounting for scene
zoom and display scale. Actor positions and picking stay unchanged.

The rebuilt client recorded 711 idle world frames at 1366×768 without
movement or grants. In private `rea-bar21/live03` captures 13–23,
Cuckoo's bar spanned x=562–611 and y=265–268 in solid RGB `B80303`.
Two Pheasant bars also measured 50×4 as their poses changed. This
checks full bars at default zoom.

### Live creature bars at different scene zoom levels

The temporary partial21 server spawned a passive WaterLord with 30,000
HP on map 1002. The English client retained MaxLife 60,000. This gave
a repeatable half-width display without combat. At 200% scene zoom,
linear texture filtering left a solid red interior of only 48×6 pixels
in the half bar and 98×6 in the full bar (private zoom02 frame 30).
Creature nameplates now use nearest-neighbor sampling like the hero
label. This affects both creature text and its bar, which share one
texture. Remote players and NPCs retain their previous filtering.

🟢 **PASSED** — The rebuilt Windows client rendered 690 world frames
at 1366×768 in the isolated session. The table measures contiguous
RGB `B80303` pixels from `private-validation/rea-bar21/zoom03`.

| Frame | Scene zoom | WaterLord half fill | Pheasant full fill |
| ---: | ---: | ---: | ---: |
| 24 | 100% | 25×4 | 50×4 |
| 28 | 150% | 38×6 | 75×6 |
| 30 | 200% | 50×8 | 100×8 |
| 33 | 250% | 63×10 | 125×10 |
| 36 | 100% | 25×4 | 50×4 |

The check sent wheel messages to the test window. No movement or
inventory grants occurred. This measures the initial spawn display.
It did not test HP loss during combat or a monitor DPI change.

### Health changes during live combat

🟢 **PASSED** — A separate Windows GPU run on the disposable hitbar21
server used WaterLord 415145 with 60,000 HP and the matching catalog
maximum. A private test build connected on separate loopback ports,
checked the level 48 fixture's identity, map, position and Battle Power
200, then sent one normal attack through `Session::attack`. The observer
logged combat events and HP at label upload. It left the production
damage calculation and rendering path unchanged.

| Capture | Server event | Floating damage | Displayed HP | Red fill |
| --- | --- | ---: | ---: | ---: |
| 12 | Before attack | — | 60,000 | 50×4 |
| 17 | 1105 skill 5030 | 3,468 | 56,532 | 47×4 |
| 21 | 1105 skill 5030 | 3,817 | 52,715 | 43×4 |
| 25 | 1022 kind 2 | 3,329 | 49,386 | 41×4 |

All three visible numbers matched the corresponding target values.
The three hits accounted for the full 10,614 HP loss. The observed
widths matched integer division of 50 times remaining HP by 60,000.
An additional zero-value 1022 kind 2 contributed no damage. The
private frames and log are in `private-validation/rea-bar21/fight02`.
This verifies the default zoom at 1366×768. The test did not exercise
mouse targeting or a killing blow.

### WaterLord killing blow and corpse removal

🟢 **PASSED** — The disposable killbar21 server gave a passive
WaterLord 2,400 HP while the English catalog retained MaxLife 60,000.
A private Windows GPU observer issued one normal attack against actor
415119 from (444,453) in Twin City. The level 48 character had Battle
Power 200. The server returned 1022 kind 2 with damage 3,131 followed
by kind 14. HP reached zero and the floating number showed 3,131.

| Time from kind 14 | Server event | Observed presentation |
| ---: | --- | --- |
| Before hit | 1014 spawn | Frame 15 shows a 2×4 red fill. |
| +0.001 s | 1017 flags `0x20` | The bar vanished. The renderer selected DeadLeft (332), then CorpseLeft (333). |
| +5.869 s | 1017 flags `0x820` | Mesh and name faded. Frame 60 shows the partly transparent corpse with sampled mesh opacity 0.4825. |
| +9.868 s | 1010 action 132 | The actor was removed. Its mesh had already reached zero opacity. |

The first sampled fade opacity was 0.9821. The first zero sample
followed 3.724 seconds later, consistent with the 3.75-second fade
from the status change. Packet times are relative to receipt of the
death message. The animation samples do not give exact frame boundaries.
Frames 18 and 25 show no red fill in the WaterLord label region.
The private log and 116 window crops are in
`private-validation/rea-bar21/kill01`. The check covers one ordinary
fall direction. It did not exercise knockback or player revival.

## Original evidence

REA/rea-agents 7.0.0 inspected the frozen client and supplied server in Docker.
The original manifest was verified unchanged (7,780 files,
SHA-256 de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1).
Client Conquer.exe is 97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89;
server MsgServer.exe is 38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351.
Raw dossiers, traces and private logs are in private-validation/rea-ui-state/
and private-validation/rea-server/7.0.0/.

| Native path | Finding |
| --- | --- |
| Client 0x4ea362 / 0x4ea441; server 0x46e2bc / 0x46e39c | MsgPlayer 1014 carries creatures and remote players. Name table starts at wire 90; native allocation retains one trailing byte. |
| Client 0x4b528e | Actor identity classification distinguishes ordinary creatures, human-form guards, summons and players. Do not infer identity from mesh alone. |
| Client 0x4ea441 | Guild is the low 24 bits at wire 20, rank the high byte; equipment at 24/28/32/36/40, dye words at 84/86/88, coordinates 52/54, hair 56, facing/action 58/59. Monster HP/level use 48/50, player level 62. |
| Client 0x4a34a5 | View creation receives lookface modulo 1000 and a separate view kind. Native monster-name metadata supplies zoom and other presentation settings; TypeID is not a replacement mesh. |
| Server 0x4a5624 | Packed-string size includes count and length bytes. This establishes the actor's one-byte and MsgString's two-byte allocation tails. |
| Client 0x4be51c / 0x4be59b / 0x4be685; server 0x476b1a / 0x476bd8 | Native MsgInteract 1022 is 32 bytes, not Redux's 40. Action is a word at 20; value and extra are separate dwords at 24 and 28. |
| Server 0x476bd8 | Magic requests use action 21 and a timestamp/level-byte check before decoding ID, target and coordinates. Stamp/obfuscate on the worker at send time. Native melee and bow paths use 2 and 25. |
| Client 0x478bb2 / 0x4c4423 | Input tests record+36 target flags: 4 ground, 1 another actor, 2 self. Ground casts use target zero and clicked coordinates through 0x4c48e8. Sort 1/6 targeted casts use target coordinates through 0x4c4c9e; its targeted Hercules branch centers on the caster. |
| Client 0x4c48e8 / 0x4c4c9e / 0x4b29cf | Hercules 1115 and skill 2000 require two equipped weapons with equal native subtype. Club plus sword is insufficient. |
| Server 0x477506 / 0x477592 / 0x47766d | MsgMagicEffect 1105 has count byte 16, 12-byte target rows at 20, and a 12-byte allocation tail; total 32 + 12*count. Preserve target auxiliary values. |
| Server 0x4858c6 | Learned skill 1103 is 12 bytes: experience at 4, ID at 8, level at 10. |
| Server 0x476151 / 0x47620d | MsgString 1015 has actor at 4, command at 8, count at 9; command 10 requests named role effects. Preserve its two allocation-tail bytes. See gem-effects.md for server proc conditions. |
| Client 0x4a8294; server 0x45d64a / 0x41e34c | Revive uses action 94. Normal revival is timed; blessed revival is a separate condition. Do not invent an instant revive or restore HP locally. |

The native attack receiver uses action 401 for the local attack path and 310 for
the hit reaction. Full weapon-specific attack selection, spell presentation,
death/revive controls, status masks and timing comparisons remain separate work.
The server validates target existence, combat state, skill eligibility and results;
client presentation never chooses damage. Empty/failed literal searches in the
data DLLs do not establish that spell metadata or effects are absent.

## Creature presentation and skill availability (December 5)

The same frozen Conquer.exe was inspected with Docker REA 7.0.0. Receiver
0x4be685 schedules death command 27, normally after 200ms; action 320 is a
positive-damage hit reaction, not a dead pose. Dispatcher 0x4a4082 reaches
0x4d687a. Its ordinary handler 0x4d68c6 selects falling actions 330/336/332/334
and follows them with 331/337/333/335. Handler 0x4d6b4e has additional moving
death variants and changes direction; 0x4d69f0 handles another special profile.
The rewrite now uses the ordinary 330 -> 331 sequence with authored durations,
holds its final pose and rejects late walks on killed actors. Server removal
still removes the actor. Fade-mask timing is now documented above. Severity-specific
variants and moving death were checked further in the December 12 notes
and the [Pheasant comparison](#pheasant-knockback-comparison). Complete
corpse-removal scheduling remains unverified.
Raw dossiers are death-start/flat/finish/flight and monster-death-controller
logs under private-validation/rea-ui-state.

Moving actors now receive the same native shadow resource as player/static NPC
rendering, centered at their unraised ground point and scaled by Monster.dat.
The captured Pheasant (mesh 104, scale 0.6) and Guard1 (900, scale 1) meshes have
ground endpoints near zero (1.28 and -0.04 native units); no guessed vertical
translation was added. Headless measurements do not establish visual grounding.

Attack sounds now use the existing native ActionSound.ini body/weapon/action-401
mapping and shared Sound volume/device for received local attack events. A paired
kill notification does not replay the same swing. This does not implement remote
spatial combat audio, all attack variations or exact native cue-frame timing.

Native 0x4c4c9e checks MP at definition+0x38 (raw record 44), stamina at +0x84
(raw 120), and weapon subtype at +0x68 (raw 92), accepting either hand for the
generic subtype check. Hercules/2000 retain the stricter matching-hand rule above.
The UI now disables unavailable learned skills from explicit received resources,
equipment and XP state, silently rejects their selection/use, and refreshes after
equipment changes. Unknown capacities/resources are not fabricated. Native icon
control 0x465577 stores the disabled flag at +0x10c; exact native tint math remains
unrecovered, so RGB-halving with preserved alpha is a compatibility treatment.
Selecting an enabled tray skill dismisses all rows, including the XP row until
reopened or a new XP-ready transition. Server validation remains authoritative.

## Runtime

The session coalesces up to 512 remote actors independently of local inventory
and static NPC records. Spawn replacement, walks, jumps/facing/social actions,
attributes and 132 despawns use actor IDs; map/session reset discards actors and
combat events. Unknown spawn/attribute/result fields survive in raw records or
attribute maps. Actor appearances prepare on a worker, with 64 cached profiles
and four preparations per batch. Unsupported profiles are reported and omitted.

Models use the original armor/weapon/motion catalogs and the existing C3/particle
renderer, sharing painter order with terrain and actor-local depth resets.
Monster zoom/max-life are used only when the received name matches Monster.dat;
unknown maxima remain unknown. Remote appearance never borrows character.ini.
The captured Pheasant/Guard1 appearances pass texture and finite-geometry checks;
that does not prove every requested action has distinct authored animation.

Left-clicking an actor starts a bounded chase/attack intent. New clicks, movement,
focus loss, modals and map/epoch changes cancel pending targeting. The current
chase closes to an adjacent cell for melee and to the equipped bow's `atk_range` for bows (see "Attack reach" below).
Skills shows server-learned records with original English catalog
names; selecting one enables right-click world casting. The server's learned
level is used, not a UI-selected or locally granted level. Full native skill
icons, tabs, hotbar bindings, passive/XP eligibility UI and tooltips remain pending.

Attack/spell messages feed a bounded 64-event presentation history, reserving
space for both local and remote results during busy creature fights. Combat numbers
come from received results. Named role effects load original C3/PTCL profiles
asynchronously and play at the server actor, without local Super-gem randomness.
Particle/material/loop and spell-projectile parity still require comparisons.
Death is server-confirmed; revival UI and the complete lifecycle are unfinished.

## Native observations and headless replay

A new actors-combat-01 private server copy and separately named bridge use only
host-loopback 49958/45816. The first eight-second observation decoded 35 real
creatures (33 Pheasants and two Guard1) and eight learned skills. World entry
stayed at Twin City (444,453). These were observations, not rendered live combat.
The first gameplay probe sent Hercules but did not observe its confirmation;
keep that failed receipt rather than claiming spell interoperability.

Later native probes confirmed the local character's 1022 melee result and kill
(types 2/14), a 1105 Phoenix 5030 weapon proc, and the server's 1015 Aegis4 role
effect. Native captures are not interactive visual comparisons. Hercules remains
unconfirmed, including after matching-club equipment and ground-targeting checks;
the guarded combat command intentionally fails until both its requested spell
and separate melee confirmation pass. Do not relabel these failed receipts as
successful spell verification. The native learned list contains Accuracy,
Cyclone, Hercules, SpiritHealing, Golem, StrandedMonster, Phoenix and Celestial;
listing a learned record does not establish its activation/eligibility UI.

The command temporarily replaces the disposable character's off-hand sword with
an existing spare club, checks native equipment acknowledgements, then restores
the sword. Successful restoration was independently read back after the probes.
An interrupted setup/acknowledgement failure requires inspecting that disposable
copy before retrying. It never grants an item or promotes a database baseline.

Validation currently includes 266 workspace tests, Clippy with warnings denied,
Windows GNU and Linux builds and an MSVC cross-check. Native appearance replay
passes for Pheasant (mesh 104, scale 60%) and Guard1 (mesh 900); missing authored
creature actions may retain their own idle clip. Reusing player jump geometry
does not establish remote movement timing parity.

Actor asset replay opens no sockets or audio devices:

```powershell
./scripts/windows/run.ps1 -CheckActorAssets private-validation/protocol/native-actors-town-01.json -UiOutput private-validation/ui-review/new-actor-check
```

```sh
bash scripts/linux/run.sh --check-actor-assets private-validation/protocol/native-actors-town-01.json private-validation/ui-review/new-actor-check
```

The input is an explicitly captured private probe, not bundled fixture data.
The new output directory receives per-appearance idle strips and actors.json,
including coverage failures. Software export never runs during ordinary drawing.
Use the separate disposable combat fixture for lab-combat-probe; it mutates that
copy's movement/combat/XP state. It must never be pointed at an occupied account,
the working server, or a baseline promotion workflow.

Still required: remote-player native round trips; crowded-scene and movement
timing comparisons; spell confirmation/effects/projectiles; original skill UI;
complete HP/status/death/revive synchronization; native Super-gem/Aegis visual
comparisons; combat audio; and Windows/Linux interactive validation.

## December 5 health, targeting and skill-tray feedback

The owner supplied seven original-client screenshots. Initial monster health now
draws from the 1014 observation instead of waiting for a 1017 update. Native
0x4ea441 already calls 0x4b7cce with the spawn's wire-48 health. Living creature
bars are red; zero health removes the bar rather than leaving an empty black
rectangle. Known capacities still come from Monster.dat. A translated/unmatched
name such as Guard1 can have an unquantified full red status bar while alive;
this compatibility presentation does not invent a maximum or a numeric HP label.
Its depleted fraction remains unavailable until a capacity is known.

Left-clicking a distant actor retains a chase intent through displayed arrival,
then requests one native attack. Ctrl-left-click latches repeat until a new world
click, movement/jump, another interaction, focus loss, death, target loss or an
epoch/map change. Repeats are paced on the socket worker using elapsed authored
attack clips, not redraws; late polls never burst to catch up. Cancellation removes
unsent melee/bow requests without deleting unrelated commands. Original weapon
reach/cooldown calibration remains incomplete; the server validates every hit.
Cancellation means stopping the approach or the next attack. It never erases
accepted combat presentation events or resets an attack clip halfway through.
An already playing attack finishes; a committed movement step also finishes
while future chase steps are discarded. This is the owner's clarified policy.

The footer Skill control now toggles compact right-edge trays separately from
the left status skill page. Physical skills use the upper row, ordinary magic
the lower row, and available XP skills the middle row. Selecting an icon updates
the footer slot. The server-gated XP row can appear independently while the
ordinary trays are closed. Rows page after ten entries; drawing and picking share placement.
The native GUI188 controls have 50-pixel cells. Magic.Ani's MagicSkillType/XpSkillType
images have padded 64-pixel DDS canvases: preserve their native 50-pixel region,
instead of shrinking the whole canvas. Status skills use icon cells, category tabs
and a clipped upper description containing received level/EXP and native upgrade
text. Proficiency rank badges are now recovered above; native list ordering
remains separate work.

Additional exact-hash REA evidence: 0x4347f7/0x434ace populate/page the ordinary
magic tray, 0x4c487a filters record+88 category zero, and 0x4c4437 excludes
record+1576 value three. The supplied table and owner references distinguish
categories zero/one/two as magic/XP/physical. Native XP visibility/timing is now
recovered at 0x4a8a52 / 0x4a8d8e as documented above. The older failed 0x4e88f5
lookup remains a diagnostic receipt. Synthetic XP screenshots do not establish
a live XP activation round trip.

The explicit world-UI export reconstructs learned skills from observed probe
fields, opens no sockets/audio, and checks tray picking at 1024/1366 widths.
Its separate XP-ready image is labelled synthetic. Interactive chase/repeat,
XP availability and final presentation still require comparison in play; these
changes do not complete combat, spells or death/revive.

## Silver pickup effect (December 26)

The owner's original screenshot shows ArcherTest at (705,632) with a
gold coin and rays after receiving 1,176 silver. Docker REA 7.2.0 on the
frozen Conquer.exe (97ccc327…) and MsgServer.exe (38c676e1…) confirms
the trigger.

* MsgServer 0x4658db handles silver floor types 1090000 through 1091020.
  After crediting silver it checks the awarded amount against 999. Only
  amounts above 999 enter the 0x45d4ff constructor with subtype 121.
* Conquer 0x4c06dd resolves actor +8 with 0x4c95e5 mode 1. For 1010
  subtype 121 at +22 it passes the amount at +12 to 0x4b7838 via
  0x4c1208. The actor effect call at 0x4b784f uses `money` (0x561640).
  The separate white `$ %u` text call to 0x4a4e51 is outside this
  effect change.
* 3DEffect.ini [money] uses mesh/texture pairs 2750/5786 and 2751/5787,
  blend 5/6, one loop, 41 ms frames and zero delay or offsets. The Rust
  client routes each received 121 for a known actor through its one-shot
  role effects. A pickup request, 1101 animation, floor removal or change
  in total silver alone cannot trigger it.

## December 6 pickup, camera, spell placement and persistent buffs

Pickup correction after the owner's interactive test: the incoming 1101/action 3
path alone did not animate the local player. Native client 0x4a78af already has
action 280 active when it constructs/sends the pickup request through 0x4dce52 /
0x4dcf86; the received 0x4dcfac animation path is separate. The rewrite now emits
`PickupStarted` only after the socket write succeeds, using the movement
snapshot's local actor ID and the request's coordinates. The request's wire-4
floor identity must never be used as the picker ID. This is presentation, not
an inventory grant or confirmation of pickup success. Incoming animations are
used for remote actors; a self-echo never restarts the local clip.
Movement/death and map/session invalidation retain the existing controls.

Additional Docker REA 7.0.0 server evidence (same hash below): `MsgMapItem` trace
finds the `MSGMAPITEM_PICK` assertion at 0x5010cc, referenced at 0x466393 inside
0x4658db. After native pickup handling it calls constructor 0x484c86 with actor
ID, actor coordinates and action 3, then broadcasts via virtual +0x140 with zero
as its second argument. The exact recipient filtering of that virtual method
has not been established; the fix does not depend on receiving a self-echo.
Client 0x4c95e5 confirms that lookup mode zero used by 0x4dcfac searches the
actor collection instead of explicitly resolving the local-player global; the
receiver has no local-player fallback. The local request path remains separate.
Receipts: ignored `pickup-fix-server-trace.log` / `pickup-fix-server-handler.log`.

The explicit world-UI replay now writes `pickup-animation.json` and
`synthetic-local-pickup-sequence.png` through the same reaction/mesh sampler used
in the world. It checks local action 280 without an incoming echo and returns to
idle after one authored clip. This fixture is labelled synthetic and never
opens a socket or changes a character; an interactive pickup retest is pending.

Pickup-fix validation: 289 workspace tests and Clippy passed. Windows GNU/Linux
clients and Windows tools were rebuilt; the MSVC check passed. The recorded
Trojan fixture sampled the 560ms clip through standing, bending, reaching and
return to idle, including injected self echoes during and after the clip. The
exported sequence was visually inspected. This validates the local presentation
path; live pickup acceptance remains server-owned and needs an interactive retest.

This investigation uses the same frozen Conquer.exe SHA-256
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
and MsgServer.exe SHA-256
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
Docker REA/rea-agents 7.0.0 receipts are under ignored
`private-validation/rea-ui-state/feedback-*`. The original corpus is unchanged.

Verified native paths:

| Behavior | Original evidence |
| --- | --- |
| Pickup pose | Client 0x4dcfac handles 1101/action 3 using the picker identity at wire 4, coordinates at 12/14, and action 280 via 0x4d755b. Floor removal is separate action 2. |
| Camera boundary | Client 0x481933 clamps map scrolling against viewport/map dimensions. 0x481caa is a direction quantizer, not camera clamping. |
| Independent role effects | Actor draw 0x4a42e3 invokes the role component at actor+0x84c with screen position/color, independently of the actor mesh scale/facing. 0x4b7ba5 adds/removes mapped role effects on status transitions. |
| Spell dispatch | 0x491e6e selects record+140 playback: 1 role effects (0x4921e2), 2 projectile (0x492b93), 3 terrain sequence (0x49271d), 98/99 special handlers. |
| Terrain sequence | 0x48745e reads count plus 144-byte records: 128-byte name, delay, jitter, X and Y; it negates X. 0x487333 schedules the rows; 0x4875d4/0x491b55 quantize directional offsets. Source is ini/tme/ plus MagicType record+1444. |
| Fast Blade / Scent Sword | IDs 1045/1046 use playback 3, sort 14, cast 401, and windblade/swordrain TME sequences. Sorts 3/4/14 anchor the sequence at the captured caster position and direct it toward the packet target coordinates. |
| Hit reactions | Role playback 0x4921e2 applies action 320 to positive hits for sorts 1/3/4/5 after record+1116 and +1580. Melee 0x4be685 distinguishes positive action 320 and zero-damage action 310. This is visual feedback, not a client-invented gameplay stun. |
| Cyclone / Superman | statuseffect.ini maps received 0x800000 to Tornado, 0x40000 to SuperSoldier. 0x4a3891 halves movement-like intervals for Cyclone and uses 2/3 attack intervals for 0x200000/0x40000/0x800000, without stacking multipliers. |
| Server duration | MsgServer 0x470f91 -> 0x48ce9f -> 0x48cf2e dispatches sort 6 to 0x490294, which validates, sends 1105 and attaches timed status through 0x424141. cq_magictype defines Cyclone/Superman with step_secs 20, with additional owner duration possible. Database status IDs must not be treated directly as client wire masks. |
| XP clocks | Client 0x4a9066 initializes active clocks at flag updates; 0x4a8a52 draws the bar. 0x4a8e8c extends the post-counter clock on kills (800/1000ms) and clamps future anchors. 0x4a8fe4 sends action 139; it is not a duration initializer. |

The rewrite uses the sent local pickup request and remote server animation to play action 280,
loads action 320 and cast actions 403/903, and renders role C3/PTCL/ribbon effects
without actor scale/facing. The owner's clarified gem policy is translation
following with independent facing/size/animation, not a fixed world origin.
Target role effects draw after actors with their own depth group, so intervening
monsters cannot hide Thunder. Terrain sequences retain captured world origins.
Persistent effects keep their clock across movement and loop until received
status removal; the initial SuperXp-3 cast remains separate from Tornado.
Worker movement/repeat pacing and visual attack timing use the received status
modifiers; clearing flags restores authored intervals for subsequent steps.

The camera clamps to the puzzle rectangle and shares its off-center player zoom
anchor with picking. A map smaller than the viewport is centered; unseen artwork
is not fabricated. Native wide-window insets and irregular blank puzzle regions
still need visual comparison. No server change applies to this local camera rule.
The owner-requested XP bar lift is 10px (viewport height minus 95 instead of 85).
Active XP has a presentation-only 20-second baseline countdown; server flags own
actual expiry. Kill extensions are implemented (see "Active-XP clock" below); native
extra-duration blocks and exact repeated flag timer resets remain unimplemented and
must not be described as full timer parity. No local timeout removes a server buff or grants speed independently.
Commit review additionally separates XP-ready expiry from the active XP display
clock: timing out the ready prompt preserves an overlapping active buff clock;
initializing a new character clears both clocks. Regressions cover both cases.

`content.ps1 -Action CombatAssets` / `content.sh combat-assets` now report every
MagicType identity/level, playback type, role/sound/TME dependencies and explicit
renderer gaps. Playback 2 projectiles are now handled (see "Projectile spells" below); special handlers 98/99, intone presentation
and unrecognized cast actions remain incomplete. Nonzero TME jitter uses stable
per-cast sampling instead of native per-tick resampling; among the Fast Blade and
Scent Sword sequences only one petal row of `swordrain8.tme` has jitter (200 ms).
The audited catalog is not proof that every skill renders correctly online.

Regression coverage includes camera edges/zoom picking, native status intervals,
future-step pacing, TME field/offset decoding and persistent effect clock/clear.
Headless actor exports now exercise standalone effect sampling and write sampled
effect PNGs without sockets or audio devices. Online pickup/combat/transfer speed
and final visual comparisons remain pending; no live account or VM was used for
this follow-up.

December 6 validation: 288 workspace tests and Clippy with warnings denied passed,
along with Windows GNU/Linux builds and the MSVC check. The read-only audit
inspected 651 skill/level records: 455 role, 155 terrain, 39 pending projectile
and two unclassified playback records. All 155 terrain records resolved readable
TME sequences. Nineteen named role/gem effects loaded and exported through the
standalone sampler. Headless screenshots were inspected for Dragon, Phoenix and
Tornado geometry; this does not verify final GPU blending, online timing or
interactive original-client parity.
All four body variants passed the headless asset check with pickup/hit/cast clips.
The December 21 repeat of the [combat audit](tools.md) checked 1,828 effect
files and 651 skill records. The same 20 references remain unresolved.
Four Pervade records lack the `tj-s` role effect at +792, twelve Bolt records
lack `hitlight` at +1120 and four ArrowStorm records lack the
`sound/zf2-e324` cue at +856. See the [dependency breakdown](dec17-training-siege-services.md).
The Windows town replay loaded Pheasant and Guard1 with 42 actions each
and sampled 20 combat effects including Thunder and KOfire01. The three
standard frames missed all visible output for rainbow, zf2-e250, zf2-e001
and Thunder. Additional sampling produced a visible preview for each.
The second replay in `private-validation/ui-review/phase3-town-02` recorded
37 nontransparent samples across the 20 effects. These are asset checks.
No replacement artwork or sound was introduced.

Follow-up validation passed 269 workspace tests, Clippy with warnings denied,
Windows/Linux builds and the MSVC cross-check. The world-UI export checked icon
selection and drawing/picking at both widths, plus the independent synthetic
XP row. Exported screenshots were inspected against the owner's references;
this is not a live online chase/repeat or XP-use verification.

## Worker-owned chase (December 11)

Clicking a creature submits one `Session::chase` intent. The session worker, not
the frame tick, re-plans the approach between completed steps (at most every
200 ms), then stops, faces the target and issues the native attack; Ctrl-click
hands the hits to the existing repeat machinery. The UI only mirrors the intent
(`pending_attack`) and cancels it on focus loss, modals or any new movement.

- Pathfinding lives in `sandbox-net/src/pathing.rs`; the client sends the map's
  walkable cells once per map (`set_walk_grid`, alongside `configure_portals`).
- `sandbox-net/src/chase.rs::decide` is a pure function of the observed state
  (local/target position, liveness, map/epoch, grid) and is unit-tested. A
  correction, map transfer, dead participant or unreachable target ends it.
- This is a relocation of the previous UI logic, not new native behavior: it has
  only been checked by unit tests. Live approach/attack timing against a server
  is still unverified, as are chases around moving obstacles.

## Hits on the local player and jumping (December 12)

Docker REA 7.1.0 (Ghidra 12.2) on the frozen binaries: Conquer.exe SHA-256
`97ccc327...0a89` and MsgServer.exe `38c676e1...8351`. Raw evidence stays in the
ignored `private-validation/rea/`.

| Address | Finding |
| --- | --- |
| Client 0x4be685 (MsgInteract receiver), hero-target branch | For a damaging hit (value > 0) or a miss, the hero's hit command is posted with action 0x140 (320) or 0x136 (310) through 0x4d755b **only if both 0x4b4ad5 and 0x4b4b91 return false**; otherwise the function returns without playing a reaction. The floating damage text (0x4d47b6) is drawn before these checks. |
| Client 0x4b4ad5 | True for the hero's current action 110, 115, 120, 121, 125, 126, 130, 131, 132 (walk/run/jump family) and 140, 320 (already in a hit), 470, 510. |
| Client 0x4b4b91 -> 0x4b4b5f | True for attack actions 401..404, 470, 520 and 620. |
| Client 0x4d755b | Builds a type-7 command {action, direction} and posts it through the role's virtual method at +0x5c; the dispatcher 0x4a4082 routes type 7/0x13 to 0x4d59d1, which sets the role's busy state (+0x128 = 6) and uses the role's current cell as the target (it holds the role in place). The same dispatcher sends type 0x10 to the jump handler 0x4d6669 and 0x14/0x16 to the attack setup 0x4d5cf4 (state 6, combo 401..404 via +0x3dc). |
| Server 0x476bd8 (MsgInteract) -> 0x41e013 -> 0x452254 | Player attacks run a timed battle loop. Checks seen: target lookup by position, a `CMsgInteract::SynPosition` consistency failure, attack range (0x452976), attackability virtual (+0x164), hit-rate roll (0x452aa0, "lev hit rate"). No explicit test of a jumping/in-air target was found. |
| Server 0x45d64a (MsgAction dispatcher), case 0x85 (jump, subtype 133) | Validates a time stamp (0x413862, "invalid jump time stamp") and distance (< 19 cells), then moves the role through virtual calls (+0x104, +0x158). There is no airborne duration state; the destination is applied when the packet is processed. |

Conclusions (verified for the client; server conclusion limited by unresolved virtual calls):

- The original client does **not** interrupt walking or jumping when the hero is hit, and
  does not cancel queued movement. It skips the hit reaction while the hero is in a
  locomotion, hit or attack action, so a hit "does not land" visually mid-jump or
  mid-step. Damage and HP remain server-owned (1017).
- The original server has no mid-jump immunity that REA found. This session did not
  resolve the virtual attackability check at +0x164, so absence of immunity is not proven.
- The rewrite mirrors this in `action::reaction_allowed`: hit/miss reactions are not shown
  over walk/run/jump, an existing hit, or a swing, and pickup/swing/cast overrides never
  replace a moving pose. The previous behavior drew the hit/swing pose while the position
  kept following network steps (a pose with no foot motion: the "slide").
- Receipt-time suppression (implemented): `Scene::intake_hits` (called from `update_npcs`
  after each snapshot) evaluates `reaction_allowed` once per newly received hero hit/miss
  using the hero's pose at that moment (stepping, an active swing, or a hit already
  playing). A blocked reaction is recorded in `suppressed` and never appears later, matching
  0x4be685. Only the hero-target branch is verified; remote actors keep the per-frame
  rule. Covered by two unit tests; not exercised against a live server.
- Owner request that a hit stop a walk or jump was **not** implemented because the original
  does not do it (owner decision: original wins).

## Cyclone timing during an attack (December 21)

Docker REA 7.2.0 rechecked the frozen 5065 Conquer.exe at `0x4a3891`.
The three speed flags above share one two-thirds multiplier. On the server,
MsgServer.exe `0x470f91` → `0x48ce9f` → `0x48cf2e` dispatches sort 6 to
`0x490294`. Cyclone 1110 level 0 has `step_secs=20` in `cq_magictype`.
The server controls the timed status (`0x424141`).

The Rust client keeps the attack start and the selected base clip. Both
the movement lock and pending repeat use current flags, so a speed change
can shorten or lengthen a pending interval. Completed intervals stay
complete. This mid-swing rule keeps the client consistent with its pose
timing. Exact native behavior across a flag transition remains unverified.

Two headless clients connected to an isolated original server on map 1038.
After natural XP readiness, casting 1110 produced flag `0x800000` for
19.8 seconds. With a 600 ms test clip and roughly 8 ms polling, the local
attack lock measured 599 ms before Cyclone, 399 ms during it and 596 ms
after expiry. This measures client input timing only. Server damage cadence
and visual animation timing were outside this check.

The renderer, local hit suppression and input fallback also check whether
the swing had completed when the last speed flag cleared. A change from
two active speed flags to one keeps the accelerated interval. For a local
401 or 403 skill received during a swing, the animation uses the preceding
attack start even on a late frame. The effect packet keeps its own time
for damage numbers and effects. These are presentation consistency rules.
Headless tests sample the Phoenix and WideStrike poses at clip boundaries
and check the final flag transition separately from server hit timing.

A private Windows GPU check sampled seven independent offline scenes using
body 3 and the repository's 5065 assets. The preview attack clip measured
957 ms at normal speed and 638 ms with Cyclone. The accelerated poses at
80, 319 and 574 ms showed the swing advancing. The hero was idle at 638 ms
and stayed idle when the flag cleared at 797.5 ms. Clearing it during a
pending swing at 478.5 ms produced the same halfway pose as the normal-speed
control. The check used synthetic attack timestamps and read the rendered
frames back from an offscreen target. It does not establish continuous
playback smoothness, live network timing or the original client's exact
transition behavior. The corrected captures are in the ignored directory
`private-validation/server-lab/revive21/poses/final-frame-*.png`.

## Server melee cadence during Cyclone (December 21)

Docker REA 7.2.0 and the isolated test server used the same MsgServer.exe
(SHA-256 `38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`).
A 1022 interaction of kind 2 reaches the melee path at `0x477362` from
`0x476bd8`. The dispatcher and the separate `ProcessAutoAttack` path
(`0x41d5e2`) call `0x41e013` at `0x477112` and `0x41d614` respectively.
With an active target, `0x41e013` checks the timer at +0x86c
against the sum of +0x8b4 and +0x8b8 before calling `0x452254`.
Timer helper `0x4a5487` advances one interval when due and resets its
reference time to the current tick when at least two intervals late.

Two headless Rust sessions used adjacent disposable players on map 1038.
The attacker used the repeat API with a 957 ms test clip and cast level 0
Cyclone (1110) after natural XP readiness. Both clients logged 1022 results
by actor and target. The recipient also logged HP. Times below are mean
intervals between observations within each phase, including zero-damage
results. The server packets carried timestamp zero, so these are arrival
times measured on the receiving client.

| Phase | Client swings | Mean swing interval | Received melee results | Mean result interval |
| --- | ---: | ---: | ---: | ---: |
| Normal repeat | 15 | 965 ms | 17 | 815 ms |
| Local repeat cancelled, still adjacent | 0 | — | 344 | 801 ms |
| Cyclone active for 19.824 s | 31 | 647 ms | 57 | 353 ms |
| After expiry | 13 | 968 ms | 15 | 781 ms |

Both clients received the same ordered 433 kind-2 damage values for the
recipient. There were 376 hits for 5 HP each and 57 zeroes. HP fell from
20,000 to 18,120, exactly matching the sum. The self-targeted kind-21 cast
carried skill ID 1110 and was excluded from damage. Evidence is in
`private-validation/server-lab/revive21/cadence/results.txt`.

Local cancellation cleared pending requests while the server continued
attacking the stationary adjacent target. This check called
`Session::cancel_attack` directly. It did not test a movement command,
a target switch or how the original UI signals cancellation. The observed
arrival rates apply to this fixture. Keep the two-thirds animation rule
separate from damage and never use these measurements to generate hits.

## Stopping an adjacent melee attack (December 21)

Docker REA 7.2.0 on the frozen 5065 binaries showed Conquer.exe
`0x4a78af` sending 1022 kind 2 via `0x4be59b`, walk/run 1005 via
`0x4dcad5`, jump 1010/133 via `0x4c060c` and turn 1010/79 via
`0x4c0578`. The turn branch (command 11, state 6) sends the actor,
current coordinates, facing and zero data. MsgServer.exe `0x45d64a`
case 79 applies the facing at wire offset 20 through virtual slot +0xf0
and falls through to the broadcast path. The exact internal battle reset
was not resolved through that virtual call.

Two disposable players on map 1038 remained adjacent throughout the test.
After one melee request, clearing client chase and sending a local Stop
plan both left the server battle running. Turning, walking one tile,
jumping back and running one tile each stopped repeated results. A hit
could still arrive around the movement update. Two further trials of a
turn from facing 7 to facing 7 stopped the attack without rotation.

Space uses this observed behavior as a compatibility choice. The original
Space binding is unverified. After a successful attack write the worker
records the movement epoch. Explicit disengagement in that epoch queues
one current-facing turn. A sent step, jump or turn clears the marker.
Ordinary path stops stay local. The client keeps committed animations and
continues applying any incoming damage. A sent attack records an attempt,
so a rejected attack can also lead to one harmless turn on Space.

The two-client melee retest called the Space handler's session method directly.
After a single attack the observer received one zero-damage result 15 ms
after stop and then no further results for the rest of the six-second
window. During repeat, stop preserved the active swing and no more results
arrived over 7.8 seconds. Neither stop changed HP or facing. Logs are in
`private-validation/server-lab/revive21/cancel/`.

### Ranged attacks and Space input (December 21)

The original server sold the disposable archer bow 500003 and arrows
1050001 through Twin City merchants 423 and 5. After equip through 1009/4
the archer saw slots 4 and 5 with 100 arrows. Two headless sessions on
map 1038 stayed four tiles apart at (47,64) and (51,64). A single attack
request produced five 1022 kind-25 results, including one miss. Calling
`stop_player` left 95 arrows and 19,922 target HP unchanged for 6 seconds.
A repeating chase produced three more results. Stopping during the swing
preserved the busy state and left 92 arrows and 19,864 HP unchanged for
7.8 seconds. The eight results summed to 136 damage. Earlier attempts
with database-staged items had empty equipment slots and were excluded.

A separate hidden Windows offline test posted Space (VK 0x20, scan 0x39)
to its own window. The winit key event reached the world keyboard handler
and cleared held movement, a queued jump, a pending attack and the movement
goal. This did not exercise physical input or an end-to-end online keypress.
Private evidence is in `private-validation/server-lab/revive21/bow/`
(`bowlive.txt` and `key.err`).

In a subsequent visible Windows offline test the owner pressed Space
in the focused Twin City window and confirmed it closed automatically.
The private test accepted a non-repeating Space press with winit's
`is_synthetic` flag clear. It seeded a walkable route, held movement,
queued jump, pending attack and movement goal before invoking the normal
keyboard handler. All five cleared. The test exited after logging success
in `private-validation/server-lab/revive21/physical/check.err`.
This confirms physical input with staged local state. The online melee
and bow checks above exercised the session method separately.

Docker REA 7.2.0 on the frozen Conquer.exe identifies the keyboard hook
at `0x46dec5`. Its shortcut branch excludes virtual keys 0x13 through
0x24 inclusive. Space therefore falls through to CallNextHookEx at
`0x46e244`. This establishes the behavior of this hook only. The separate
DirectInput reader at `0x463944` and the inspected Windows message handlers
did not establish an original gameplay binding for Space.

## Active-XP clock: kill extensions (December 12)

REA 7.1.0 (Ghidra 12.2) on Conquer.exe SHA-256 `97ccc327...0a89` (hash verified).
Raw output is in the ignored `private-validation/rea/`. Server MsgServer code was not
analysed for this item; server buff ownership and removal stay authoritative.

| Address | Finding |
| --- | --- |
| Client 0x4a9066 (status-flag update, param = new flags) | For 0x40000 (SuperSoldier) or 0x800000 (Tornado/Cyclone) set in the new flags, a newly set bit resets the kill counter (+0xfec). Start (+0xfe4) = now and anchor (+0xfe0) = extra-seconds(+0xe30)*1000 + now, immediately clamped to `now` when it is not in the past. A falling Cyclone bit with a nonzero count sends digits to the HUD. See the December 21 correction below. |
| Client 0x4a8a52 (HUD draw) | Active bar: remaining = (anchor - now) + 20000 ms over a 20000 ms bar (0x4db4ab); XpBlock icons (35 px apart, one per remaining extra second, +0xe30 = 1..3) are drawn before it. The ready-state bar uses a separate clock (+0xfd0 via 0x4db40c). |
| Client 0x4a8e8c (hero kill hook) | If status 0x40000: kill counter++, per-creature-type tally, anchor += 800. Else if 0x800000: same with anchor += 1000. Else (no XP buff) only the tally/counter-without-XP path runs and the anchor is untouched. The anchor is then clamped: if `now <= anchor` it is set to `now`. Net effect: each kill refills the bar by 0.8 s / 1.0 s, never beyond a full window. |
| Client 0x4be685 (1022 receiver), kind 14 branch, call at 0x4beaf5 | Only caller of 0x4a8e8c. Runs when the interaction's actor (wire 8) is the hero and the victim (wire 12) id is in (400000, 500000) or (500000, 600000); passes the victim's creature type and count 1. |

Implemented: `State::combat_at` (sandbox-net) moves `xp_active_started` forward by the
native amount, clamped to now, on exactly that condition. CORRECTION (later on December 12):
nothing drew this clock when this was written. The GPU bar only follows the XP-ready window; the
original's active indicator is the 3D effect `KOfire01` moving along the bottom of the screen,
which is now rendered (see "Active-XP indicator `KOfire01`" below). Unit test:
`hero_kills_refill_the_active_xp_bar_by_the_native_amount_and_clamp_at_full`.

Per-creature kill tallies remain unimplemented. The extra-seconds source is resolved below.

### Cyclone expiry and live Windows verification (December 21)

Docker REA 7.2.0 on the frozen Conquer.exe (`97ccc327…0a89`) shows two distinct
paths in 0x4a9066. The call to 0x4a8fe4 is guarded by a newly set XP bit.
When Cyclone clears with a positive count, the client formats +0xfec with
`%d` (0x55c4ac) and calls 0x4dc1c7. That function loads a `CountK%c` effect
for each decimal digit. For example, `ini/3DEffect.ini` maps CountK1 to
texture 8023 and `ini/3DTexture.ini` maps 8023 to `c3/effect/CountR/CountR1.dds`.
The earlier claim that this call posts a system message was incorrect.

Two isolated sessions used the Windows Rust renderer and the supplied MsgServer.exe
(`38c676e1…8351`). A private test driver waited for natural charge 100 and
attribute 26 bit `0x10`, then invoked the normal cast path for level 0 Cyclone
(1110). Both sessions received interaction kind 21 and a self spell result.
Charge fell to zero and bit `0x800000` replaced the ready bit. Times below are
sampled client observations relative to each run, in milliseconds.

| Run | Ready | Active | Cleared | Observed display |
| --- | ---: | ---: | ---: | --- |
| Town, no hero kill | 293503 | 297624 | 317372 | Green ready bar and XP tray, then moving fire, overhead 00 and red zero |
| Map 1038, one Pheasant kill | 297002 | 301124 | 321680 | Overhead 01 and red one, then a floating red one above the normal counter |

In the second run the driver requested one attack. MsgServer returned kind 2
and 1022 kind 14 with hero actor, target 415145 and value 65537. Between
305205 and 305287 ms the elapsed display clock went from 4109 to 3190 ms,
consistent with a one-second refill. On status clear the XP count fell from
one to zero and the normal count rose from zero to one. The observed active
windows (19.748 and 20.556 seconds) alone cannot establish the server's
extension rule. Neither run observed attribute 22. Manual selection, Superman
and side-by-side original-client appearance remain unchecked in these runs.
Private traces and frames are under `private-validation/rea-bar21/xp-live01`
and `xp-live02`.

### Superman and the KO leaderboard (December 21)

Docker REA 7.2.0 on the same MsgServer.exe (`38c676e1…8351`) connects
the leaderboard to the extra seconds shown by the client.

* The server loads up to 100 rows from `cq_superman` ordered by descending
  `number`. At 0x49e9a4 it looks up the character ID in 24-byte rows and
  passes the zero-based index to 0x49e443.
* 0x49e9e4 distributes the character ID and bonus as two 32-bit fields in
  internal message 0x3f6. The `KERNEL_SUPERMANLIST` branch in 0x407ad4
  looks up the user and calls 0x42341f at 0x40839a. The setter stores the
  bonus at user+0x600 and calls 0x4151f4 with attribute 22.
* In the timed status path at 0x490294, internal values 0x2000 and 0x40000
  take the extra duration from owner+0x600 (read at 0x490499) before
  0x424141. Keep these internal values separate from the client's status bits.

| KO rank | Extra seconds | Common.Ani XpBlock art |
| --- | ---: | --- |
| 1–3 | 3 | Frame2 red |
| 4–50 | 2 | Frame1 blue |
| 51–100 | 1 | Frame0 green |

The Windows observer used level 0 Superman (1025) on map 1038. The unranked
character received no attribute 22. Natural readiness appeared at 297003 ms,
status 26 bit `0x40000` at 301314 ms and clear at 321921 ms. The server
returned kind 21 and a self spell result for 1025. After one attack it returned
kind 2 and kind 14 with value 65537 for Pheasant 415145. Between 305362 and
305457 ms the elapsed display clock fell from 4094 to 3389 ms, an 800 ms
refill including the 95 ms between samples. On clear the single XP kill
transferred to the normal total. Only the opening frame was saved in
`private-validation/rea-bar21/xp-live03`, so these observations rely on logs.

On December 26, `private-validation/priority26/ko.log` recorded a fresh
unranked character on map 1002. Natural readiness at 297479 ms led to
Superman at 297650. The 31st Pheasant kill at 346206 carried kind 14
value 2031617. At 348615 the XP count cleared and the normal count
became 31. No rank notice appeared. The 100 rows in cq_superman still
ranged from 71 to 1261 and excluded this character.

The second lab used a temporary score of 1262 above the existing maximum
of 1261. Its first world snapshot already included attribute 22 = 3, before
the first charge update. The client reads the server value directly.
The regression `ranked_superman_keeps_the_block_clock_and_transfers_a_kill_once_on_server_clear`
also exercises a repeated clear and checks that the rank bonus persists.

In `xp-live04`, the ranked character became ready at 296502 ms and active
at 300647 ms. The same Pheasant kill registered at 304917 ms. The server
cleared the status at 324251 ms with attribute 22 still at 3. The observed
window was 23.604 s versus 20.607 s unranked. Both runs included one kill.
Frames 26, 29, 32 and 36 showed three, two, one and zero red blocks. Only
the three-second tier was exercised against the server.

**Earlier layout experiment.** Frame 26 at 1366×768 showed the blocks obscuring
the red KO suffix. Conquer.exe 0x4a8a52 places the row at screen height
minus 140, with 35 px between blocks. Its 0x4db83d uses 3D counter effects.
The first workaround raised the counter 8 px clear of the blocks. The
original-client comparison below supersedes that workaround.

The interim Windows run (`xp-live05`, 1366×768) showed the full KO suffix
above three blocks in frame 26 and above two after the first kill in frame 29.
The server credited four kills, three before the driver's logged attack, so
this run is separate from the one-kill duration comparison. On status clear
the normal count became four and the rank bonus remained three.

### Original Windows Superman recording and zoom (December 21)

The original client ran directly on the host with a disposable first-place
character on map 1038. Private evidence under `private-validation/rea-bar21`
includes the owner's 53 s recording (`owner-ko21`, 30 fps) and window frames
(`origko21early` and `origko21`, 1024×768). Approximate recording times:

* 00:05–00:09 — XP tray, Superman selection and a red overhead 00. The
  normal total before the cast was eight. Early window frames 45 and 50
  show the tooltip and the blocks behind the lower counter.
* 00:15–00:27 — three kills, smoke as corpses disappear, and two more
  kills. Early frame 70 shows the green soul trail near the hero.
* 00:29–00:33 — zoom enlarged the overhead digits and damage. The KO emblem
  stayed near its original screen position. The lower counter and fire
  disappeared from the zoomed view and returned after zooming out.
* Around 00:39 the red six floated over the normal total of 14. A second
  XP tray and activation are visible near the end.

REA 7.2.0 on Conquer.exe (`97ccc327…0a89`), 0x4a8a52, draws the blocks
before 0x4db83d. The Rust HUD now follows that order at height minus 140.
At 0x4b79b0 the client draws the Common.Ani KO bitmap at two thirds size
and passes a separate point to 0x4e07be for the digits. The bitmap starts
four thirds of its scaled width left of the hero and is centered 140 px
above the standing anchor. The digit point is two scaled emblem widths
to the right of the bitmap origin. The observed digit center sits about
11 px above that point. The renderer uses this measured offset and scales
the digit run about the hero. See
`ko_zoom_scales_the_digits_around_the_hero_and_keeps_the_emblem_fixed`.

The subsequent Windows Rust run (`xp-live06`, 1366×768, original server)
used the same rank bonus. Frame 28 shows the block row behind the lower KO
symbol. Frame 49 shows the first kill at normal zoom. The observer applied
2× zoom at 309205 ms and frame 62 shows the larger, higher red 01 with
the emblem still in place. The server cleared the status with normal total
one. The lower counter and fire still stayed visible at 2× in that build.
The windows differed in width, and the original recording does not provide
a numeric zoom factor.

### Scene zoom for the lower active KO counter and fire

In the original recording at roughly 00:29–00:33 the lower counter and
fire leave the viewport while the enlarged overhead count advances from
05 to 06. Both lower effects reappear on zoom-out during the same cast.
Docker REA 7.2.0 on the same frozen Conquer.exe confirms that 0x4db4ec
passes the fire point through 0x48129c and 0x481b65. The active counter
uses a separate 3D effect at 0x4db83d. Applying scene magnification to both
effects around the projected hero is an inference from those paths and
the recording. Exact intermediate scales and edge clipping are unmeasured.

The renderer now applies the world vertex transform to each of those two
draw ranges, preserving their draw order. Viewport clipping handles partial
and full disappearance. The XP blocks, toolbar, and overhead bitmap retain
their screen positions. Overhead digits already have a separate transform.
Only presentation changes. MsgServer status 26, the kill count and the
running fire clock continue independently of zoom. The regression is
`active_ko_and_fire_leave_the_view_at_double_zoom_without_moving_the_hud`.

Verified in the Windows client against the isolated original server on map
1038 (`private-validation/rea-bar21/xp-live07`, 1366×768). The test driver
cast Superman after natural readiness. The server credited one Pheasant
kill. Frame 52 shows the red one and fire before zoom. At 309203 ms the
driver set 2× zoom. In frame 62 both lower effects were out of view while
the overhead 01 enlarged and the footer stayed fixed. After restoring 1×
at 314245 ms, frame 77 showed the same count and the flame farther right.
The normal total was one after expiry. The driver used renderer zoom
commands, so this check did not exercise physical wheel input.

### Monster soul transparency and edges (December 26)

Docker REA 7.2.0 on Conquer.exe (97ccc327) reconfirmed the 1022
kind 14 path at 0x4be685. It passes the victim at +12, killer at +8
and mode 99 to 0x491d78. Playback 0x491eeb releases the flight object
on arrival. Only a local destination requests GreenGlow, increments
the local counter at hero+0x884 through 0x4a8d65 (capped at 100) and
posts 0x40f. The original server supplies the kill identities. The
graphics measurements below do not change server state.

All three layers use source alpha and inverse source alpha (5/6).
The installed 64 × 64 DDS files advertise no mip chain. The private
`effect-review-1226` probes (soul.txt, edges.txt, rows.txt) used the
software sampler at 1× on transparent black. Edge pixels are visible
pixels adjacent to transparency along X or Y. These measurements use
nearest sampling and an 8/255 cutoff. They cannot establish the exact
filtered result on the original GPU.

- **Orb.** Object and texture 53 use one particle system with 16 frames
  at 140 ms each. C3_CORE_DLL (16ea2e10) Ptcl_Prepare 0x1000ef30
  disables culling and selects linear filtering with no mip filtering.
  Ptcl_Draw 0x1000f070 uses white vertices and alpha at least 8/255.
  The isolated particle at 863 ms covered 33 × 33 pixels with 32.2%
  mean opacity, 100% peak and 6.60% mean edge opacity. Mesh culling
  has no effect. The Rust GPU discards texture alpha below 0.01.
- **Tail.** Object 52 supplies two crossed, 12-segment SHAP strips.
  Shape_Prepare 0x10014110 disables culling and uses linear filtering.
  Shape_Draw 0x10013ae0 stores pairs of endpoints with white vertex
  color and a 0.95 U span. Rust uses one camera-facing strip with
  additional taper and feathering. The original texture already fades
  across the width. At x=60 the alpha bytes at rows 0, 31 and 63 are
  119, 238 and 0 respectively. The renderer's zero-alpha sides and
  0.72 spine multiplier are compatibility choices.
- **Arrival.** Object 56 has one Box01 mesh without 2SID. Its texture
  peaks at 102/255. At 10 ms per frame the alpha keys rise from zero
  to full at 100 ms, hold through 200 ms and reach zero at 300 ms.
  The 800 ms retention limit covers the visible portion of the 1.21 s
  track. At 113 ms the current two-sided sample and clockwise-culling
  comparison both measured 88 × 136. Mean alpha fell from 34.0% to
  19.8%, peak from 163/255 to 102/255 and mean edge alpha from 12.31%
  to 6.55%. The comparison does not change the runtime renderer.

### Monster soul flight and arrival (December 21)

The original Windows reference shows a green tail near the killer
(`origko21early` frame 70) and a green glow near 00:27 of the owner recording.
On frozen Conquer.exe (`97ccc327…0a89`), Docker REA 7.2.0 shows 0x491d78
creating the effect object. Playback 99 at 0x491eeb raises it by
`floor(100 * elapsed_ms / 1500)` pixels over the victim before homing.
0x4920a9–0x49212a computes speed from seconds since the rise ended
(`100 + 300 * seconds`, converted to integer) and passes the time since
the previous update separately to 0x491a08. The helper advances toward
the current target and snaps on arrival. The target point gets +50 in Y
while the effect retains the 100 px lift. Arrival at the hero requests
`GreenGlow`. The server supplies the 1022 kind 14 attacker and victim
identities. Flight and glow are presentation only, with no XP grant.

Rust keeps the last 13 positions per soul, advances toward the current
killer and records arrival once. It uses a 32 ms sampling step and retains
fractional coordinates between steps. These are approximations to the
original per-frame integer movement. A delayed update uses the latest
available target for catch-up. The 32-flight cap, six-second stale cutoff
and 800 ms glow window bound the work and lifetime. The regression
`monster_kill_launches_rising_and_homing_soul_then_green_glow` covers
the rise, turn, trail history, repeated draw time and one-way arrival.

Live Windows verification on map 1038 without an active XP skill
(`private-validation/rea-bar21/soul-flight01`) recorded 1022 kind 14 for
the hero killing Pheasant 415145. Frame 14 and the observer at 12869 ms
show the orb at the top of its rise (offset 0, −100). At 13091 ms the
head was at (12.2, −74.8) while the oldest sample remained at (0, −89).
The first observed GreenGlow was at 13345 ms and frame 20 shows the green
overlay on the hero. The character stood still during this kill. Turning
toward a moving character is covered by the regression. The nearby actors
obscured part of the trail, so its exact brightness is unverified.

### Corpse fade and four visibility boundaries (December 21)

Docker REA 7.2.0 on frozen Conquer.exe confirms that 0x482396 returns
in range only if both absolute tile differences are below 0x13.
0x488258 checks positive hero coordinates before applying the helper.
The server's separate removal path is covered at 0x47ae4c and 0x4790f1
above. The following observations use the Windows Rust client with the
original server and passive Pheasants in an isolated map 1038 fixture.

The 1022 death for 415145 at (74,70) arrived at trace time 15.516 s.
Status 26 was 0x20 at 15.520 s and 0x820 at 21.273 s. The observer
sampled opacity 0.990, 0.429 and zero at 37, 2137 and 3838 ms after fade
onset. The record remained present at zero opacity until 1010/132 at
25.252 s. Frames 11, 22 and 26 show the body and name fading while the
LargeCPCard stays visible. A live replacement at (74,70) had ID 417244.

The driver walked from (75,70) along each axis and back. The table lists
hero tiles from session snapshots. Each returning creature kept its ID.

| Pheasant | Spawn | Present at 18 | Absent at 19 | Present again |
| --- | --- | --- | --- | --- |
| 415146 | (58,70) | (76,70) | (77,70) | (76,70) |
| 415147 | (75,53) | (75,71) | (75,72) | (75,71) |
| 415148 | (92,70) | (74,70) | (73,70) | (74,70) |
| 415149 | (75,87) | (75,69) | (75,68) | (75,69) |

The live boundary crossings used living creatures. The regression
`fading_creature_leaves_at_nineteen_cells_and_needs_a_new_spawn_to_return`
also checks a fading creature at a diagonal (18,18) offset, duplicate
spawn refresh, all four edges and re-entry with a fresh server spawn.
Private samples and frames are in `private-validation/rea-bar21/range01`.

## Attack reach (December 12)

Evidence classes are kept apart. **Verified (frozen binaries):** MsgServer.exe SHA-256
`38c676e1...8351`, 0x452254 (battle loop) calls 0x452976, which compares
`attacker.distance(target) <= attacker.GetAttackRange(target size term)`, using two
virtual calls (+0x84/+0x80 distance, +0x18c range, +0x194/+400 target size). The range
check failing triggers the cancel path 0x452a9b. The client attack setup 0x4d5cf4 only
starts the swing animation (action 0x191..0x194 combo); it contains no range test.
The server's `cq_itemtype` schema (verified in `server/baseline/cq.sql`) has
`atk_range` at column 31, and the client `itemtype.dat` uses the same column order
(price 12, amount 21/22, sockets 24/25 already match), so column 31 is the range.
Supplied table values: every sword/blade/club/axe/etc. family (410xxx..490xxx) is 1;
bows (500xxx) are 8..25 and fall within a family as quality tier rises.

**Unresolved:** the concrete implementation behind vtable slot 0x18c (the player's
`GetAttackRange`, plus the size-add terms) was not located. The vtable scan only found
the base-class stubs (0x4506bf asserts "GetAttackRange") and could not pin the player
class table, so the exact formula, the distance metric and the unit of `atk_range` are
not verified for 5065.

**Secondary (not authority):** Redux 3.05 `IsInAttackRange` uses
`max(2, weapon AttackRange) >= Chebyshev distance` with `AttackRange` read from the
same item column. Using it was the owner's decision on December 12.

Implemented (hypothesis-backed, server-validated): `Chase.reach` (sandbox-net) is the
Chebyshev engage distance and the approach goal is any open tile within reach nearest
to the character; reach 1 keeps the exact previous adjacent behavior. The client
supplies `Catalog::attack_reach`: the equipped main-hand (slot 4) bow's `atk_range`,
otherwise 1. Melee stays adjacent on purpose (data is 1 and Redux's melee 2 is not
confirmed). Ranged engagement faces the nearest of eight directions. Skill casts do
not use this (their MagicType distance is a separate item), and line of sight is not
modelled. Risk: if the native size terms make the true reach smaller than `atk_range`,
shots at the edge are rejected by the server; it is never a client-side authority.
Tests: `chase::tests::a_ranged_weapon_engages_from_its_reach_and_faces_the_target`,
`melee_reach_stays_adjacent_and_unknown_reach_falls_back_to_one`,
`item_catalog::tests::attack_reach_comes_from_the_equipped_bow_and_defaults_to_adjacent`.

## Death variants, corpse and revive (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified); raw output in ignored
`private-validation/rea/`. Action IDs: 0x14a/0x14b = 330/331, 0x14c/0x14d = 332/333,
0x14e/0x14f = 334/335, 0x150/0x151 = 336/337, 0x154..0x15b = 340..347, 0x172/0x173 =
370/371, 0x226 = 550, 0xb4 = 180.

| Address | Finding |
| --- | --- |
| Client 0x4be685, kind 14 branch | Posts death command 27 on the victim with `type` (+0x14c) and `direction` (+0x150). Victims below id 1000000 are delayed by the attacker's action-record delay (default 200 ms; a per-attacker `ActionDelay.ini` `DieDelay`, e.g. 300, via the key 0x4b5351 builds); players get an immediate command with type 1. Type is chosen from the killing hit as a percent of the victim's max life: <30% -> 1; 30-69% -> 2 with 30% chance else 1; 70-99% -> 2 with 50% chance else 1; 100-199% -> 2; 200-399% -> 3; >=400% -> 4. Forced 2 when the packet value word at wire 24 is 2, and forced 1 unless the victim id is a creature (400001..499999) or if its record flag bit 0 is set. |
| Client 0x4b53fc | Direction = f((attacker-to-victim direction - victim facing + 8) % 8): folded to 0..4; 0/1 -> 2 (attacker behind the victim: the victim faces away), 2 -> 3 (one side) or 4 (other side), 3/4 -> 1 (attacker in front) -- corrected December 12: the clip mapping is native, only the earlier "front/behind" wording was inverted. An unknown attacker gives -1. |
| Client 0x4d687a | Dispatch on type: 1/default -> ordinary 0x4d68c6; 2/3/4 -> knockback flight 0x4d6b4e with 4/6/8 cells; 5 and 7 -> 0x4d6a74 (hit 320 then 330 or 332, then 331/333); 6 or flag +0x234 -> 0x4d69f0 (action 550, then 331). |
| Client 0x4d68c6 | Ordinary fall by direction: 1 -> 330->331, 2 -> 336->337, 3 -> 332->333, 4 -> 334->335, otherwise 330->331. |
| Client 0x4d6b4e | Flight: actions 340/342/344/346 by direction (then 341/343/345/347), moving the corpse up to 4/6/8 cells opposite the attacker and stopping at the first blocked cell (0x4b48a6); 340 becomes 370/371 when the flight is cut to half or less. |
| Client 0x4b7305 | When status 0x20 (dead) is removed it posts action 180 (once) and, for the hero, the role effect `bless`. |

Implemented: the type-1 direction falls (`death_direction` and
`Scene::death_actions`, chosen once from positions known when the kill is received, so
later movement never changes the clip), the new actions 332-337 and 180 with a safe
fallback to 330/331/standby for bodies lacking a clip (`Action::fallback`), and
`Motion::Revive` for actors whose received flags drop 0x20 (only when the actor had the
status, matching the native transition test). Entity removal stays server 132. Tests:
`fall_direction_follows_the_native_front_side_and_back_rule`,
`kills_fix_their_fall_clips_from_the_positions_known_at_receipt`,
`removing_the_dead_status_revives_once_and_only_from_a_status_death`; the asset check
loads all new clips with authored durations (330/331 660/66 ms, 332-337 likewise, 180
660 ms).

Not implemented (explicit gaps): severity types 2-4 and the knockback flight (needs the
victim's max life, the native random rolls, the 340+ clips and obstacle stops), types
5/6/7 (their trigger was not found), the per-attacker `DieDelay` (resolved later on
December 12: see "Kill delay" below), the local hero's revive pose and `bless` effect, monster/NPC death sounds, and
any live comparison. Corpse removal remains purely server 132.

### Player corpse orientation (December 20)

Docker REA 7.2.0 recheck on Conquer.exe
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
and MsgServer.exe
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
MsgServer 0x476bd8 resolves actor and target in the 32-byte 1022
interaction (IDs at +8 and +12, kind at +20). Conquer 0x4be685
handles kind 14 by copying the victim's current facing (role +0xa0)
into command 27 at +0x14. It also computes the relative fall direction
via 0x4b53fc. The ordinary 0x4d68c6 action pairs above use that relative
direction. Both the heading and the clip selection matter.

In the two-client 1038 fixture the victim at (50,64) attacked the player
at (51,63) before being killed. The observer retained the turn toward
the target. The local swing temporarily turned the model, then fell back
to movement facing 0. The two clients rendered different corpse poses.
On received melee and ranged results (2 and 25), the rewrite now turns
the local actor toward a known target using the same direction calculation
as observers. The interaction coordinates can be the attacker's tile.
This queues no movement or facing packet. Both render paths keep the
victim's heading captured with the fall through the grounded phase.
Ghost movement and revival use current facing again.

In the muted Windows rerun, both clients reported facing 5 after the
victim's attack and at death. Paired GPU captures showed the same
horizontal corpse with the head to the left. The ghost then walked to
(48,65) with facing 1 in both sessions. Revival moved the victim to
6001 (30,76), restored 93 HP and cleared flags. The observer on 1038
lost sight of the victim. This verifies the scripted melee case against
the supplied server. It does not establish original-client pixel parity
or synchronized playback timing. The first ghost capture showed the
local model still changing appearance while the observer already saw
the ghost. Later captures showed both ghost models.

## Projectile spells, playback 2 (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified); raw output in ignored
`private-validation/rea/`. The server resolves damage; flight is presentation only.

| Address | Finding |
| --- | --- |
| Client 0x491e6e | Reads the playback type at record+140 and dispatches 1 -> 0x4921e2, 2 -> 0x492b93, 3 -> 0x49271d, 98 -> 0x4a251b, 99 -> 0x491eeb. |
| Client 0x492b93 (state 0) | On the first update: caster plays cast action record+144 facing the target, caster effect record+792 and cast sound record+856; creates one missile effect named at **record+1508** at the caster, orients it toward the primary target (target ground y + 50 px), and enters flight. |
| Client 0x492b93 (flight) | Every frame: `t` = seconds since the cast; the missile advances toward the primary target by `trunc(trunc(t*300 + 100) * t)` screen pixels (floats 0.001 at 0x5351f8, 300 at 0x5351f4, 100 at 0x52bf10; helper 0x491a08, distance 0x4919d4), drawn 50 px above the stored point; rotation = atan angle (0x491a82) + 1.57. It arrives when the step covers the remaining distance. |
| Client 0x492b93 (arrival) | For every listed target: hit reaction 0x140 (320) when the sort is 1, 3, 4 or 5 and the target is not dead; target effect record+1120; the floating damage number; the HP update; hit sound record+1184. Then the missile is destroyed. |
| Data (`assets/5065/ini/MagicType.dat`) | All 39 playback-2 records (27 skills) name a missile: dianjian, huojian, fireball-fly, fireball-fly2, zf2-e008/e009/e010/e036; every one maps in `3DEffect.ini`. Their hit effects map except `hitlight`. Intone effects are at record+468. |

Implemented: `projectile.rs` (the speed law evaluated at a nominal 33 ms cadence and
interpolated between frames, independent of redraw rate; arrival time; rotation using
the screen vector described below), `Definition::projectile()`, and
`Scene::projectile_visuals`/`flight` in `actors.rs`. One missile flies from the caster's
position (worker-captured, else the actor record) toward the first listed target,
hidden on arrival while its effect stays
prepared. Target effects and the 320 hit reaction now start at the missile's arrival time
instead of the fixed record delay. `audit-combat-assets` now reports the 39 records as
"projectile" with their mapped missile names. Tests: four in `projectile.rs` and
`projectile_spells_fly_from_the_caster_and_hide_after_arrival`.

The [December 16 update](dec16-combat-crafting-quests.md) tracks the moving
primary target in world space and synchronizes impact sound, reaction, numbers
and effects. Losing the target ends the flight. The caster sound uses +856.
### December 18 projectile heading

Rechecked the [frozen binary hashes](gameplay-followup.md) and used REA
7.2.0 on Conquer.exe. The existing MsgServer 0x477506, 0x477592 and
0x47766d evidence applies. Packet 1105 supplies the target list at wire
20 with a count at 16 and 12-byte rows. The first target guides the
single missile. Heading is local presentation and changes no hits or packets.

At launch and during tracking, 0x492b93 passes the stored point and
the primary target's screen point with 50 added to Y to 0x491a82.
Both Z arguments are zero, so a nonzero flight vector has zero pitch.
The caller adds 1.57 to the first angle and 0x4913c3 stores the two
angles at +0x6c and +0x70. The heading helper computes the absolute
arctangent of the screen slope, substituting one for a zero denominator.
It selects the sign and offset using the original differences. For
exactly vertical paths both Y signs take the same 1.570795 minus slope
angle branch. The rewrite preserves this behavior and uses zero rotation
for a coincident point where there is no visible travel.

Both the initial path and moving-target path now use the same screen
vector. Previously the initial path used the tile direction and tracking
converted the screen vector back to tiles. Tests cover quadrants, vertical
shots, distance-dependent angles, and identical launch headings for a siege
target before and after tracking begins. Fractional interpolated positions
are preserved in the rewrite. Native coordinates are integers.

The 33 ms cadence is still an assumption. Final model orientation and
live visual timing still need comparison.

### December 18 spell camera and map effects

The same hash checks and MsgServer 1105 evidence apply here. These are
local effects of received spell results. No additional request is sent.
The original terrain handler 0x49271d passes record byte +1572 to
0x493175 at cast start independently of the terrain sequence lookup.
Of the 657 indexed MagicType.dat rows only Rocket73 (10173), Rocket82
(10182) and Rocket83 (10183), all level 0 and playback 3, set any bits.
The first two set 1 and Rocket83 sets 3. All three have NULL at
+1444 and zf2-e001 at +1120. All 39 playback-2 rows have zero here.

REA 7.2.0 on Conquer.exe shows the following paths.

* Bit 1 calls 0x4827da. After camera clamping at 0x481933,
  0x4828e7 adds offsets to +0x58/+0x5c at 50 ms intervals. Ticks
  0 through 60 inclusive cycle through (-8,0), (8,0), (0,-8), (0,8).
  Drawing and picking share the camera displacement sampled for the frame.
* Bit 2 calls 0x482862. It saves the map color at +0x208 and targets
  RGB (34,34,34). 0x4829d4 applies two seconds each of fade, hold
  and recovery with integer channel deltas. 0x48f788 and 0x4900b4
  consume the color at 0x56c8d8 during map drawing. The rewrite models
  the default white base and converts the shade to a linear brightness
  multiplier on map sprites and parallax layers. Nonwhite base masks and
  precise color matching against the original remain unverified.
* Bit 4 calls 0x482814. No supplied record sets it. Its presentation
  remains unimplemented.

Independent receipt clocks survive history eviction and repeated reads
of the same event. A later shake alone leaves a running fade intact.
The scene owns both clocks and discards them on replacement. Regression
tests cover the phase boundaries, overlapping casts and suppression.

An offline Windows GPU check used the supplied Rocket83 definition
and a synthetic spell event on map 1038. Five 1366×768 readbacks
covered the baseline, two horizontal ticks, the 3.3 s hold and
recovery after 7 s. Sampled world brightness matched opposing
eight-pixel shifts best on the two ticks, fell during the hold and
returned close to baseline. All sampled footer pixels stayed identical.
This isolated camera and map rendering from other spell art.

### Picking during camera shake

The camera clamp and shake evidence above and the 0x478bb2 ground
selection path apply. A ground spell with target flag 4 uses target
zero and the cursor tile. The renderer now retains the camera origin,
zoom, anchor and hero bounds together after a successful world frame.
Pending zoom, movement and pan no longer change how the displayed
frame is picked. Warmup and skipped frames cannot publish a new view.
Map replacement, resizing and display scale changes invalidate it.
Ground spells, navigation and placement share the tile conversion.
Actor and object picking use the displayed transform with current
entity records. The actor picker also retains the displayed mesh bounds.

An offline Windows GPU check on 1038 located a synthetic floor
marker in six readbacks covering center, left and right clamping,
1×, 1.45× and 2.5× zoom, both shake axes and the end of shake.
All twelve checks recovered the expected tile and item ID at the
marker and missed the item 18 pixels away, including with pending
zoom, pan and player position changes. These checks called the
pickers directly, without sending gameplay requests.

In the isolated game18 lab the test character's staged cq_magic
rows for 10173, 10182 and 10183 did not appear in its learned list
on either admission. The second run received the control skill 1045.
The client rejected the unlearned casts locally. The December 22 monster
test below verified live reception. Manual targeting of moving actors
during shake remains unverified.

### Moving actor selection

Reused the verified Conquer 0x478bb2 and 0x4c96c1 evidence above.
The original checks role validity and dead status, includes fallen roles
for 1050 and 1100, and compares overlapping candidates using tile sums
and additional preference rules. MsgServer 0x476bd8 handles 1022 actions
2, 25 and 21. Client selection does not confer a hit. The existing
target ID, range, PK and worker checks still use current state.

The renderer now accumulates a rectangle from the indexed vertices
of each visible actor's textured body and equipment during drawing.
Particles, effect meshes and shadows do not expand the rectangle.
The renderer publishes these rectangles and pose depths with the camera
only on successful presentation. Picking no longer resamples the pose
at input time. It drops absent and fully faded actors and rejects a
change between living and fallen state until the next displayed frame.
Revival skills require a fallen player. The rectangles and tile-sum
ordering remain approximations of native hit testing and overlap rules.

Six offline Windows GPU readbacks used a synthetic remote actor with
a marked copy of the preview model on map 1038. The check sampled
running and jumping poses, both shake axes, edge clamping and zoom
from 1× to 2.5×. At the centroid of the rendered marker, all twelve
ordinary and Thunder selection checks returned the same ID before and
after pending position, pan and zoom changes. Revival rejected the
living actor. Removing the actor cleared eligibility immediately.
This tested the picker directly and sent no packets.

### Overlapping spell targets

Rechecked the frozen hashes listed in [PK and chat](pk-chat.md). Reused
Docker REA 7.1.0 for Conquer 0x478bb2 and 0x4c96c1, with a new 7.2.0
decompilation of 0x4b7885. MagicType.dat record+36 selects ground (4),
explicit actor (1, including Cure), self (2), or fallback.
Only [eligible sort 6 skills](sash-training-combat.md#team-targeting-and-rapidfire)
use the team portrait lookup.
Only fallback adds picker mask 4 when record+24 equals 1 (Thunder, Fire,
Tornado), or 8 otherwise. Revive and Pray also add mask 2 for fallen roles.

The picker walks the role list backwards. A candidate with equal or greater
tile sum can replace the current role. Mask 4 protects a current ID below
1,000,000 against a player, and mask 8 protects a player against a lower
ID. Human model classification is separate. The client saves 0x56f294
as PkModeRecord. In Peace (1) an ID below 1,000,000 replaces a player even
behind it. In Capture (3), 0x4b7885 tests status bits 1, 0x8000 and
0x4000. A marked candidate behind an unmarked role can enter the same
mask comparison. Generic hover still uses displayed depth. The original's
zero-mask path reads a cached target.

The rewrite scans presented actors in reverse ID order. Native container
ordering, additional player relationship checks and special map overrides
remain unresolved. The hero still uses the separate hover fallback. This
local choice feeds the existing 1022/21 cast path. MsgServer 0x476bd8
and the server's skill validation remain authoritative.

An offline Windows GPU check on map 1038 placed IDs 400001 and
1000045 in the same running or jumping pose using a shared marked model.
Across six readbacks, before and after pending camera and position
changes, generic picking returned 1000045 and Thunder picked 400001
in PK mode 0. Pray rejected both living actors. These twelve checks
used synthetic roles and did not exercise a live multiplayer cast.

## Special playbacks and intone (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified); raw output in ignored
`private-validation/rea/`. Evidence from `assets/5065/ini/MagicType.dat`: the 651 records
use playback 0 (2), 1 (460), 2 (39) and 3 (156); **no record uses 98 or 99**.

| Address | Finding |
| --- | --- |
| Client 0x491e6e | Playback 0 matches no case and returns 1, so the spell object ends at once with no effect, action or sound. The two such records are 1210 Disguise (sort 19) and 1230 Strike (sort 16). |
| Client 0x491eeb (playback 99) | Creates one effect from a fixed string at the caster, rises it for 1500 ms, then flies it to the target with the 0x491a08 speed law; on arrival at the hero it plays role effect `GreenGlow`, calls 0x4a8d65(hero, 1) and posts UI message 0x40f. Unreachable from any MagicType record. |
| Client 0x4a251b (playback 98) | Waits 800 ms plus a delay, then builds an object from a role-data row (names copied from the row, scale from the row) and flies it from the caster to the target position. RapidFire selects this at runtime. |
| Client 0x4e6e34 (1105 receiver) | Returns before any presentation when record byte +75 has bit 0x10 (only 9000 Intensify, cast action 630). Cast action 800 (8000 RapidFire) posts action 620 on the caster and creates `level + 2` objects 150 ms apart carrying `total / (level + 2)` of the first target's damage, the last holding the remainder. Action 801 (Scatter) posts 401 and creates one playback-98 arrow per target. Both branches return before generic playback 3 builds a terrain object (0x492686). |
| Client 0x4921e2 (playback 1) | Uses record+792/856 for the caster, record+1116 as the target-effect delay and record+1580 for the reaction delay; it never reads record+468. |
| Client 0x4c46fc | The skill-learn update plays the role-data `learn` effect and sound for skill*100+level; it is not the intone effect. |

Implemented: `shows_presentation` suppresses role effects, the terrain/projectile visuals,
the hit reaction and the cast pose for playback-0 and flag-0x10 records, and
`volley`/`Scene::spell_numbers` split RapidFire's floating numbers over level+2 hits at
150 ms. `audit-combat-assets` now reports all 651 records as role 455, terrain 155,
projectile 39 and none 2, with no direct 98/99 records. Tests:
`playback_zero_and_flagged_records_have_no_presentation` and
`volleys_split_damage_over_level_plus_two_hits_with_the_remainder_last`.

**Intone was unresolved when this section was written; it is resolved in "Intone" below.** 24 distinct effect names sit at record+468 (for example
`Intone-1`, `fireball-Intone15`, `zf2-e024`), populated on 296 records, but none of the
playback handlers, the 1105 receiver or the learn update reads that field, neither binary
contains an "Intone" string, and a literal search for the offset found nothing. Where the
original plays it (likely a hero-side cast-start or server-sent role effect) is unknown, so
no intone presentation was added.

### Phase 3.1 bow comparison

December 22, 2026. Times are milliseconds from receipt of the result on
each client. The table separates scheduled presentation from sampled frames.
For the follow-up measurements see the [paired sessions](#paired-windows-sessions-on-bowpair22).
Request kinds come from the rewrite's 1022 builders in
[combat.rs](../crates/sandbox-net/src/combat.rs). A request alone establishes
neither a hit nor an HP change.

| Stage | RapidFire level 2 | Scatter level 0 | Normal arrow |
|---|---|---|---|
| Request | 1022 kind 21, skill 8000, [47,64] to [51,64] | 1022 kind 21, skill 8001 | 1022 kind 25, bow 500003 and arrows 1050001 in bolt01 |
| Server result and HP | One 1105 target row for 7, HP 8096 → 8089 | bowpair22 first 1105 row for 10, HP 20000 → 19990 | Five kind-25 results 0, 0, 0, 7, 0, HP 8096 → 8089 |
| Swing | Native 620 resolves to isolated ground 401 | Cast action 801 selects 401 | Ground bow 401 is the isolated control. Swing timestamps pending |
| Projectile | Playback 98, four launches at 800, 950, 1100, 1250. mesh22 sampled all four windows | One playback-98 arrow per row, simultaneous launch at 800 | One playback-98 arrow per shot, launch at 800 |
| First and last impact | Scheduled 874 and 1324 with 150 spacing | Each flight uses its own distance. Four- and eight-tile controls arrive at 874 and 963 | Four-tile control arrives at 874 |
| Numbers | 1, 1, 1, 4 at 1174, 1324, 1474, 1624 | Full row values 300 after each impact | 300 after impact including misses |
| Sound | cast22 submitted bow01.wav once, device closed | One remote bow01.wav per cast in flightb | ActionSound 500.401 maps to bow01.wav. Five remote submissions in flightb |

Sources include [playback 98](#rapidfire-and-area-spell-verification-december-22),
[the isolated swing and corrected target](#rapidfire-draw-scale-and-swing-sound)
and [bolt22](#ranged-hits-and-spell-number-timing-december-22). The supplied
MagicType.dat row for (8001, 0) has sort 4, playback 3 at +140, action 801
at +144, fire-bomb at +1120 and zero delays at +1116 and +1580. The
earlier implementation incorrectly applied the generic terrain path to
that record. The native action branch overrides it.

The [actor regression](../crates/sandbox/src/tests/actors/effects.rs)
`late_rapid_fire_and_scatter_keep_distinct_impact_clocks` first polls
10 ms after the fourth impact. Only that pulse interrupts movement,
the stop ends relative to impact, and polling twice gives no second stop.
At 1630 ms all four digits overlap. The Scatter control uses synthetic
values 7 and 2 at different distances and checks separate number clocks
after movement and target loss. It requires the supplied 5065 assets.

[Drawing](../crates/sandbox/src/renderer/combat_draws.rs) skips missing
remote actors for attached effects and digits. Fixed flight positions
survive independently. Check re-entry for stale hits, including reuse of
the same ID while an event is still active. Ghost/revival tests cover a
different transition.

#### Normal and Scatter arrow correction

Docker REA 7.2.0 confirmed the following callers of Conquer.exe
`0x4a234f` on the frozen 97ccc3276d46 build.

* The normal shot send paths at 0x4a78af and 0x4dff62 create an arrow
  after writing 1022 kind 25. The receiver at 0x4be685 has calls at
  0x4bf322 and 0x4bf3cf and a local suppression branch. The response
  attaches target +12, value +24 and extra +28 through 0x491e34.
* In 0x4e6e34, action 801 (0x321) posts 401, then 0x4e72c0 creates an
  arrow with zero additional delay for each 1105 row. The count is at
  +16 and the 12-byte rows start at +20. Each receives its own target,
  value and extra via 0x491e34. This branch returns before 0x492686.
  RapidFire uses the separate call at 0x4e720f.
* 0x4a23c8 sets playback 98, ammunition +0x44 and extra delay +0x48.
  0x4a251b waits 800 ms plus that delay and queues digits on arrival
  with 300 ms and spread 30. The [mesh and ammunition lookup](#rapidfire-attachments-and-audio)
  supplies the trail and target effect. Generic Scatter fire-bomb and
  bow1.wav cues no longer play.
* Frozen MsgServer.exe 38c676e1db7e handles 1022 kinds 25 and 21 at
  0x476bd8. Kind 25 reaches 0x477362 with server position validation.
  The 1105 builders at 0x477506, 0x477592 and 0x47766d supply the spell
  results. The rewrite keeps HP and inventory updates on the server clock.

The rewrite snapshots visible positions during first presentation and
uses 1600 px/s and a 25 px initial offset with the
[archer's lift](#airborne-archers-december-22). A missing endpoint yields no invented trajectory.
Local normal shots start on write. Pairing a result with the last unmatched
write for that actor and target is a compatibility choice. Subsequent
server repeats get independent flights. A write alone grants no hit.

The kind 25 local animation previously stopped after the first write
while subsequent results still launched arrows. Both the worker and
arrow renderer now look up the last matching normal shot in the event
history. A result following a result starts another swing and sound
even if the previous clip has a few frames left. The first reply after
a write uses that write's swing. This compatibility rule applies to
hits and misses on the ground and with Fly. Repeats neither send a new
request nor renew the movement lock or block a queued jump.

On isolated run93c the Windows archer fired at a WaterLord while
flying, continued through expiry and requested another ground shot.
The renderer logged the action and normalized progress on every
attacking frame. From the first write onward, counting the first
sample and each progress reset gave 31 airborne swings and 21 ground
swings for 31 and 21 respective kind 25 results, including two misses
in flight and one on the ground. Two writes paired with their first
replies and 50 repeats started independent swings. PlayBeta saw 520
and then ground swings. Some first samples were already partway
through the clip, so this establishes swing counts, not continuous
frame delivery. Private traces are in `ui-review/fps92/*93c.err`.

### Bow frame pacing (December 22)

Run94b repeated the run93c sequence with the same instrumented Windows
executable and no concurrent project builds. Both clients used 1366×768,
a 144 FPS limit and VSync off. On map 1038 the archer at (47,64) equipped
500009 and 1050001, cast Fly at second 18 and requested normal attacks
at seconds 27 and 68. The observer stood at (51,64). The first attempt
on run94 had no matching target at second 27 and only 11 ground results,
so it is excluded from this comparison.

| Run and view | Intervals | Median ms | p99 ms | Max ms | Over 50 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 93c archer | 5372 | 7.95 | 45.86 | 748.69 | 27 |
| 94b archer | 6728 | 7.02 | 32.67 | 82.02 | 3 |
| 93c observer | 6621 | 6.96 | 37.62 | 235.83 | 28 |
| 94b observer | 7265 | 6.96 | 17.29 | 57.79 | 1 |

For each private `ui-review/fps92/{attacker,observer}{93c,94b}.err`,
subtract consecutive PRESENT microsecond timestamps with both endpoints
inside seconds 27–79. Sort the differences and take the nearest integer
index to 0.50 or 0.99 times the count, starting at index zero. These are
client frame intervals. The trace does not measure monitor scanout.

Run94b logged 52 results and 52 animation starts. There were 31 at
height 100, one at height 10 during descent (event 36, a miss using
AttackFourth after status removal) and 20 at ground level. The latest
first rendered sample of any swing was 3.97% through the clip versus
57.30% on run93c. The remaining archer gaps over 50 ms began at 30.264,
39.009 and 57.004 seconds. None coincided with a screenshot request.
The earlier run overlapped Docker verification. Other machine load and
cache state were uncontrolled, so these two runs cannot attribute stalls
to a specific process or establish sustained 144 FPS.

Remote normal shots and Scatter start on receipt. The local timing origin
therefore differs from receipt in the table above.

**Corrected online run.** In bowframes22, PlayAlpha at [47,67] used
500003 and 1050001 against PlayBeta at [55,64] and two WaterLords.
Both clients received Scatter rows 1/10/1 then 1/9/1. Each cast showed
three distinct flight paths with no generic spell cues. Normal kind 25
then returned 20, 19, 19, 19, 20 on both clients. HP fell from 19724
to 19608. The remote side submitted seven bow01.wav swings in total.
The probes disabled keyboard and mouse input and kept audio output closed.
The attacker and observer JPEGs `flighta-frames/2605839108.jpg` and
`flightb-frames/2605839124.jpg` show the Scatter launch.
`flighta-frames/2605850705.jpg` shows a normal arrow between the players.
Exact release timing relative to original-client frames and audible onset
remain unmeasured.

#### Paired GPU captures on bowframes22

December 22, 2026. Two Windows GNU debug probes from the 8fec1c5 working
tree used the client's game-only screenshot path at 1366×768. The frozen
7,780-file baseline matched de4f88225d9a and the SQL-first preparation
verified 1,173 base files. The isolated map 1038 fixture used PlayAlpha
at [47,64], PlayBeta at [51,64] and two passive type 8500 WaterLords
at [52,62] and [52,66]. Raw logs and JPEGs are under
`private-validation/server-lab/bowframes22`. Suffix a denotes the archer,
b the target. Ages below are sampled at redraw before rendering. File
names reflect asynchronous saves. Both audio devices stayed closed.

**Before the arrow correction.** The archer waited until both monsters and the
player appeared in the session snapshot. Both clients received a single
8001 result with rows (415150, 1), (4983957, 9), (415151, 1) in that
order. The target's HP changed from 20000 to 19991. The next login
showed both monster IDs with 59999 HP, down from 60000. Both clients
queued three spell cues. A second attempt 25 ms after the first was
rejected locally during recovery. There was no second 1105 result.

| Private frame | Sample age | What the image shows |
|---|---|---|
| tripa-frames/2605018964.jpg | 270 ms | Archer in bow pose, orange impact over PlayBeta and all three digits |
| tripb-frames/2605019048.jpg | 257 ms | Yellow local 9 and two pale ones. No matching orange burst in this sample |
| tripa-frames/2605024247.jpg | 489 ms | Normal shot for 19, with both WaterLords visible |

The monster models are absent from both early Scatter frames even though
their digits are visible. The cast followed their first appearance in
the archer snapshot immediately. Asset readiness and the differing burst
need a repeat with the models already visible. These images establish
neither the first visible frame nor original-client parity.

**Leaving range.** Both clients then saw seven kind-25 results, three
19s and four 20s, leaving 19854 HP. RapidFire dealt 41 once. PlayBeta
jumped to [66,64], 19 tiles from PlayAlpha. The attacker no longer had
the target at result age 224 ms. The number queue contained 10, 10, 10,
11 at 1651 ms but none reached the remote digit draw path. The attacker
frame `tripa-frames/2605072219.jpg` shows neither PlayBeta nor its digits.
The first attempted return did not move PlayBeta. The next login confirmed
[66,64] and 19813 HP.

**Same-scene return before the correction.** In `return`, additional
movement and Scatter inputs occurred outside the scheduled probe steps.
Use only the isolated RapidFire interval for the range observation.
With PlayAlpha at [47,67], PlayBeta moved from [55,64] to [66,64].
The attacker lost ID 4983957 at result age 219 ms. The target was still
stunned after landing at 1255 ms and requested a step back at 2065 ms.
At age 2272 ms on the attacker, the same ID was back at [65,64].
Four aging tens reached the draw path there. HP fell once, 19764 → 19724.
The [Phase 3 follow-up](#phase-3-paired-checks) addresses this stale queue.

### Phase 3 paired checks

December 22, 2026. The disposable SQL-first lab `phase3all22` used the
verified 5065 inputs and five new characters. These are headless Windows
sessions against the supplied server. Times below are elapsed milliseconds
in each probe, sampled after processing packets. The private lab directory
contains the setup, drivers and logs. No shared character was used.

**Arrows.** In the frozen Conquer.exe, playback 98 at 0x4a251b resolves
both roles via 0x4c95e5 at arrival before calling 0x4d47b6 with delay 300
and spread 30. A missing target cannot receive that queued number. The
rewrite now tracks the beginning of continuous visibility through movement
and spawn refreshes. A returning target skips older arrow hits, target
effects and digits. This is a target-side correction. The regression uses
the four-tile control above, returning at 1100 ms (last two arrows only)
and 2272 ms (none). The earlier GPU capture used a different distance.
Repeat the bowframes22 crossing to compare the corrected frames. Original
audio onset and synchronized release frames still need a reference recording.

**Repeat and chase.** In `chase.txt` the attacker started at [47,64] on
1038. The target ran from x=51 to 54 during pursuit. On the restricted
walk grid the attacker reached x=53. Both saw eight 20-point hits, HP
492 → 332. Stopping at 23011 left five seconds without another hit.
In `town.txt` three repeat writes at 11136, 12067 and 13036 preceded
the target moving to x=56 at 13511. No more writes appeared until an
explicit new chase reached x=55 (write 19847). The 957 ms clip was a
probe input. This run used unarmed attacks. Use the separate progress21
weapon evidence and the Cyclone, passive swing and stall regressions below
when comparing a filmed weapon run.

**XP.** In `xp.txt` the ranked warrior had attribute 22 = 3 and the
unranked Trojan had no 22. Both received each other's 1105. Both counters
stayed zero across both cycles. Cyclone's ready flag arrived while charge
still read 90 both times, before the 100 update.

| Skill | Ready | Active | Cleared | Duration |
| --- | ---: | ---: | ---: | ---: |
| Superman 1025 | 294179 | 294261 | 316755 | 22494 |
| Cyclone 1110 | 297251 | 297417 | 316850 | 19433 |
| Superman 1025 | 594016 | 594097 | 616780 | 22683 |
| Cyclone 1110 | 597327 | 597570 | 616780 | 19210 |

The owner's 53 s recording (owner-ko21, contact samples about 2 s apart)
shows normal 8, tray, red 00, 02, 03, 05, 06, floating 6 over 14, normal
14, green tray, then red 00 and 01. Align these transitions with ready
0x10, active 0x40000, kill 1022 kind 14 and server clear. The recording
has no matching packet clock. The six-kill regression checks 4800 ms
of refill, one transfer, a fresh empty cycle and an immediate server clear.
Interruption is synthetic. Rank announcements and icon coordinates still
need a synchronized recording.

**Death.** In `rapid.txt` the four-tile RapidFire 8000/2 request at 62502
returned one 1105 for 41 and 1022 kind 14 value 7 on both clients at
62603. HP 5 → 0 and flags 32 preceded all scheduled impacts. Ghost flags
1056 and look 980011003 appeared at 65597. Early revival and melee and
spell targeting failed locally. Revive Here at 88719 restored look 11003,
flags 0 and HP 492. The next login retained 492. In `town.txt` both saw
death at 35302 and ghost at 38331. Early revival failed again. Town
revival returned the victim to 1002 [438,398] with 492 HP. The attacker
remained on 1038. SQL confirmed both locations after logout. The volley
ends before legal revival, so the overlapping pulse case uses the ghost
and revival regression. No safe boss fixture was identified in this run.

**Healing.** In `injured.txt` an intentionally excessive resource request
and an immediate retry failed locally. The intervening Thunder produced
kind 21 and cost one mana without a damage result. Potion 1000000 changed
HP 332 → 402 at 6811. Cure 1005 on the team member ID returned 1105 power
20 to both clients at 14870, HP 422 and caster MP 479. The next login
confirmed both values and Cure EXP 20. SQL agreed on the caster, one
remaining potion, unequipped bow 500003 and arrows 1050001. No weapon
proficiency rows were present. See progress21 for positive saved gains.
This exercises the session request after target selection. The follow-up
below covers the UI handler.

### Phase 3 Windows GPU follow-up

December 22, 2026. The isolated `p3run22` lab used a fresh SQL import,
1,173 verified base files, map 1038 and five disposable characters. Private
Windows observer code, logs and captures are under
`private-validation/server-lab/p3finish22`. Letters a–e identify PlayAlpha
through PlayEpsilon. Times are milliseconds from each window's own world
handoff. Compare events by ID and skill across windows. The windows did
not start simultaneously. Screenshot requests can coalesce.

#### RapidFire crossing

Repeat with a at [47,64], b at [55,64], bow 500003, arrows 1050001,
level 2 RapidFire and full stamina. After 1105, b jumps to [66,64],
then steps to [65,64] after the hit interruption. In `crossa.err` the
target was present at result age 88, absent at 118 through 2127 and
present again at 2177. The four aged tens computed while absent had
no visible recipient. At 2177, 2208, 2236, 2263 and 2294 the attacker's
visible number list was empty. The target retained its own four tens at
2207 and 2259. HP changed once from 20000 to 19960 and matched SQL after
logout. This reproduces the earlier failure on the corrected GPU path.
The returning actor was outside the camera in the saved attacker frame.
The per-frame actor and number trace establishes the result. These runs
used a closed audio device and cannot establish audible onset.

For a synchronized audio comparison, use the first swing after ten idle
seconds and align to the 401 action. The supplied `sound/bow01.wav`
contains 2,864 mono PCM16 samples at 11,025 Hz. Starting at its data
chunk, the first absolute sample at least 328 (1% full scale) is index
266, 24.13 ms into the file. Index 487 reaches 3,277 at 44.17 ms.
These are waveform landmarks for matching a recording. Neither measures
when the mixer started or when a player heard the shot.

#### Team casts and buffed death

In `raide.err` the observer selected learned skills, placed the logical
cursor and called the normal right-click handler at 1366×768. This used
the renderer picker and HUD routing without sending global mouse input.
PlayDelta was at [51,69] and PlayEpsilon at [47,69].

| Input | Caster input | Caster 1105 | Target 1105 | Result |
| --- | ---: | ---: | ---: | --- |
| Cure 1005 at [794,350] | 9636 | 9794 | 11857 | Actor 4983959, power 20, HP 5 → 25 |
| Invisibility 1075 at [1343,214] | 14232 | 14282 | 16346 | Portrait 4983959, flags 0x400000 |
| Stigma 1095 at [1343,214] | 18218 | 18404 | 20409 | Same portrait, flags 0x400200 |

After team dismissal, both views saw two hits of 20. The first cleared
Invisibility and left Stigma with 5 HP. The second produced kind 14
at 24900 on e and 26976 on d. The following are first sampled states.

| State | Victim d | Attacker e | Flags |
| --- | ---: | ---: | --- |
| Stigma only | 26226 | 24104 | 0x200 |
| Dead, no buffs | 27133 | 25038 | 0x20 |
| Ghost | 30173 | 28032 | 0x420 |
| Human again | 54069 | 52192 | 0 |

Revive Here was requested at 54028 on d. Its HP returned to 492.
The observer saw look 11003 → 980011003 → 11003. Compare zero-based
frames d6/17/24/34 and e8/14/23/32 in the sorted raid captures. Both
show the red foot effect, falling body, translucent ghost and restored
human without the effect. SQL confirmed HP 492 and caster MP 90.
This was player combat. No boss was substituted for the player.

The socket-free `--check-world-ui` replay with
`private-validation/protocol/native-actors-town-01.json` passed. It
checks portrait acceptance for 1075 and 1095, exclusion for Cure,
Thunder and the self-only control, captured presses, a covering panel
and recovery. The hotbar check drags the selected Thunder icon to the
floor and requires no command, no selection and no pointer capture.
The copied fixture isolates its two potion stacks from existing potions
of the same type. A secondary level-one Redux snapshot passed those
checks but stopped later at the Mall quantity dialog.

#### Scored XP and stalls

PlayEpsilon had a disposable first-place score of 1262 and attribute
22 = 3. In `raide.err` the 1025 request at 296916 was followed by
1105 and flag 0x40000 at 297045. Kind 14 for Pheasant 415147 at
299265 carried 65537. Both views saw that result. The active count
became one and transferred to normal on clear at 321341. No new
rank announcement was established by this one-kill run.

Compare original `origko21early/frame-244352-50.png` at 1024×768 with
`raide-frames/2608594658.jpg` at 1366×768. Both show overhead red
digits centered approximately 28 px right and 151 px above the screen
center and a separate lower-right counter over the fire strip. The
original frame shows 00, the later Rust sample 01. These samples support
the placement comparison at normal zoom. They have different kill counts
and independent clocks.

In `raidc.err` Cyclone was active from 295796 to 316162. The render
thread slept 1150 ms starting at 301474. Two attack events appeared
in the same later frame at 303414, aged 1506 and 727 ms. Subtracting
the ages gives starts 301908 and 302687, 779 ms apart. The next start
was 303557. The worker continued during the render stall. These are
client attack starts, distinct from server auto-attack results.
The first fixture's SQL sword was absent from the next login's item
list and only unarmed proficiency advanced. It cannot verify Phoenix.

**Server-issued sword retry.** For the repeat, the logged-out disposable
PlayGamma was restaged at [47,64] with 5000 silver. Buy sword 420013
through NPC 423 and equip in slot 4. The earlier manually inserted 420003
row remained in SQL but never appeared in the admitted inventory. Do not
use that row as evidence of a second equipped item.

In `retryc.err` the observer selected FastBlade 1045 at 9504 and checked
the selection at 11504. It had already cleared. The observer did not
find an active drag. No 1045 cast start, interaction or spell result
followed. Only the separate Thunder UI replay proves explicit drag
cancellation. Repeat with an eligible learned ground skill and verify
that selection remains active until the pointer crosses the drag threshold.

Cyclone was first sampled active at 295730 and clear at 315796. The
attack against WaterLord 415146 started at 298275. Both observers saw
Phoenix 5030 results, including two at 298406 and 298603 on c before
the next attack start at 299086. The attacker observed 12 Phoenix
results during Cyclone. The 1150 ms render stall began at 300980.
The surrounding attack starts were 300742, 301571 and 302409 (829 and
838 ms apart). Review sorted retryc frames 8–11 and 13–17 for the
swing, effects and recovery. The sampled frames and event starts show
no extra write for the pair of procs. The clip-boundary regression
checks pose continuity between sampled frames. One further Phoenix
result arrived at 319030. After logout the next login and SQL both
showed Phoenix EXP 13 and level 12 Sword EXP 16.

**Interruption.** In `retrye.err`, 1025 was active at 297197. Kind 14
on 420607 at 299179 carried 65537. The observer exited at 303562 with
flag 0x40000 and one XP kill. The fresh login in `read4.log` showed
flags 0, no active clock, both counts zero, attribute 22 still 3.
SQL retained the prior score of 1262. This tests a session exit while
active. No score change or new rank message was observed.

#### Paired Windows sessions on bowpair22

These historical observations predate the normal and Scatter arrow correction.

On December 22 two instrumented Windows GNU debug clients from the
8fec1c5 working tree joined a fresh SQL-first Docker lab on map 1038.
The frozen manifest matched 7,780 files (de4f88225d9a) and preparation
verified 1,173 server files. The backend used the isolated punishment-off
profile. Private traces are under `private-validation/server-lab/bowpair22`.
Suffix a is PlayAlpha at [47,64], b is PlayBeta at [51,64], the target
and second observer. Each probe sampled presentation state at redraw,
with audio output closed. Frame ages below are relative to each client's
own event clock. They do not measure rendered pixels or sound onset.

In `one` the archer bought and equipped 500003 and 1050001. Both skills
were learned. The first RapidFire request failed the local stamina check.
The server definitions require 100 stamina and three arrows for 8000/2
and zero stamina and two arrows for 8001/0.

| Request | Attacker and target observations | Target HP |
|---|---|---|
| Scatter at 20518 ms on a | Both saw kind 21 and one 1105 row for 10. Neither had a digit at age 83 ms. First sampled digit at 106 ms on a and 102 ms on b. Both queued one spell cue. | 20000 → 19990 |
| Normal attack at 25505 ms on a | Both saw six kind-25 values in order, 0, 19, 20, 20, 19, 19. The target logged six remote bow01.wav submissions including the miss. | 19990 → 19893 |
| Scatter at 32511 ms on a | Both saw another 1105 row for 10 and one spell cue each. | 19893 → 19883 |

The next sign-in confirmed 19883. This is single-target Scatter coverage.
The two-row timing check remains synthetic. The normal arrow probe sampled
results and audio dispatch, leaving flight, contact and digit onset open.

Subsequent probes waited for reported stamina 100 before casting RapidFire.
Each run started with a fresh login. The probes sampled the arrow positions
and number queue separately from the final draw.

* **Delayed redraw** (`late`). Both received one 1105 row for 41. HP fell
  from 19883 to 19842. The attacker sampled four flights and first saw
  digits 10, 10, 10 and 11 at ages 1178, 1330, 1487 and 1632 ms. The
  target paused its redraw thread for 500 ms starting at age 858 ms.
  Its first post-pause number sample already held two tens aged 186 and
  36 ms. That trace line carries the pre-pause timestamp. The third and
  fourth digits first appeared at ages 1482 and 1641 ms. Only the first
  flight was sampled on the stalled side. The target logged one remote
  bow01.wav submission. Both sides queued zero generic spell sounds.
* **Target exit** (`leave`). Both received 40. The target exited at age
  878 ms with HP 19842 → 19802. The attacker first reported the target
  absent at age 1167 ms, between the second and third scheduled impacts.
  The last arrow still had positions at attacker times 64576 and 64615 ms
  after removal at 64501 ms. The number queue retained four tens at age
  1690 ms. This does not establish that digits were drawn without a target.
  The next login confirmed 19802. A fresh login cannot test ID reuse in
  a still-active scene.
* **Caster disengagement** (`stop`). PlayAlpha called `stop_player` at
  result age 868 ms. Both clients still sampled all four tens at ages
  1638 and 1630 ms respectively. HP fell once from 19802 to 19762.
  This covers disengagement after acceptance. It leaves cancellation
  before the server result untested.

Both lab containers were stopped after the probes exited. Prepare a new
fixture for repeats. The private startup script imports the disposable
character rows on launch and is unsuitable for a persistent restart.

### RapidFire and area spell verification (December 22)

Docker REA against the frozen Conquer.exe (SHA-256 prefix `97ccc3276d46`)
confirms that 0x4e6e34 sends action 800 through 0x4a234f and 0x4a23c8.
The latter writes 0x62 (98) at +0x20 and the fourth argument at +0x48.
0x491e6e dispatches 0x4a251b, which waits 800 ms plus 150 ms per zero-based
arrow index, launches on a subsequent update and resets the clock at +0x1c.
0x4a274f calls 0x491a08 with speed 1600 px/s and zero acceleration.
On arrival 0x4d47b6 receives 300 ms and spread 30. Ordinary spells retain
100 ms and spread 10. No playback 99 trigger was verified here.

The rewrite uses the projected endpoints below. Native frame rounding
remains unverified.

#### Arrow origin at creation

Docker REA 7.2.0 on the verified Conquer.exe shows 0x4a23c8 reading
both role tiles through virtual slot +0x14 and projecting them with
0x481226. For a projected tile difference (x,y), let d be the integer
part of its length, at least one. The target is (x,y−60) relative to
the source tile. The arrow starts at (trunc(25x/d), trunc(25(y−60)/d)
−60−h), where h is the caster's current height from 0x4a500d. Only
the caster contributes lift. The delay at +0x48 is used later by
0x4a251b. The launch coordinates are already stored at +0xc/+0x10.

Rust snapshots caster lift alongside equipment when processing the
shot, before the windup. The arrow mesh and trail share the corrected
heading and converge on the same attachment. For (47,64) to (51,64) with 100 px
of lift, the initial offset is (22,−160) and the endpoint is (128,4).
Regression coverage includes negative offsets, a vertical trajectory
and a Rapid Fire caster landing before the first arrow leaves.

#### Flight distance and damage timing, December 26

Docker REA 7.2.0 on Conquer.exe (SHA-256 prefix `97ccc3276d46`)
and the instructions before the call at 0x4a274f show the stored
+0xc/+0x10 and +0x14/+0x18 endpoints passed to 0x491a08. Its helper
0x4919d4 takes the square root of the sum of squared differences and
converts to an integer. This corrects the previous tile distance minus
25 approximation. The same tiles can yield different arrival times.
For a horizontal 320 px shot the ground path is 295 whole pixels.
With 100 px of lift it is 312, extending flight by 10.625 ms at
1600 px/s. A shot towards a higher screen position can instead be
shorter. RapidFire uses the cast-time lift for the mesh, attachment,
reaction, target effect and digit schedule even after landing. Normal
shots and Scatter use the same endpoint calculation per target.
The native 800 ms gate, 150 ms staggering and server result handling
are unchanged. The software mixer and paired gameplay samples below
predate this correction.

#### Bow skill traces (December 22)

On run97, before correcting the origin, both Windows clients recorded
action 520 and three Scatter paths while PlayAlpha was flying at
(47,64). The two 1105 results for 8001/0 each listed WaterLord 415145
for 1, PlayBeta 4983957 for 11 and WaterLord 415146 for 1. PlayBeta's
HP went from 20000 to 19989 and 19978. Regular Fly 8003/0 consumed
100 stamina. Two Rapid Fire attempts at zero stamina failed the local
resource check. After landing and sitting to recover, 8000/2 returned
44 for PlayBeta, lowering HP to 19934. The clients sampled four
release delays of 800, 950, 1100 and 1250 ms. Private traces are in
`ui-review/fps92/{attacker,observer}97.err`. These record render inputs
and server results, not screen pixels.

After the origin change, run98c used XP Fly 8002/0 on the original
server. The archer waited for XP-ready, equipped 500009 and 1050001
and selected PK mode 0. XP Fly left stamina at 100. Both Windows
clients sampled action 520 at height 100 for both skills. Scatter
returned three rows for 1, 11 and 1 on the same identities as run97.
At ages 804, 809 and 812 ms the archer sampled the three paths near
(32,−162), (28,−151) and (0,−133) relative to the projected source.
Rapid Fire at second 303 consumed 100 stamina and returned 43 for
PlayBeta. Target HP went from 20000 to 19989 and then 19946.

Private traces `ui-review/fps92/{attacker,observer}98c.err` record
SPELL 8000 followed by ARROW samples at all four delay values on
both clients (24 and 23 samples respectively). For each offset (x,y),
the expected line is y = −160 + (x−22) × 164/106. The last samples
were near (116,−15) before impact. Earlier run98 lacked ammunition
and run98b missed the PK-mode change. Neither returned the Rapid Fire
damage row. A successful request alone does not establish a hit.
Each arrow keeps a deterministic horizontal offset throughout its lifetime.

For each arrow 0x4e6e34 passes the caster's +0x70 value to 0x4a234f.
At launch 0x4a251b queries RoleData slot +0x38 using the saved value
and caster +0x6c. It passes the result's +4 object ID to 0x4a2d25,
gets heading from 0x491a82 and updates screen positions through 0x4a2bb2.
All 117 supplied `ini/3DFlyingObj.ini` entries use SimpleObjID 10001,
including the fallback `999999.1050001` with FlyingSound `bow`.
`3DSimpleObj.ini` maps this to part 952350000 and texture 50000.
`3dobj.ini` and `3dtexture.ini` resolve `c3/mesh/952350000.c3` and
`c3/texture/50000.dds`. The asset worker prepares this common model
during windup. Its Line01 mesh points along negative Y after the embedded
motion is applied. The renderer compensates for isometric projection
when orienting it and uses a nominal 33 ms motion interval.
The equipment lookup and the limits of the sound evidence are described below.

In the isolated mesh22 run, the Windows observer recorded the model loaded
in all four level-2 flight windows. A captured frame at 11,979 ms shows the
third arrow between PlayAlpha and the target. The 1105 event arrived at
approximately 10,848 ms and the server reduced HP from 8096 to 8089.
The supplied-mesh regression samples the projected tip and shaft after
the embedded motion, including its 180-degree turn at frame zero.

#### Original ArcherTest recording, December 26

The owner's 15:23:10 recording runs 541.27 seconds at 30 fps. Times
below are relative to the clip. The bow swap changes both quality and
required level, so the separate contributions come from the original
item table and 3DFlyingObj.ini.

| Time | Original client observation |
| --- | --- |
| 0:02.87 | Equipped Super AncientBow (+5), required level 110 |
| 0:45.47 and 2:23 | Lightning strikes and fire bursts on grouped targets |
| 1:14.10–1:14.17 | A shaft travels down-left, followed by a bright tip near the Birdman. A purple attachment is particularly clear at 1:14.80. |
| 3:46.60–3:47.57 | Repeated 688 digits overlap a radial burst. LuckyArrow gives way to CruelArrow by 3:47. The rays cannot be counted as RapidFire projectiles. |
| 5:20–5:24 and 7:46 | Intensify charge bar and purple effect |
| 8:31.57 | Purple trails on the Super bow's outgoing arrows |
| 8:39.00–8:39.50 | Unique HornBow, required level 45, in the bag and then equipped |
| 8:40.60–8:40.73 | Two simultaneous plain shafts diverge toward separate targets |

The upper-left moving pale green bolts in the earlier 5:40 sequence
travel toward the player. Keep incoming Birdman attacks out of the
outgoing trail comparison. The recording has audio. A waveform check
against bow01.wav found candidate starts at 73.281 and 73.991 seconds
(normalized correlations 0.60 and 0.58 after linear resampling to
24 kHz mono). These are approximate alignments in mixed audio.

The December 26 offline frame strip starts at 73.900 s. Counting from
zero, frame 6 shows the outgoing shaft below and left of the rider and
frames 7–8 show it continuing toward the lower left. That puts first
visibility near 74.100 s, about 109 ms after the second audio candidate.
The 30 fps sampling and overlapping shots prevent assigning a precise
audio offset. Keep this separate from the action-to-release delay.

For a speed check, seek to 74.100 s, keep three consecutive frames
at 30 fps, and crop 340×270 at (270,300) without scaling. The same
down-left tip is near (166,173), (144,211) and (114,268). The net
displacement is about 108 px in two frame intervals. The regression
`diagonal_arrow_travel_matches_two_original_frame_intervals` checks
the rendered shaft and attachment together on a representative
down-left trajectory. The predicted distance is about 107 px.
The 4 px tolerance allows for manual tip placement and the bright
flare in the last frame. The recording does not identify the exact
target tile or the instant the server awarded damage.

The isolated 5065 test used the native shop, equip, attack and cast
requests with three disposable players on map 1038. GPU captures and
the 24 kHz mono mixer output are under private-validation/bowreview.
With 500209 and 1050001, two bow01.wav matches at 41.836 and 42.506 s
(0.98 and 0.91) are 670 ms apart versus 710 ms in the recording.
The first shaft was sampled at age 803 ms and remained visible at
950 ms over eight tiles. A second 1022 had already arrived by launch.
Consecutive hits can overlap. Different targets, network conditions
and the test's software mixer preclude measuring device latency here.

Level 4 RapidFire returned one 1105 for 368 damage. Six releases were
scheduled from 800 to 1550 ms, with one bow01.wav match near 95.656 s.
For level 5 Scatter with SpeedArrow 1050002, both 500077 and 500209
received two targets. The first produced bare shafts, the second two
arrow500209 attachments. Both scheduled hitstar on arrival. An online
follow-up showed an empty free hand at idle, an arrow during the attack
and the orange hitstar at the target. These are separate test scenes,
so the comparison does not establish frame-perfect synchronization.

For LuckyArrow, IronArrow and SpeedArrow (1050000–2), all 33 Super bow
types have explicit rows. They share 23 distinct trails. For example,
500209 uses arrow500209 and 500229–500269 share arrow500229 for
levels 120–124. Unique HornBow 500077 falls back to no attachment.
SpeedArrow keeps hitstar on impact with either bow. The +5 enhancement
is separate from the item type used for this lookup.

| Ammunition IDs | Trail | Impact |
| --- | --- | --- |
| 1050020–23 | arrow-l1 | levin-9 |
| 1050030–33 | arrow-f1 | body |
| 1050040–43 | arrow-p1 | hit-p |
| 1050050–52 | arrow-i1 | body-9 |

These 15 profiles use wildcard bow 999999. The asset regression checks
all 117 profiles and the non-Super fallbacks. RapidFire 8000 levels
0–5 launch 2–7 arrows respectively. The flight regression checks one
mesh and one attachment per scheduled release and conservation of the
first target's damage. This is the 0x4e6e34 split described above.
The recording alone does not establish every level or ammunition ID.

#### RapidFire attachments and audio

Docker REA 7.2.0 on GameData.dll (SHA-256
`f9201b407c2b278b4210d2323418e00be058df9ad0f524424814bdccfb09d4d2`)
identified RoleDataQuery at 0x10001000 and the +0x38 entry of the table
at 0x100120e0. The parser at 0x1000526a reads SimpleObjID, EffectIndex,
FlyingSound, HitSound and TargetEffect at +4, +8, +72, +136 and +200.
The query at 0x10005084 tries bow.ammunition, 999999.ammunition and
bow.999999 in order. For missing equipment the rewrite keeps the plain
mesh and the existing MagicType impact fallback. This avoids picking
an unrelated table entry when the actor is unavailable.

Conquer.exe 0x4a251b copies +8 and +200. It creates the simple object
through 0x4a2d25 and 0x4a2cf3, attaches the non-NULL EffectIndex through
0x4a2bed (object slot +0x40) and submits TargetEffect on arrival. The
rewrite snapshots the visible equipment at first processing of the
event. Native code saves the ammunition when creating the arrow and
queries the caster's bow at launch. Swapping equipment mid-volley may
therefore differ. No server inventory or damage changes are involved.
For 500239.1050001 the trail is `arrow500229` with no impact effect.
For 500329.1050002 the trail is `arrow500329` with `hitstar` on impact.
All 27 distinct non-NULL attachments loaded from the supplied assets.

In the isolated lab PlayAlpha purchased bow 500009 from
merchant 423 (temporary shop listing) and arrows 1050001 from merchant
5, then equipped both through the server. Directly staging inventory rows
had yielded an empty bag and was excluded. The level-2 cast returned
7 damage, reducing HP from 8096 to 8089. The observer recorded matching
loaded arrow and `arrow500009` positions across all four flight windows
and no `hitstar` for this ammunition. The 11,203 ms capture shows the red
attachment. This checks the rewrite against the original server. The
original client's exact trail orientation and timing remain unmeasured.

102 profiles list FlyingSound `bow`, 15 specify NULL and all 117 have
NULL HitSound. The supplied `sound/bow.wav` exists. None of the traced
playback-98 calls established a read of +72 or +136 for audio, and
ActionSound.ini has no action 620 entry. All six RapidFire levels have
an empty +856 and `sound/bow2.wav` at MagicType +1184. Playback 98
bypasses that ordinary spell path.

#### RapidFire draw scale and swing sound

Docker REA 7.2.0, hashes rechecked for Conquer.exe and GameData.dll above,
Role3D.dll `439322c2c2fce198a87917aa4db5b8d0ea81ec791a03adabf8b69ca0c9d69db6`
and RoleView.dll `bc675ae6f15b2723063a15f8c924e806a7426211081c11094516f5942cec3fc9`.
The MsgServer 1105 result and first-target damage split are unchanged.

Conquer 0x4a251b passes 1 to 0x4a2d25. At 0x4a2cf3 this becomes
the +0x2c flag. Draw method 0x4a2c03 selects 0x3f266666 (0.65) for
that flag, passes the heading to slot +0x1c and advances the frame via
slot +0x38 using elapsed milliseconds divided by 33. The imported
Role3D Simple3DObjCreate (0x10006240) creates the object whose methods
0x100055a0 and 0x100055c0 store rotation and uniform scale. 0x10005600
scales then rotates the model. Slot +0x40 (0x10006070) attaches the
effect to the same object. The rewrite scales the arrow mesh and attached
effect together without scaling screen travel or the impact effect.

0x4e6e34 posts 620 via 0x4d755b. Command 7 follows 0x4a4082 to
0x4d59d1, where 0x4b4b5f includes 620 in the attack cycle. After
10,000 ms without a swing (0x4b4b46) the effective action at +0xd4
is 401. In a chain the original advances 401 through 404. The ground
action update 0x4a39f2 passes +0xd4 and a visibility check to the role
view at +0x3ec, slot +8. RoleView 0x10002289 uses RoleData slot +0x14
when sound is enabled and the action is not idle. GameData 0x10001f42
loads ActionSound.ini. 0x100020c3 tries body.weapon.action followed by
body.999.action. All four player bodies have 500.401 mapped to
`sound/bow01.wav`. The rewrite uses the existing isolated swing path
once per received cast, with no per-arrow MagicType hit sounds. Full
combo progression, airborne remapping, and exact native audio timing
remain outside this check.

The cast22 Windows observer logged one remote submission of
`sound/bow01.wav` at gain 0.63158 with zero queued spell cues for a
level-2 RapidFire from [47, 64] to [51, 64]. All four flight windows
had matching mesh and trail coordinates with the attachment at 0.65.
The server reported 7 damage and HP fell from 8096 to 8089. The observer
kept its audio device closed. A separate regression decoded the clip.
The initial admission without a damage result was excluded.

In an isolated Windows client session against MsgServer.exe (`38c676e1db7e`,
0x48cf2e dispatch to 0x48d10f for sort 1 and 0x48f3a3 for sort 5),
two Fire Circle casts (1120) each returned three 1105 results. Both WaterLords
took 1 and the player took 7 each time. The observer showed all three values,
HP fell from 8096 to 8082 and caster mana fell from 2000 to 1700.
The server omitted Rocket83 from the learned list, so this run did not
verify shake or dimming. A level 2 RapidFire (8000) at full stamina returned
one target with 7 damage and reduced HP to 8075. The client splits that
single result for display only. These runs used the rewritten client.

On a repeat, 1105 words +8/+10 decoded as [3219, 76] for a caster at
[47, 64] and target at [51, 64]. Using those words as the destination
produced a spurious 71 s flight. For 8000 the entity event now snapshots
the first target's tile at receipt, preserving the original raw bytes.
An unknown target falls back to the source tile for zero travel time.
With the correction, a fresh Windows session at the same tiles received
7 damage and HP changed from 8096 to 8089. The observer scheduled the
first impact at 0.874 s, then numbers 1, 1, 1 and 4 at 1.174, 1.324,
1.474 and 1.624 s. The captured frames show the staggered yellow digits,
partly overlapping the name and health bar. Frame-by-frame timing
comparison with Conquer.exe remains open.

The isolated server had level-zero sort-5 definitions for all three
Rocket skills but no monster assigned those spell IDs. In a temporary
database a Bandit at [55, 64] was configured to cast 10183. The unmodified
server sent 1105 with one point of damage to the player at [51, 64].
The Windows observer recorded the initial [8, 0] camera displacement,
a [0, -8] sample, shade 34 during and after shake, then [0, 0] and
shade 255 by 6.43 s. This verifies a configured encounter only.

## Knockback death flights (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified) plus byte-level scans of the
executable; raw output in ignored `private-validation/rea/`.

| Address | Finding |
| --- | --- |
| Client 0x4be685, kind 14 branch | For a creature victim (id < 1000000) the severity is `lastDamage * 100 / maxLife` (max life divided by 1 when zero): < 30 -> 1; 30..69 -> 2 with a 30% chance (`rand(100) < 30`) else 1; 70..99 -> 2 with a 50% chance else 1; 100..199 -> 2; 200..399 -> 3; >= 400 -> 4. The packet value word equal to 2 forces 2. The type is forced to 1 unless the victim id is 400001..499999, and when bit 0 of the monster record's +0x18 field is set. The type goes to command 27 (role+0x14c) with the 0x4b53fc direction (role+0x150) and the victim's facing (role+0x138). Only types 1..4 are produced here: types 5 and 7 (0x4d6a74) and 6 (0x4d69f0) are never built by a kill packet. |
| Client 0x4be685, hit branch | The last damaging hit on a non-hero victim stores its packet value in role+0xdac (the only stores are 0x4b56f7 and 0x4bef53); a kill's severity uses that value, not the killing blow. |
| Client 0x4ea441 (1014 spawn) | For creatures sets the maximum life through the role virtual at +0x94 (0x4b768e, field role+0x888, read back by the +0x90 virtual 0x4abd39) from the Monster.dat record at +0x10: the rewrite already reads `MaxLife` from the matching section. The unmatched (translated) names keep an unknown maximum, so those victims use the plain fall. |
| Client 0x4d687a / 0x4d6b4e | Type 2/3/4 calls the flight handler with 4/6/8 cells. Direction 1 selects clip 340 and heading (facing + 4) % 8, 2 -> 346 along the facing, 3 -> 342 at (facing + 2) % 8, 4 -> 344 at (facing + 6) % 8. The handler walks up to the limit one cell at a time and stops before the first cell that fails 0x4b48a6 (outside the map, or the cell's access word equals 1: 0x482297 returns 1 for a missing cell). Clip 340 becomes 370 when the stop counter is at most half the limit. After the flight clip the landed clip is 341/343/345/347/371. Heading tables at 0x53636c/0x53638c are the same eight steps as `DIRECTIONS`. |
| Data | Clips 340 and 330-337 exist for 664 body keys, 342/344/346/370 for 220. The 90 `ActResCtrl=1` creatures in Monster.dat are bats. |

Implemented: `Action::FlightAir/FlightLanded(Flight)` (ten new clips with the usual
fallback to 330/331), the native `death_type` rules, `plan_flight`, the per-victim last
damage, `Character::plain_death`, and a pose that slides the body from its tile to the
landing tile over the flight clip, then holds the landed clip. The native passability
(`access != 1`) is passed in from the loaded map. All results are fixed when the kill is
received. Tests: `severity_follows_the_native_thresholds_and_exclusions`,
`flights_travel_along_the_native_heading_and_stop_before_walls`,
`a_thrown_body_slides_over_the_flight_clip_and_then_stays`,
`the_last_damaging_hit_on_a_creature_is_remembered_in_order`. The asset check loads all ten
flight clips with authored durations.

Hypotheses and gaps: that the +0x18 flag is Monster.dat `ActResCtrl` bit 0 (the loader's key
names are not strings in the executable; correlated only by the bats being the 90 flagged
creatures); the deterministic substitute for `rand(100)`; the kill delay
(resolved under "Kill delay" below);
spell kills (they do not update the stored last damage in the native code either, so they
use the previous melee hit or 0); kind-25 shots do not update it in this implementation
(not located in the native kind-25 path); hero deaths stay type 1.

### Pheasant knockback comparison

🟢 **PASSED** — The two [server-backed captures](#two-client-corpse-fade-and-respawn)
show 80 damage each. The asset loader resolves Pheasant to 33 maximum HP,
scale 0.6 and no plain-death override. An 80-point hit gives 242% after
integer division. For a frontal hit without a packet override, this selects
type 3 and a six-tile backward flight. Docker REA 7.2.0 confirmed the
dispatcher at 0x4a4082, death handlers 0x4d687a and 0x4d6b4e, relative
direction at 0x4b53fc and cell check at 0x4b48a6 on the frozen client.
The original map 1038 file `map/map/faction.DMap` has access word zero
and height zero along both six-tile paths.

| Attacker | Victim | Predicted landing | Projected anchor in attacker's 1024×768 frame |
| --- | --- | --- | --- |
| (75,70) | (74,70) | (68,70) | (288,272) |
| (73,75) | (74,76) | (80,82) | (512,608) |

The bodies in `d/astill.png` and `c/bstill.png` agree with these projections.
Chat partly covers the second body. Coordinates are inferred from the
static rules and the captured views. The authoritative position remains
the victim's tile.

For the unarmed body-3 swing, `ActionDelay.ini` section 13000401 gives
300 ms. The `3DMotion.ini` entries 0104000340 and 0104000341 map to
`c3/monster/104N/340.c3` and `341.c3`. The rewrite loads 41 frames at
33 ms for each. With local assets, the regression
`pheasant_knockback_matches_recorded_landings` exercises hit and
death events, samples flight at 1,652 ms and landed pose at 1,654 ms,
and checks the held position at 5 seconds. Both paths use the original map
and a neutral death value. A separate plan on that map starts at (45,64)
and stops at (43,64) before blocked (42,64), selecting short action 370.

### Eight-tile knockback and wall collision

🟢 **PASSED** — Two Windows GPU sessions against the isolated flight21
server on map 1038 used a disposable unarmed level 130 attacker and
passive Pheasants. Each 1022 kind 2 reported 19,800 damage against
33 HP. Kind 14 carried value 1. Both hits therefore selected type 4.
The observer recorded the displayed pose separately from the actor's
server tile at 1366×768.

| Capture | Actor | Attacker | Victim and facing | Animation | Rendered landing | Travel |
| --- | ---: | --- | --- | --- | --- | ---: |
| flight01 | 415119 | (75,70) | (74,70), 7 | Back 340 → 341 | (66,62) | 8 tiles |
| flight02 | 415120 | (46,64) | (45,64), 3 | Forward 346 → 347 | (43,62) | 2 tiles |

The second path stops before blocked (42,61). The short clip 370
only substitutes for a backward flight. Both actors retained their
original server tiles through landing and fade. Server action 132
removed them 9.252 and 9.421 seconds after death, respectively.
The second session observed a new living Pheasant 418057 at (45,64).

The asset-backed regression above also covers both type 4 routes.
Private logs and window crops are under `private-validation/rea-bar21/`.
The first landing is at the upper edge of the crop, so its exact
coordinates come from the recorded render pose. These sessions verify
the Rust presentation against the server and the static 5065 rules.

### Knockback travel speed

Docker REA 7.2.0 on the frozen 5065 files traced Conquer.exe 0x4a3d20
(lookup at 0x4a3df1–0x4a3e07) to RoleView.dll property 30 at 0x100021ec
and GameData.dll 0x1000492e. GameData.dll 0x1000470f reads
`ini/ActionCtrl.ini`. For unarmed monsters the lookup tries the body motion
key then body 999 with the same clip. Pheasant 104 uses `0999000340`.
The generic entries for 340/342/344/346/370 pair time percentages
20/23/35/70/100 with movement percentages 2/15/40/90/100. Bodies
148/188/348/548/748 instead use 10/13/25/35/100 for time.

The client selects the first time anchor beyond the elapsed whole percent,
truncates anchor times to milliseconds, rounds local progress to the nearest
percent and truncates the interpolated movement percentage. At 677 ms of
the 1,353 ms clip this yields 61% travel. The pose clock advances independently.
The rewrite falls back to linear travel for missing or invalid controls.
This affects only presentation after the 1022 kind 14 death.

### Knockback pixel offsets

Docker REA 7.2.0 on Conquer.exe (`97ccc327`) shows the offsets at
0x4a3edc–0x4a3f08 multiplied by the integer movement percent and 0.01
(0x5358b8). Without a curve, 0x4a3f1e–0x4a3f66 uses elapsed milliseconds
divided by clip duration. Both paths convert each signed screen displacement
separately before adding the starting pixel. At 0x4ebd3e the two calls to
_ftol truncate the value and the value plus 0.5 (0x5351d8). The larger
integer wins. For example, at 40% a displacement of +192 becomes +77
and −192 becomes −76. Completed controlled travel copies the destination
at 0x4a3f0a.

Rust now projects the tile delta, converts signed pixel offsets and maps
them back to fractional tiles shared by the model and shadow. The test
`pheasant_knockback_matches_recorded_landings` checks four paths at
2%, 15%, 40%, 61% and 90%, plus the delay and landed positions. These
are calculated samples from the native algorithm. The timings of the
individual original video frames are independent.

### Original Windows host observation, December 21

The original 5065 client observed a disposable Rust attacker and a Pheasant
on the isolated original server. The attacker used a private test build.
Only the original client's window was recorded. Frame numbers and start/end
times in milliseconds are in ignored `private-validation/server-lab/host49/`.

* In `wall53hit`, the attacker stood at (46,64) and the Pheasant at (45,64).
  Frame 31 (1,824–1,860 ms) shows the first visible 80. The level-up effect
  partly obscures the flight. Frames 46 (2,729–2,770 ms) and 50 onward show
  the body resting beside the wall. With the observer at (51,65), the projected
  anchor for (43,64) is (288,240) in the 1024×768 window, consistent with
  the visible body. The region saved for this run starts at (160,100).
  The anchor is inferred from the terrain and camera, not a server position.
* In `openhit52`, the attacker at (44,63) hit the same spawn location.
  Frame 46 shows 80 damage. By frame 62 the body has moved down the screen
  along the expected diagonal. Capture ended during flight. A later diagonal
  trial after leveling showed a fall in place and cannot establish the same
  flight timing.

The wall observation supports stopping before (42,64). The roughly 0.9 s
between visible damage and a resting pose includes rendering and effect timing.
It does not measure the exact clip duration, identify the action number or
verify every interpolation point.

### Full diagonal flights observed on the Windows host

Two further original-client recordings on December 21 captured the whole
flight on map 1038. The disposable unarmed attacker at (73,75) hit the
Pheasant at (74,76) for 80 each time. The observer at (69,80) saw the
flight clear of chat. In the 1024×768 window the predicted map anchors
are (800,400) and (800,592) for the spawn and the six-tile landing at
(80,82). The images show the bird moving straight down. The final pose
has a vertical discrepancy measured below. These are projected anchors inferred from the map,
not coordinates sent by the server for a moving corpse.

The ignored `private-validation/server-lab/host49/` directory holds the
`flight54` and `repeat54` PNG sequences and matching text files. Each row
gives the zero-based frame number and the start and end of the window
capture in milliseconds. The saved region starts at (642,226). To find
the resting pose, compare the 87×85 pixel region starting at (112,274)
within each crop against the same region in frame 80 of that run.
The first identical frame stayed identical through frame 130 in both runs.

| Run | First frame without the Pheasant name | First identical resting frame | Elapsed between capture starts |
| --- | --- | --- | --- |
| flight54 | 7 (368–387 ms) | 44 (1,885–1,902 ms) | 1,517 ms |
| repeat54 | 5 (297–326 ms) | 41 (1,924–1,946 ms) | 1,627 ms |

The previous frames still show the name and differ from the resting
pose at the respective boundaries. The name disappears before the damage
number becomes legible. Neither marker timestamps receipt of the death
packet. The observed intervals include sampling and rendering effects and
cannot isolate the 300 ms delay from the 1,353 ms clip. Keep the authored
timing in the regression. These observations establish the direction
and approximate duration. The exact landing tile remains unverified.

### Diagonal Pheasant frame comparison, December 22

The two original sequences agree on the late poses. Coordinates below are
inclusive pixel rows in the saved crop. Within x=90..197, y=256..397,
exclude pixels identical to frame 0 of the same run, then select R−B > 14
and G > B. This keeps the brown body and left wing clear of the gold pile
and the adjacent guard. The mask deliberately excludes the right wingtip.

| flight54 frame | repeat54 frame | First to last selected row |
| ---: | ---: | ---: |
| 35 | 34 | 268–328 |
| 38 | 36 | 277–349 |
| 39 | 37 | 279–351 |
| 40 | 38 | 280–352 |
| 42 | 39 | 281–354 |
| 44 | 41 | 285–357 |

Using the existing diagonal case in `pheasant_knockback_matches_recorded_landings`,
the Rust actor at 1,700 ms is in action 341, facing 3. The assumed crop
anchor is (158,366). Adding the projected body vertices gives x=103.5..212.4,
y=315.6..390.7. The midpoint of those vertical bounds is about 32 pixels
below the original color mask midpoint. Pixels and mesh bounds differ at
transparent edges. The agreement in height (73 visible rows versus a
75.1-pixel mesh span) alone cannot prove the cause of the offset.

REA 7.2.0 on the hash-checked Conquer.exe confirms the inclusive comparison
at 0x4d6c2a–0x4d6c2d. After the successful last test, 0x4d6c31 uses the
incremented counter minus one. 0x4d6c68 calls 0x481226, which projects
each (+1,+1) step as 32 pixels downward. The base faction.DMap and the
composed map both have access 0 through (80,82). Keep the six-cell rule.
The inverse at 0x4811ae subtracts the same map offsets (+0x44, +0x48).
Its two doubles at 0x534f60 and 0x534f68 are 1/64 and 1/32. It converts
Y/32 + X/64 and Y/32 − X/64 using 0x4ebd3e. At the exact projected
centers both inputs are integral, so round-tripping the assumed endpoints
cannot account for the lost row. This does not prove the role was centered.
The 1022 death result supplies no corpse landing tile. A synchronized capture
of the original role's position at impact, the observer camera and the
landing is needed to separate an origin difference from a travel difference.

#### Resolved: an NPC closes the sixth cell (December 25)

The difference is one cell, and the original's code and data explain it.
Conquer.exe `97ccc327…`.

- **Verified:** when an NPC enters view, `0x4c8f63` writes access 1 on the top
  layer of cells around it. Both NPC handlers (`0x4e0390` for packet 2030,
  `0x4e5fdb` for 1109) copy the NPC type into actor+`0x3cc`, which selects the
  shape: types 1–7, 10 and 29 close a 3x3 block; 9, 15, 16 and 21–23 their own
  cell; 14 (booth) five cells that turn with its facing (table `0x5360e8`);
  others none. The knockback walk (`0x4d6b4e`, check `0x4b48a6`) reads that word.
- **Verified:** map 1038 has `TheBeasts`, type 2, at (81,81) (`cq_dynanpc` 819 in
  the lab's baseline database). Its block includes (80,82), so a flight from
  (74,76) stops at (79,81), where both recordings show it.
- The client now closes the same cells for knockback flights
  (`npc::closes_cell`). `pheasant_knockback_matches_recorded_landings` checks
  flight54 with that NPC in place.
- **Not modelled:** other code reads the same access word, including movement
  (for example `0x4a62f0` and `0x4dfc69`, not traced further), so the original
  may also refuse steps next to NPCs; walking here is unchanged. Removing an NPC
  natively writes 0 over its cells even where the map had 1. Spawns with an
  identity of 100001–199999 close their own cell. The booth facing is taken
  from the lookface's last digit (assumed).

Raw output is in `private-validation/rea/2026-12-25-pheasant/`. The sections
below are the earlier measurements that led here.

#### Shadow measurement

The shadow also ends about one diagonal step above the predicted location.
Compare frame 0 with frame 80 of each run in x=142..174. For each row,
use frame 0 as background and frame 80 as foreground at the landing.
Reverse the frames at the spawn. Keep foreground pixels with |R−G| ≤ 7
and B ≥ G where background G > 60. Average max(0, 1 − foreground G /
background G) across the retained pixels and discard rows with fewer than
five samples. The following rounded values sample the shadow flanks clear
of the center of the mesh.

| Center row | Rows sampled (center ± 6) | flight54 | repeat54 |
| --- | --- | --- | --- |
| 174, spawn | 168, 180 | 18%, 13% | 25%, 12% |
| 334, five steps | 328, 340 | 18%, 18% | 18%, 18% |
| 366, six steps | 360, 372 | 0%, 0% | 0%, 0% |

The two faction.DMap files in the installation and prepared run02 client
have SHA-256 `8df017f9fe7d26e1a0d6d93d75e910638f6f0f7cbf9ad75a20f73c950ce8d355`.
REA 7.2.0 confirms 0x481390 indexes a bounded row-major array with
16-byte cells. 0x482297 calls 0x482200 to follow +8 links to the last
layer before reading access at +2. Neither the runtime layers nor the
impact coordinates are in the PNGs. A different wing pose alone would
not shift the shadow. Retain the native limit pending a synchronized
observation of the last collision check.

### Pheasant shadow during flight (December 22)

The shorter path is visible before the landing. Using the recorded
capture start times and the [authored travel curve](#knockback-travel-speed),
I fitted the flight start separately for each distance. I tried every
integer start time from 300 to 850 ms in each recording and minimized
mean absolute vertical error in pixels. These are estimates of the
animation start in the recording. They do not timestamp a packet.

| Run and frames | Five steps (160 px), start and error | Six steps (192 px), start and error |
| --- | --- | --- |
| flight54 20–43 | 502 ms, 3.75 px | 620 ms, 15.96 px |
| repeat54 19–40 | 534 ms, 3.86 px | 642 ms, 17.55 px |

To reproduce the samples, use frame 0 as the background and the
[shadow measurement](#shadow-measurement) color and darkening rules.
Use columns 141–152 and 164–175 to avoid the body center. Test center
rows 213–379 inclusive. For each, average darkening over all retained
pixels within nine rows either side, requiring at least 90 pixels.
Take the first maximum and subtract spawn row 174. The selected frames
all exceed 10% darkening and precede the first identical resting pose.
The mask is sensitive to overlap with the wings. Repeating the fit
through frame 33 only still favors five steps in both recordings
(5.43 vs 9.86 px and 4.40 vs 12.40 px).

The frozen Conquer.exe (`97ccc327`) uses two starting positions.
Docker REA 7.2.0 shows 0x4d6bd7–0x4d6bec copying screen position
+0xb4/+0xb8 to the interpolation origin +0xc4/+0xc8. The call at
0x4d6bf7 reads the tile for the collision loop. The four tables with
0x4a3d20 at slot +0x48 (0x535930, 0x535b88, 0x535c88, 0x536510)
all point slot +0x14 to 0x4abb1e. That function reads the same role's
+0x23c and +0x300 via 0x4cc66f. The attacker tile is not an argument.

`pheasant_knockback_matches_recorded_landings` now loads map 1038 with
the online scenery layers. With (80,82) open, the trajectory still
covers six cells. A separate test case denies only that last cell and
checks five intermediate offsets, the landing at (79,81) and the
unchanged server tile (74,76). This reproduces the displacement under
a hypothetical obstruction. The original role fields and the result
of 0x4b48a6 at impact remain unknown. No gameplay rule changed.

### Pheasant wing poses (December 22)

The bird in the two diagonal recordings matches the backward flight
at facing 3. The private `phase4-89/poses.rs` comparison used the
[shadow samples](#pheasant-shadow-during-flight-december-22) above plus
the first resting frame in each run, 48 images in total. For each
image it compared every integer pose of each flight track with the
heading held at 7, using the facing implied by 0x4d6b4e. The mean
of each image's best silhouette intersection over union was 0.828 for
backward, 0.522 for forward and 0.354 for either side (rounded).
The two first resting images scored 0.879 and 0.880 against the
first pose of 341. The final air poses also fit those images.

`ini/3dmotion.ini` maps 0104000340 and 0104000370 to the same
`c3/monster/104N/340.c3`. Both 0104000341 and 0104000371 use
`341.c3`. The short and normal backward clips tied exactly. A visual
comparison cannot determine the short-flight branch or transition time.

The comparison used the changed brown pixels (R−B > 14 and G > B)
from x=94…197 relative to frame 0 of each run. Ignore pixels with
x < 146 and y < 245 to exclude the gold. Center the software render
at x=158 and the estimated shadow row. Allow ±2 pixels horizontally
and ±12 vertically, comparing alpha ≥ 128 in a 150-row window starting
100 pixels above the shifted anchor.

The regression uses the unshifted shadow rows below. Measure the
leftmost selected column relative to 158, then average y relative to
the shadow over the first six selected columns of the bounding box.
Use the final shadow center of 334 for the resting frame.

| flight54 image | Shadow row | Rust clip and frame | Wing x | Mean y |
| ---: | ---: | --- | ---: | ---: |
| 31 | 307 | 340 frame 27 | −41 | 4.5 |
| 32 | 316 | 340 frame 28 | −41 | 18.6 |
| 35 | 316 | 340 frame 32 | −56 | 0.9 |
| 36 | 322 | 340 frame 33 | −55 | 14.5 |
| 38 | 326 | 340 frame 35 | −52 | 19.6 |
| 44 | 334 | 341 frame 0 | −53 | 19.9 |

`pheasant_knockback_matches_recorded_landings` samples elapsed time
after the 300 ms delay in 33 ms steps. It compares the outer six
pixels of projected mesh vertices with the wing measurements, allowing
3 px horizontally and 5 px vertically for the textured edge and
shadow estimate. This checks relative poses independently of travel.

## Intone effect (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified) plus a byte scan of the
executable for accesses at skill-object offset +0x1e0 (the record copy sits at +0xc, so
record+468 = object+0x1e0). Only two instructions in the whole binary touch it: 0x4c4b73
and 0x4c5306.

| Address | Finding |
| --- | --- |
| Client 0x4c48e8 (hero cast at a position) | After the validations (not already casting, equipment, MP at +0x38, stamina at +0x84, range at +0x50) it builds the 0x15 magic request (0x4be42e) and sends it (0x4be64f); then, if the hero's role-effect component (hero+0x84c) exists, calls its +0x10 method (the same "add effect, 1" used for `bless`, status and spell role effects) with the name at object+0x1e0, and starts the skill cooldown (0x4c4c2c with record+0x94 + record+0x40). |
| Client 0x4c4c9e (hero cast at a target) | The same sequence for a target (including the range check, the self/ground cases and the special-skill branches 0x41a/0x41b/0x44c/0x45b/2000): request sent, then the intone role effect, then the cooldown. |
| Playback handlers 0x4921e2/0x492b93 and the 1105 receiver 0x4e6e34 | Never read record+468; they play record+792 on the caster for every received spell. |

So the intone effect is presentation of the **local hero only**, fired when the request is
written and independent of the server's reply, success or failure; remote casters show
nothing until their 1105 arrives.

Implemented: `Event::CastStarted` is recorded by the worker when a kind-21 request is
written. The request is already stamped at that point, so `unstamp_cast` inverts the
rotation/xor/offset obfuscation (including the extra 0x6279 level mask that
`stamp_request` applies when the stored skill field falls in its list); `Scene::visuals`
then plays the record+468 role effect on the hero once, unconditionally on the spell's
playback type or flags. Tests: `a_written_cast_request_yields_its_skill_and_level_for_the_intone_cue`
and `the_intone_effect_plays_for_the_local_hero_when_the_cast_is_sent`.

Data: 284 records name one of 19 readable intone effects and all 19 map in `3DEffect.ini`.
Ten Snow records name `1-bomb4` ... `5-bomb1` with a full-width GBK dash; those sections
exist in `3DEffect.ini` neither with that spelling nor with an ASCII hyphen, so nothing
plays (the original's add-effect call would find nothing too; its failure handling was not
read).

Gaps: the meaning of the second argument (1) of the add-effect method is assumed to be the
same non-looping presentation as the other role effects; the intone is not removed when a
cast is later rejected by the server (the native code does not remove it either, as far
as the two functions show); sounds are separate (record+856/1184). No live or visual
comparison was made.

## XpBlock extra-seconds icons (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified) plus byte scans of the
executable. The hero is a global (0x56e0b0), so its fields are also addressed absolutely.

| Address | Finding |
| --- | --- |
| Client 0x4e7f2c, case 0x16 | In the 1017 attribute handler, attribute **22** for the hero stores its value in hero+0xe30 (the absolute store at 0x4e883e to 0x56eee0). That field is the "extra seconds" of the active XP status; its only other write is the constructor's 0 (0x4a56bd). |
| Client 0x4a9066 | On entering 0x40000 or 0x800000 the display start (+0xfe4) is set to now; the anchor (+0xfe0) is separate (see the kill extension). |
| Client 0x4a8a52 | Not in the ready state (0x10) with 0x40000 or 0x800000 active: `n = extra - (now - start) / 1000` (whole seconds). If `n >= 1` it draws `n` XpBlock images, rightmost first: the first at x = screenWidth - 150 + 35 n, then 35 px to the left each, y = screenHeight - 0x8c, art frame by the extra total (1, 2, 3 -> Common.Ani `XpBlock` Frame0 xpBlockG, Frame1 xpBlockB, Frame2 xpBlockR; any other total draws nothing); then the active indicator at the *full* position 0x4db4ab(..., 20000, y, 20000). With `n < 1` the indicator uses the real remaining time. |
| Client 0x4db4ab / 0x4db4ec | The active indicator is not a bar but the 3D effect `KOfire01` (3DEffect.ini, looping) placed at x = (screenWidth - 100) * elapsed / 20000 + 100, y = screenHeight - 0x55, so it travels left to right as time runs out (a kill extension moves it back). The ready prompt (0x4db40c) is the separate coloured bar. |

Implemented: `State` keeps `xp_active_since` (the activation time, fixed; the anchor still
moves on kills), `xp_timer::blocks` computes the native layout, `world_ui` loads the three
frames from Common.Ani and exposes them as a GPU layer. The renderer draws the
blocks before the KO counter at the original vertical position. The
headless world-UI check now also writes `synthetic-xp-blocks-*.png`. Tests:
`extra_time_blocks_count_down_from_the_right_and_pick_their_colour` and the extended
activation/kill clock tests.

The original's three frames are verified for totals 1..3. See the December 21
Superman runs above for the server rank thresholds. Block art is drawn at its
native size with its top-left at the computed point. The original draw anchor
has yet to be verified.

## Active-XP indicator `KOfire01` (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified); the decompilations of 0x4a8a52,
0x4db4ab and 0x4db4ec are recorded above. The indicator is the looping 3D effect
`KOfire01` (3DEffect.ini: EffectId0/TextureId0 4171, ASB 5 / ADB 2, LoopTime 999999,
FrameInterval 33, OffsetX 460, OffsetY -35), moved by 0x4db4ec with the engine's screen-to-world
round trip (0x48129c, 0x481b65) and shown at white (0xffffffff).

Implemented: `xp_timer::fire_remaining` (not ready, an active bit set; the full window while
extra-time seconds remain, even totals without block art; otherwise `20000 - time since the
kill-extended anchor`, parked at the native 50 ms floor), `xp_timer::fire_position`
(`x = (width - 100) * elapsed / 20000 + 100` in integer arithmetic, `y = height - 95`, the
bar's lifted slot), `Scene::set_xp_fire`/`Visual::xp_fire`, a renderer branch that anchors the
effect to that screen point and adds its authored `OffsetX/OffsetY` (new
`Catalog::offset`/`CoolEffect::offset`; other effects still ignore theirs), and a main-loop
input from the status snapshot (flags, attribute 22, the two clocks). The looping animation
clock persists while the indicator stays on. The kill extension from the XP section is now
visible: each hero kill moves the flame back toward the left. Tests:
`the_active_indicator_follows_the_native_window_and_blocks`,
`the_active_xp_indicator_is_a_screen_anchored_looping_effect_with_a_steady_clock`. The headless
actor check exports `xp-fire-{20000,10000,1000}.png` and the effect's sampled bounds.

Measured geometry: five meshes, 1.023 s loop, about 718 px wide (x -369..349, y -23..50
around its anchor); with the offset its left end sits roughly 90 px right of the moving
point and the strip runs off the right edge as the window shrinks.

Gaps: the section offsets are added by the original's effect engine (Role3D `0x10007420`,
[screen effects](#effects-placed-on-the-screen-december-25)); the screen-to-world-to-screen snap of
0x48129c/0x481b65 (which could quantise the position to tiles) was not reproduced.
The renderer submits the indicator after the HUD panels with scene zoom
applied to its vertices as described above.
The ranked Superman run above verified attribute 22 before activation.
There was no side-by-side comparison with the original client.

## Kill delay: `DieDelay` (December 12)

REA 7.1.0 on Conquer.exe `97ccc327...0a89` (hash verified); the death branch is the one
decompiled under "Knockback death flights". Raw output stays in ignored `private-validation/rea/`.

| Address | Finding |
| --- | --- |
| Client 0x4be685, kind 14 | For a victim below id 1000000 the death command is posted for `now + delay`, where `delay` is record+8 of the RoleData table (vtable +0x78) entry for the key 0x4b5351 builds, or 200 ms without a record. A player victim (id >= 1000000) gets the command at once. The same lookup supplies record+0 (`WoundDelay`) to the delayed hit reaction (command 9) and record+4 (`BlockDelay`) to the delayed miss pose (0x136), also 200 ms without a record. |
| Client 0x4b5351 | `key = ((u1 % 10 + (distance % 10 + relative * 10) * 10) * 1000 + weapon) * 1000 + action % 1000`. `u1` is role+0x40, set by 0x4a34a5 to `lookface % 1000` (so the body digit is `lookface % 10`); `distance` is 0x4b4826, the Chebyshev distance between attacker and victim cells; `relative` is `(0x4b47f4 direction + 8 - facing) % 8`; `weapon` is the role view's property 0x12 (in Role3D); `action` is the attacker's current action id (role+0xd4). |
| `assets/5065/ini/ActionDelay.ini` | 2712 sections named by that key, all with `WoundDelay=50`, `BlockDelay=50`, `DieDelay=300`. Body digit 1..4, relative direction 0 (attacker facing the victim, which the native attack command guarantees), distance 1..2 for every weapon code and 3 only for the long-reach classes 500, 510, 530, 540, 560, 561, 562 and 580; weapon codes are 0, the 19 single weapon classes 410..580 and about 90 two-weapon codes (6xx/7xx); actions 401, 402 and 403. |

So a creature's death waits 300 ms when the attacker is a body 1-4 character swinging 401-403
within reach of a known weapon code, and 200 ms otherwise.

Implemented: `sandbox_data::action_delay::Table` parses the table (bounded, validated) and builds
the native key; `Scene::die_delay` evaluates it when a kill is received (attacker lookface, right
and left hand, Chebyshev distance, and whether the attacker's latest action was a spell); the
result is stored in the kill's `Death` record and `pose` starts the fall after it. Kills of players
now fall at once (they were delayed 200 ms before). `audit-combat-assets` reports that the
supplied table parses (2712 records). Tests: `native_keys_are_built_from_body_distance_relative_weapon_and_action`,
`records_parse_by_key_and_missing_ones_stay_absent`, `malformed_or_oversized_tables_are_rejected`,
`creature_deaths_wait_for_the_attackers_die_delay_or_the_native_fallback`,
`a_spell_is_not_a_swing_and_player_victims_fall_at_once`.

Assumptions and gaps: the weapon code is the right-hand item class (`kind / 1000`), or any
two-weapon record when a weapon class is also held in the left hand (the pair code itself is not
decoded, because the role view that produces it is in Role3D.dll, which was not analysed);
the relative direction is taken as 0. The [swing cycle](#repeated-player-attacks-december-22)
uses 401 when history is missing and 200 ms for 404. Distance is computed
from the tiles known when the kill arrives; monsters use the same key from their lookface
digit, which most monsters will not match (200 ms); `WoundDelay` and `BlockDelay` are parsed but
the hit and miss reactions still play at once; no live or visual comparison was made.

## 3D effect translucency, `KOfire01` placement, kill counters and actor name colors (December 12)

REA 7.1.0 on frozen `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`), `C3_CORE_DLL.dll` (`16ea2e1027ffb989abec4786dbd0975e8a98cb80a0f51f56bdf4261d8ccbfbb5`), `Role3D.dll` (`439322c2c2fce198a87917aa4db5b8d0ea81ec791a03adabf8b69ca0c9d69db6`), `GraphicData.dll`, and `graphic.dll` (saved in ignored `private-validation/rea/`):

- **Semi-transparent 3D skill & status effects (`C3_CORE_DLL.dll 0x1000b450` `Phy_DrawNormal_CPU`, `0x1000a770`, `0x10014110` `Shape_Prepare`; `Role3D.dll 0x10007420`)**:
  `3DEffect.ini` leaves `ZBuffer=0` across effects and `C3_CORE_DLL` draws effects and particles with `ZWRITEENABLE=0` (`SetRenderState(0xe, 0)`) and alpha blending (`Key_ProcessAlpha`), never static vertex-alpha multiplication. Previously `renderer.rs` wrote Z on `Blend::Alpha` effects and placed role combat effects into separate cleared `depth_group` passes with `sort_depth = f32::INFINITY`. `Draw` now separates `depth_write: bool` (`true` only on solid actor/NPC body meshes with `part.effect.is_none()`, `false` on all 3D effects/particles/sprites/UI); role-attached effects share their target actor's `depth_group` and `sort_depth` so solid actor geometry writes Z before surrounding translucent effect layers (`Tornado`, `SuperSoldier`, `phoenix`, `flysword6`, `zf2-e001`, `zf2-e314`). `Blend` in `weapon_effects.rs` also covers `(9, 2|7)`, `(5, 9)`, and `(8, 4)`.
- **XP fire indicator `KOfire01`, `Progress42` reset & dual kill counters (`Conquer.exe 0x4a8a52`, `0x4a9066`, `0x4a8d31`, `0x4a8d8e`, `0x4a8e8c`, `0x4db4ab`, `0x4db4ec`, `0x4dc5a4`, `0x4b79b0`, `0x4e07ed`)**:
  Moved `KOfire01` from pre-HUD `draw_combat` to a separate draw after the HUD, now with scene zoom applied to the effect alone (`draw_xp_fire`, `depth_test: false`, `depth_write: false`, additive screen blend), and added dead-state (`flags & 0x20 != 0`) hiding to `xp_timer::fire_remaining`, `world_ui::xp_bar` (also gated on `flags & 0x84_0000 == 0`), and `xp_blocks`. Clearing XP-ready `0x10` (on activation or 20s `expire_xp`) resets `Progress42` attribute `28` to `0` (`0x4a9066` / `0x4a8d31`). `KOfire01` (`0x4db4ab`) represents the active Cyclone/Superman duration indicator distinct from the 20s green/yellow/red selection bar (`0x4db40c`). Wired Settings `[138-1087]` (`Action::Counter`) to toggle `preferences.counter`, separated persistent bottom-right `normal_ko_count` (`<n>Z` rendered from authored `c3/effect/CountB/CountB{0..9,Z}.dds`) from active `xp_ko_count` (rendered above the hero with `data/pic/ko/ko.dds` at 2/3 size and `%02d` `CountB` digits tinted green for Cyclone or red for Superman, then added into `normal_ko_count` when active XP ends).
- **Monster & player name colors (`Conquer.exe 0x4b5d53`)**:
  Implemented `labels::actor_name_color` (`level >= hero + 5` black `[0, 0, 0]` with `0xaaaaaa` gray shadow, `level > hero` red `[255, 0, 0]`, `level + 5 > hero` white `[255, 255, 255]`, `level + 5 <= hero` green `[0, 255, 0]`; players: `0x8000` black, `0x4000` red, `0x1` 200ms flashing blue) and keyed `renderer.actor_labels` by resolved color.
- **Click-spam swing gate (`Conquer.exe 0x4be685`, `MsgServer.exe 0x476bd8` -> `0x4270a2`)**:
  `chase::Me.attacking` (read from `Entities::attack_active(now)`) causes `chase::decide` to wait while the current authored attack clip is in flight so repeated left-clicks on a target finish the committed swing before starting the next one (`waits_while_attack_clip_is_still_active`).
- **Server-driven ghost transforms (`MsgServer.exe 0x4198bd` `CUser::BeKill` / `0x416dd7` `CUser::GetLookFace`; `Conquer.exe 0x4e7f2c` case `0xc`/`0x1a`, `0x4ea91a`, `0x4a4e6f`, `0x4a42e3`, `ini/TransForm.ini`)**:
  When a player dies, `MsgServer` attaches `0x20 | 0x400` and encodes `lookface = orig + 980_000_000` (male) or `orig + 990_000_000` (female). `sandbox-net::actors` (`transform_id`, `is_ghost`), `character::Character::transform_look` (`c3/ghost/098/100.c3`, `c3/ghost/099/100.c3` with empty equipment/hair), `state::State` (`0x400` `appearance_revision` bump), and `renderer` (skipping `@shadow`, setting `0.55` translucent opacity and `depth_write: false`) render dead remote and local players as translucent upright floating ghosts while treating dead/ghost actors as unattackable in `session`.
- **Kill soul orb & arrival glow (`Conquer.exe 0x4be685` -> `0x491d78` -> `0x491eeb`)**:
  On player monster kills (`actor >= 1_000_000`), `Scene::intake_deaths` queues a `SoulFlight` rendered via `Scene::soul_visuals`: `3DEffect.ini [soul]` rises above the victim for `1.5 s`, accelerates to the killer, and plays `[GreenGlow]` on the local hero upon arrival (`monster_kill_launches_rising_and_homing_soul_then_green_glow`).
- **`CountB`/`CountR` kerning, floating damage numbers, and full XP KO lifecycle (`Conquer.exe 0x4d47b6`, `0x4a8a52`, `0x4db83d`, `0x4dc5a4`, `0x4dc1c7`, `0x4dc281`, `0x4b79b0`)**:
  `prepare_counter_glyph` / `crop_opaque` crops X and Y transparent padding (1 px margin) from `CountB*`/`CountR*` DDS sprites (`CountB0.dds` is ~40 px tall in a `64x64` sheet, matching `CountB` and `CountR` glyph scales cleanly without squishing). `draw_combat` renders floating hit damage using `CountB` digits (28 px target height, yellow `[255, 255, 0]` on hero damage, untinted purple/blue on enemies, brief pop + end fade). `draw_kill_counter` renders normal `CountB` at 48/56 px height (`y = viewport_h - 138`), switches bottom-right display during active Cyclone/Superman to large red `CountR` `{xp}Z` at 82/96 px height (`y = viewport_h - 178`) with 140 ms increment pop, renders above-hero `ko.dds` + `%02d` `CountB` with a 34 px base digit height (see the December 21 zoom comparison), and on XP end records `State::xp_ko_bonus` so `CountB` steps up while red `CountR` bonus (56 px) floats/fades above the counter for `3 s`.
- **Monster-kill soul tail (`Conquer.exe 0x491eeb`, `c3/effect/soul/1.c3` & `2.c3`, `c3/effect/soul/1.dds`)**:
  Rust uses a 5.2 px head half-width and a three-vertex cross-section
  with transparent sides and a fading center. See the [December 26
  measurements](#monster-soul-transparency-and-edges-december-26) for
  the original ribbon geometry and corrected texture edge values.
- **Multi-tile DMap depth sorting (`Conquer.exe 0x48b224` `CInteractiveLayer::InsertObj`, `0x4818f4` `GetBase`, `0x48bb64`)**:
  The Twin City noticeboard resolves to `capital54.dds` at (435,446).
  Its 2×5 footprint spans X 434–435 and Y 442–446. GhostMaster stands
  at (437,444). The older test tile (436,443) is a separate example of
  an actor in front of the board despite a smaller X+Y sum (879 vs 881).
  `map.rs` stores the tile and footprint on each sprite. The renderer
  orders overlapping footprints before the depth and overlay passes.
- **19-cell out-of-range culling & preserved corpse fade (`Conquer.exe 0x482396`, `0x488258`, `0x4c9ac5`, `MsgServer.exe 0x47ae4c`)**:
  `MsgServer.exe 0x47ae4c` deletes monster corpses on a server timer without guaranteeing an explicit `1010/132` vanish packet when the hero moves away, and repeated `0x800` fade updates must not reset `fade_started`. `sandbox-net::actors` now uses `fade_started.get_or_insert(now)` (cleared only on revive), `entities::Entities::prune_out_of_range` + `state::State::prune_ground_out_of_range` + `session::Session::prune_out_of_range` evict remote actors, NPCs, and ground items when `abs(hero_x - x) >= 19 || abs(hero_y - y) >= 19` (`OUT_OF_RANGE_DISTANCE = 19`), matching native `0x488258`/`0x4c9ac5`.
- **Live skill & weapon EXP updates via `1104` `MsgFlushExp` (`MsgServer.exe 0x47d779`, `Conquer.exe 0x4e739b`)**:
  `MsgServer.exe` sends 12-byte `1104` packets (`[len=12, kind=1104, exp: u32, type: u16, action: u8, pad: u8]`) whenever combat awards weapon proficiency EXP (`action == 0`) or skill/magic EXP (`action == 1`) without leveling up, and `1103` `CMsgMagicInfo` (`MsgServer.exe 0x4858c6`, `Conquer.exe 0x4e6d7d`) on initial login and level-up (`MsgServer.exe 0x47025e`, `0x47092d`, `0x470b8b`, `0x470d2d`). `Conquer.exe 0x44ee4f` (`Dialog9`, `StrRes 10019`) computes `100.0 * exp / need_exp` from `MagicType.dat` offset `80` (`0x4cd44f` / `0x4c441f`). `sandbox-net::combat::FlushExp::decode`, `State::flush_exp`, and `session.rs` (with opt-in `CONQUER_NET_TRACE` logging for `1025`/`1103`/`1104`) apply `1104` updates to existing proficiencies and skills (`flush_exp_decodes_native_weapon_and_skill_exp_updates`, `flush_exp_updates_existing_weapon_and_skill_experience_without_inventing_entries`, `skill_text_formats_exp_percentage_and_updates_revision_on_flush_exp`, `level_exp_updates_from_1017_and_matches_levexp_dat`, `weapon_proficiency_exp_formats_from_1025_and_1104`). Note: lab EXP rate tuning must keep `cq_magictype.need_exp` aligned with frozen `MagicType.dat` (adjusting `cq_disdain.exp_factor` instead, which scales `CUser::AdjustExp` `0x42565a` / `0x43bfb3`); dividing `cq_magictype.need_exp` on the server causes skills to level up before reaching `1%` of the client's `MagicType.dat` denominator, leaving displayed EXP near `0.000%`. Similarly, `/lab/weapon-exp-10x.enabled = 100` (`tools/client-tools/src/lab_settings.rs`) divides `MsgServer.exe`'s in-memory weapon threshold table `0x004d83b8` by `100` while frozen `WeaponSkillLevelExp.ini` stays 1x (so weapon proficiency levels up 100x faster, with displayed EXP% climbing `0.000%`–`0.999%` before leveling up; character Level EXP uses unmodified `cq_levexp` + 100x `cq_disdain.exp_factor` and displays `0.000%`–`100.000%`).

The December 21 Windows runs above verified visible `KOfire01` and the counter
transition online. In `xp-live05`, the fourth Pheasant (419809) received a
kind 2 interaction with value 19800, followed by kind 14 with value 262145.
Frame 66 at 314080 ms showed blue-white `19800` above the victim and an
overhead red `04` above the attacker. The damage digits had disappeared by
frame 68 at 314645 ms. This checks one outgoing hit, not damage to the hero
or the exact animation lifetime. These frames do not establish the soul
ribbon trajectory, noticeboard depth around `GhostMaster`, 19-cell culling,
`1104` EXP% progression or monster name color tiers.

### Player name colors and incoming hits (December 21)

Docker REA 7.2.0 on the frozen binaries above confirmed both the local
0x4a8a52 and ordinary remote 0x4b5962 paths call Conquer.exe 0x4b5d53.
See the [December 26 caller details](#actor-labels-and-transparency-december-26).
For IDs
at least 1,000,000, 0x4b4c34 tests flag 0x8000 before 0x4000 to select
black, red or default white. It then tests 0x1 independently. Odd
200 ms intervals override even red and black with blue. The original
uses elapsed time from a shared first draw. The rewrite uses the shared
frame clock, so blink phase can differ. Local attribute 26 and remote
actor flags supply status. Changing local color invalidates both normal
and hover textures. No local PK point thresholds or expiry timers apply.

On the isolated MsgServer lab, a level 130 disposable character with
55 PK points entered map 1038 with flag 0x4000. A fixture Bandit
(415145, modified attack stats) sent a kind 2 interaction via 1022
with value 2 targeting 4983955. HP fell from 8096 to 8094. Windows
capture `pkhit01` frame 61 shows the red hero name, hit pose and
yellow 2 over the hero. Frame 66 shows the standing pose without the
digit. The adjacent labels partly overlap. This checks the local hit
response without establishing exact original timing or label placement.

After logout, setting the same isolated record to 115 PK points produced
0x8000 on the next login. Frame 35 of `pkhit02` shows the black local
name and white monster name. The two sessions did not trigger 0x1 or
include a second player. Regression coverage checks both label paths at
199, 200 and 400 ms with white, red, black and combined base flags, and
checks that monster colors are unaffected.

**Adjacent names.** In the ordinary 0x4b5d53 path, the client measures
each name with `CalcuTextExtent` and subtracts half its width from the
actor's screen X. Y uses that actor's height and font offset. Helper
0x482427 scales the point around the screen center for zoom. Neither
routine compares neighboring label rectangles. Remote 0x4b64f3 calls
this path before the creature comparison. We retained independent
anchors. Nearby names can overlap, and exact font and model offsets
still need a side-by-side comparison.

**Two-player Windows check.** On the disposable `blue21` server, Test[PM]
stood at (444,453) on map 1002. Newly created PlayBeta (4983956) stood
at (445,453) with the lab level set to 110. Its headless session selected
PK mode 0 and sent one attack request. The observer logged nine 1022
interactions from PlayBeta during the ensuing combat. Both clients saw
flag 0x1. The observer sampled it from 6723 through 13521 ms. In
`private-validation/rea-bar21/blue03`, frame 34 shows PlayBeta in blue,
35 in white and 36 in blue. The observer's own name stayed white.
Frame sampling is asynchronous and does not measure exact blink duration.
Actor 403951 killed PlayBeta (1022 kind 14), followed by flags 0x20
and 0x420. This did not test natural expiration of the crime flag.

The adjacent names partly overlap as PlayBeta changes pose. Multiple
yellow zeroes are also visible together in frame 34. In the trace both
419253 and 4983956 reported kind 2 value 0 against 4983955 at 14.692 s.

### Overlapping physical damage numbers (December 22)

Docker REA 7.2.0 on the frozen binaries above confirms MsgServer
0x476a70 writes kind at wire +20 and value at +24 of the 32-byte
1022 interaction. Zero is a valid value. Conquer.exe 0x4be685 passes
the value, tint, 300 ms delay and 30-pixel spread to 0x4d47b6. A
nonpositive value forces a single count, so zero uses CountB0. Each
call creates a separate 24-byte queue entry via 0x4d4cf5. The random
helper 0x4ec40c yields an X offset of rand() % 60 − 30 after centering.

The call at 0x4b5a5d anchors 0x4d49cd at the actor's X and Y − 100.
For the first 250 ms after the delay, scale falls from 1 to 0.3 and
alpha rises from 32 to 255. A second pass draws at 1.3 times scale,
0.3 times alpha and 6.4 pixels higher. The next 1,200 ms hold scale
at 0.3, rise 80 pixels and fade to transparent. Cleanup at 0x4d4c06
removes entries past 1,450 ms of visible age. The two-pass draw
uses 0x4a2fdb and a 64-unit glyph advance.

The Rust renderer uses event sequence for reproducible offsets in
the same range. It preserves separate misses and leaves 1105 spell
arrival timing alone. The first implementation used a 40-pixel height
estimate and tight spacing. The mesh correction below supersedes it.
The earlier one-second pop and fade description is historical.

In the isolated `hits22` Windows run on 1002, actors 403148 and
4983956 both hit 4983955 for zero at 14.379 and 14.380 seconds on
the network clock. Further pairs arrived at 15.292/15.294 and
15.997/15.998. Frames 44 and 47 in `private-validation/rea-bar21/hits01`
show distinct yellow zeroes side by side. In frame 47 an older pair
is faint above the new pair. Capture filenames use the observer's
world clock, not the network clock. Numbers can still cross labels
and health bars. This run checks melee presentation, without measuring
native pixel parity or exercising ranged kind 25.

### Floating damage size (December 22)

Rechecked the frozen Docker REA 7.2.0 findings above. MsgServer 0x476a70
supplies the result value. Conquer.exe 0x4d47b6 selects the CountB family
and writes 64 to the advance field at +0x50. At 0x4a2fdb the client
applies the animated scale to X and Z and spaces digit centers by
advance × scale. The renderer at 0x4a2eb3 positions the effect in world
coordinates. The animation at 0x4d49cd still settles at 0.3.

Object 8000 in 3DEffectObj.ini points to `c3/effect/CountB/Count.c3`.
Its 64-unit quad has two identical motion keys. The first bone maps
local X to X by 1.460352 and local Y to Z by −1.925509. Applying these
factors to the cropped textures gives a 40-pixel crop a resting height
of 23.1 logical pixels, up from 12. Centers are 19.2 pixels apart at
rest. The Rust quads center each crop on its slot, an approximation of
the original projection. Physical hits, missiles and spells share this
geometry. KO counters and Battle Power badges have independent layouts.

The isolated Windows observer on run53 logged damage 1 against WaterLord
415141. In `private-validation/server-lab/check53/frames/`, 2646173994
shows the early enlarged echo and 2646174330 and 2646174706 show the
smaller rising blue-white digit. `observer56.err` records the settled
scale of 0.3. This verifies a single digit in live melee. Spell scale has
regression coverage.

### Four-digit damage on run57

The isolated server used map 1038 and a Pheasant generator at 52,62.
The first observation ended without a target. After confirming the
NpcServer connection, PlayAlpha equipped 420009 and attacked Pheasant
415145 at 52,61. PlayBeta observed the server result **4650**. The
private record is in `private-validation/server-lab/check53/observer57b.err`
and its adjacent `frames/` directory. The first sampled age was 314 ms
at scale 0.9608. At 561 ms the scale had settled to 0.3.

Frame 2646939045 shows the enlarged echo. In 2646939331 the digits cross
the target's label. Frame 2646939612 shows the separated number as it
rises. In the latter frame the blue outline spans about 76 × 31 pixels
(blue above 140, exceeding green by 40 and red by 35). The complete
textured rectangles include low-alpha edges. Their combined extent at
default zoom is 81.48 × 36.97 logical pixels, including three 19.2-pixel
center advances. The asset regression checks these outer bounds using
the four installed CountB textures. A matching original-client recording
is still needed to verify pixel parity.

### Ranged hits and spell number timing (December 22)

The isolated `bolt22` fixture on map 1038 moved merchants 423 and 5
near the archer. PlayAlpha bought and equipped 500003 and 1050001
through the normal game requests. At a four-tile separation the observer
received five 1022 kind-25 results (0, 0, 0, 7, 0). HP dropped from
8096 to 8089. Windows capture `bolt01` frame 35 shows the yellow 7.

PlayBeta used level-zero 1160 and 1000 from five tiles away. Server
validation and 1105 target rows remain authoritative (0x476bd8 and
0x477506/0x477592/0x47766d). The first 1160 reached its target at the
264 ms flight tick. The old renderer already showed a number at 284 ms.
Docker REA 7.2.0 confirms the ordinary calls in Conquer.exe 0x4921e2,
0x49271d and 0x492b93 pass 100 and 10 to 0x4d47b6. The renderer now
waits another 100 ms after impact, then uses the same 1,450 ms animation
as physical damage with X offsets from −10 to +9. Sound, projectile
tracking, target effects and received HP keep their own clocks.

In `3DEffect.ini`, 1160 uses zf2-e036 (7072–7074) in flight and
zf2-e037 (7075–7076) on impact. Thunder uses 35. These IDs map through
`3DEffectObj.ini` to their respective C3 files. Frame 75 of `bolt01`
shows the red projectile and frame 111 shows translucent blue lightning
over the visible target. This checks those assets visually. Exact
original alpha and flight cadence have not been compared frame by frame.

After the fix, in `bolt02` the first 1160 landed at 264 ms. At spell
age 348 ms there was no digit. At 385 ms the number was 21 ms into its
animation. Frame 94 shows the emerging 7 with the floor visible through
the red impact. The first Thunder had no digit at 87 ms and a digit at
119 ms. Both pairs of spells hit for 7 each, reducing HP from 8061 to
8033. These readings come from the Windows observer's presentation
state, independent of asynchronous screen capture timestamps. Special
split-hit scheduling was not verified in this fixture.

The equipped archer issued a request early in `bolt02` with no
kind-25 response observed. In `bolt03` the observer entered the world
11.5 seconds before starting the other client. Six kind-25 misses
arrived. The reason for the previous missing response is unknown.
The first 1160 in this repeat dealt zero. At age 356 ms the digit
was absent and at 391 ms it was visible, 27 ms into its animation.

### Online monster name colors and progression (December 21)

The isolated `progress21` server placed passive monsters on map 1038 with
controlled levels. The Windows client received their levels in spawn data.
With a level 48 hero, `progress01` frame 1 at 30001 ms showed Pheasant
(43) green, Turtledove (48) white, Robin (49) red and Bandit (53) black
in the same view. This covers both five-level boundaries in the native
`0x4b5d53` comparison. The fixture changed levels and spawn locations in
the disposable database. It did not override label colors. Player PK flags
and blinking were outside this check.

In `progress02` the observer initiated one chase against WaterLord (415145)
and selected the panels automatically. The server awarded EXP during combat.
Both equipped proficiencies started at level 12 with zero EXP in the lab.
The trace recorded 33 `1104` packets. Action 0 reported the running totals
for Sword (420) and Club (480). With the level 13 threshold of 142,500,000
in `WeaponSkillLevelExp.ini`, Sword showed 0.002% in frame 22 (3,145 EXP)
and Club showed 0.015% in frame 38 (21,014 EXP). Frame captures can include
an update after the observer sampled the timestamp in the filename.

Action 1 advanced elementary Phoenix (5030) from 13 to 20 EXP. Its open
panel changed from 0.094% in frame 45 to 0.099% in frame 58, matching
19 and 20 EXP against `cq_magictype.need_exp` 20,240. After logout, the
saved totals matched the final packets and client state for Sword (18,408),
Club (36,822) and Phoenix (20). This verifies awards within a level. The
run did not cross a level boundary or exercise manual panel selection.

In frames 22 and 38 the old 174-pixel hint clipped `StrRes.ini` entry
100089. It also chose the wrong message for that level 48 character.
REA 7.2.0 on the frozen hashes above traced the selected weapon in
`Conquer.exe` from 0x44fd43 (call at 0x44ff9c) through 0x4cace8,
0x468b22 and ShowStringEx with the Arial resource 10049. The character
record handler 0x4e9e9e sets 0x56ec58 from payload byte +0x42. If the
proficiency level is at most the integer hero level divided by ten, the
hint uses 100089. Above that limit it uses 100090 with (level − 1) × 10
below level 12 and 100091 with level − 12 otherwise. That gives
`Attack +0%` at proficiency 12 on a level 48 hero. The Windows rewrite
fits only the hint to 170 pixels plus room for overhang and shadow.
This is a layout accommodation for the local font. Native pixel sizing
has not been established. The hint never controls progression.

On the server, 0x41fe94 calls 0x47d891 at 0x41fefa and 0x4200b8
to construct complete 1025 records with identity, level and EXP.

The separate `level21` disposable server started the level 130 hero
one point below each threshold. During one chase against WaterLord,
Sword and Club went from level 2 at 67,999 EXP to level 3 at zero
via 1025. Subsequent 1104 awards used the new level. In the `level01`
Windows capture, frames 26 and 41 showed Sword at 2.194% and Club at
6.499%, three stars each and the complete 100089 sentence. Phoenix
received 1104 action 1 at 20,240 followed by 1103 at level 1 with
zero EXP. Frame 72 showed one star and 0.024% (9 of 37,060).
The observer selected the panels automatically.

## Death -> Ghost Transform & Revive Flow (December 13)

REA 7.1.0 on frozen `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`) and `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`), stored in ignored `private-validation/rea/`:

- **3,000 ms Ghost Request (`Conquer.exe 0x4a9066` / `0x4a8546`, `MsgServer.exe 0x4198bd` `CUser::BeKill` & `0x45d64a case 0x89` -> `0x41e551` `CUser::SetGhost`)**: `CUser::BeKill` sets dead bit `0x20` and starts a 20-second server revive timer (`0x14`), without setting `0x400`. `3,000 ms` after the client gains `0x20` without `0x400`, `sandbox-net::state::State::due_ghost_request` / `session::worker` sends `1010` subtype `137` (`0x89` `actionGhost`) with zero coords/data. The server responds by setting `0x400` and ghost `lookface = orig + 980_000_000 / 990_000_000`.
- **20s Countdown & Revive / Revive Here UI (`Conquer.exe 0x4a9066`, `0x4de50f`, `0x438cb2`, `0x45fd5c`, `0x4a8294`; `MsgServer.exe 0x45d64a case 0x5e` -> `0x41e34c`)**: Entering `0x400` starts `revive_started`, pushes `"You have to wait for 20 seconds to revive!"`, suppresses the overhead health bar when `health == 0` (`labels.rs`), renders the translucent upright ghost mesh (`0.55` opacity, `depth_write: false`, no `@shadow`, `frame.rs`), draws `CountB` `20..0` at `(viewport_w - 80, viewport_h - 200)` (`overlays.rs`), and displays `XpSkillType0` (`Revive`) / `XpSkillType5` (`Revive Here`) at `(width - 100, height - 173)` and `(width - 50, height - 173)` (dimmed until `20 s` elapses, and dimmed for `Revive Here` without Heaven Blessing (positive attribute 18 or flag bit 28 or 33), auto-brightening via `revive_locked` in `world_ui`). Clicking checks 20s wait, stationary state, and Heaven Blessing before sending `1010/94` (`actionReborn`, `data = u32::from(here)`).

Automated tests (`ghost_transform_and_revive_timer_follow_native_protocol`, `ghost_transform_lookface_and_flag_pick_native_ghost_bodies`) verify the 3s request latch, `0x400` notice/timer lifecycle, and ghost body mapping.

### Ghost presentation timing (December 20)

The Rust client preloads both models from `ini/TransForm.ini` (sections 98
and 99, matching Look values, Scale 100) with textures and audio. Local and
remote players share the prepared forms within a session. Only the server's
ghost flag or explicit ghost transform selects one. The local renderer applies
opacity and shadow changes with the installed body. The equipment portrait
keeps the human model when identity, body, hair, profession and visible gear
match. A cache miss or changed equipment uses the existing appearance loader.
This optimization leaves the original request and revive timers unchanged.

In a muted two-client Windows run on the isolated supplied server, the victim
on map 1038 went from flags 0x20 with body 3 directly to 0x420 with body 98.
The observer drew body 98 about 56 ms before the victim, down from 395 ms in
the earlier run. These are render timestamps on one host, not a latency
guarantee. Both views showed the ghost. City revive restored body 3, flags 0
and 93 HP on map 6001. Private traces and captures are in
`private-validation/server-lab/ghost20` and `ghost21`.

The follow-up run in `private-validation/server-lab/ghost22` used female
body 1 and two muted Windows clients. In one connection the victim died on
1038, revived on 6001, returned via a temporary lab NPC and died again on
1038. Map cleanup released 10 and 35 textures on the two transfers. Both
deaths hit the local cache and went directly from body 1 with flags 0x20
to body 99 with flags 0x420. Both clients showed the ghost in each capture.
The local draw followed the observer by 22 ms and 25 ms respectively
(`a/err2.log`, `b/err.log`, captures `ghostA` and `ghostB`). Both city
revivals restored body 1, 93 HP and clear flags on 6001. These checks
cover the model and visible textures after map cleanup. The temporary
return route was specific to the test fixture.

### Windows Revive Here check (December 21)

In the disposable revive21 lab, a private Windows build received positive
attribute 18 with local flags zero. The character died at (50,64) on map
1038. The second session recorded dead flags 0x20, then 0x420 and
lookface 980011003 about 3.01 seconds later.

The test posted mouse messages to the Windows game window at (1341,620)
in a 1366 × 768 viewport. A click just after one second of ghost time
produced "You can't revive at the moment!" with both buttons dimmed.
At 20.326 seconds both buttons were bright and the countdown was gone.
Clicking Revive Here restored 93 HP and cleared the timer and flags on
the same tile without a transfer. The observer recorded lookface 11003
and Revive motion 20.64 seconds after ghosting. Its cached attribute 0
still read zero, so only the local session confirms restored HP.

The local health bar returned while the ghost was still visible during
the revival effect. Samples first showed restored HP at 33.505 seconds
and body 3 at 33.803 seconds. This is an observed delay in the Rust
build. Original-client timing and physical mouse input remain unchecked.
Private evidence is in `private-validation/rea-bar21/revive02/`
(`bar.err`, `checks.txt`, `peer.txt` and window captures).

### Returning to human form after Revive Here (December 21)

Docker REA 7.2.0 on the frozen binaries above shows MsgServer 0x41e34c
calling 0x41e806 on the accepted revival path. Conquer 0x4e7f2c reads
1017 attribute 12 (lookface) from the value at +16 in the first entry.
It passes the body remainder to 0x4a3711 and the quotient by 10,000,000
to 0x4a4e6f. The zero-transform branch restores appearance components
directly via 0x4b502f, 0x4b50a8 and 0x4b513d. There is no explicit wait
in that branch. This static check does not measure original frame timing.

The Rust status path previously waited for the background appearance
load when no new World event arrived. It now restores the stored human
portrait when both 0x20 and 0x400 are clear, the transform is zero and
identity, body, profession, hair and visible gear still match. The load
continues to refresh textures and audio. HP alone cannot trigger reuse.

The private Windows retest in `private-validation/rea-bar21/revive04/`
logged the HUD snapshot and installed body together on each redraw.
The first redraw with 93 HP after death (33.482 s) already had flags
zero, lookface 11003 and body 3 on the original tile. The background
job was still pending until 33.791 s. Earlier 100 ms samples in
`revive02` and `revive03` polled network state independently of the HUD
and cannot establish an exact frame count.

### Targeting a revived player with unknown HP (December 21)

The two-player run in `private-validation/rea-bar21/revive06/` repeated
the [player targeting check](gameplay-followup.md#player-targeting-death-and-revival)
on 1038. The observer's attack request was blocked locally during ghost
form. After Revive Here, the Windows player had 93 HP at (50,64).
The observer saw lookface 11003, flags zero and Revive motion while
attribute 0 still held zero. Its next physical attack about ten seconds
later produced a second death on both clients. The Windows player became
a ghost again. The earlier revive05 run did not complete revival after
the automated click. Its cause is unknown.

The regression `remote_revive_restores_targeting_without_a_health_packet`
covers both orders of 1017 attributes 12 and 26, a later HP update and
the opposite eligibility of ordinary and revival spells. Only physical
attacks were exercised live. The observer does not infer a positive HP
value from a change of form.

### Diagnosing revival clicks (December 21)

With `CONQUER_NET_TRACE` enabled, the temporary `conquer-net-trace.log`
records ghost left-button events, logical pointer coordinates and focus.
`revive click here=true` means the HUD dispatched Revive Here. Local
countdown, movement, blessing and session rejections have separate entries.
The worker records a failed recheck or `1010/94 written` after a successful
socket write. Confirm the outcome separately from server state. No retry
or change to the eligibility clock is part of this tracing.

In `private-validation/rea-bar21/revive07/` the Windows test posted
press and release at (1341,620) with focus. The early click stopped at
the countdown check. The next release dispatched at 37.756 s and the
single write completed at 37.762 s on the trace clock. The HUD regained
93 HP and body 3 on the same tile. The observer saw Revive motion.
The repeat in `revive08` also produced one write on the first eligible
click and restored 93 HP. Both runs used automated Windows messages.
Physical mouse input remains untested. The older
revive05 trace predates these markers and cannot identify where its
click stopped.

## Combat Polish, Ghost Lockout & `SpiritHealing` (December 13 Follow-Up)

- **Dead Pre-Ghost Lockout & Ghost Walk-Only (`app/navigation.rs`, `app/events.rs`, `app/network.rs`, `sandbox-net/src/session/client.rs`, `worker.rs`)**: During the 3-second dead pre-ghost window (`flags & 0x20 != 0 && !is_ghost`), all movement, jumping, skills, NPCs, items, and UI service commands are blocked. Once transformed into a ghost (`is_ghost`), only walking (`running = false`) is allowed: jumping, running, portal triggers (`worker.rs` skips `Portals::poll`), NPC contact, item/teleport-scroll use, shops, warehouses, trade, booth, combat, and social poses are blocked. City `Revive` (`1010/94`, `!here`, distinct from `Reborn`/Rebirth) enters the black `"Connecting to the server... Please wait..."` transfer screen (`app/network.rs`) and never reuses a ghost `Character` on `Event::World`.
- **Monster Facing, `1105` Health Updates & Spell Hit Stun (`Conquer.exe 0x4921e2`, `0x4b47f4`, `0x4b5a69`, `0x4b7cb4`)**:
  - `Entities::combat` (`sandbox-net/src/entities.rs`) turns the attacker toward its target (`direction_towards`) on `1022` (`[2, 14, 25]`) and `1105` (`Spell`), and updates non-hero target HP on `1105` (`sort == 2` heal skills add capped at `Actor::max_health`; other sorts subtract). `renderer/entities.rs` sizes the 50px `ShowLife` bar against `max(model.maximum_health, actor.max_health).max(health)`.
  - `actors::Scene::intake_with` no longer suppresses hostile `1105` hits (`sort` in `{1, 3, 4, 5}`) during locomotion; `take_local_spell_stun` stops active movement and holds the hero in place for the `Action::Hit` (`320`) clip.
  - `Repeat.reach` replaces the hardcoded `> 1` check in `worker.rs::pump_attack` so ranged/polearm attacks do not stall. Server `NpcServer.exe` remains authoritative over monster `1005` movement (including fleeing when `cq_monstertype.escape_life > 0`).
- **`SpiritHealing` Self-Cast (`MagicType.dat 1190`, `Action::Magic 903`)**: `actors::Scene::reaction` evaluates `p.actor == identity` before target hit reactions so self-targeted `SpiritHealing` plays `Action::Magic` (`903`), and `worker.rs` clears `Social::Sit` (`State::clear_social`) on cast/`1105` so the hero stands up.

### SpiritHealing seen by a nearby player (December 21)

Docker REA 7.2.0 on the frozen binaries above confirmed that MsgServer
0x48cf2e routes sort 2 to 0x48da86. It builds the 1105 effect through
0x477506 and 0x477756 and applies the health change separately. Conquer
0x4e6e34 receives the caster at +4, skill and level at +12/+14, count at
+16 and 12-byte targets beginning at +20. Playback 1 reaches 0x4921e2
through 0x491e6e. It posts the caster action via 0x4d75d6 and bounds
remote healing by the maximum from virtual slot +0x90. MagicType.dat
1190 levels 0–2 use sort 2, stamina 100 (+120), playback 1 (+140) and
action 903 (+144). Powers at +48 are 500, 800 and 1300.

Two headless clients used adjacent tiles on 1038. A disposable level 40
Trojan with level 0 SpiritHealing sat until stamina reached 100. Natural
recovery raised HP from 1 to 7 before casting. Both clients received
1105 with the caster as the sole target and value 500. The caster had
97 HP and zero stamina after the cast. The observer previously retained
Sit (250) after the cast and projected 500 HP without a known maximum.

On repeat the self-cast replaced the observer's seated base pose with
Idle. The effect still carries the original power. For remote players
with no observed HP capacity the client skips the healing projection.
This is a compatibility safeguard for incomplete player data. The
observer still had no HP observation five seconds later. Private logs
are in `private-validation/server-lab/revive21/heal/log1.txt` and
`log2.txt`. The asset test checks action 903 during the clip and its
expiry separately. No live graphical comparison was made.

### Delayed hits and potion checks (December 21)

Docker REA 7.2.0 on the frozen binaries confirmed the dead-bit check
before action 320 via 0x4d75d6 in Conquer 0x4921e2 and 0x492b93. The
server supplies the spell result through 1105 (MsgServer 0x477506,
0x477592 and 0x47766d). The client now synchronizes life state before
processing hits. The local movement stop uses the same life check as
the pose, and entering death or ghost form clears an outstanding stop.
Ignoring old-life events across revival is a reconciliation safeguard.
The RapidFire regression checks dead, ghost, revived and fresh hits.

### Remote reactions across revival (December 21)

The client and server hashes matched the frozen pair for the REA 7.2.0
findings above. The remote pose path now applies the same life boundary
as local hit presentation for player IDs starting at 1,000,000. A ghost
can have idle motion, so checking only for dead motion allowed a delayed
1105 hit to replace the ghost or revival pose. The original dead check
supports suppressing the hit while dead. Filtering old events after
revival is a rewrite reconciliation choice.

The actor keeps the revival time independent of subsequent movement.
1017 attributes 12 and 26 restore the living form. A replacement 1014
for the same visible player carries forward the boundary, or establishes
one when it replaces a dead or ghost appearance with a living one.
Server HP, damage, movement and attack scheduling are unchanged.

The regression uses the supplied skill 8000 level 0. An observer sees
the first hit, then death at 10 ms, ghost at 30 ms and revival at 60 ms.
Before the fix the second pulse at 150 ms returned Hit. The regression
requires no old reaction and accepts a new spell at 150 ms. These times
exercise event ordering in a synthetic test, not measured server delays.
The [two-player revival check](#targeting-a-revived-player-with-unknown-hp-december-21)
used physical attacks.

### Two-player Thunder and revival checks (December 21)

Two headless Rust sessions used the original server on an isolated internal
network. The victim stood at (50,64) and the caster at (51,64) on map 1038.
The disconnected fixture used a future `god_status` value of 26122919,
matching the date format of an active lab record. Both runs waited for
server-reported blessing. The earlier staged stone never appeared in the bag
and was not consumed. A different disposable target had previously timed
out waiting for character data after account login. The cause is unknown.

| Private log under `private-validation/server-lab/phase3live21` | Starting HP | Ghost time before request | HP after Revive Here | HP after fresh Thunder |
| --- | ---: | ---: | ---: | ---: |
| run07.txt | 1 | 21.012 s | 93 | 87 |
| run08.txt | 5 | 21.004 s | 93 | 87 |

Both sessions saw 1105 skill 1000 level 0 report 6 damage on each hit.
The first hit reduced HP to zero, with flags 0x20 and Dead motion.
About three seconds later the observer saw flags 0x420 and lookface
980011003. Immediate revival and melee targeting were blocked. Run 08
also checked that Thunder rejected the ghost as an unavailable target.
Revive Here restored lookface 11003, flags zero and Revive motion on the
same tile. The observer rejected the stored first hit's receipt time
through `Actor::can_react` and accepted the fresh hit about 11 seconds
later. After disconnection the database confirmed 87 HP and the same
positions in both runs. Caster mana fell from 50 to 48 to 46.

These sessions verify server state and reaction eligibility. They did
not render GPU frames or deliver a delayed RapidFire pulse across an
actual revival. That short overlap is covered by the synthetic test above.

### Windows observer during remote revival (December 21)

Two isolated sessions on 1038 repeated the Thunder check with a muted
1366×768 Windows caster and a headless target. The private build automated
the two casts and logged remote motion. The original server supplied both
1105 results and the revival. Each run captured 89 game-window images.

The observer discarded the human model when the ghost key replaced it.
After revival both the model and name were missing while the worker
reloaded the appearance. In `private-validation/rea-bar21/phase3gpu01`
the observer logged Revive at 30239 ms. Samples at 30267, 30406 and
30552 ms showed empty ground. The human was visible at 30704 ms.

The cache now retains a matching human model and its audio in spare slots
while the ghost is visible. This follows the body remainder used by
Conquer 0x4e7f2c and the direct appearance restoration described above.
Ghost rendering still uses the received form. Gear, colors and hair must
match the human key. Current appearances have priority within the existing
64-model budget. A cache miss still uses the worker.

In `phase3gpu02` the observer logged Revive at 30182 ms. The first sample
afterward (`frame-30244-38.png`) showed the human in the revival pose.
No sampled gap appeared through 32522 ms. The second Thunder strike
(`frame-41546-59.png`) showed the lightning and a 6 over the player.
The target recorded 93 → 87 HP and the database confirmed 87 HP and
48 caster mana after logout. Frame labels use the last observed redraw
time before capture. They do not measure exact presentation latency or
establish original-client frame parity.

Two headless clients on 1038 saw Thunder 1000 level 0 report 6 damage
to the same target. HP fell from 93 to 87. The staged potion did not
appear in the bag in either attempt. In a separate session at (466,328)
on 1002, the character bought 1000000 from Pharmacist 3 for 5 silver,
then used 1009 action 4 with parameter zero. The item disappeared and
HP rose from 10 to 80. Private evidence is in
`private-validation/server-lab/revive21/hit/{log1,log2,buy}.txt`.

Conquer 0x4b108b plays the mapped item sound. GameData 0x10004232
loads MediaEffect.ini. Asset tests check 9 gethp, 7 getmp and 18
getarrow mappings and non-silent decoded samples from the three WAVs.
The live tests did not exercise speaker output or a delayed hit across
death. Movement interruption and animation timing were tested separately.

## December 14 Stun, Hit Reaction, Potion Audio & Instant Same-Map Revive

REA 7.1.0 on frozen `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`), `GameData.dll` (`f9201b407c2b278b4210d2323418e00be058df9ad0f524424814bdccfb09d4d2`), and `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`):

- **No Sliding on Melee Hit or Spell Stun (`Conquer.exe 0x4a7847` `CHero::SetCommand`, `0x4a3854` `CRole::SetCommand`, `0x4d59d1`, `0x4921e2`)**:
  - `renderer/frame.rs` uses `crate::action::reaction_allowed(action, reaction)` uniformly so melee `Action::Hit` (`320`) never overrides active locomotion (`Walk`/`Run`/`Jump`) and never causes in-place sliding while walking/running.
  - `Movement::stun_stop` / `Session::stun_stop` cancel queued future locomotion (`route`, `jump`, `face`, `social`) while preserving any already-sent in-flight `step`/`previous_step` so the committed step finishes smoothly without teleporting to its destination (`stun_stop_clears_queued_route_without_teleporting_in_flight_step`). Note: in original 5065, `1010/133` moves server coordinates immediately on jump so monsters can still hit mid-jump, and `0x4921e2` stuns the hero in place.
  - `Snapshot::has_heaven_blessing` (`MsgServer.exe 0x453ee2` / `0x4540c6`) checks status bits `(1 << 28) | (1 << 33)` and attribute `18 > 0` (`heaven_blessing_checks_status_bits_and_attribute_18`) so `Revive Here` (`1010/94 data=1`) is enabled when Heaven Blessing is active.
- **Potion / Consumable Use Sound (`Conquer.exe 0x4b108b` `CHero::UseItem`, `GameData.dll 0x10004232`, `ini/MediaEffect.ini`)**: `MovementAudio::load` parses `ini/MediaEffect.ini` (`sound/gethp.wav`, `sound/getmp.wav`, `sound/getarrow.wav`) and `Command::Item` (`kind == 4`) plays `play_item_use(item_kind)` after a successful `item_request` (`media_effect_maps_hp_mp_and_arrow_sounds_and_decodes_cleanly`).
- **Instant Same-Map Revive (`Conquer.exe 0x4a8294`, `0x4c06dd`, `0x4813e7`)**: Removed the artificial `world_transfer = true` / `revive_transfer_deadline` block in `Command::Revive`; `Event::World` now relocates in-place without a black screen whenever `self.map.id == world.location.map` (snapping back to `portrait_character` human form when `!is_ghost`). Only cross-map revives/teleports enter the `"Connecting to the server... Please wait..."` transfer screen.
- **Guild Name Resolution (`Conquer.exe 0x4e6c39` -> `0x4c9f53` -> `0x4c9da6`; `MsgServer.exe 0x481491 case 6` -> `0x47620d`)**: `State::guild` (`sandbox-net/src/state.rs`) caches resolved guild names (`guild_names`, bounded 256) and returns `Some(guild_id)` when `1106` arrives with an unknown name so `worker.rs` sends `1107` action `6` (`QUERY_SYN_NAME`). `worker.rs` now handles `1015` subtypes `3 | 21 | 22` (`NAMEACT_SYNDICATE` / ally / enemy) via `RoleEffect::decode` and updates `State::guild_name`, while `app/network.rs` calls `Renderer::reset_label()` (`@label` cache invalidation) whenever `character.guild` or `character.guild_rank` changes (`guild_1106_requests_1107_query_and_caches_1015_syndicate_name`).
- **Trojan Cyclone (`0x800000`) Attack Speed Consistency (`Conquer.exe 0x4a3891`, `0x4b4b5f`; `MsgServer.exe 0x41e013`)**: `Conquer.exe 0x4a3891` + `0x4b4b5f` accelerate attack actions `401..404, 470, 520, 620` to `2/3` interval under Cyclone (`0x800000`) while `903` magic casts remain unscaled, and `MsgServer.exe` still enforces `cq_magictype.delay_ms` (e.g. `600 ms` on FastBlade `1045` / ScentSword `1046`). `actors::Scene::hero_combat_pose` (`actors.rs`, `renderer/frame.rs`) prevents passive `401` weapon-skill procs (`1105` for Phoenix `5030`, Rage `7020`, etc.) from restarting an active `AttackStarted` swing from `0`, aligns `403` weapon-skill procs (`WideStrike 1250`, `Boreas 5050`, `Snow 5010`) onto the `AttackStarted` Cyclone clock (`cyclone_weapon_procs_do_not_restart_or_extend_hero_swing`), and `Repeat::due_with` (`combat.rs`, `worker.rs`) immediately shortens pending auto-attack deadlines if `0x800000` activates mid-chain (`repeated_attack_deadline_never_bursts_after_a_stall`).

## Drop, impact, hit, death and KO audio (December 24)

REA 7.2.0 static analysis, hashes rechecked: Conquer.exe `97ccc3276d46`,
GameData.dll `f9201b407c2b`, RoleView.dll `bc675ae6f15b`; raw output in ignored
`private-validation/rea/`. No live session, listening or visual comparison has
been run for this section.

### Floor-item drops (Conquer 0x4dcfac, 1101 action 1)

The clip depends on the item type only. Quality does not change it.

| Condition, in order | Clip |
| --- | --- |
| 1090000..1091019 (silver piles) | `dropMed.wav` |
| 1091020 (largest pile) | `dropMoney.wav` |
| 1088000, 1088001, 1088002 | `bell.wav` |
| Equipment position (0x4b2a3b) 4 or 5, weapons | `dropequip.wav` |
| Position 1-3 or 6-8 | `dropequip1.wav` |
| Position 0 (sort 10), bucket (0x4b2afb) 0 or 10000 | `DropMedicine.wav` |
| Position 0, bucket 30000 | `DropBook.wav` |
| Anything else, including gems and garments | `DropItem.wav` |

MsgServer.exe `38c676e1db7e` (file offset 0x878cc) picks the pile type from the
amount (<=10, <=100, <=1000, <=2000, <=5000, more), so only more than 5000 silver
plays `dropMoney.wav`. This was read from instruction bytes, not decompiled.
`dropGem.wav` ships with the client but Conquer.exe never names it.

Native playback is `DXPlaySound(path, x, y, 2000, 0, 100)` and only if
0x481845(x, y, 2) finds the cell on screen or two cells outside it.
**Compatibility choice:** the rewrite uses its existing 19-tile gain curve
instead of the screen test and the 2000 range.

### Action sounds (RoleView 0x10002289, GameData 0x100020c3)

Every non-idle action change of any visible role plays ActionSound at range 3000.
The key is `body.weapon.action`, then `body.999.action`. No other action is
substituted. Consequences:

- Players hit (`320`) play `bruise01`-`04`. Creatures map `320` to `none`.
- A death plays the clip actually chosen by 0x4d68c6 (`330/332/334/336`) or the
  knockback flight (`340`-`346`, `370`). Creature knockbacks use `blk_monster*`.
- Player bodies map only `330`, so a player falling with `332/334/336` is silent
  in the original data. The rewrite matches this.

### Melee impact (Conquer 0x4be685, WeaponEffect.ini)

RoleData slot `+0x7c` (GameData 0x10004213) returns the record; slot `+0x78` is
the `ActionDelay.ini` record. The key (0x4b52f7) is the attacker's weapon action,
plus `BodyType * 1000` from Monster.dat for a creature target. All shipped keys
are below 1000. All 418 entries in the supplied `Monster.dat` have `BodyType=0`,
so every creature gets the attacker's spark and clip.

| Event, target not the hero | Pair | Delay (default 200 ms) |
| --- | --- | --- |
| 1022 kind 2, value > 0 | `HitEffect`, `HitSound` | `WoundDelay` |
| 1022 kind 2, value 0 | `BlkEffect`, `BlkSound` | `BlockDelay` |
| 1022 kind 14, id below 1000000 | `BlkEffect`, `BlkSound` | `DieDelay` |

Blows on the hero and arrows (kind 25) have neither. The shipped `Hit` and `Blk`
values are identical. **Inference:** the weapon code from role-view slot `+0x28`
equals the ActionSound weapon action the rewrite computes from held items.

### XP kill milestone (Conquer 0x4dc44b)

`KOflash.wav` plays without position when the displayed count is set to exactly
20, 50 or a multiple of 100. **Hypothesis:** this counter object is the XP KO
counter; the rewrite uses `xp_ko_count`. The other call site (0x4dc57e, reached
from 0x4bc08c case 0x1c) belongs to the gem-enchant reply described below.

## Repeated one-shot playback (December 26)

Static REA 7.2.0, rechecked SHA-256 prefixes Conquer 97ccc3276d46,
MsgServer 38c676e1db7e and NDsound.dll 9e5bb8fcac74. MsgServer
0x477506/0x477592/0x47766d builds 1105 with caster +4, count +16 and
targets +20 stride 12. Conquer 0x4e6e34 and 0x4921e2/0x492b93 can
schedule MagicType +856 at cast and +1184 at each target. Interaction
1022 carries actor +8 and target +12 including kind 14 deaths
(Conquer 0x4be685). These identities and positions are separate from
the native audio API.

NDsound 0x10007ff0 forwards to 0x100055f0. For non-looping playback
0x100057fa compares the path stored at +0x2c. Reuse updates the buffer
(volume 0x10001ed0 and pan 0x10001f50). The 0x10002250 to 0x10002340
path seeks to zero and plays via DirectSound slots +0x34 and +0x30.
The match has no actor key. Loop -1 skips this check.

Rust restarts a matching one-shot from the beginning with the latest
gain, regardless of actor. Case and slash aliases match within each
pool. Gameplay holds up to 64 voices. Frontend and map ambience use
separate bounded pools. Music and weather loops keep their own lifetimes.

By request, each monster death (1022 kind 14, target 1–999999), its
delayed killing impact and each fresh floor drop (1101 action 1,
including both money clips) can overlap even when the paths match.
These voices count toward the same gameplay limit. Repeated snapshots
stay silent. All fresh drops in a batch are eligible, including those
after the fourth. Player deaths, ordinary impacts and XP milestone
sounds follow the normal restart rule. No listening test was run.

## Interface, item, weather and firework sounds (December 24)

Static REA analysis of the same frozen `Conquer.exe` (`97ccc3276d46…`) and
`NDSound.dll` (`9e5bb8fcac74…`). `DXPlaySound` takes path, x, y, range, loop and
volume; loop `-1` repeats. Nothing here was checked by ear or in a live session.

### Interface and item cues (verified)

| Clip | Native trigger | Address |
| --- | --- | --- |
| `AddPoint.wav` | every attribute "+" click, instead of `BtnClick` | 0x44e555, 0x44e5f6, 0x44e697, 0x44e738 |
| `ChangePage.wav` | shop previous/next page buttons | 0x43e49f, 0x43e526 |
| `error.wav` | potion refused because its pool is full (HP, else mana) | 0x4b108b |
| `Open.wav` | training "Start" offer shown | 0x41e17c |
| `window_close.wav` | either training window hidden | 0x41e17c, 0x444dd6 |
| `Equip.wav` | equipping into positions 1–8, from the bag or a carried item | 0x474d34, 0x44cb46 |
| `Unequip.wav` | double-click on an equipment slot | 0x44d4a2 – 0x44d7e4 |
| `Sell.wav` | sell confirmation click | 0x473444, 0x474418 |
| `Fix.wav` | repair confirmation click, before any check | 0x472d1b |

The item cues play on the click, not on the server's `1009` reply, so the rewrite
plays them when it sends the request. Compatibility choices: the rewrite stays
silent when its own checks stop a request (native `Fix.wav` does not), and keeps
its existing potion rule, which refuses when either restored pool is full.

`Open.wav`, `window_close.wav`, `leaf.wav` and `worm.wav` are named by the
executable but are not in the supplied install, loose or in `data.wdf`/`c3.wdf`,
so the original is silent for them as well. The rewrite keeps the triggers and
plays them if an install provides the files.

### Gem enchant and fireworks (`1009` replies)

- Action 28 (HP enchant), item found in the bag: the reply dispatcher 0x4bc08c
  shows the value and calls 0x4dc57e, the second `KOflash.wav` site (verified).
- Action 26: fireworks, described below (verified).

### Fireworks (December 24)

**Verified** (static, `Conquer.exe` `97ccc3276d46…`):

- The dispatcher 0x4bc08c calls 0x498b92 three times, which reaches 0x496e11 and
  queues one burst each.

  | Burst | Radius | Delay ms |
  | --- | --- | --- |
  | 1 | `rand%160+260` | 0 |
  | 2 | `rand%120+260` | `rand%300+700` |
  | 3 | `rand%300+200` | `rand%600+1000` |

  Radius is clamped to 5–400 and the colour is `rand%5+1`, naming `YinFa1`–`YinFa5`
  in `ani/weather.ani` (nine 16×16 DXT3 frames each, all in `data.wdf`).
- Each centre is picked on screen (`width/2 - 100 + rand%200`,
  `height/2 - rand%200`) and converted to map coordinates at launch (0x48129c), so
  a burst stays put while the camera moves.
- The client runs a frame at most every 25 ms (near 0x468d1d), and every sprite
  moves once per frame.
- 0x496f15: once the delay has passed, the first frame plays `firework1.wav` and
  adds rings of target points at `r/4` and `r/12`; the next three frames add
  `r/2`, `2r/3` and `r`. A ring is an ellipse two thirds as tall as it is wide,
  sampled every 4, 6 (`r` over 300) or 8 (`r` over 500) pixels and mirrored
  vertically. A burst has at most 1024 sprites.
- 0x496a41 / 0x496acc: each sprite starts 200 px below the centre and climbs in
  frame 0, then takes `r/28+2` steps out to its target under a gravity term while
  its frame advances (up to 7), then falls in frame 8 and fades. The burst and
  fall stages draw a second copy 10 px down and right.

**Hypothesis:** the draw-call flag (1 while climbing and bursting, 0 while
falling) has an unknown meaning; the draw position is taken as the sprite's
top-left corner.

**Compatibility:** the rewrite alpha-blends every sprite, derives the random
values from the reply's sequence number, steps on its own 25 ms timeline, uses
its logical viewport as the screen size and applies the scene zoom. A burst that
could not start within a second of being due is skipped.

**Not checked:** side-by-side comparison with the original, or a live server
reply in the running client.

### Weather loops (`1016`)

0x4e7814 rejects intensity outside 0–1022 and direction outside 0–359, then turns
the packet type into an effect number. The renderer's mapping already agreed.

| Packet type | Effect | Loop | Native volume |
| --- | --- | --- | --- |
| 2 | 1 rain | `rain.wav` | ramps to intensity×300/512, 55–140 |
| 3 | 2 snow | `sand.wav` | ramps to intensity×400/200, 20–120 |
| 5 | appearance+3 (3–10) | `leaf.wav` | ramps to intensity×300/200, 20–120 |
| 4 | 13 | `sand.wav` | 20 |
| 7, 8 | appearance+10, appearance+14 | by effect number; 14 and 18 are `sand.wav` | 50 |
| 9 | 18 | `sand.wav` | 50 |
| 10 | 19 | `worm.wav` | 30 |
| 1, 6, 11 and others | none or silent | — | — |

Loops close when the weather clears or changes type. NDSound (0x10001ed0)
attenuates 0.5 dB per volume step below 100 and clamps higher values to full.

The loop follows the live particle count of the drawn weather (below), so it
ramps up and down with the picture. Rain, snow and leaves do this natively.
Effects 13 and 19 change the volume of a clip that is not playing, so they keep
their starting level, as here. The fliers (effects 14 and 18) start their loop
at 50 (`0x49a5db`); each time their count then moves, after a second packet or
while thinning out, `0x49a773` sets it to twice the count, 30 to 120. The client
does the same (December 25). The effects slider applies to the loop as described in
[world-ui.md](world-ui.md#effects-volume-focus-and-output-device-december-24),
with the 0.8 factor used for world cues.

### Weather drawing (December 24)

Static REA 7.2.0 and disassembly of Conquer.exe
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`. No original session was watched.

**Verified: packet and lifetime.** 0x4e7814 accepts types 1–11 except 6,
intensity 0–1022 and direction 0–359 (over 180 means negative). A rejected
packet changes nothing. 0x498c0c starts an effect and drops the old one at once.
The same effect again goes to 0x498e4b, which moves the particle count one at a
time and rolls each particle's direction again. Intensity 0, or a type with no
effect, thins the weather out (0x498fc4). Frames are at least 25 ms apart.
Leaving a map releases every effect. Nothing clears it on death or revival.

**Deliberate correction (December 26).** On the same frozen client, REA 7.2.0
shows the rain update at `0x498e4b` clamping intensity to 2–512 and calling
`0x495b25`. That routine writes the target at +0xd4 and the ramp mode at
+0x104 only when intensity differs from the live count at +0xd0. This can
leave an earlier ramp running. The rewrite holds the current count when a
new positive target matches it for rain, snow, sand and leaves. This affects
local presentation only. The server still supplies weather via
[`1016`](protocol-packets.md) and receives no response to this adjustment.

| Effect | Draws | Count | Placement |
| --- | --- | --- | --- |
| 1 rain | 1 px lines, then a `Ripple` or, on closed ground, `RippleWater` | 2–512 (under 2 starts at 20), from 4 | view; splashes on the map |
| 2 snow | `Snow`, then it lies and fades | 1–512, from 4 | view; lying flakes on the map |
| 13 sand | streaks, plus 2 px dots from intensity 170 | 100–512, from 10 | view |
| 3–9 | `Leaf1`–`Leaf6` (8 and 9 share the last), then they lie | 5–200, from 1 | map |
| 10 | `flying1`, falling and lying like leaves | 5–200, from 1 | map |
| 11, 12 | nothing | — | — |
| 14, 18 | `flying1`, `dandelion` | 2 until a second packet, at most 99 | map |
| 19 | `firebug` | 4 until a second packet, at most 99 | map |
| 15–17, 20 | nothing (20 is clouds; this install has no cloud art) | — | — |

Native behaviour that looks like a fault, reproduced on purpose:

- Sand at intensity 340 and over draws nothing, but still sounds.
- Fireflies at 99 never thin out; only leaving the map ends them.
- Half of the fliers have colour 0 and are never drawn.
- Most rain drops fall far below the view before landing, so rain looks thinner
  than its count, and most splashes are off screen.

`weather.rs` and `weather/` hold the formulas (matching `0x49573f`'s
unsigned 32-bit `timeGetTime()` subtraction; `0x49573f` tints the shared
`ani/weather.ani` sprite via `SetColor`, whereas the rewrite bounds and evicts
`@weather/` GPU textures). Randomness comes from a seeded
generator, so the pattern does not match the original drop for drop.

**Compatibility choices:** weather is scaled by the view zoom; a stall skips
frames after eight; a zero-intensity packet for a different type thins the old
weather instead of starting the new one; the coloured splash tint is a
multiplication. **Hypotheses:** the size of the sand dots, and the tint method.
**Checked:** unit tests for the families, ramps, limits, reset and rejected
packets; every section frame decodes; headless PNG export
(`WEATHER_PNG=<folder>`). **Not checked:** the running window, and comparison
with the original client or a live server.

### Line skill drawing: Fast Blade and Scent Sword (December 24)

Static analysis only. Conquer.exe 97ccc327…, Role3D.dll 439322c2…, GameData.dll
f9201b40…, RoleView.dll bc675ae6….

Both skills are sort 14, playback 3. `MagicType` record+1444 names one sequence
per level, read from the archives as `ini/tme/`: `windblade4`, `5`, `6`, `7-1`,
`8` for Fast Blade and `swordrain4` to `8` for Scent Sword. Target effects are
`zf2-e001` and `ballblast1`.

**Verified, and already matched by this client:**

- Direction is `0x4b47b8` (the raw sector of `0x481caa`), eight ways. It differs
  from `direction_towards` only when the target is the caster's own cell.
- Each row's effect is turned by `(-3 - direction) * 45 * 3.14/180` (`0x487333`).
  `0x4912ea` hands that to Role3D (vtable +0x2c) as a turn about the vertical
  axis. The draw (Role3D `0x10007420`) applies it and then the camera tilt,
  -45 degrees from `ini/graphic.ini`. The effect's +X axis therefore points along
  the attack in all eight directions.
- Row offsets (`0x491b55`) are `trunc(step * |row X * 1/32|)` on both axes,
  where `step` is the quantized direction of length 16 to 32 pixels. The row's Y
  value is not used. The sequence is anchored at the caster.

**Verified, and fixed:** size. Role3D starts every effect object at scale 1
(`0x10006500`), the sequence and role-effect paths never change it, and
GraphicData.dll defaults each part's `Scale%d` to 100 (no `3DEffect.ini` entry
sets one). See [effect sizes](#effect-sizes-december-25).

**Distance by level.** `MagicType` record+64 is 4, 5, 6, 7 and 8 tiles for levels
0 to 4 of both skills (SpeedGun 3 to 7). The sequence handler (`0x49271d`) does
not read it: each level's file is authored to reach in step with it, the farthest
row at 210, 270, 330, 380 (Scent Sword 390) and 444 (450) units. With the
quantized offsets above, level 0 therefore draws about 3.3 tiles when the attack
is straight across or up the screen and 5.7 along a map axis (level 4: 6.9 and
12.1). The server decides the hits; its table and reach were not compared. The
click range is the separate record+68 (10, SpeedGun 9) at every level, checked
by the client as in the original.

**Derived from the above, not seen in a running original:** the swords of Scent
Sword and the upright half of each wind slash are flat sheets along the attack.
Attacking straight up or down the screen turns them edge-on, so Scent Sword shows
only petals and hit effects there, and Fast Blade only its ground squares. No
billboard handling was found in the meshes or the draw path.

Weapon swing flashes, which also play during these skills, are described in
[weapon effects](weapon-effects.md#weapon-swing-flashes-december-25).

**Checked:** unit test for size, facing and offsets in all eight directions; a
headless render of both skills at levels 0 and 4. **Not checked:** the running
window, and comparison with the original client or a live server.

### LevelUp, Cyclone and Superman opacity and size (December 26)

Rechecked the frozen Conquer.exe, MsgServer.exe, Role3D.dll and
C3_CORE_DLL.dll hashes above. The original client requests LevelUp
at 0x4a8902 via 0x4b71b2 on a level increase. For the two XP skills,
MsgServer 0x490294 sends 1105 and applies timed status via 0x424141.
The level-zero MagicType target field at +1120 selects SuperXp-3 for
1110 and SuperXp for 1025. The persistent layers come separately from
statuseffect.ini masks 0x800000 and 0x40000. No server opacity or
size override was identified.

All five 3DEffect.ini sections use ASB 5 and ADB 6, zero offsets and
default scale. Role3D 0x10007420 multiplies the part percentage by
0.01 and the holder scale. Rust uses the equivalent 1.0 projection
and role scale. C3_CORE_DLL 0x1000a770 processes animation alpha keys.
The two status textures for Tornado peak at 170 and 221 out of 255.
SuperSoldier uses 51 out of 255 on all four meshes, one of which also
fades from 0 to 1 to 0 over frames 0, 16 and 32. Texture maxima alone
do not determine the final opacity where layers overlap.

**Face culling discrepancy.** Docker REA 7.2.0 shows Phy_Clear
0x100090a0 zeroing mesh +8 and Phy_Load 0x10009140 setting it to 1
for the 2SID extension. Phy_DrawNormal_CPU 0x1000b450 sets render
state 22 to 1 for that flag, otherwise 2 or 3 according to winding.
None of the 53 sampled mesh instances has 2SID. The Rust sampler now
rejects clockwise triangles after motion and projection for these five
effects, before GPU or software drawing. This uses the Phy_Prepare
default (state 22 = 2) with screen Y increasing downward. In graphic.dll
(2d138a9c), the non-reflected branch around 0x1000e132 passes false
for the winding switch on both normal draw paths. The reflected branch
is outside this comparison. Particles, ribbons and
2SID meshes retain their previous treatment.

The private `effect-review-1226` diagnostic used the installed assets
and Rust's standalone sampler on transparent black. For each effect,
select the sampled frame with greatest total alpha, then bound pixels
with alpha at least 8/255. Average alpha only over visible pixels.
The last column repeats the rasterization keeping one triangle winding
at a time. Both alternatives are software estimates, not original
screenshots. The cast rows use quarter-scale sampling to avoid clipping
and report the resulting dimensions multiplied by four.

| Effect | Sample | Rust bounds at 1× | Both sides | One side |
| --- | ---: | ---: | ---: | ---: |
| LevelUp | 396 ms | 477 × 470 | 43.3% | 32.3–32.4% |
| Cyclone, Tornado | 800 ms | 64 × 88 | 73.8% | 62.1% |
| Superman, SuperSoldier | 140 ms | 81 × 137 | 37.4% | 26.8–27.4% |
| 1110, SuperXp-3 | 1360 ms | about 1944 × 1260 | 53.5% | 38.8–38.9% |
| 1025, SuperXp | 1360 ms | about 1944 × 1260 | 53.5% | 38.8–38.9% |

The cast bounds include distant rays. At 1280 ms the outer mesh
vertices extend about 771 pixels horizontally from the origin while
the particle batch stays within 168 pixels horizontally. The measured
extent is not the diameter of the aura. See `report.txt`, `quarter.txt`
and `faces.txt`. The caster, terrain, filtering and live depth tests
are absent. The final in-game appearance remains unverified. No global
scale or alpha adjustment was applied.

The installed-asset regression `role_effect_coverage` repeats those
times through the updated sampler, preserving particle quads. Measured
visible bounds and mean alpha were 477 × 470 at 32.36% for LevelUp,
64 × 88 at 62.08% for Tornado and 73 × 128 at 26.84% for SuperSoldier.
Both casts measured 486 × 315 at quarter scale and 38.92% mean alpha.
See `after.txt`. The reduced SuperSoldier footprint comes from removing
back faces at the perimeter.

**Edge filtering.** C3_CORE_DLL Phy_Prepare 0x1000a630 enables alpha
testing with reference 8 and comparison 7 (greater or equal). Stage 0
uses linear minification and magnification, switching to anisotropic
filtering with maximum anisotropy 2 when DAT_100ad354 is at least 2.
Mip filtering is linear in both branches. The Rust GPU path uses linear
filtering on a single mip level and textured.wgsl discards texture alpha
below 0.01 before multiplying by opacity. The native cutoff can remove
faint edges while filtering can smooth angled or reduced textures if
mip levels are available. Neither the static states nor the nearest
sampling software diagnostic proves softer edges in live play.

### Cool, second rebirth and Lucky Time comparison (December 26)

Docker REA 7.2.0 on the same frozen pair found the following distinctions.

- Conquer.exe 0x4b7d14 stores the count at actor+0xbbc. Exactly 2 checks
  for `2NDMetempsychosis` on the role holder and adds it if absent.
  The asset has five additive meshes, a 33 ms frame interval and a
  3000 ms loop interval. The local login path at 0x4e9e9e reads byte
  69 of 1006. Remote 0x4ea441 reads byte 60 of 1014 (MsgServer
  0x46e39c writes parameter 2 there). Attribute 23 in 1017 calls the
  same setter at 0x4e8383. Equipment refresh 0x4b15f8 rechecks the
  cached value. Role3D 0x10007850 computes a cycle as the longest
  part frame count times FrameInterval plus LoopInterval, suppressing
  drawing in the pause. GraphicData.dll (53c22f9c) references the
  LoopInterval key at 0x1000b7bb and 0x1000c148. The installed track
  lasts 6.633 seconds, giving a 9.633 second cycle including the pause.
  Rust now uses the matching hero snapshot and remote spawn with
  attribute updates taking precedence. The holder clock survives
  repeated updates. A corrected count or departed actor drops the
  clock as a reconciliation choice. The native setter only shows the
  add path. Rust treats the 999999 repeats as continuous while active.
- Conquer.exe 0x4b7305 adds and removes `LuckDiffuse` and `LuckAbsorb`
  on transitions of 0x40000000 and 0x80000000 respectively, consistent
  with statuseffect.ini and the Rust status clocks. The first has six
  meshes and twelve particle systems using three additive blend modes.
  The second has six particle systems and no meshes. Both use 50 ms frames.
  MsgServer.exe 0x4239d6 constructs a separate type 10 string effect
  `LuckyGuy` at 0x423ad1. Neither that name nor `Lucky` substitutes for
  the two status effects.
- For the eight Cool variants see [the 1010/81 grant and recordings](weapon-effects.md).
  MsgServer.exe 0x45d64a handles action 230. The high bytes select the
  class and full set. Local Cool uses character drawing and observer
  Cool uses the standalone sampler.

The private `effect-review-1226/extra.txt` probe sampled 32 times per
asset. All loaded at scale 1.0. No sampled mesh declared 2SID. Only
Tornado advertised a mip chain (seven levels) among the effects checked.
The other DDS headers reported zero mip count. The original loader's
runtime mip selection remains unverified. Reflect, ReflectMagic and
Dodge appeared in statuseffect.ini without matching 3DEffect.ini sections.

The standalone software probe in `measure.txt` picked the greatest
total alpha among 12 evenly spaced samples, then compared that same
frame with clockwise mesh faces removed. Mean alpha is over visible
pixels. For additive effects the preview converts light to coverage,
so this metric cannot predict brightness on terrain. The larger follow-up
canvases in widegems.txt and revival.txt replace clipped samples for
Taoist, LuckDiffuse and bless. The Current column records the baseline
before this change. Local character draws, software Cool previews and
observer draws now cull clockwise mesh faces for all four armor-only
variants plus full Warrior (fighter) and Taoist. Full Trojan (warrior),
full Archer, Lucky effects, shields and revival retain their prior drawing.
The armor-only Taoist row uses the final three-mesh comparison in
tao.txt, keeping all ten SHAP ribbons and six particle systems intact.

| Effect | Time (ms) | Bounds (px) | Current | Cull CW |
| --- | ---: | ---: | ---: | ---: |
| Trojan Cool | 1897 | 557 × 541 | 32.2% | 32.2% |
| Trojan armor | 1552 | 213 × 358 | 44.9% | 32.4% |
| Warrior Cool | 707 | 327 × 455 | 36.1% | 23.7% |
| Warrior armor | 1354 | 414 × 538 | 43.6% | 36.3% |
| Taoist Cool (quarter scale) | 1563 | 405 × 287 | 77.2% | 62.1% |
| Taoist armor | 1354 | 198 × 229 | 55.6% | 48.8% |
| Archer Cool | 1443 | 248 × 264 | 62.7% | 62.7% |
| Archer armor | 937 | 174 × 315 | 55.2% | 53.5% |
| Second rebirth | 1381 | 132 × 161 | 29.1% | 29.1% |
| LuckDiffuse | 210 | 553 × 843 | 5.8% | 5.8% |
| LuckAbsorb | 2018 | 150 × 114 | 12.3% | 12.3% |
| LuckyGuy | 1938 | 123 × 134 | 14.1% | 14.1% |
| Lucky | 694 | 25 × 23 | 99.7% | 99.7% |
| BodyShield and GodBelieve | 225 | 122 × 87 | 60.9% | 42.0% |
| bless | 631 | 197 × 533 | 25.9% | 23.3% |

### Bless caster brightness (December 26)

Skill 9876 level 0 in MagicType.dat is Bless (Pray for Luck) and names
`sound/LuckDiffuse.wav`. The caster status above selects `LuckDiffuse`.
The client maps IDs 266–270 to `c3/effect/LuckDiffuse/1` through `5`
in 3DEffectObj.ini and 3DTexture.ini, pairing C3 and DDS files.
3DEffect.ini uses source alpha for 266, source color for 267 and
destination color for 268–270, each with destination factor ONE.
The server still controls the status. No network or timing changes.

All nonblack texels in these five DXT3 files have full alpha. Estimated
mean peak RGB over those texels is 6.2%, 14.8%, 10.1%, 12.4% and 12.0%
respectively. The previous GPU sRGB decode reduced those values to
0.6%, 3.0%, 1.6%, 2.4% and 2.2% before blending. These are texture
measurements, not final frame luminance.

As a compatibility adjustment, upload just those five light textures
as RGBA8 UNORM to retain the authored weights. Original GPU color
space and live appearance remain unverified. The 50 ms tracks, six
meshes and twelve particle systems remain intact. LuckAbsorb and
the separate revival effect `bless` retain their previous sampling.

### Effect sizes (December 25)

Client presentation only; the server sends no size.

The evidence above (`0x10006500`, GraphicData `Scale%d` = 100) applies to every
standalone `3DEffect.ini` effect, so they are drawn at 100%: skill, hit, status,
level-up and terrain effects, the Cool burst including the armor-only `-s`
variants, and map portals and decorative effects. Before this they were drawn at
75%, except sort 14 casts and the full Trojan phoenix. The phoenix had already
been matched to a recording at 100%
([measurements](weapon-effects.md#job-center-wing-measurements-december-23)).
The noble title keeps the size measured against its reference, 0.9375.

An NPC's `Effect=` is one of these, although the NPC itself is drawn at 75%.
The NPC enter-view handler `0x4e0390` reads the role record for `lookface / 10`
and calls `(actor+0x84c)->+0x10(record+0x14, 1)`. `actor+0x84c` is the role
effect holder, a `Game3DEffect` from Role3D.dll (ctor `0x10006500`, scale
1, 1, 1); none of the calls on it sets a scale.

**Kept at 75%:**

- Weapon glows and swing flashes, which are bound to the weapon's socket and
  share the model's scale.
- The rapid-fire arrow, which is a simple object and not an effect.

#### Effects placed on the screen (December 25)

Static analysis, Conquer.exe 97ccc327… and Role3D.dll 439322c2…. All five are
`Game3DEffect` holders: `+0x10(name, 1)` adds an effect, `+0x0c(x, y, -1)` draws
it at a screen position, and `+0x30` (Role3D `0x10006f00`) sets the scale. None
of the code below calls `+0x30`, so they are drawn at 100%. Role3D `0x10007420`
adds the `3DEffect.ini` offsets to the position, which also confirms how the XP
indicator's `OffsetX=460` is used.

| Effect | Holder and draw position | Now |
| --- | --- | --- |
| `autorun`, `autorun_end` | The hero's role holder (`0x56e0b0+0x84c`), drawn by the actor draw `0x4a42e3` at the feet, less any height. | 100% at the feet. It was 75% and drawn above the head. |
| Region banner | Map object `+0x440`, drawn by `0x48e4f0` at (screen width / 2, screen height / 2). | 100% at the centre (was 75%, at 48% of the height). |
| Broadcast bird | Broadcast bar `+0x3f4` (ctor `0x455b1a`), drawn by `0x455d84` at (text left, text top − 20). | 100% at that anchor (10 px lower than before). Narrow windows still shrink it. |
| Active XP indicator | `0x4db4ec` | 100% (was 75%); position unchanged. |
| Monster star | Monster `+0xdb0`, drawn by `0x4b7f52` at the comparison text's left and top. | 100%. **Position not matched:** at that anchor our star covers the first digit, so it stays 14 px left of the text. |

**Checked:** unit test for the bird's anchor; a headless render of the star
rows. **Not checked:** the running window, and a side by side comparison with
the original client. In particular the star's position needs an original
screenshot of a monster with stars under the cursor.

**Not checked:** the running window, and a side by side comparison of any effect
other than the two cited. Model sizes are covered in the next section.

### Character, monster and NPC sizes (December 25)

Static analysis and original client screenshots. Conquer.exe 97ccc327…,
RoleView.dll bc675ae6…, Role3D.dll 439322c2…, GameData.dll f9201b40…. The client
already matched, so nothing changed.

**Verified original:**

- The actor draw (`0x4a42e3`, reached from `0x4b5962`) places the role view
  (actor+`0x3ec`, slot +`0x0c`) with scale = actor+`0xa8` × 0.75 × 0.01. The
  0.75 is the float at `0x560f4c`. Its only write (`0x4a6b09`) is the
  `/rolescale N` chat command, for names ending `[PM]`.
- actor+`0xa8` is 100 by default (`0x4a33e3`). A transformation takes the
  TransForm `Scale` (`0x4a4f39`). A monster spawn takes `Monster.dat`
  `ZoomPercent`, looked up by the monster's name (`0x4ea6cd`; GameData parses it
  at `0x100024b9`).
- That one number scales all three axes (RoleView `0x100029ab`, Role3D
  `0x10005600`). Male, female, small and big bodies have no factor of their own:
  they differ only by their meshes.
- NPCs are the same actor class (spawn handler `0x4e5fdb`) and keep 100.

**Compared with screenshots** (1024x768; our software render fitted over the
original by scale in 2% steps and by position):

- The four player bodies on map 1010, standing, facing 7: best scale 1.00, offset
  0 to 1 pixel.
- NPCs Conductress, TCCaptain and GhostMaster, two Guard1 monsters and two
  Pheasants (`ZoomPercent` 60), in Twin City: best scale 1.00. All sit 3 to 4
  pixels right of and above the positions predicted from their cells. The shift
  is common to NPCs and monsters, so it is taken to be that shot's view offset,
  not a model anchor (inferred).

**Not checked:** transformed players and the running window of this client. Raw
output is in `private-validation/rea/2026-12-25-role-scale/`.
