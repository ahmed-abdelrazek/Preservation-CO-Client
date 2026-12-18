# Moving actors and combat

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
The owner's report of indefinitely retained drops still needs a session capture
showing whether the live server sends action 2 after its lifetime; this work did
not log in to the occupied account, drop items, or restart its services.

Actors now retain dead/fade spawn state and received status 26, render a monotonic
3.75-second fade, and stop drawing/picking after it reaches zero. Server despawns
still remove the authoritative record; new live spawns reset the visual clock.
Names, particles and shadows share the actor fade for consistent disappearance;
the native shadow has a separate curve, and full shadow/death-variant parity is
not claimed. Kill alone is not permission to start an invented expiry timer.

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
fade/XP timing and the reported long-lived floor-drop session remain unverified.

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
from hit results; the latter also cycles 401..404, whose full combo policy remains
pending. The body-3 club/sword 401 clip has 31 frames at the 33ms fallback interval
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
variants, moving death and complete corpse-removal scheduling remain unverified;
this is not full death parity.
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
per-cast sampling instead of native per-tick resampling; the reported Fast Blade
and Scent Sword sequences have zero jitter. The audited catalog is not proof that
every skill renders correctly online.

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
The audit additionally found 20 unresolved role-effect references across three
names (`tj-s`, `hitlight`, `zf2-e324`); preserve those missing-asset findings rather
than inventing replacement artwork.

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

## Active-XP clock: kill extensions (December 12)

REA 7.1.0 (Ghidra 12.2) on Conquer.exe SHA-256 `97ccc327...0a89` (hash verified).
Raw output is in the ignored `private-validation/rea/`. Server MsgServer code was not
analysed for this item; server buff ownership and removal stay authoritative.

| Address | Finding |
| --- | --- |
| Client 0x4a9066 (status-flag update, param = new flags) | For 0x40000 (SuperSoldier) or 0x800000 (Tornado/Cyclone) set in the new flags: if not previously set, the kill counter (+0xfec) is zeroed; then start (+0xfe4) = now and anchor (+0xfe0) = extra-seconds(+0xe30)*1000 + now, immediately clamped to `now` when it is not in the past (so the anchor starts at now). When both bits clear, the kill total is shown as a system message. 0x4a8fe4 (action 139) runs only on the transition off. |
| Client 0x4a8a52 (HUD draw) | Active bar: remaining = (anchor - now) + 20000 ms over a 20000 ms bar (0x4db4ab); XpBlock icons (35 px apart, one per remaining extra second, +0xe30 = 1..3) are drawn before it. The ready-state bar uses a separate clock (+0xfd0 via 0x4db40c). |
| Client 0x4a8e8c (hero kill hook) | If status 0x40000: kill counter++, per-creature-type tally, anchor += 800. Else if 0x800000: same with anchor += 1000. Else (no XP buff) only the tally/counter-without-XP path runs and the anchor is untouched. The anchor is then clamped: if `now <= anchor` it is set to `now`. Net effect: each kill refills the bar by 0.8 s / 1.0 s, never beyond a full window. |
| Client 0x4be685 (1022 receiver), kind 14 branch, call at 0x4beaf5 | Only caller of 0x4a8e8c. Runs when the interaction's actor (wire 8) is the hero and the victim (wire 12) id is in (400000, 500000) or (500000, 600000); passes the victim's creature type and count 1. |

Implemented: `State::combat_at` (sandbox-net) moves `xp_active_started` forward by the
native amount, clamped to now, on exactly that condition. CORRECTION (later on December 12):
nothing drew this clock when this was written. The GPU bar only follows the XP-ready window; the
original's active indicator is the 3D effect `KOfire01` moving along the bottom of the screen,
which is now rendered (see "Active-XP indicator `KOfire01`" below). Unit test:
`hero_kills_refill_the_active_xp_bar_by_the_native_amount_and_clamp_at_full`.

Remaining gaps: the extra-seconds source is resolved below; per-creature kill tallies and the system
message on buff end are not implemented; live timing against a server is unverified;
whether the server also extends the buff on kills was not analysed.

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
The client rejected the unlearned casts locally. Live Rocket reception
and manual targeting of moving actors during shake remain unverified.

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
explicit actor (1, including Cure's portrait path), self (2), or fallback.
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
| Client 0x4a251b (playback 98) | Waits 800 ms plus a delay, then builds an object from a role-data row (names copied from the row, scale from the row) and flies it from the caster to the target position. Unreachable from any MagicType record. |
| Client 0x4e6e34 (1105 receiver) | Returns before any presentation when record byte +75 has bit 0x10 (only 9000 Intensify, cast action 630). Cast action 800 (8000 RapidFire) posts action 620 on the caster and creates `level + 2` objects 150 ms apart carrying `total / (level + 2)` of the first target's damage, the last holding the remainder; 801 (Scatter) and the rest use action 401 and one object. Playback 3 builds a terrain object (0x492686), the others a role/projectile object (0x491d78) and add every target (0x491e34). |
| Client 0x4921e2 (playback 1) | Uses record+792/856 for the caster, record+1116 as the target-effect delay and record+1580 for the reaction delay; it never reads record+468. |
| Client 0x4c46fc | The skill-learn update plays the role-data `learn` effect and sound for skill*100+level; it is not the intone effect. |

Implemented: `shows_presentation` suppresses role effects, the terrain/projectile visuals,
the hit reaction and the cast pose for playback-0 and flag-0x10 records, and
`volley`/`Scene::spell_numbers` split RapidFire's floating numbers over level+2 hits at
150 ms. `audit-combat-assets` now reports all 651 records as role 455, terrain 155,
projectile 39 and none 2, with 98/99 recorded as unreachable. Tests:
`playback_zero_and_flagged_records_have_no_presentation` and
`volleys_split_damage_over_level_plus_two_hits_with_the_remainder_last`.

**Intone was unresolved when this section was written; it is resolved in "Intone" below.** 24 distinct effect names sit at record+468 (for example
`Intone-1`, `fireball-Intone15`, `zf2-e024`), populated on 296 records, but none of the
playback handlers, the 1105 receiver or the learn update reads that field, neither binary
contains an "Intone" string, and a literal search for the offset found nothing. Where the
original plays it (likely a hero-side cast-start or server-sent role effect) is unknown, so
no intone presentation was added. The 150 ms RapidFire spacing assumes the fourth argument
of 0x4a234f is a millisecond start delay (hypothesis); sub-object visuals other than the
damage numbers were not reproduced; the 98/99 handlers need a trigger that was not
found, so they are documented but not implemented. No live comparison was made.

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
creatures); the deterministic substitute for `rand(100)`; that the body slides linearly over
the whole flight clip; the kill delay (resolved: see "Kill delay" below);
spell kills (they do not update the stored last damage in the native code either, so they
use the previous melee hit or 0); kind-25 shots do not update it in this implementation
(not located in the native kind-25 path); hero deaths stay type 1. No live or visual
comparison was made.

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
frames from Common.Ani and exposes them as a GPU layer, and the renderer draws them above the
HUD (cached texture upload, no HUD recomposition). The lift is +10 px like the bar. The
headless world-UI check now also writes `synthetic-xp-blocks-*.png`. Tests:
`extra_time_blocks_count_down_from_the_right_and_pick_their_colour` and the extended
activation/kill clock tests.

**Not implemented here:** the `KOfire01` indicator (done in the next section); the original's use of the three frames is only
verified for totals 1..3; whether the server ever sends attribute 22 > 0 for the supplied
server was not checked (the data path is correct but unexercised online); block art is drawn
at its native size with its top-left at the computed point (the native draw anchor was not
read); no live or visual comparison with the original client.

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

Gaps: that the section offsets are applied by the original's effect engine as pixels is
inferred (460 is about half of the 924 px travel range, which fits a strip centred 460 px right
of its left anchor), not read from the engine; the screen-to-world-to-screen snap of
0x48129c/0x481b65 (which could quantise the position to tiles) was not reproduced; the
indicator is drawn in the world pass, under the HUD panels, at the lifted bar slot (+10 px);
whether the supplied server sends attribute 22 and the status flags in the same order as the
native client expects is unverified; no live or visual comparison with the original client.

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
the relative direction is taken as 0; the swing is action 401 (the 402/403/404 combo is not
modelled: 404 has no record, so a native fourth swing would use 200 ms); distance is computed
from the tiles known when the kill arrives; monsters use the same key from their lookface
digit, which most monsters will not match (200 ms); `WoundDelay` and `BlockDelay` are parsed but
the hit and miss reactions still play at once; no live or visual comparison was made.

## 3D effect translucency, `KOfire01` placement, kill counters and actor name colors (December 12)

REA 7.1.0 on frozen `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`), `C3_CORE_DLL.dll` (`16ea2e1027ffb989abec4786dbd0975e8a98cb80a0f51f56bdf4261d8ccbfbb5`), `Role3D.dll` (`439322c2c2fce198a87917aa4db5b8d0ea81ec791a03adabf8b69ca0c9d69db6`), `GraphicData.dll`, and `graphic.dll` (saved in ignored `private-validation/rea/`):

- **Semi-transparent 3D skill & status effects (`C3_CORE_DLL.dll 0x1000b450` `Phy_DrawNormal_CPU`, `0x1000a770`, `0x10014110` `Shape_Prepare`; `Role3D.dll 0x10007420`)**:
  `3DEffect.ini` leaves `ZBuffer=0` across effects and `C3_CORE_DLL` draws effects and particles with `ZWRITEENABLE=0` (`SetRenderState(0xe, 0)`) and alpha blending (`Key_ProcessAlpha`), never static vertex-alpha multiplication. Previously `renderer.rs` wrote Z on `Blend::Alpha` effects and placed role combat effects into separate cleared `depth_group` passes with `sort_depth = f32::INFINITY`. `Draw` now separates `depth_write: bool` (`true` only on solid actor/NPC body meshes with `part.effect.is_none()`, `false` on all 3D effects/particles/sprites/UI); role-attached effects share their target actor's `depth_group` and `sort_depth` so solid actor geometry writes Z before surrounding translucent effect layers (`Tornado`, `SuperSoldier`, `phoenix`, `flysword6`, `zf2-e001`, `zf2-e314`). `Blend` in `weapon_effects.rs` also covers `(9, 2|7)`, `(5, 9)`, and `(8, 4)`.
- **XP fire indicator `KOfire01`, `Progress42` reset & dual kill counters (`Conquer.exe 0x4a8a52`, `0x4a9066`, `0x4a8d31`, `0x4a8d8e`, `0x4a8e8c`, `0x4db4ab`, `0x4db4ec`, `0x4dc5a4`, `0x4b79b0`, `0x4e07ed`)**:
  Moved `KOfire01` out of world-space zoom / pre-HUD `draw_combat` into post-zoom, post-HUD screen space (`draw_xp_fire`, `depth_test: false`, `depth_write: false`, additive screen blend), and added dead-state (`flags & 0x20 != 0`) hiding to `xp_timer::fire_remaining`, `world_ui::xp_bar` (also gated on `flags & 0x84_0000 == 0`), and `xp_blocks`. Clearing XP-ready `0x10` (on activation or 20s `expire_xp`) resets `Progress42` attribute `28` to `0` (`0x4a9066` / `0x4a8d31`). `KOfire01` (`0x4db4ab`) represents the active Cyclone/Superman duration indicator distinct from the 20s green/yellow/red selection bar (`0x4db40c`). Wired Settings `[138-1087]` (`Action::Counter`) to toggle `preferences.counter`, separated persistent bottom-right `normal_ko_count` (`<n>Z` rendered from authored `c3/effect/CountB/CountB{0..9,Z}.dds`) from active `xp_ko_count` (rendered above the hero with `data/pic/ko/ko.dds` at 2/3 size and `%02d` `CountB` digits tinted green for Cyclone or red for Superman, then added into `normal_ko_count` when active XP ends).
- **Monster & player name colors (`Conquer.exe 0x4b5d53`)**:
  Implemented `labels::actor_name_color` (`level >= hero + 5` black `[0, 0, 0]` with `0xaaaaaa` gray shadow, `level > hero` red `[255, 0, 0]`, `level + 5 > hero` white `[255, 255, 255]`, `level + 5 <= hero` green `[0, 255, 0]`; players: `0x8000` black, `0x4000` red, `0x1` 200ms flashing blue) and keyed `renderer.actor_labels` by resolved color.
- **Click-spam swing gate (`Conquer.exe 0x4be685`, `MsgServer.exe 0x476bd8` -> `0x4270a2`)**:
  `chase::Me.attacking` (read from `Entities::attack_active(now)`) causes `chase::decide` to wait while the current authored attack clip is in flight so repeated left-clicks on a target finish the committed swing before starting the next one (`waits_while_attack_clip_is_still_active`).
- **Server-driven ghost transforms (`MsgServer.exe 0x4198bd` `CUser::BeKill` / `0x416dd7` `CUser::GetLookFace`; `Conquer.exe 0x4e7f2c` case `0xc`/`0x1a`, `0x4ea91a`, `0x4a4e6f`, `0x4a42e3`, `ini/TransForm.ini`)**:
  When a player dies, `MsgServer` attaches `0x20 | 0x400` and encodes `lookface = orig + 980_000_000` (male) or `orig + 990_000_000` (female). `sandbox-net::actors` (`transform_id`, `is_ghost`), `character::Character::transform_look` (`c3/ghost/098/100.c3`, `c3/ghost/099/100.c3` with empty equipment/hair), `state::State` (`0x400` `appearance_revision` bump), and `renderer` (skipping `@shadow`, setting `0.55` translucent opacity and `depth_write: false`) render dead remote and local players as translucent upright floating ghosts while treating dead/ghost actors as unattackable in `session`.
- **Kill soul orb & arrival glow (`Conquer.exe 0x4be685` -> `0x491d78` -> `0x491eeb`)**:
  On player monster kills (`actor >= 1_000_000`), `Scene::intake_deaths` queues a `SoulFlight` rendered via `Scene::soul_visuals`: `3DEffect.ini [soul]` rises above the victim for `1.5 s`, accelerates to the killer, and plays `[GreenGlow]` on the local hero upon arrival (`monster_kill_launches_rising_and_homing_soul_then_green_glow`).
- **`CountB`/`CountR` kerning, floating damage numbers, and full XP KO lifecycle (`Conquer.exe 0x4d47b6`, `0x4a8a52`, `0x4db83d`, `0x4dc5a4`, `0x4dc1c7`, `0x4dc281`, `0x4b79b0`)**:
  `prepare_counter_glyph` / `crop_opaque` crops X and Y transparent padding (1 px margin) from `CountB*`/`CountR*` DDS sprites (`CountB0.dds` is ~40 px tall in a `64x64` sheet, matching `CountB` and `CountR` glyph scales cleanly without squishing). `draw_combat` renders floating hit damage using `CountB` digits (28 px target height, yellow `[255, 255, 0]` on hero damage, untinted purple/blue on enemies, brief pop + end fade). `draw_kill_counter` renders normal `CountB` at 48/56 px height (`y = viewport_h - 138`), switches bottom-right display during active Cyclone/Superman to large red `CountR` `{xp}Z` at 82/96 px height (`y = viewport_h - 178`) with 140 ms increment pop, renders above-hero `ko.dds` + `%02d` `CountB` at 34 px above the head (`player_height + 100/126`), and on XP end records `State::xp_ko_bonus` so `CountB` steps up while red `CountR` bonus (56 px) floats/fades above the counter for `3 s`.
- **Monster-kill soul tail (`Conquer.exe 0x491eeb`, `c3/effect/soul/1.c3` & `2.c3`, `c3/effect/soul/1.dds`)**:
  `3DEffect.ini [soul]` pairs `soul/2.c3` (`PTCL` glowing orb) with `soul/1.c3` (two `SHAP` 12-segment crossed ribbon strips, stationary `SMOT`, additive/alpha blend `(5, 6)` `Blend::Alpha`). Because `c3/effect/soul/1.dds` (`64x64` `DXT3`) still has `alpha = 136/255` at its top/bottom edges (`y = 0, 63`), `renderer.rs` (`trail_ribbon_vertices` in `draw_combat`) uses a `5.2 px` head half-width (tapering to `~0.6 px`) with a 3-vertex cross-section (`opacity = 0.0` at left/right edges, `0.72 * (1 - frac)^1.35` along the center spine) so the tail feathers smoothly to transparent without hard pixelated edges (`trail_ribbon_feathers_outer_edges_to_transparent_and_tapers_center`).
- **Multi-tile DMap depth sorting (`Conquer.exe 0x48b224` `CInteractiveLayer::InsertObj`, `0x4818f4` `GetBase`, `0x48bb64`)**:
  Twin City noticeboard (`capital54.tga` at `(435, 446)`) has DMap `base=(2, 5)` spanning `X: [434..435], Y: [442..446]`, while `GhostMaster` stands at `(436, 443)` `base=(1, 1)`. Instead of scalar `(x + y)` depth values (which sorted `435+446 = 881` in front of `436+443 = 879`), `crates/sandbox/src/map.rs` now stores `tile: [f32; 2]` and `base: [f32; 2]` on `Sprite`, and `renderer.rs` (`WorldObject`, `order_world_objects`, `insert_world_object`) orders world objects using the native `0x48b224` 2D footprint overlap rules before depth-clearing/overlay passes.
- **19-cell out-of-range culling & preserved corpse fade (`Conquer.exe 0x482396`, `0x488258`, `0x4c9ac5`, `MsgServer.exe 0x47ae4c`)**:
  `MsgServer.exe 0x47ae4c` deletes monster corpses on a server timer without guaranteeing an explicit `1010/132` vanish packet when the hero moves away, and repeated `0x800` fade updates must not reset `fade_started`. `sandbox-net::actors` now uses `fade_started.get_or_insert(now)` (cleared only on revive), `entities::Entities::prune_out_of_range` + `state::State::prune_ground_out_of_range` + `session::Session::prune_out_of_range` evict remote actors, NPCs, and ground items when `abs(hero_x - x) >= 19 || abs(hero_y - y) >= 19` (`OUT_OF_RANGE_DISTANCE = 19`), matching native `0x488258`/`0x4c9ac5`.
- **Live skill & weapon EXP updates via `1104` `MsgFlushExp` (`MsgServer.exe 0x47d779`, `Conquer.exe 0x4e739b`)**:
  `MsgServer.exe` sends 12-byte `1104` packets (`[len=12, kind=1104, exp: u32, type: u16, action: u8, pad: u8]`) whenever combat awards weapon proficiency EXP (`action == 0`) or skill/magic EXP (`action == 1`) without leveling up, and `1103` `CMsgMagicInfo` (`MsgServer.exe 0x4858c6`, `Conquer.exe 0x4e6d7d`) on initial login and level-up (`MsgServer.exe 0x47025e`, `0x47092d`, `0x470b8b`, `0x470d2d`). `Conquer.exe 0x44ee4f` (`Dialog9`, `StrRes 10019`) computes `100.0 * exp / need_exp` from `MagicType.dat` offset `80` (`0x4cd44f` / `0x4c441f`). `sandbox-net::combat::FlushExp::decode`, `State::flush_exp`, and `session.rs` (with opt-in `CONQUER_NET_TRACE` logging for `1025`/`1103`/`1104`) apply `1104` updates to existing proficiencies and skills (`flush_exp_decodes_native_weapon_and_skill_exp_updates`, `flush_exp_updates_existing_weapon_and_skill_experience_without_inventing_entries`, `skill_text_formats_exp_percentage_and_updates_revision_on_flush_exp`, `level_exp_updates_from_1017_and_matches_levexp_dat`, `weapon_proficiency_exp_formats_from_1025_and_1104`). Note: lab EXP rate tuning must keep `cq_magictype.need_exp` aligned with frozen `MagicType.dat` (adjusting `cq_disdain.exp_factor` instead, which scales `CUser::AdjustExp` `0x42565a` / `0x43bfb3`); dividing `cq_magictype.need_exp` on the server causes skills to level up before reaching `1%` of the client's `MagicType.dat` denominator, leaving displayed EXP near `0.000%`. Similarly, `/lab/weapon-exp-10x.enabled = 100` (`tools/client-tools/src/lab_settings.rs`) divides `MsgServer.exe`'s in-memory weapon threshold table `0x004d83b8` by `100` while frozen `WeaponSkillLevelExp.ini` stays 1x (so weapon proficiency levels up 100x faster, with displayed EXP% climbing `0.000%`–`0.999%` before leveling up; character Level EXP uses unmodified `cq_levexp` + 100x `cq_disdain.exp_factor` and displays `0.000%`–`100.000%`).

Live interactive visual verification of active 3D effect transparency, `KOfire01`, kill counter sizes, ghost rendering, soul orb ribbons, noticeboard depth order around `GhostMaster`, 19-cell culling, live `1104` EXP% progression, damage numbers, and monster name color tiers remains pending against the running server.

## Death -> Ghost Transform & Revive Flow (December 13)

REA 7.1.0 on frozen `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`) and `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`), stored in ignored `private-validation/rea/`:

- **3,000 ms Ghost Request (`Conquer.exe 0x4a9066` / `0x4a8546`, `MsgServer.exe 0x4198bd` `CUser::BeKill` & `0x45d64a case 0x89` -> `0x41e551` `CUser::SetGhost`)**: `CUser::BeKill` sets dead bit `0x20` and starts a 20-second server revive timer (`0x14`), without setting `0x400`. `3,000 ms` after the client gains `0x20` without `0x400`, `sandbox-net::state::State::due_ghost_request` / `session::worker` sends `1010` subtype `137` (`0x89` `actionGhost`) with zero coords/data. The server responds by setting `0x400` and ghost `lookface = orig + 980_000_000 / 990_000_000`.
- **20s Countdown & Revive / Revive Here UI (`Conquer.exe 0x4a9066`, `0x4de50f`, `0x438cb2`, `0x45fd5c`, `0x4a8294`; `MsgServer.exe 0x45d64a case 0x5e` -> `0x41e34c`)**: Entering `0x400` starts `revive_started`, pushes `"You have to wait for 20 seconds to revive!"`, suppresses the overhead health bar when `health == 0` (`labels.rs`), renders the translucent upright ghost mesh (`0.55` opacity, `depth_write: false`, no `@shadow`, `frame.rs`), draws `CountB` `20..0` at `(viewport_w - 80, viewport_h - 200)` (`overlays.rs`), and displays `XpSkillType0` (`Revive`) / `XpSkillType5` (`Revive Here`) at `(width - 100, height - 173)` and `(width - 50, height - 173)` (dimmed until `20 s` elapses, and dimmed for `Revive Here` without Heaven Blessing bit `1 << 33`, auto-brightening via `revive_locked` in `world_ui`). Clicking checks 20s wait, stationary state, and Heaven Blessing before sending `1010/94` (`actionReborn`, `data = u32::from(here)`).

Automated tests (`ghost_transform_and_revive_timer_follow_native_protocol`, `ghost_transform_lookface_and_flag_pick_native_ghost_bodies`) verify the 3s request latch, `0x400` notice/timer lifecycle, and ghost body mapping; live interactive kill -> ghost -> revive verification against the running server remains pending.

## Combat Polish, Ghost Lockout & `SpiritHealing` (December 13 Follow-Up)

- **Dead Pre-Ghost Lockout & Ghost Walk-Only (`app/navigation.rs`, `app/events.rs`, `app/network.rs`, `sandbox-net/src/session/client.rs`, `worker.rs`)**: During the 3-second dead pre-ghost window (`flags & 0x20 != 0 && !is_ghost`), all movement, jumping, skills, NPCs, items, and UI service commands are blocked. Once transformed into a ghost (`is_ghost`), only walking (`running = false`) is allowed: jumping, running, portal triggers (`worker.rs` skips `Portals::poll`), NPC contact, item/teleport-scroll use, shops, warehouses, trade, booth, combat, and social poses are blocked. City `Revive` (`1010/94`, `!here`, distinct from `Reborn`/Rebirth) enters the black `"Connecting to the server... Please wait..."` transfer screen (`app/network.rs`) and never reuses a ghost `Character` on `Event::World`.
- **Monster Facing, `1105` Health Updates & Spell Hit Stun (`Conquer.exe 0x4921e2`, `0x4b47f4`, `0x4b5a69`, `0x4b7cb4`)**:
  - `Entities::combat` (`sandbox-net/src/entities.rs`) turns the attacker toward its target (`direction_towards`) on `1022` (`[2, 14, 25]`) and `1105` (`Spell`), and updates non-hero target HP on `1105` (`sort == 2` heal skills add capped at `Actor::max_health`; other sorts subtract). `renderer/entities.rs` sizes the 50px `ShowLife` bar against `max(model.maximum_health, actor.max_health).max(health)`.
  - `actors::Scene::intake_with` no longer suppresses hostile `1105` hits (`sort` in `{1, 3, 4, 5}`) during locomotion; `take_local_spell_stun` stops active movement and holds the hero in place for the `Action::Hit` (`320`) clip.
  - `Repeat.reach` replaces the hardcoded `> 1` check in `worker.rs::pump_attack` so ranged/polearm attacks do not stall. Server `NpcServer.exe` remains authoritative over monster `1005` movement (including fleeing when `cq_monstertype.escape_life > 0`).
- **`SpiritHealing` Self-Cast (`MagicType.dat 1190`, `Action::Magic 903`)**: `actors::Scene::reaction` evaluates `p.actor == identity` before target hit reactions so self-targeted `SpiritHealing` plays `Action::Magic` (`903`), and `worker.rs` clears `Social::Sit` (`State::clear_social`) on cast/`1105` so the hero stands up.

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
