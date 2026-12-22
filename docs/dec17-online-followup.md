# December 17 online follow-up

The original client and MsgServer match the [verified December 17
hashes](dec17-multiplayer.md). This pass reuses the Docker REA 7.2.0
[combat and sound evidence](dec17-training-combat.md), the
[gate traces](dec17-gates-trials.md) and the supplied server action tables.
The observations below come from a disposable PairAlpha server with staged
locations, stats and Thunder. They do not establish normal travel or skill
acquisition. No working account or baseline was used for those changes.
The private lab retains staged skill and stat data across container
restarts. Keep it separate from the baseline.

## Guild War and combat

* Right gate 105151 at (223,177) received three 5-point hits from
  (224,178). Left gate 105145 at (163,210) received two 5-point hits
  from (165,211) and three Thunder results for another 21 points.
  The resulting client HP values were 9,999,985 and 9,999,964.
  These are projections from combat replies. The run did not destroy
  either gate or verify the subsequent walkable cells.
* The kind 10, sort 17 pole at (84,99) on 1038 offered link 0 for
  repair. HP stayed at 20,000,000. Tasks 150010–14 and 150020–30
  test leader rank 100, collect up to ten bytes and assign data0
  for automatic repairs. The rewritten label preserves the offered
  link and limit. See the [December 18 Guild War checks](gameplay-followup.md#guild-war-capture-and-repair)
  for later observations of ownership, repair and guild funds.
* Immediately before encoding 1022, check the plaintext target at 12,
  action at 20 and skill at 24. This local race check complements the
  server's decision. Actions 2 and 25 require a live combat target.
  Action 21 distinguishes ground, self, living roles and dead or ghost
  players for skills 1050 and 1100. A player with unknown HP may still
  receive support. A stale request cannot confer damage or progression.
* Repeated 1014 snapshots of the same visible profile preserve the onset
  of a continuing 0x800 fade and 0x20 death. Fresh position and HP still
  replace predictions. A new appearance or live spawn does not inherit
  the death animation. Boss-specific behavior, transformation timing,
  XP skill recovery and interactive revive timing need further checks.

## Training Ground

Directly staging map 1039 returned the fixture to Twin City. The kind 2
NPC at (350,335) on 1002 had runtime ID 104797. Two successive 2032
pages offered link 0. The second charged 1,000 silver and transferred
the character to (544,475) on 1039, consistent with actions 16200–12
and 16220–22. The return location specified by 16221 is (430,380).
Received kind 21, sort 17 stakes included 100111 at (528,466) with
1,827/10,000 HP and 100117 at (532,462) with 3,128/10,000 HP.
See MsgServer 0x483fa9 and Conquer 0x4e5fdb in the combat notes.
Depleted stakes and magic targets no longer open a waiting dialog.
The follow-up login timed out before character admission, including
after restarting the isolated server. Magic targets,
skill and proficiency awards, resource use, restrictions and HP resets
remain unverified online.

## Housing and services

* Market NPC 30156 uses tasks 410060–76 and 410270–93. Purchase
  requires permit 721170 and 300,000 silver. Level two requires
  721174 and 500,000 silver. Only recognized, complete pages change
  wording. The server supplies every choice. Placement waits for
  neighboring kind 25/26 terrain footprints before testing overlaps.
  See [housing evidence](dec16-interactions.md) for the existing
  server checks. Purchase and upgrade were not performed in this run.
* The [broadcast receiver](pk-chat.md) at Conquer 0x4e4b8d handles
  2051 offsets. Invalidate old paid selections after successfully
  queuing a 2050 query, including when a reply never arrives. This
  is a client safeguard. The wire does not provide a local request ID.
  A ranking query returned one row and one page. No paid promotion,
  training settlement or mentor power change was attempted here.
  GameServer/adapter_cfg.ini lists Pigeon, Training, Peerage and Guide.
  The [December 18 loader check](gameplay-followup.md) found a separate
  adapter.ini route for Lottery.dll. Live rewards remain unverified.

## Effects and sound

Conquer 0x492b93 and NDsound 0x10007ff0 / 0x100055f0 motivate
positioning cue 856 at the caster and 1184 at each resolved impact.
Non-projectile hits retain their role delay. Tracked missiles still use
the arrival clock and split-hit offsets. Action 800 uses only the first
result for its split sounds, like its numbers. Caster fallback for a targetless
effect and the existing attenuation curve are implementation choices.
Audible range, frame-by-frame visual timing, unsupported particle
profiles and missing source art still require separate validation.

## Second disposable character

The follow-up used the same frozen executables, verified by SHA-256
against the [multiplayer review](dec17-multiplayer.md). The first
character still timed out after key exchange. The MsgServer log included
m_setStatus and pUser assertions near the failed admissions. Disabling
the test blessing or clearing the offline logout time did not fix it.
Both fields were restored. PairBeta entered through the same transport
and completed several sessions. This narrows the issue to the first
fixture or its admission state. It does not establish a cause.

### Gate changes

The second character received hits of 28, 0, 28 and 28 against the
right gate. No control page was offered. See [gate picking and repair
evidence](dec17-gates-trials.md) for Conquer 0x4e5fdb, MsgServer
0x484083 and the meaning of 1109 fields 16–24. The client now
invalidates an outstanding gate page and its response timer when a
gate on the same tile changes identity or displayed appearance.
It uses the resolved appearance so a repeated left-gate compatibility
correction cannot cancel a valid page. This is a local safeguard.
Tests cover repair replacement and rotation. Live opening, repairs,
capture and scoring were not exercised.

### Training and ordinary combat

For this check PairBeta had a staged level of 100, 50 Spirit, 150
mana and Thunder level 0. Entry from (435,440) is the Market route.
Training used the two pages at (350,335) described above.

* Unarmed training produced 1025 weapon ID 0, level 1, EXP 0, then
  the client session ended. The supplied WeaponSkillName.ini maps
  000 to Boxing. See [weapon and magic EXP](actors-combat.md) for
  MsgServer 0x47d891 and the 1025 and 1104 layouts. A 12-byte 1104
  gives EXP at 4, type at 8 and action at 10. Accept zero only for
  weapon action 0 and update only an existing proficiency. The trace
  did not preserve the failing packet, so this fixes a concrete decoder
  incompatibility without proving the exact disconnect cause.
* On retest, the client stayed connected through both targets.
  The stake at (532,462) received two physical hits of 2. Thunder
  against the magic target at (514,460) produced repeated 1105
  results. Its displayed HP went from 3,895 to 3,887 at the first
  sample. Mana stayed at 150. The server saved Boxing level 1.
  Both experience fields were zero after the session. No reciprocal
  damage was confirmed for the other attack and target combinations.
  This sample does not establish exclusions, gain rates or reset timing.
* In Twin City, Thunder on a 33 HP Pheasant at (444,458) yielded
  1104 action 1, type 1000, EXP 241. The database agreed after logout.
  Mana fell to 149. The server sent 1022/14 and 1017 flags 0x20
  at 3.253 seconds and 0x820 at 9.087 seconds. The interval before
  fade onset is distinct from the 3.75-second fade itself. No fixed
  death delay was introduced. Boss behavior and revival remain open.

### Promotion and trial evidence

NPC 10022 on map 1004 at (44,33) returned the garbled battle warrior
denial for a Trojan. Actions 10732, 10740 and 10751–54 route insufficient
stats to 730100, with level 40 and minima 60/25/25. ProfessionalName.ini
names job 12 VeteranTrojan. Only that complete, recognized page changes.
The reply link remains 255. No promotion was taken.

On map 1700, actions 5031740–43, 5031800–03, 5031860–63 and
5031920–23 check rebirth count and level 120. The stage comparison
routes stage 1 or higher to refusal. The [stage 0 test](dec17-guild-trials.md)
corrects the earlier interpretation of this branch.
5031980–83 requires stage 3. The additional seal hints describe
prerequisites without claiming the player's stage. See the
[trial task chain](dec17-gates-trials.md) for Smokey's counter and
material consumption. These branches have not been completed live.

### Market and cleanup

Direct Market login returned to Twin City. The Conductress at
(435,440) offered the Market link and transferred the character to
1036 (291,236). The client reached (262,221) and found artisan 35.
The prepared gear and gem were absent from the received bag even
though their test rows existed. No 1027 was submitted in this run.
The [December 22 retry](dec16-online-transactions.md#market-crafting-on-run45)
used server-created items and completed insertion, removal and composition.
See [socket evidence](dec16-interactions.md).

The two staged items were returned to their previous owner. The
test character's original location, level, EXP, Spirit, HP, mana and
silver were restored and the temporary Thunder and Boxing rows removed.
A backup of the two items remains in the isolated database. The test
server was stopped. No changes were made to the working game database.
