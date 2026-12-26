# Training Ground and combat presentation

## Evidence

The December 17 Docker REA 7.2.0 analysis used the
[verified Conquer and MsgServer hashes](dec17-multiplayer.md).
The same private run verified the following client modules before
following their exports. Raw evidence remains under private-validation.

| Module | SHA-256 |
| --- | --- |
| NDsound.dll | 9E5BB8FCAC7423A4400C4A4C13F96125B6A627C720A4140EC9158617D1BE98A1 |
| graphic.dll | 2D138A9C6AAAE796135C0527657BDA6AFB20E002B5A65C1140446A9D32E21B86 |
| C3_CORE_DLL.dll | 16EA2E1027FFB989ABEC4786DBD0975E8A98CB80A0F51F56BDF4261D8CCBFBB5 |

## Training Ground

### Map selection and the entry tile

The supplied client and server disagree on map 1039. The client's
ini/GameMap.dat names map/map/playground.DMap (496 by 496). The
server's ini/GameMap.dat and GameMap.ini both specify map/map/target.DMap
(560 by 560). Both catalogs use 256-pixel puzzle tiles. The supplied
client includes target.DMap, map/puzzle/target.pul and the corresponding
MiniMap.Ani section 1039 pointing to data/MiniMap/target.jpg.

Server action 16222 and the [recorded transfer](dec17-online-followup.md)
place the player at (544,475). That X coordinate is outside playground.
The earlier packet probe did not load the graphical map. The shared map
loader now resolves the specific 1039 playground entry to the client's
target.DMap, retaining the server map ID and exact coordinates. This
compatibility rule does not change either original catalog. All normal
collision and bounds checks still apply. The two target files have
different hashes, but both grids mark the spawn accessible.

### Attack targets

The supplied cq_dynanpc table places 416 stakes (type 21) and 416
magic targets (type 22) in map 1039. Examples include look 1507 at
(40,114) and 437 at (462,512), both sort 17. The ordinary NPC catalog
uses look divided by ten and the final digit for direction.

MsgServer 0x44e0aa and 0x44e244 branch between object representations.
The field 4 checks at 0x45074e and 0x4507bd compare with 9 and 20
and can lead to the 1014 builder at 0x46e39c. The 1109 builder
0x483fa9 copies field 4 to wire 22, field 27 to 24, appearance to
20, position to 16/18 and the two life values to 8/12. Other branches
can use 0x482ce2. Conquer 0x4e5fdb has a general NPC fallback for
these types. The Rust decoder now accepts 1109 types 21 and 22.
Combat requires the training map, sort 17 and a valid HP pair with
a positive maximum. A booth's extra words never become target life.

Left click reuses approach, reach and attack scheduling. Targeted
offensive magic reuses range and learned-skill checks. Ground,
self and resurrection handling remain separate. The session checks
the latest visibility before queuing a targeted cast. Training does
not locally grant skill experience, proficiency or rewards.
The [second disposable character](dec17-online-followup.md#second-disposable-character)
confirmed physical stake damage, repeated Thunder hits against a magic
target and Boxing level 1. Experience rates remain open.
No physical versus magic exclusion was inferred from the two names.

### Keeping the same stake targeted

On the isolated original server a 250-point hit against stake 100339
with 61 HP produced 1022 action 14. On returning, the same ID had
10,000 HP. A single ordinary attack then left it at 9,750 without
further hits. Conquer's 1022 receiver (0x4be685) and damage handling
(0x4b7cb4, 0x4b7cce) provide the combat context. The immediate refill
is a requested client display rule. Exact native refill timing is unknown.

On map 1039, project zero life as the received maximum for both training
types, preserving the raw 1109 bytes. Keep signed changes for missiles
so a refill appears on impact. Ordinary physical attacks on type 21 use
the existing timed repeat loop without Ctrl. Each sent attack starts a
swing. Only server results count as hits. Target removal and player
movement still interrupt the loop.

The follow-up worker probe on stake 100333 recorded 30 swing starts
at a configured 600 ms interval and 23 server damage results. Display
HP went from 37 to 10,000 across lethal damage and action 14, then
to 9,750 on the next hit. Jumping ended the chase. The probe exercised
the network worker without rendering the character.

## Projectile timing and audio

Conquer 0x492b93 follows the primary actor, then updates remote
health and plays the resolved target sounds in the arrival loop.
The worker continues to apply results immediately. Per remote actor
the client stores up to 64 actual signed spell changes. Only changes
for missiles in flight are reversed for the displayed health bar.
Explicit HP updates, death and fresh spawns supersede the projection.
An evicted or lost track cannot hold stale HP indefinitely.

NDsound 0x10007ff0 forwards to 0x100055f0. This routine has range
and volume checks. Tracked hits use the resolved target position,
preserve split offsets and now share identical active clips per caster
(see [December 26 playback](actors-combat.md)). The local 128-cue
limit and existing 19-tile gain curve are compatibility choices. The original call uses 3000
for its range argument. Exact coordinate conversion and the 33 ms
flight cadence remain unverified.

## Rendering, death and monsters

graphic 0x1000ad90 forwards to C3_CORE_DLL 0x100089c0. Matrix
elements interpolate between motion keys. 0x100070d0 interpolates
alpha and holds endpoint values. Mesh, texture and alpha sampling
share a clock. The rewrite keeps fractional frame positions because
rounding broke the measured Pigeon flight bounds. This is a local
presentation choice. No server change is involved.

See [death and delay evidence](actors-combat.md) for Conquer
0x4d68c6, 0x4b7305 and 0x4be685. The hero holds the directional
corpse clip after the fall and uses action 180 when idle on removal
of flag 0x20. The original 3DEffect.ini bless entry uses a 33 ms
interval. The effect is prepared during death and plays once on
the transition. Death flags, ghost changes and removal remain
server controlled. A 74/108 correction keeps the dead pose.
Creature fall timing considers the attacker's events preceding
the kill. Damage history is discarded on kill or leaving view.
Monster AI, aggro and boss scripts are server responsibilities.
Interactive playback, pathing under load and boss behavior remain
unverified.

## Follow-up on creature updates, death and training targets

For the same verified binaries see the [actor evidence](actors-combat.md).
MsgServer 0x46e39c and Conquer 0x4ea441 use packet 1014 with creature
HP and level at 48/50 and coordinates at 52/54. The rewrite compares
repeat spawns with current creature HP and tile as well as the saved
spawn record. A walk or damage event can change those values between
identical 1014 packets. An explicit refresh supersedes pending damage.
An ID reused with a different creature name, appearance or level starts
its own observed HP maximum. The server controls movement and AI.

Conquer 0x4be685 handles 1022 action 14. A kill targeting the hero
invalidates buffered movement and cancels pursuit and repeat attacks.
The worker distinguishes a fallen character (attribute 26 bit 0x20)
from a ghost (0x400 or lookface form 98/99). Changes invalidate further
route steps while a committed step finishes. A ghost may submit a new
walking route. Repeated flags for the same life state preserve it.
Revival still requires server confirmation via the existing 1010/94
path (Conquer 0x4a8294, MsgServer 0x45d64a and 0x41e34c).
Conquer 0x492b93 checks whether victims are alive for hit reactions.
The rewrite excludes pre-revival spells from hero stun and hit playback.
Movement epochs and the revival timestamp guard are local safeguards.

For 1109 stakes, targets, gates and poles, 1105 damage affects targeting
immediately. The label restores only the clamped HP lost to missiles
still in flight, keyed by event sequence and arrival time. The history
is limited to 64 changes per object. A new 1109 supersedes the old
projection. Applying the missile arrival rule to structures is a client
presentation choice awaiting comparison. Tests cover both training
types, depletion, refresh and removal. They do not establish the live
attack restrictions, skill awards, boss scripts or revival timing.
