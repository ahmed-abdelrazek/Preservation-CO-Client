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
  link and limit. Capture, alliance eligibility, actual deductions,
  live score channels 2108/2109, ownership and rewards remain unverified.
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
  There is no active Lottery adapter in that file. Other possible
  server routes remain unconfirmed.

## Effects and sound

Conquer 0x492b93 and NDsound 0x10007ff0 / 0x100055f0 motivate
positioning cue 856 at the caster and 1184 at each resolved impact.
Non-projectile hits retain their role delay. Tracked missiles still use
the arrival clock and split-hit offsets. Action 800 uses only the first
result for its split sounds, like its numbers. Caster fallback for a targetless
effect and the existing attenuation curve are implementation choices.
Audible range, frame-by-frame visual timing, unsupported particle
profiles and missing source art still require separate validation.
