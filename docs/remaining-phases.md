# Conquer 5065 remaining development plan

Working baseline, 26 December 2026 · **Phase 9 session recovery tested on the isolated server**

The [joint run45 report](dec16-online-transactions.md#combined-actor-and-item-checks-on-december-22)
records the observer and ledger checks. Include the outstanding 3.1 bow
recording in the next synchronized original-client session.

The goal is a native Windows and Linux client in which players can sign in,
play together, progress and return to the same server-owned world. The first
milestone is a repeatable private online session through combat, loot, trade
and a fresh login. Public distribution requires all release gates below.

This checklist follows the Maps → Interface → Combat sequence. Phases 4–12
are a proposed delivery order. The [audit](5065-audit.md#implementation-order)
keeps its original stage numbers. Its historical progress notes can predate
the linked feature reports. An unchecked task means acceptance is open.
Check existing evidence before scheduling another implementation or live run.

| Phase | Work | Audit stages | Prerequisite |
|---|---|---|---|
| 1–2 | Movement and interface follow-ups | 5, 7–8, 10 | Carry into relevant sessions |
| 3 | Combat, skills, XP and revival | 6, 9, 12 | Existing online lab |
| 4 | Actors, equipment rendering and effects | 6–7, 9, 12 | Phase 3 event traces |
| 5 | Items, storage, crafting and progression | 7, 10–11 | Online inventory and combat results |
| 6 | Multiplayer, trading and social systems | 5–6, 10–12 | Two independent accounts and phase 5 balances |
| 7 | NPCs, quests, events and world services | 5–8, 10–12 | Phases 5–6 settlement checks |
| 8 | Audio, weather and presentation | 7, 9–10, 13 | Representative scenes from 3–7 |
| 9 | Full online session and recovery | 1–6, 10 | Phases 1–8 integrated |
| 10 | Secure production connection | 14 | Functional comparison passed |
| 11 | Performance and platform qualification | 15 | Repeatable secured session |
| 12 | Release validation and packaging | 16 | All prior gates closed or exceptions recorded |

## How to execute each task

1. Read [AGENTS](../AGENTS.md), the [workflow](agent-workflow.md), relevant
   [invariants](agent-invariants.md) and linked evidence. Inspect the current
   tree and preserve unrelated work. Record the build, corpus and lab revision.
2. Reuse verified findings for the exact frozen hashes. For unresolved game
   behavior follow the [REA guide](rea.md) with Docker REA 7.2.0 before coding.
   Trace client input, presentation and timing through server validation and
   replies. Document addresses, fields, conditions, assets and any inapplicable
   side. Label observations, hypotheses and compatibility choices separately.
3. Use the existing Rust/winit/wgpu client. Keep packet decoding, authoritative
   session state and rendering separately testable. Track actor and item IDs
   within the correct session and map. Never award a result on request alone.
4. Reproduce a gap, add a regression and reject malformed or stale inputs.
   Run the applicable checks below. Compare accepted and denied cases online
   and confirm persistent changes after a fresh login where applicable.
5. Use only isolated disposable characters for mutations. Check occupancy,
   baseline, storage and fixture visibility first. Use the documented host
   reference path when original footage is insufficient. Preserve active labs,
   avoid unrelated Docker cleanup and restore staged state after each run.
   Retired labs with removed maps need restoration or fresh preparation first.
6. Update the topic document and tick the task only with evidence. Keep raw
   traces and captures in ignored private-validation/. Record representative
   frames and failure cases, remove redundant run copies after verification.
   Consult duplicates-20261222.csv there for relocated historical evidence.

## Phases 1 and 2 · Carry-over checks

The [portal follow test](item-lock-team.md#follow-at-the-portal-entrance)
already passed with two Windows clients. The [interface report](world-ui.md)
records physical Ctrl+1 through Ctrl+7 and 30 control centers at each of four
sizes. Keep these as regression baselines. Neither needs a complete rebuild.

- [x] **1.1 sample** Run the [558-step warehouse route](movement.md#twin-city-warehouse-route)
  from the Bird Island return, open NPC 8 and verify the saved position.
- [x] **1.1 sample** [Scaled minimap input](dec16-online-transactions.md#scaled-movement-and-display-checks)
  covered walk, run, Ctrl-jump, focus gating and a render stall.
- [x] **1.1 sample** The [online terrain run](movement-timing.md#raised-terrain-and-jump-direction-december-22)
  covered stopping mid-route, bridge jumps, elevated stairs in both
  directions and refusal at a cliff. SQL confirmed the final positions.
- [x] **1.1** Captured [two live route corrections](movement.md#live-route-corrections)
  on the supplied server. The probe supplied stale routes. The original
  server generated both 1010/108 replies and the client answered with 138.
  New movement and persistence after correction both passed.
- [x] **1.2** During phase 6 verify that Follow stops before the portal and
  its eight neighbors, including intermediate route cells. Only the leader
  transfers. Manual crossing still works. Record this as the chosen policy.
- [ ] **1.3** Maintain the [content exceptions](content-coverage.md). Keep
  missing Kunlun 1712–1720 explicit until matching files exist. Preserve the
  approved private NPC 873 fallback and report unresolved profiles separately.
- [x] **2.1 sample** [Four live viewport captures](#paired-follow-up-december-26)
  show the bag tooltip with Status and Inventory open.
- [x] **2.1 online matrix** [Four viewport checks](world-ui.md#online-interface-matrix-december-26)
  covered inventory hover, multiple panels, focus and draft retention,
  shortcuts, notices and Settings clearance. Closing or repositioning
  panels released world input. Cuckoo hover agreed with the recorded
  client rule at the tested power.
- [ ] **2.1 original comparison** Compare against original captures at all
  four sizes when available. The existing original hover references
  cover individual examples, including Cuckoo at 1024×768.

## Phase 3 · Combat, skills, XP and revival

See the [paired checks and timestamps](actors-combat.md#phase-3-paired-checks)
and [training settlement](sash-training-combat.md#positive-training-settlement).
The [Windows GPU follow-up](actors-combat.md#phase-3-windows-gpu-follow-up)
covered all five areas. Unchecked items below are the remaining acceptance cases.

- [ ] **3.1** Complete the [bow comparison](actors-combat.md#phase-31-bow-comparison).
  [Paired GPU captures](actors-combat.md#normal-and-scatter-arrow-correction)
  now show normal and multi-target Scatter arrows. The [original recording](actors-combat.md#original-archertest-recording-december-26)
  identifies both bows and their trails. The paired lab checked release,
  hitstar, digits and mixer output. Repeat after the [endpoint correction](actors-combat.md#flight-distance-and-damage-timing-december-26)
  with matching target positions and physical audio output.
- [x] **3.1** Repeated the crossing on GPU. The returning ID no longer
  receives digits from impacts while absent.
- [x] **3.2** Paired moving-target chase, repeat, range loss and stop.
- [x] **3.2** Captured Phoenix under Cyclone through a render stall.
  Checked attack starts, paired results, saved gains and cancellation
  through the socket-free UI replay.
- [x] **3.2** [Live Thunder cast and footer drag](actors-combat.md#paired-thunder-and-bless-december-26).
  Selection persisted through 1105. Dragging cleared it without another cast.
- [x] **3.3** Reviewed the owner's six-kill sequence, tested transfer and
  early clear in regression, and observed two zero-kill cycles per skill.
- [x] **3.3** Checked normal-zoom KO placement, one live ranked
  Superman kill through server clear and transfer, and a separate
  interruption by logout with one active kill.
- [ ] **3.3** Correlate an actual rank announcement with a score change.
  On December 26, 31 Superman kills transferred on server clear.
  The lowest leaderboard score remained 71.
- [x] **3.4** Lethal RapidFire, ghost targeting, blocked revival, Revive
  Here, town and saved HP. See also [paired corpse fade](actors-combat.md#two-client-corpse-fade-and-respawn).
- [x] **3.4** Compared both views of a buffed death through revival.
  The first hit cleared Invisibility and death cleared Stigma. No safe
  boss fixture was available.
- [x] **3.5** Team Cure by ID, potion, resource checks, status expiry,
  saved HP, mana, skill EXP, inventory and positive training EXP. See
  progress21 in the combat report for saved weapon proficiency.
- [x] **3.5** Verified Cure on the actor and Invisibility and Stigma on
  the portrait through the right-click handler with scripted coordinates.
- [ ] **3.5** Repeat with a physical mouse, including a covered portrait.
  The [original portrait filter](sash-training-combat.md#team-targeting-and-rapidfire) excludes Cure.

**Exit** — Every tested action reconciles on both clients. Document timing
differences with timestamps and retain a reproducible case for each open gap.

## Phase 4 · Actors and rendering

- [x] **4.1** Capture two body and hair combinations, five equipment slots,
  nearby NPCs and WaterLord from a second player's view.
- [x] **4.1 sample** Verify [DivineHare forms 207 and 267](actors-combat.md#online-transformation-sample-december-22)
  with two casters and an online observer, including a jump and expiry.
- [x] **4.1 knockback** Match [signed pixel offsets](actors-combat.md#knockback-pixel-offsets)
  on four trajectories at five points during flight.
- [x] **4.1 Pheasant trajectory** Compare [both original flights](actors-combat.md#pheasant-shadow-during-flight-december-22)
  against five and six steps. Test the composed map and a blocked final cell.
- [x] **4.1 Pheasant poses** Compare [wing movement and landing](actors-combat.md#pheasant-wing-poses-december-22)
  relative to the shadow in the original diagonal flight.
- [x] **4.1 Pheasant** Resolve the [32-pixel vertical difference](actors-combat.md#resolved-an-npc-closes-the-sixth-cell-december-25):
  an NPC closes the sixth landing cell, as the original's code shows.
- [x] **4.1 assets** Sample six NPC types, three monsters and three more
  player forms in [eight directions](actors-combat.md#twin-city-arrival-and-appearance-samples-december-22).
  Document the [missing form 367 motions](content-coverage.md#transform-367-motion-family).
- [x] **4.1 NPC turn** Verify [GhostMaster turning on contact](actors-combat.md#npc-turns-on-contact-december-22)
  from the original player tile on the isolated server.
- [x] **4.1 NPC idle** Compare [standby loop timing](actors-combat.md#twin-city-npc-idle-timing-december-22)
  for GhostMaster, Conductress and TCCaptain with the original recording.
- [x] **4.1 attack recovery** Restore the [player fighting stance](actors-combat.md#player-stance-after-a-swing-december-22)
  and verify the return to idle from a second client on map 1038.
- [x] **4.1 repeated attacks** Verify the [four-swing cycle](actors-combat.md#repeated-player-attacks-december-22)
  and ten-second reset with a second player on the isolated server.
- [x] **4.1 airborne archers** Verify [Fly and bow attacks](actors-combat.md#airborne-archers-december-22)
  from both clients through server expiry. Transition clips and exact timing remain open.
- [x] **4.1 bow repeats** Confirm one local swing per normal bow shot
  across 31 airborne and 21 ground results, including misses (run93c).
- [x] **4.1 bow frame pacing** Repeat [52 shots through landing](actors-combat.md#bow-frame-pacing-december-22)
  without concurrent builds and measure late swing starts in both runs.
- [x] **4.1 airborne death** Verify [action 550 through corpse and ghost](actors-combat.md#death-while-elevated-december-22)
  on the victim and shooter clients against the isolated server (run95).
- [x] **4.1 Fly expiry** Verify [hover through the final descent step](actors-combat.md#standby-during-descent-december-22)
  after movement on both Windows clients (run96).
- [x] **4.1 airborne bow skills** Verify [three Scatter paths and four Rapid Fire arrows](actors-combat.md#bow-skill-traces-december-22)
  with XP Fly on both clients and reconcile target HP (run98c).
- [x] **4.1 unarmed player** Compare [hit, counterattack, stance and idle frames](actors-combat.md#unarmed-counterattack-frames-december-22)
  in two original recordings and verify the reaction change online (run99).
- [x] **4.1 Twin City jumps** Compare [two flat-ground jumps](movement-timing.md#twin-city-jump-projection-december-22)
  with 49 original frames and verify both peaks online from two clients (run100).
- [x] **4.1 bridge** Compare [five terrain shifts and shadow positions](movement-timing.md#twin-city-bridge-jump-and-shadow-december-22)
  on the original jump from (443,443) to (440,431). Map 1002 is flat here.
- [x] **4.1 raised terrain** Check [jump clearance and facing](movement-timing.md#raised-terrain-and-jump-direction-december-22)
  in both directions on map 1037 with two clients and a temporary map entry
  (run101d). Matching original footage over a raised scene remains open.
- [x] **4.1 player turn** Match [landing direction](movement-timing.md#facing-at-takeoff-and-landing-december-22)
  against three original frames and verify both turns on two clients in Twin City (run102).
- [x] **4.1 equipment** Audit [44 Super armor types](weapon-effects.md#passive-armor-and-super-equipment-december-22)
  across four bodies and compare +0 and +12 sets online. Check the Trojan
  weapon halo and class effect placement on both male bodies.
- [x] **4.1 idle** Compare [two player standby loops](actors-combat.md#player-idle-entry-and-recurrence-december-22)
  with flight54 and verify frame zero after combat on both Windows clients.
- [x] **4.1 replay** Capture Guard1 and Pheasant at the [Twin City camera tile](actors-combat.md#twin-city-pose-replay-december-26).
  Sample their world poses and replay multiple synthetic looks on one identity.
- [x] **4.1 Fly commands** Trace [takeoff and landing](actors-combat.md#standby-during-descent-december-22)
  to status changes and check clip selection, repeats and death interruption.
- [ ] **4.1** Match original idle, turn, movement, attack, transform and
  death frames for the expanded sample.
- [x] **4.2** Inspect the sword effect, shadows, labels and transparency
  in paired GPU captures with overlapping actors.
- [x] **4.2 assets** Require visible samples for [all eight Super gem effects](gem-effects.md#actor-replay-coverage-december-22).
- [x] **4.2 ordering** Check [Twin City bridge sections, noticeboard and crowded tiles](actors-combat.md#scenery-and-crowded-tiles-december-22)
  against the original layer and child insertion rules.
- [x] **4.2 online** Capture [two players at the Twin City noticeboard](actors-combat.md#online-twin-city-noticeboard-check-december-22)
  from a fixed observer camera. Measure the route with unlimited and capped FPS.
- [x] **4.2 NPC names** Compare [GhostMaster, Conductress and TCCaptain](actors-combat.md#twin-city-npc-names-at-the-original-camera-center-december-22)
  at (443,443) and verify stable green labels on the original server.
- [x] **4.2 guard** Check [Guard1 crossing behind GhostMaster](actors-combat.md#guard1-crossing-behind-ghostmaster-december-22)
  against two projected positions and the map 1002 noticeboard footprint.
- [x] **4.2 gate** Compare [weapon light through the Twin City arch](actors-combat.md#twin-city-gate-and-weapon-light-december-22)
  with the foreground texture masks at five recorded player cells.
- [x] **4.2 phoenix** Compare [two full-set Cool bursts](weapon-effects.md#two-recorded-phoenix-bursts-december-22)
  with the software preview.
- [x] **4.2 phoenix GPU** Measure [both male bodies in Twin City and in isolation](weapon-effects.md#windows-gpu-phoenix-comparison-december-23).
  Correct software depth writes.
- [x] **4.2 phoenix size** Match the [Job Center wing span](weapon-effects.md#job-center-wing-measurements-december-23)
  on both male bodies. Exact brightness and live observer playback remain open.
- [x] **4.2 steps** Inspect [two original players beside the steps](actors-combat.md#two-players-beside-the-twin-city-steps-december-22)
  through the first weapon light, name overlap and separated shadow.
- [x] **4.2 camera** Recheck the original arch and guard footage and confirm
  all three [NPC positions and looks](actors-combat.md#twin-city-pose-replay-december-26)
  in a new server session. The guards occupied a different tile.
- [x] **4.2 labels** Trace status alpha, death filtering and label anchors.
  Compare [two staged Windows GPU views](actors-combat.md#guard-behind-ghostmaster-on-the-windows-gpu)
  with the original guard crossing. Exact motion and blade angles remain open.
- [ ] **4.2** Verify [attachments](weapon-effects.md), [gems](gem-effects.md),
  shadows, transparency, name colors and occlusion in crowds and behind
  scenery. Compare matched camera positions and animation frames.
- [x] **4.3** Swap gear during movement, leave view, re-enter and change map.
  Check accepted and rejected shield changes from the observer.
- [x] **4.3** Force a [transfer during a pending load](dec16-online-transactions.md#map-transfer-during-an-appearance-load).
  Check the old label, prepared sounds, cold return and missing assets.
  Restore [Market NPC 430](content-coverage.md#market-npc-430).
- [x] **4.3** Measure [Windows audio output and returning armor](dec16-online-transactions.md#separated-return-and-remote-sound)
  with the two players on separate tiles.
- [x] **4.3** Verify [cold body loading](dec16-online-transactions.md#body-texture-on-the-first-frame)
  keeps the returning player's label and shadow from appearing ahead of the body.
- [x] **4.3** Verify [hair and helmet on return](dec16-online-transactions.md#hair-and-helmet-on-return)
  against the first draw of the cold armor texture on the original server.
- [x] **4.3** Verify [shared armor and different heads](dec16-online-transactions.md#shared-armor-and-different-heads)
  with three players and a delayed helmet texture.
- [x] **4.3 local** Measure [original Twin City arrival](actors-combat.md#twin-city-arrival-and-appearance-samples-december-22)
  and allow simple guard shadows during texture loading.
- [x] **4.3** Compare [the first remote body and hair frames on observer re-entry](dec16-online-transactions.md#original-observer-at-twin-city-re-entry-december-22)
  with the cold Rust return. The original shows a bare head for one sample.

**Exit** — No stale identity or equipment after a transition. Every missing
asset has a reproducible catalog entry and documented presentation behavior.

## Phase 5 · Items and progression

- [x] **5.1** Reconcile equipped IDs, drop and pickup, repeated potion use,
  full bags, undamaged repair rejection and lock persistence.
- [x] **5.1** Verify [two identical potions](dec16-online-transactions.md#identical-potions-on-run46)
  retain separate IDs across pickup, login and selective withdrawal.
- [x] **5.1** Check [delayed repair](dec16-online-transactions.md#delayed-repair-on-run47),
  invalid shop, charge, repeat rejection and persistence at login.
- [x] **5.1** Follow [combat wear](dec16-online-transactions.md#combat-wear-and-repair-pricing)
  across login, zero-price rejection, paid repair and a second login.
- [x] **5.1** Establish native [arrow pack merge and split behavior](dec16-online-transactions.md#arrow-packs-on-run51).
  Automatic merging is online. Splitting remains a lab-only server check.
- [x] **5.1** Verify [live durability updates](dec16-online-transactions.md#live-durability-updates-on-run52)
  at a whole-unit crossing and compare a same-unit fight with the next login.
- [x] **5.2** Reconcile silver, CP, Mall, bank, warehouse and sash transfers,
  insufficient funds, full bags and immediate exit after queuing.
- [x] **5.2** Verify [Mall cancellation](dec16-online-transactions.md#mall-cancellation-on-run48)
  at both prompts and [bank disconnects](dec16-online-transactions.md#interrupted-bank-writes-on-run47)
  after each write and before processing the settlement reply.
- [x] **5.3** Resolve the [Market fixture issue](dec17-online-followup.md#market-and-cleanup).
  Confirm server-created items at login and [track each ID](dec16-online-transactions.md#market-crafting-on-run45)
  through insertion, removal, enchantment, composition and both upgrades.
- [x] **5.4** Confirm [attribute points](attribute-points.md), promotion
  and skill learning after relog. Link proficiency and training evidence.
- [x] **5.4** Cross [levels 10 and 120](attribute-points.md#two-trojan-level-boundaries-on-run46)
  and compare derived stats, unspent points and persisted values at relog.

**Exit** — The server ledger explains every change. Rejected operations
leave balances and equipment intact. No synthetic inventory grants are needed.

## Phase 6 · Multiplayer, economy and social systems

- [x] **6.1 sample** [Paired Windows clients](dec16-online-transactions.md#graphical-journey-and-trade-recovery-december-26)
  checked invitations, rejection, shared EXP, Follow, portal separation,
  captain logout, re-forming under the second captain and dismissal.
- [x] **6.1 dismissal** [Both portraits cleared](#paired-social-checks-december-26).
  The [team dispatcher](item-lock-team.md) has no observed in-place
  leadership transfer. Keep the captain logout and re-formation check above.
- [x] **6.2 sample** Verified changed offers, cancellation, item and silver
  settlement, full bag refusal and disconnect with one player agreed.
- [x] **6.2 sample** [Inspected equipped gear and filled the final slot
  after the offer](#paired-social-checks-december-26). Both balances and
  ownership survived relog.
- [x] **6.2 currency** [CP for silver](#paired-follow-up-december-26)
  settled with a full bag. The safe-area follow-up confirmed the item
  ID, both inventories and both currencies after fresh login and in SQL.
- [x] **6.3–6.4 sample** [Paired social checks](#paired-social-checks-december-26)
  covered whispers, blocking, friendship, guild ranks, mentor and nobility.
- [x] **6.3 sample** [Seven channel shortcuts](#paired-follow-up-december-26)
  retained an unsent draft. Four PK modes applied and invalid input failed.
- [ ] **6.3** Exercise [PK targeting](pk-chat.md) with changing team and
  criminal status. Keep [experimental Unicode](unicode-text.md) separate.
- [ ] **6.4** Test [guild permissions](inventory-settings-guild.md),
  [mentor relationships](mentor.md), [nobility and social panels](nobility-social.md)
  with authorized and denied actions. Include an offline counterpart.

**Exit** — Participants agree on membership, messages and settlement.
Complete the private milestone with combat, loot, trade and fresh sign-in.

### Paired follow-up, December 26

An instrumented Windows build with the mentor refresh and slot anchor
joined the isolated journey1226pair server. Separate private profiles
and the local bridge kept this run independent of the regular client.
The probe invoked input and session handlers and muted the output device.
Logs and GPU frames are in private-validation/social26/round5.

* The [mentor retest](mentor.md#presence-changes-on-december-26) worked
  in both directions without opening the list. Channel 2111 rejected the
  ordinary guild member and the leader's notice reached that member.
* The channel shortcut handler kept Ready5 through 2000, 2001, 2003,
  2004, 2009, 2014, 2500 and back to 2000. The draft was never sent.
  PK modes 0, 1, 2 and 3 each appeared in session state. Mode 4 was
  refused and left 3 selected. No player was attacked in this test.
* I and C toggled Inventory and Status. After restoring focus and
  hovering the same Stancher slot, captures 3010103414, 3010106428,
  3010109804 and 3010113268 show the tooltip over the grid at
  1024×768, 800×600, 1366×768 and 1920×1080 respectively. Earlier
  captures with no tooltip do not establish a cause. The character
  remained at (464,329) through the panel checks.
* With 40 and 5 bag entries, the two characters traded 3 CP for
  15 silver. The first went from 10 CP and 899800 silver to 7 and
  899815. The second went from 0 and 75 to 3 and 60. Both clients
  and SQL agreed. Both CP balances persisted at login. The first
  character then died during the [terrain test](movement-timing.md#raised-terrain-and-jump-direction-december-22)
  before its new bag and silver could be sampled safely.
* In the separate round5/safe run both characters stayed in Twin City.
  LabDawn offered potion 771041 and 3 CP for LabBirch's 15 silver.
  After both logged out, SQL showed one copy with LabBirch. Both fresh
  sessions agreed on ownership, 22 and 4 bag entries, 759664 and 75
  silver, and 10 and 0 CP respectively. The server had already processed
  the test death before this run began.

### Actor and effect replay, December 26

The Windows actor export on the phase4-1226 mixed fixture produced
194 PNGs identical to the accept26 export. Across nine eight-by-eight
pose sheets a five-pixel sampling grid found foreground in every cell.
The sheets include forms 207 and 267, four base bodies, Pheasant,
Guard1 and an armed player. The seven gem effects from goldendragon
through moon each have at least one nonempty exported sample. These
checks catch blank or changed renders. They do not measure server
activation, crowd occlusion or frame parity with the original client.
See [the recorded arch crossing](actors-combat.md#scenery-and-crowded-tiles-december-22)
and [the bow speed comparison](actors-combat.md#original-archertest-recording-december-26).

### Paired social checks, December 26

Two instrumented Windows GPU clients used the isolated journey1226pair
original server through a local bridge. Commands drove client actions.
The logs and screenshots are under `private-validation/social26/extra/pair`.
These checks cover server results and selected rendered frames. Physical
input and synchronized original-client comparisons remain separate.

* A cross-map whisper arrived. A blocked whisper stayed out of the thread.
  After unblocking, the next message raised unread from one to two. Nearby
  reciprocal friend requests populated both lists. Logout changed the
  friend's status and both lists survived a server restart.
* The inspection screenshot shows the sword and armor. Team chat arrived
  on 2003. Both views show a peer portrait after acceptance and empty
  portrait space after dismissal. See the 30062051xx and 30062075xx frames.
* The Guild Director refused creation at level 40. At level 90 creation
  took 1,000,000 silver and established a 500,000 fund. A 20 donation
  produced 500,020 on both clients. Guild chat arrived on 2004. The member
  went from rank 50 to deputy 90 and sent a 2111 notice. After demotion
  the client refused another notice. Leadership transfer left ranks 50
  and 100, retained after login.
* Accepting mentor invitation action 8 produced reciprocal entries.
  On logout the friend status changed before the mentor status. A list
  request returned the offline mentor. After staggered logins an apprentice
  also appeared offline initially and online after refresh. Compare original
  refresh timing before changing presence handling.
* A 3,000,000 nobility donation left 900,000 silver. The reply showed
  ranking 0 and bonus 12. Donation persisted in both the client and SQL.
* At shop 3 the recipient had 39 items when the sender offered potion
  771041. A scripted five-silver purchase filled slot 40 during trade.
  Both clients still displayed the same offered ID. After both accepted,
  the trade closed. Fresh sessions and SQL agreed on 40 and 5 bag items,
  899,800 and 75 silver, and one copy of 771041 with the sender. This
  exercises settlement with a concurrent purchase via the session API.
* The [paid broadcast follow-up](pk-chat.md#broadcast) confirmed two
  deliveries, 5 CP each, and refusal at zero. Level 120 entered both
  with zero CP and after earning 10 CP through the server. SQL confirmed
  level 120 and 10 CP. Earlier balance-only SQL edits match the documented
  [fixture failure](inspection-trade.md). Use server rewards for CP.
  This result rules out a general level-120 admission failure. It does
  not diagnose unrelated timeouts.
* The [presence follow-up](mentor.md#presence-changes-on-december-26)
  adds a targeted Guide query on friend presence transitions.

## Phase 7 · World services and quests

- [x] **7.1 Inventory** [Cataloged](server-catalog.md#npc-service-inventory)
  1,543 configured records on 86 maps. Live checks covered link selection,
  cancellation, travel, buying, selling and server and translated dialogue.
- [x] **7.2 Sample** [Flower crafting and HillSpirit](#phase-7-online-checks)
  covered missing materials, relog, cancellation, consumption, turn-in,
  a persistent reward and a refused repeat.
- [x] **7.3 Sample** [Service checks](#phase-7-online-checks) covered owner
  gate crossing, training entry and return, Market socket refusal, both
  empty redemption branches in Twin City and the zero-PK prison exit.
- [ ] **7.1–7.3 Remaining checks** Resolve the unclassified dynamic NPC,
  test the remaining script branches and rebirth stages, and collect
  positive redemption, paid bail and scheduled Guild War results under
  the conditions below.

**Exit** — Each confirmed service has a tested route or explicit limitation.
No local quest completion, teleport, reward or timer substitutes for a reply.

### Phase 7 online checks

December 26, private lab phase7dec26. An instrumented Windows GPU client
used a new disposable character, the database-backed lab login service
and the supplied 5065 game server. The worker sent ordinary game requests.
Private logs, screenshots and the unmodified baseline inventory are under
`private-validation/server-lab/phase7dec26`. Position, level, rebirth,
funds and ownership were staged between sessions. Item prerequisites
came from temporary NPC 15140 action 501 chains. No player item rows
were inserted. Staging does not prove ordinary travel or acquisition.

**Quest and crafting.** The [flower script](dec16-combat-crafting-quests.md#flower-quest)
was unchanged. NPC 3610 moved from map 1020 to Twin City for safety.
Cancel 255 left the bag empty. Link 0 refused the empty bag. Using
722735 consumed the red set and created 722732. A second attempt then
requested the white flower. The nine remaining items survived login.
Using 722739 left only 722732 and 722736. Two successive link 0 replies
exchanged them for a single 722740, ID 770978. The next attempt again
requested the red flower. SQL and later sessions retained that same ID.
Shop 3 charged five silver for 1000000 and returned one on resale.

**Trial.** The [seal checks](dec17-guild-trials.md#second-rebirth-and-ghost-form)
ran at level 120 with one rebirth and ambient generators paused on 1700.
NPC 3605 offered no confirmation before materials were supplied.
Items 722723–725 produced the HillSpirit confirmation. Cancel and
relogin preserved all three. Confirming consumed one each and the live
actor list reported HillSpirit 500009 at (447,875). The server retained
only token 770978 after logout. Subsequent stages still require kills,
refinements and the corresponding server counters.

**Guild War.** The Guild Director created guild 2 and charged 1,000,000
silver. The right gate in map 1038 was database row 516075, runtime
105151. A non-owner click offered no controls. With ownership staged
to guild 2, clicking at (466,278) on the 1024×768 client offered entry,
opening and cancel. Link 1 opened it. The leader cancelled the close
prompt, walked from (224,178) to (221,179) and back, then closed it via
link 0. The jump across the closed gate stayed at (224,178). SQL showed
look 277 and 10,000,000 HP. The separate entry link moved the player
to (192,173), confirmed after logout. See the [gate profiles](dec17-gates-trials.md#siege-terrain).
Pole capture, scoring and rewards need an active event and opposing guilds.

**Travel and services.** The Market hall 968 cancel left the player in
Twin City. Conductress 10080 link 5 reached Market (291,236) without a
silver change despite the generic fare text. Artisan 1550 offered first
and second sockets. Choosing first socket then boots without worn boots
produced a refusal. See [successful socket operations](dec17-guild-trials.md#socket-creation-and-composition).
Market logout returned the character to Twin City. Redemption NPC 4450
is there at (413,381). Links 0 then 0 reported no detained equipment,
and 1 then 0 reported no ransom. Positive branches require a matching
detention record for the claimant.

Training NPC 805 at (350,335) appeared as runtime 104797. Links 0 then 0
charged exactly 1,000 silver and reached 1039 (544,475). Cancelling
600075 kept that position. Accepting returned the character to 1002
(430,380). On map 6000, prison director 10082 link 1 displayed fees.
At zero PK the director offered a free exit again after relog.
Accepting moved the player to 1002 (518,356) with unchanged silver.
Paid branches require PK thresholds 30, 100 or 300. The separate
[verification prison](server-prison.md) on 6002 was outside this test.

## Phase 8 · Audio, weather and environment

- [ ] **8.1** Listen on physical output to login, region music, ambient loops,
  footsteps, ranged hits, spells and potions. Compare near and distant actors,
  overlapping effects and transitions to another map.
- [ ] **8.2** Check sound and music independently, volume extremes, mute,
  saved settings, focus changes and absent audio output. Verify labels and
  checkbox spacing at the four phase 2 sizes.
- [ ] **8.3** Compare live weather, lighting, map effects, parallax and
  animated scenery. Check reset on transfer, death and sign-out.

**Exit** — Sound and weather follow current state without stale loops.
Record listening results separately from sample decoding and image checks.

### Phase 8 checks on December 26

The hidden Windows probe used an isolated copy of the supplied 5065 server
and no physical audio output. Evidence is under the ignored
`private-validation/server-lab/phase8dec26/` directory. The client and
NDSound hashes matched the REA 7.2.0 evidence in
[weather drawing](actors-combat.md#weather-drawing-december-24) and
[effects volume](world-ui.md#effects-volume-focus-and-output-device-december-24).

**8.1** Software mixer tests cover login cues, movement and effect selection,
distance gain, simultaneous hits, potion cues and weather loop replacement.
The new regional music test delays a decoder reply across a map change,
re-enters the same region, checks that only the current reply plays, then
mutes and leaves the world. Physical playback, relative loudness and
transition listening remain open.

**8.2** Options captures 3016995643, 3016999478, 3017003296 and 3017007818
show the music slider, switch and sound slider at 800×600, 1024×768,
1366×768 and 1920×1080 respectively. The labels and switch stay distinct.
Welcome chat originally covered Help and Close at the bottom of the panel.
The sliders moved independently to near minimum, then both reached maximum
with music disabled. The private settings file retained both gains at 1.0
and the disabled switch. A separate test loaded that file through
`View::load`, verified muted music and full sound, then restored full music
by enabling the switch (`reload.log`). Focus and stream-loss tests use simulated state.
An OS device unplug and audible focus recovery remain unverified.

**8.3** The new character entered map 1010 at (60,108). At 1920×1080
the sky ended in a black strip on the right (3017007818). After staging
the signed-out character in Twin City (438,443), the same window filled
normally there and after Conductress 10080 link 5 transferred the player
to Market (291,236). Compare 3017201575 and 3017209866. Logout returned
to Login.

### Phase 8 display corrections

The original map draw in Conquer.exe (same SHA-256 as above, REA 7.2.0
at 0x481933) clamps the map camera. On map 1010 the supplied puzzle is
3840×2304. Its separate sky starts at `data/map/puzzle/newbie/bg000.dds`
and has only 6×6 tiles of 256 pixels with scroll rates of 18% and 35%.
At (60,108) the 1920×1080 camera starts at (0,1204), exposing 384 pixels
beyond the sky on the right. Widescreen coverage is a compatibility choice.
Use the larger of the two ratios of viewport plus maximum scroll to
background extent, with a minimum scale of one. This keeps the same scale
throughout a pan, preserves the scroll rates and leaves the 800×600 and
1024×768 starter sky unchanged. The foreground and input projection stay
in map coordinates.

The original chat limiter (Conquer.exe 0x455121, 0x46e259 and 0x455c0c)
controls the visible lines. Our extra display rows extend Dialog10 into
those lines. The client now preserves the settings rectangle while drawing
chat and excludes it from Alt-click targeting. This is a local layout
choice. Neither correction changes server coordinates, messages or packets.

The rebuilt Windows probe created a fresh character on the isolated original
server. On map 1010 at (60,108), captures 3018190304, 3018194455,
3018198611 and 3018203295 show clear Help and Close labels with welcome
chat visible at all four sizes. Capture 3018204753 shows the full sky at
1920×1080 after closing Settings. The images are in the ignored
`private-validation/server-lab/phase8fix/b/ScreenShot/` directory.

The lab had no nonzero `cq_map.weather` presets. The 19 focused weather
tests passed and exported three frames each for rain, snow, sand, leaves,
fliers, fireflies and dandelions. These are software renders. Live packet
1016, lighting changes, animated scenery and original-client comparisons
remain open. For the live death check, preserve active weather through
death and revival. The original clears it on map exit.

## Phase 9 · Session reliability and integrated acceptance

- [x] **9.1** Exercise native [login and creation](login-ui-reference.md),
  server selection, invalid credentials, duplicate names, failed connection,
  loading cancellation and successful world entry. Keep online as default.
- [x] **9.2** Test interrupted reads, late replies, corrections and disconnect
  during admission, transfer, trade and combat using bounded fixtures and
  isolated sessions. Clear stale state and return to login on connection loss.
  Require manual sign-in. Never reconnect automatically or enter offline mode.
- [x] **9.3 online sample** [Two pairs on the original game server](dec16-online-transactions.md#two-player-online-journey-december-26)
  completed creation through trade and fresh login. All four saved
  characters and 29 items matched SQL. The second pair completed the
  sequence continuously.
- [x] **9.3 graphical sample** [Two fresh graphical logins](dec16-online-transactions.md#graphical-journey-and-trade-recovery-december-26)
  covered creation, movement, team, combat, loot, shopping, trade, portal,
  logout and explicit sign-in. SQL matched all 14 items. The harness used
  scripted inputs and session calls, forming the team early for shared EXP.
- [x] **9.3 packet review** Checked registration, movement corrections and
  transfer handling against [packet coverage](protocol-packets.md). Corrected
  the obsolete description of 74/86 cross-map handling.
- [ ] **9.3** Repeat the journey through visible controls with manual sign-in.

**Exit** — Both clean and interrupted sessions recover consistently. Resolve
state loss, duplication, crashes and incorrect map transfers before advancing.

### Phase 9 recovery checks

Two hidden Windows clients used a disposable copy of the supplied original
server. The probe selected the lab endpoint and drove the graphical frontend
and session requests with scripts. Server selection labels also have a
frontend test. The proxy only forwarded local game traffic and could close
one client's socket. No player account or live server was used. Logs and
the six-case loopback report are under the ignored
`private-validation/server-lab/phase9dec26/` directory.

- An incorrect password closed the account connection. A refused loopback
  endpoint and a cut during admission also returned to online login.
  Escape cancelled a pending account reply. A separate Escape after
  WorldReceived discarded the pending world load. The latter client still
  had no session, world job, textures, handoff or HUD snapshot 46 seconds
  later. Entry required another explicit sign-in.
- A duplicate LabDawn request originally returned silently to Details.
  After the fix the same request displayed “That character already exists!”
  on Details. Dismissing it and choosing LabCedar reached map 1010. SQL
  showed exactly one LabDawn and one LabCedar.
- Signed-out fixtures were positioned for each scenario. Cutting the game
  connection after Conductress 10080 link 5 started the Market transfer
  cleared the transfer and pending assets. The server recorded Twin City
  (430,380). A separate cut after a Pheasant attack saved 8 EXP and 68 HP.
  The next login showed those values, including the server's later damage.
- Both players bought one potion from shop 3. After both offered their
  potions and only LabBirch accepted, cutting LabBirch's connection closed
  LabDawn's trade and cleared both offers. Fresh sign-ins and SQL agreed
  on the first row below. A second trade with both approvals exchanged
  the items. The two then joined a team. Cutting the leader's connection
  cleared the other player's team. A further sign-in and SQL check matched
  the second row, with no active trade, team or prompt.

| Result | LabBirch potion | LabDawn potion | Silver per player |
| --- | --- | --- | --- |
| Interrupted | 770961 | 770960 | 95 |
| Completed | 770960 | 770961 | 95 |

The six loopback cases covered success, creation, rejection, partial account
input, a bad footer and cancellation. Regression tests cover the bounded
event queue, late dialog replies and the subtype 108 correction with its
138 acknowledgement. The separate live runs in 1.1 confirm both directions.

## Phase 10 · Production security

- [ ] **10.1** Document deployment boundaries, identity, session lifecycle,
  credential handling and logging. Select the production endpoint or gateway
  from the [audit security direction](5065-audit.md#security-direction-for-the-rewrite).
- [ ] **10.2** Implement TLS 1.3 with maintained libraries, verified server
  identity and protected authentication. Isolate the legacy lab connection.
  Check rejection of invalid identities, expired sessions and insecure fallback.
  *(Client-side `--modern` TLS 1.3 + `--tls-ca` + UTF-8 profile implemented
  with loopback `rustls` tests; live external modern server and expired-session
  / deployment-boundary review remain open.)*
- [ ] **10.3** Review access controls, log redaction, dependency updates,
  operational recovery and release signing. Repeat phase 9 through the secured
  endpoint and document the security review before public exposure.

**Exit** — Production requires authenticated transport and passes the same
gameplay checks. No credentials or private evidence enter release artifacts.

## Phase 11 · Performance and platforms

- [ ] **11.1** Establish hardware-specific budgets from repeatable cold and
  warm starts, Twin City crowds, repeated portals and mass combat. Record
  load time, median and p95/p99 frame time, peak RAM/VRAM and cache growth.
- [ ] **11.2** Profile stalls before changing loading, texture ownership or
  draw ordering. Repeat identical scenes, compare images and test sustained
  play for leaks. Record before and after values with hardware and settings.
- [ ] **11.3** Build Windows 11 x64 and [Linux](linux.md) executables. Track
  Debian, Ubuntu, Fedora, Arch and Bazzite separately. Test graphics, DPI,
  fullscreen, keyboard, mouse, IME, audio and an online session on each.

**Exit** — Publish measured results and untested configurations. A successful
cross-build alone cannot establish platform support.

## Phase 12 · Release candidate

- [ ] **12.1** Freeze a candidate revision and repeat the [compatibility cases](compatibility-target.md),
  negative packet fixtures, paired visual comparisons and two-player scenario.
  Record all unresolved differences with severity, impact and reproduction.
- [ ] **12.2** Verify the public source allowlist and inspect clean packages.
  Exclude private assets, server inputs, captures and secrets. Test installation,
  local asset discovery, authenticated updates, interrupted update and rollback.
- [ ] **12.3** Prepare release notes, supported systems, known limitations,
  operator recovery steps and a final evidence index. Hold release for any
  unresolved security failure, crash, state corruption or failed core session.

**Exit** — A clean installation passes the secured online scenario on every
claimed platform. Record the release decision separately from publishing.

## Verification and handoff

Use the pinned Rust toolchain and [tool guide](tools.md). On Windows run
the applicable commands from the repository root. Use the Linux equivalents
from the guide for native Linux verification.

| Check | Command | What it establishes |
|---|---|---|
| Rust changes | `./scripts/windows/verify.ps1 -Action Tests` | Format, tests and Clippy |
| Platform changes | `./scripts/windows/verify.ps1 -Action WindowsCheck` | MSVC type check |
| Windows executable | `./scripts/windows/verify.ps1 -Action BuildWindows` | GNU x64 link |
| Linux executable | `./scripts/windows/verify.ps1 -Action BuildLinux` | Linux build |
| Reference paths | `./scripts/windows/verify.ps1 -Action CheckReferences` | Local input locations |

For small asset edits use the targeted map audit. Record replay, visible GPU,
physical input, audio and original-server results independently. Use
**🟢 PASSED** only for checks actually run successfully. Mark remaining checks
open, failed or blocked and state why. For each handoff fill one row per case
and update the current task at the top.

| Task and date | Build and lab | Expected and observed | Check type and result | Evidence | Next action |
|---|---|---|---|---|---|
| 8.2/8.3 weather and sound settings · Dec 24 | 03129c1 + local changes, Windows GNU build | Original weather art and motion replace placeholder dots. Both sliders follow the native curves, effects mute when unfocused, a lost device is reopened | 🟢 PASSED · static analysis, tests and headless images only. Open: listening, alt-tab, unplugging, live weather | [weather](actors-combat.md#weather-drawing-december-24), [sound](world-ui.md#effects-volume-focus-and-output-device-december-24) | Listen and compare with the original |
| 4.2 Phoenix size · Dec 23 | Offline Windows, Job Center (48,62) | 229 px on both male bodies vs 224 recorded, previously 164 on body 3 | 🟢 PASSED · wing span | [Matched floor](weapon-effects.md#job-center-wing-measurements-december-23) | Check residual brightness and live observer playback |
| 4.2 Phoenix GPU · Dec 23 | 03129c1 + local changes, offline Windows probe | Before resizing, isolated centers within 4 px of the original midpoints on bodies 3 and 4. Neither burst repeated | 🟢 PASSED · GPU readback and software tests | [GPU comparison](weapon-effects.md#windows-gpu-phoenix-comparison-december-23) | See Job Center comparison above |
| 4.2 Phoenix · Dec 22 | 03129c1 + local tests, recording 014848 | Both bursts brighten after the floor flash and fade by 2.5 s. Software centers differ by 5–20 px | 🟢 PASSED · timing and one-cell placement check | [phoenix](weapon-effects.md#two-recorded-phoenix-bursts-december-22) | Match GPU brightness and position |
| 4.2 Gate · Dec 22 | 03129c1 + local tests, recording 014523 | Stone covers both sides, then opens on the left as the player crosses the arch | 🟢 PASSED · original video and ten texture samples | [gate](actors-combat.md#twin-city-gate-and-weapon-light-december-22) | Match GPU and gem frames |
| 4.1 Bridge · Dec 22 | 03129c1 + local tests, recording 205800 | Five vertical shifts agree within 1.1 px after horizontal alignment. The original shadow stays near the ground anchor | 🟢 PASSED · original video and movement regression | [bridge](movement-timing.md#twin-city-bridge-jump-and-shadow-december-22) | Match a raised scene |
| 4.2 Guard · Dec 22 | 03129c1 + local tests, recording 205800 | Guard1 passes behind GhostMaster with the board behind both | 🟢 PASSED · original video and map regression | [crossing](actors-combat.md#guard1-crossing-behind-ghostmaster-december-22) | Match crowd and gem frames |
| 4.1 Idle · Dec 22 | 8fec1c5 + local edits, run111 probe 113 | Both views started idle at zero after about ten seconds | 🟢 PASSED · online pose logs, 774 tests, Windows check and build | [idle](actors-combat.md#player-idle-entry-and-recurrence-december-22) | Match remaining forms |
| 4.2 Steps · Dec 22 | Original social recording, part 2 | White labels, overlap, weapon light and shadow visible | Open for matched crowd frames | [steps](actors-combat.md#two-players-beside-the-twin-city-steps-december-22) | Match camera and gem timing |
| 4.3 Observer return · Dec 22 | Original social recording, part 2 and run53 | Name, body and hair at samples 5, 9 and 10. Rust holds the cold first draw for hair | 🟢 PASSED · recorded comparison | [return](dec16-online-transactions.md#original-observer-at-twin-city-re-entry-december-22) | Retain the documented loading difference |
| 4.3 Shared armor · Dec 22 | run60 observers 60 and 60b | Draws without Gamma's helmet fell from 48 to zero. Alpha stayed visible | 🟢 PASSED · three sessions, GPU, SQL and tests | [shared armor](dec16-online-transactions.md#shared-armor-and-different-heads) | Compare original timing |
| 4.3 Head textures · Dec 22 | run53 observers 59 and 59b | First draw had armor plus hair or helmet. Removing the helmet restored hair | 🟢 PASSED · online GPU, SQL and queue tests | [head textures](dec16-online-transactions.md#hair-and-helmet-on-return) | Compare original client timing |
| 4.3 Cold return · Dec 22 | run53 observer58 | Label and shadow waited for armor. Hair loaded one draw later | 🟢 PASSED · online GPU and stream tests | [body texture](dec16-online-transactions.md#body-texture-on-the-first-frame) | Compare native timing |
| 4.2 Damage · Dec 22 | run57 observer57b | Server hit 4650 appeared as four digits through impact and fade | 🟢 PASSED · online GPU | [four digits](actors-combat.md#four-digit-damage-on-run57) | Compare original at the same age and zoom |
| 4.2 Damage · Dec 22 | run53 observer56 | CountB mesh scale restored on a WaterLord hit | 🟢 PASSED · online GPU and geometry tests | [digits](actors-combat.md#floating-damage-size-december-22) | Match a multi-digit original frame |
| 4.3 Transfer · Dec 22 | 8fec1c5 + edits, run53 | Late sword load left Market clear. Return loaded armor 131009 | 🟢 PASSED · two sessions, GPU, SQL and regression | [transfer](dec16-online-transactions.md#map-transfer-during-an-appearance-load) | Check first frame |
| 4.3 Return · Dec 22 | run53 observer55 | Separate armor visible. Sword and boxing audio reached Windows | 🟢 PASSED · GPU and process meter | [return](dec16-online-transactions.md#separated-return-and-remote-sound) | Compare first frame |
| 4.3 Missing profile · Dec 22 | run53 Windows rebuild | NPC 430 appeared with foot03 and left on transfer | 🟢 PASSED · online frame and asset test | [profile](content-coverage.md#market-npc-430) | Compare with original camera |
| 5.1 Durability · Dec 22 | 8fec1c5 + local edits, run52 | Slot 4 reported 7000 → 6999 during combat. Further wear to 6996 appeared at login | 🟢 PASSED · headless, SQL and tooltip test | [threshold](dec16-online-transactions.md#live-durability-updates-on-run52) | Compare visible warning effects during Phase 4 |
| 5.1 Arrows · Dec 22 | 8fec1c5 + local edits, run51 | Returning 98 to a bag with 44 produced 100 and 42 | 🟢 PASSED · session and SQL | [merge](dec16-online-transactions.md#arrow-packs-on-run51) | Compare login bursts with original |
| 5.1 Split · Dec 22 | run51 | 45 became 33 and 12, visible only at relog | Server persisted, live refresh open | [split](dec16-online-transactions.md#arrow-packs-on-run51) | Keep manual split out of UI pending client evidence |
| 5.1 Wear · Dec 22 | 8fec1c5 + local edits, run49 | 1599 → 1598 at login, zero-price repair left blade and silver unchanged | 🟢 PASSED · headless and SQL | [pricing](dec16-online-transactions.md#combat-wear-and-repair-pricing) | Observe longer fight |
| 5.1 Paid repair · Dec 22 | run50 | 7099 → 7096 → 7099 on same ID, 27 silver charged | 🟢 PASSED · headless, relog and SQL | [repair](dec16-online-transactions.md#combat-wear-and-repair-pricing) | Check mid-session notification |
| 5.1 Repair · Dec 22 | 8fec1c5 + local edits, run47 | 700 held during pause, 1599 after reply, 43 silver spent once | 🟢 PASSED · session, login and SQL | [repair](dec16-online-transactions.md#delayed-repair-on-run47) | Capture combat wear |
| 5.2 Bank · Dec 22 | run47 | Interrupted deposit and withdrawal each settled 321 once | 🟢 PASSED · post-write stops, login and SQL | [bank](dec16-online-transactions.md#interrupted-bank-writes-on-run47) | Reuse in recovery tests |
| 5.2 Mall · Dec 22 | run48 | Both cancellations kept 50 CP, control purchase left 24 | 🟢 PASSED · scripted UI, session and SQL | [Mall](dec16-online-transactions.md#mall-cancellation-on-run48) | Physical input in integrated run |
| 5.4 Level · Dec 22 | 8fec1c5 + local edits, run46 | Level 11 HP 372, level 121 HP 3922 and three free points | 🟢 PASSED · headless, login and SQL | [levels](attribute-points.md#two-trojan-level-boundaries-on-run46) | Carry results into longer sessions |
| 5.1 Same type · Dec 22 | run46 | 770961 stayed stored and 770962 returned to bag | 🟢 PASSED · headless and SQL | [potions](dec16-online-transactions.md#identical-potions-on-run46) | Establish native stack support |
| 4.1 Appearance · Dec 22 | 8fec1c5 + local edits, run45 | Five slots visible, temporary shirt during swaps | 🟢 PASSED · paired GPU sample | [observer](dec16-online-transactions.md#observer-during-equipment-changes) | Match original transforms |
| 4.2 Crowd · Dec 22 | run45 | Sword effect, shadows and labels visible near WaterLord | 🟢 PASSED · GPU sample | [crowd](dec16-online-transactions.md#observer-during-equipment-changes) | Compare scenery and gem effects |
| 4.3 Return · Dec 22 | run45 | Shield present after accepted swap, absent after rejected one | 🟢 PASSED · observer state | [return](dec16-online-transactions.md#observer-during-equipment-changes) | Cold load and audio |
| 5.1 Bag · Dec 22 | run45 | Same potion ID recovered, two uses consumed one, 40 slots held | 🟢 PASSED · online | [bag](dec16-online-transactions.md#storage-and-purchases) | Stack split |
| 5.2 Storage · Dec 22 | run45 | Sash returned 770975, bank 200 survived login, Mall charged 16 CP | 🟢 PASSED · online and SQL | [storage](dec16-online-transactions.md#storage-and-purchases) | Cancel and interrupt after write |
| 5.3 Market · Dec 22 | run45 | Blade 770960 retained +1 and 51 HP through both upgrades | 🟢 PASSED · online and SQL | [craft](dec16-online-transactions.md#market-crafting-on-run45) | Keep factory setup for future runs |
| 5.4 Progression · Dec 22 | run45 | Profession 11, skill 1015 and separate strength spend persisted | 🟢 PASSED · relog and SQL | [stats](dec16-online-transactions.md#promotion-and-points) | Cross level boundary |
| 3.1 RapidFire · Dec 22 | 8fec1c5 + local edits, bowpair22 | Both received 41, digits summed to 41 across a 500 ms stall | 🟢 PASSED · paired state | [late](actors-combat.md#paired-windows-sessions-on-bowpair22) | Compare actual frames |
| 3.1 Target exit · Dec 22 | p3run22 | No stale tens on return at 2177 ms, HP 20000 → 19960 once | 🟢 PASSED · GPU draw trace and SQL | [return](actors-combat.md#rapidfire-crossing) | Use wider framing for a visible target |
| 3.2 Stall · Dec 22 | p3run22 | 12 Phoenix results during Cyclone, attack intervals 829 and 838 ms across stall | 🟢 PASSED · GPU, event timestamps and SQL | [stall](actors-combat.md#scored-xp-and-stalls) | Live aimed cancellation |
| 3.3 Interruption · Dec 22 | p3run22 | Exited with 1 active KO, next login both counters 0 and rank bonus 3 | 🟢 PASSED · next login | [interruption](actors-combat.md#scored-xp-and-stalls) | Rank announcement still open |
| 3.3 Rank · Dec 22 | p3run22 | Attribute 22 = 3, one active kill transferred once | 🟢 PASSED · paired events and frames | [XP](actors-combat.md#scored-xp-and-stalls) | Capture rank change |
| 3.4 Buffs · Dec 22 | p3run22 | Both views agreed through death, ghost and human return at 492 HP | 🟢 PASSED · paired GPU and SQL | [death](actors-combat.md#team-casts-and-buffed-death) | Boss conditional on safe fixture |
| 3.5 Targeting · Dec 22 | p3run22 | Actor Cure +20, portrait 1075 and 1095 on same ID | 🟢 PASSED · scripted UI and 1105 | [team](actors-combat.md#team-casts-and-buffed-death) | Physical pointer |
| 3.1 Disengage · Dec 22 | bowpair22 | Stop at 868 ms preserved four tens on both clients | 🟢 PASSED · after acceptance | [stop](actors-combat.md#paired-windows-sessions-on-bowpair22) | Check interruption before result |
| 3.1 Scatter · Dec 22 | bowframes22 | Both clients saw three trajectories per cast, 1/10/1 and 1/9/1 | 🟢 PASSED · paired GPU and results | [flight](actors-combat.md#normal-and-scatter-arrow-correction) | Check audible onset and reference timing |
| 3.1 Arrow · Dec 22 | bowframes22 | Normal arrow visible between players, five matching results, HP fell by 97 | 🟢 PASSED · GPU and paired results | [flight](actors-combat.md#normal-and-scatter-arrow-correction) | Compare release and contact with original |
