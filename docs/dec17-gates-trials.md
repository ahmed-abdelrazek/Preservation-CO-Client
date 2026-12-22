# Gate movement, trial objectives and crafting

The Conquer.exe and MsgServer.exe SHA-256 values match the
[December 17 binaries](dec17-multiplayer.md). The gate follow-up used
the repository's Docker REA 7.2.0 image and the supplied 5065 data.

## Siege terrain

MsgServer 0x484083 sends 1109. Conquer 0x4e5fdb handles the tile at
16/18, appearance at 20, type 26 at 22 and sort 21 at 24. The role
path at 0x4a3546 (case 9) calls 0x486d50 with identity, appearance
divided by ten, direction from the remainder and the tile.
The four wall scenes in map/scene match the server versions byte for
byte. The table lists blocked cells after applying scene offsets and
subtracting column and row from the anchor. The blocked cells have
access mask 1 and altitude 220, above the usual jump rise of 210.

| Map 1038 anchor | terrainnpc.ini type and direction | Scene | Blocked cells |
| --- | --- | --- | --- |
| 163,210 | 24 dir 1 | wall-l1 | x 163–167 at y 210 |
| 163,210 | 25 dir 1 | wall-l2 | x 163 at y 206–209 |
| 223,177 | 27 dir 7 | wall-r1 | x 223 at y 176–180 |
| 223,177 | 28 dir 7 | wall-r2 | x 220–223 at y 177 |

Server tasks 5030121/140 and 5030186/200 switch appearances.
5030160–161 and 5030220–221 open damaged gates with 100 life.
402770–771 and 402790–791 replace them. Only received visible
structures alter movement. UI pathfinding and worker pursuit share the
footprints. The worker rechecks unsent steps and jumps while preserving
committed movement. MsgServer's walk dispatch through 0x433115,
0x485e9a and 0x485f24 includes 0x486217 and virtual calls. Exact server
segment sampling remains unverified. The client checks each crossed grid
boundary and both adjacent tiles at exact corners for pending movement
and jump selection. Corrections remain authoritative.

### Left gate startup mismatch

The running server saved the affected player at (166,211) on 1038.
Read-only inspection showed look 251 with 10,000,000 current and
maximum HP at (163,210). The isolated server copy has the same state
with database name LeftGateClosed and base 24. Client and server
faction.DMap agree on all three road cells, with access 0 and height 0.
The type 26, sort 21 packet 1109 carried look 251 and no name or base.
The art alone incorrectly suggested the gate was passable.

Three separate private PairAlpha sessions tested run mode 1 of 1005.
The original MsgServer rejected (166,211) to (166,210), (165,211) to
(165,210), and (165,211) to (164,210). Each yielded Invalid coordinates
and a correction back to the previous tile. The isolated connections
remained up. This establishes the collision mismatch. It does not
identify the exact cause of a subsequent socket disconnect. Additional
REA 7.2.0 review of 0x486217 found a field 0x15 bit 6 check, insufficient
to establish the server terrain algorithm.

As a compatibility measure the client projects an initial 251 with
10,000,000 maximum HP and over 100 current HP at this map and anchor
as 241, including after re-entry following damage. Rendering, picking,
pathfinding and worker checks consequently share the closed footprint.
The raw packet is retained. Normal damage preserves the decision until
an opening update such as the scripted 100 life or an observed 241 to
251 transition. The session remembers this distinction across visibility
changes and clears it on world reset. A gate already legitimately open
above 100 HP before first sight may be indistinguishable. The right
gate has no such override.

The patched isolated client sent the approach to (166,211) and suppressed
the next blocked step. No correction or invalid coordinate notice arrived.
Separate packet tests cover subsequent opening, re-entry and map isolation.
Live guild operation and the graphical appearance still need comparison.

### Left gate attacks and controls

The isolated original server accepted 1022 action 2 (MsgServer 0x476bd8)
in PK mode from (166,211) and (165,211). The session pursuit path with
one-tile weapon reach produced confirmed five-point hits from both tiles.
Pursuit now allows at least three tiles to the anchor of either gate,
preserving longer weapon range. Right gate reach is inferred. After
reconnecting at 9,999,875 HP the diagonal run from (165,211) toward
(164,210) sent no blocked step and received no correction.

For 2031 contact and 2032 replies (MsgServer 0x482f8e and 0x4836c9),
the supplied cq_action rows 5030101/105 check look 241 and ownership.
5030106 takes look 251 to 5030130, which checks data1 for repair.
Otherwise 5030132–134 check guild ownership and rank before offering
close. The observed gate had data1 zero and a different owner guild.
The isolated non-owner received no menu. Initial gate contact waits
silently for a real page. As of December 18 unanswered requests expire
silently after three seconds, or eight for an incomplete page. The client
does not create links or change ownership. The isolated run reproduced
coordinate rejection but did not establish a socket disconnect cause.

### Gate picking and visual aim

Rechecked the above executable hashes. REA 7.2.0 shows Conquer
0x4b498b dispatching role class 9 to 0x486de6. At 0x488108 the
terrain manager finds the identity at +0x18 and invokes virtual
slot +0x24 on the scene at +0x1c. The scene created through 0x487d0e
has vtable 0x535200. Its 0x493496 tests the parts loaded at 0x493323.
The part vtable 0x5350f0 leads to 0x4905ce. This function converts the
cursor to frame coordinates using the map projection and authored
offset, then accepts a zero result from frame slot +0x28. There is
no separate seam-width constant in that path.

The four scenes above reference mapscene-snail.ani wall12, wall13,
wall16 and wall17 respectively. The corresponding .MSK files contain
16,384 bytes each. The client interprets them as 256 by 512 low-bit-first
silhouettes based on the frame dimensions and row patterns, falling
back to texture alpha for missing or mismatched masks. This is an
inference about the frame implementation. Picking remains active
with Show Names on map 1038.

For attack facing, projectiles and impacts, use the owner's seam
and hinge observation. The closed targets are the middle of each
five-cell span, (165,210) and (223,178). The open targets are the
occupied cells nearest the pivots, (163,209) and (223,177). These
are inferred visual points, not new server coordinates. The original
MsgServer 1022 action 2 path still receives the same attacker position
and target identity. Pursuit and repeat range retain the 1109 anchor.
Interactive comparison of both orientations remains pending.

### Jumps over walls on any map

The client and server executable hashes still match the references above.
The REA 7.2.0 follow-up confirms that Conquer 0x4a4082 dispatches
command 0x10 to 0x4d6669. That code enters busy state 6, selects the
jump animation and projects the destination. The saved MsgServer
0x45d64a case 0x85 handles packet 1010 action 133, including distance
below 19 and movement through virtual calls. See [combat evidence](actors-combat.md).
These routines do not establish the precise native terrain sampling
rule or the reason for the reported disconnect.

The local audit read all 144 client DMaps and parsed 140 of 141 server
DMaps, applying fixed scene layers. Only the base grid was inspected for
the server-only 双重背景.DMap, which failed full parsing. The private
audit and counts are in private-validation/wall-audit.rs and wall-audit.txt.
On faction.DMap the only base elevation difference was at (77,83).
At x 178 the outer ground at y 213 is zero, the wall at y 205–211
is 220 and the courtyard at y 198 is 50. Using the higher endpoint
plus 210 let that jump through. Other examples of blocked elevations
include 220 on faction01, 300 on faction-white and desert, 150 and 180
on newplain, and 225 on island. A height alone does not identify artwork.

The shared online and preview planner uses a conservative compatibility
rule across maps. After the distance clamp, test each tile touched by
the segment including diagonal corners. A closed gate, a climb above
120 or a rise above 210 from takeoff vetoes the jump. A blocked tile
above the lower endpoint also vetoes it if its elevation exceeds 210
or its height above that endpoint exceeds 120. This can include high
non-wall obstacles. Low unsuitable landings may still shorten a jump.
Each shorter candidate was checked again in this version. The later
[jump destination check](movement.md#jump-destination-and-feedback)
supersedes the range clamp and landing fallback. No plan or animation is
created on rejection. The worker still rechecks changing gate states
before sending. No packet format or server permissions changed.

Asset-backed tests exercise both directions on 1038, 1550, 1561 and
1000, including the raised landing. Other cases cover gate state,
diagonal contact, low obstacles and a shorter legal landing. These are
local planning and animation checks. No live jump was sent.

### Jump rejection notices

Conquer 0x4a64f3 calls 0x4a81bf to check jump height. That routine
uses 0x481f9a and compares the elevation difference against a role
limit. A failed check selects StrRes 100022, a blocked landing selects
100023 and a distance rejection selects 100032. These branches call
0x47d43b on channel 2005 and return before posting command 0x10.
See [system notice timing](pk-chat.md). These checks are local and
do not require a MsgServer response.

The shared planner reports 100022 for walls and 100023 when no suitable
landing remains. Existing range clamping is unchanged. Online feedback
uses the session system slots, while preview feedback uses the local
slots. Both stop held retries after rejection. Jump submission errors
also use system notices. Connection failures retain their own handling.

## Combat and audio

See [actor timing](actors-combat.md) for 1022 and 1105. After action
14, a late 2/25 or spell cannot turn a dead attacker or restart its
attack motion. Target results still apply. Conquer 0x492b93 uses
record+856 for the cast and +1184 on arrival. A tracked impact now
stores its offset separately from the estimated travel time. Lost
shots discard pending hits. The synthetic combined missile and split
test covers the 150 ms spacing from 0x4e6e34. It does not establish
that the original RapidFire record uses playback 2. The 33 ms
flight cadence remains an estimate.

## Trial dialogs

The [2031/2032 path](dec16-combat-crafting-quests.md) uses MsgServer
0x482f8e, 0x4836c9 and 0x487114. Extra text is a client aid. It
leaves the original link, revision and server responses intact. On
map 1700 these cq_npc IDs lead to the following cq_action branches.

| NPC | Checks and consumption | One of each item | Spawn |
| --- | --- | --- | --- |
| 3605 | 5031744–46, 5031790–97 | 722723, 722724, 722725 | HillSpirit |
| 3606 | 5031804–07, 5031850–59 | same three plus 722721 | SwiftDevil |
| 3607 | 5031864–67, 5031910–19 | same three plus 722728 | Banshee |
| 3609 | 5031924, 5031970–75 | 722730 | CleansingDevil |
| 3608 | 5031983–87, 5032015–17, 5032030–31 | 722727 | Puyo |

FlyingHead shows the destinations of held refinements. RedLeaf
5031416 checks stc(61,1) against 40,000. Smokey 5031525 checks
stc(61,21) against 9. 5031560 sets stage 3 and 5031612 checks
722727. Puyo's seal requires stage 3. 5032104 sets stage 4. Bag
counts exclude equipment and cannot establish any of those counters.

## Crafting, content and presentation

The [2036 rules](dec17-multiplayer.md) at Conquer 0x41b2eb/0x41b6b4
and MsgServer 0x46ad54 now inform both ways of filling minor slots.
Changing the main item rechecks existing materials. The session
still validates the full request. In the [ArtisanCloud dialog](dec16-interactions.md)
an embedded gem uses item metadata without a shop price or synthetic
shop durability. This display change leaves 1027 untouched.

The schema 2 content report lists unresolved Kunlun paths and absent
observed NPC types separately from broken references inside defined
profiles. The original file and definition failure totals retain their
meaning. This run found all nine maps unresolved, appearances 324 and
939 absent and [seven missing bitmaps](content-coverage.md) among
1,143 referenced files. No replacements were introduced.

Automated coverage uses scene comparisons, synthetic events, item
records and dialog projections. No live siege, rebirth, crafting,
multiplayer combat or audio session was performed for these changes.
