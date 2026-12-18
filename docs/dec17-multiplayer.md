# December 17 multiplayer checks

Rechecked SHA-256 before using the repository's REA 7.1.0 decompilations.

| File | SHA-256 |
| --- | --- |
| Conquer.exe | 97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89 |
| MsgServer.exe | 38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351 |
| Guide.dll | 35373748CA2A55322FA77140C3B818D79E7C4C1CDED85ADD70CFC73417C58761 |

Two disposable Rust clients used the private loopback server with the supplied
binaries under Wine. The test database provided levels, professions, locations,
appearance, quest state, tutor credit, transfers and prerequisites. These tests
exercise actual packets and server scripts. They bypass normal acquisition,
travel and some progression. No live accounts or working server data were used.

## Combat and Guild War

The [impact timing evidence](actors-combat.md) at Conquer 0x4e6e34,
0x492b93 and 0x4921e2 applies to 1105. Damage numbers now check each
impact's own one-second display interval. This removes the competing
three-second cutoff from receipt. A synthetic 3.5 s flight exercises the
late case. Actual flight cadence, ranged and XP skills still need comparison.

On map 1038 two adjacent players saw the same 1022/2 hit for 14 and the
victim's HP fell from 93 to 79. A separate run reached zero HP with flag
0x20, then ghost flag 0x400. After the revival wait, 1010/94 returned
the player to Twin City (438,398) with 97 HP and flags cleared. This
covers network state, without verifying animations or balance.

MsgServer 0x484083 constructs 1109. Conquer 0x4e5fdb dispatches on +22.
Type 10 reads the appearance at +20 divided by ten for the NPC model,
overrides the name with the first packed string at +26 when present,
and applies +8 and +12 to the role. The latter goes to 0x4b7cce with
attribute 1 as in creature health initialization. The rewrite reads
maximum/current respectively. Both were equal in the observed records.
The gate uses the terrain branch. Observed profiles on 1038 were

| Object | Type / sort | Appearance | Tile | HP |
| --- | --- | --- | --- | --- |
| Pole | 10 / 17 | 1137, npc.ini NpcType113 | 84,99 | 20,000,000 |
| Left gate | 26 / 21 | 251, terrainnpc.ini NpcType25 Dir1 | 163,210 | 10,000,000 |

The right gate at (223,177) uses 277 in cq_dynanpc. Selection reuses the
terrain mask for gates and model picking for the pole. The pole label uses
a creature health bar. Only these profiles on 1038 can submit a basic
attack through this new path. Furniture removal still requires sort bit
32. The two clients submitted separate attacks through MsgServer 0x476bd8.
In a follow-up, the left gate took three 28-point hits. On reconnect
the 1109 current field was 9,999,916 and the maximum stayed at 10,000,000.
Conquer 0x4be685 uses 0x4b7cb4 and 0x4b7cce to subtract received damage
(+24) from attribute 1 down to zero. The rewrite keeps the original packet
intact and replaces displayed health on the next spawn update. In a second
run the gate received 28, 0 and 28 and its tracked HP reached 9,999,860.
The pole showed no confirmed loss. The client routes PK and Team clicks
through normal attack approach and reserves Peace and Capture for NPC
contact. This input choice and applying non-healing spell results to
structures still need comparison. Server tasks 5030101 and 5030103
check gate ownership and rank. Scoring, destruction, collision, repeat
timing, ownership changes, alliances and prizes remain unverified.

## Delivery and training

The [quest evidence](dec16-combat-crafting-quests.md) was checked with
a level 18 character. GeneralChan's choice at 8901285 starts delivery.
The rewrite clarifies that label and retains its 2032 link. The server
issued 721134, Private added 721135, ChiefWu exchanged both for 721133
and GeneralChan took the reply and gave 410057. Lab positions were staged
between logins. The bag hints use these receipts and the supplied NPC
positions. Travel and visual layout remain unchecked. See also the
[training reply sizes and settlement check](sash-training-combat.md).

## Promotions and rebirth

The read-only hints extend [promotion feedback](dec16-online-transactions.md)
and use confirmed attributes 13–17 and 23. The supplied cq_action chains
include 10000–10105 and 10871–10925 (Taoist), 10120–10225 (Warrior),
10700–10816 (Trojan), 40000–40161 (Archer), and 50700–50952 for later
ranks. The level 70 branches consume 1080001. Archer 40140–42 checks
profession 44, strength 68 and agility 235. Requirements shown are partial.
The server still decides eligibility, fees, inventory and all skills.

* Market 300500 runs task 300500 through 303300 and the ordinary path
  through 303650, 303200 and 9509000. It checks three free spaces and
  item 721259. The level checks include 302530/610/715/930 at 120 and
  303350 at 110 for profession 135. The level 120 Trojan fixture chose
  Trojan, small build and Phoenix. Actions 700510, 302544–546 and 302595
  lead to the gem, profession 11 and skill processing. The session received
  level 15, rebirth 1, 72 unspent points and skill 3050.
* NPC 3600 on 1020 checks 5031000–4 including quest statistic (61,0).
  The isolated fixture was advanced to level 120, profession 15 and
  stage 4 for this check. The same-class small build route passed
  5036010–17, 5036065, 5036070 and 5036075–78. The session received
  profession 11, level 15, rebirth 2, 42 points and skills 3050 and 9876.
  Other class pairs, blessed rebirth and the full trial chain remain open.

Choice translations retain each offered 2032 link. For example, the two
ambiguous English labels Warriors and Soldiers lead to jobs 11 and 21
respectively (302545/302558 and 5036077/5036117). No client-side class
or item change occurs on selection.

## Housing

Housekeeper 30156 in Market accepted permit 721170 and 300,000 silver
(410060–76). Upgrade 410270–93 consumed 721174 and 500,000. The database
showed mapdoc 1099, res_lev 2. Entry initially left the player in Market.
After a lab restart, 410250 transferred the owner to 1099 at (51,80).
This does not establish when an uninterrupted server activates the upgrade.
The [furniture flow](inventory-settings-guild.md) for 721181 gave a 2031
placement offer. Placing at (52,80) consumed the item and returned 2030
with type 25, sort 32 and look 51. A spouse used 410260 to visit. Both
saw the same ID and both lost it when the owner removed it. Visitor
permissions outside that case and interactive placement need comparison.

## Mentors and marriage

Reused [Guide.dll evidence](mentor.md) including 0x1000bfdc, 0x10006122
and 0x1000bbaf. A 2065 recruitment produced action 8 for the invitee.
Acceptance and 2066 queries populated both rosters. A later check at
mentor level 130 showed 24 shared points in the apprentice's roster.
The separate 2066/6 master-power pair remained unavailable in the
snapshot. A later 2066/1 on login with a level 100 mentor carried 9 at
+20 and 999999 at +24. Conquer 0x4c7d66 handles these separately.
The rewrite uses the online roster share for icon 44 until an explicit
2066/6 update or clear from Guide 0x100010f8. It never treats the roster's
+24 field as total power. The isolated client snapshot contained icon 44
and 9 shared points. This fallback is a presentation choice. Tooltip
appearance, actual damage benefit and live action 6 remain unverified.
Using disposable cq_tutor_access credit [600,1,100], 2067 claims for
stone, blessing and EXP reduced the reported balance to [0,0,0].
The inventory gained 730001. This does not verify accrual, daily ranking
or precise EXP and blessing duration.

In Market, Marriage Stone 390 led through 5042506, 600088–89 and
400000–12, including level check 400005. The observed 1010/116 value
1067 starts player selection. Conquer 0x4be685 handles 1022/8 by resolving
the proposer at +8 and posting 0x42c. MsgServer 0x476bd8 dispatches
8 and 9 to 0x4270a2 and 0x4271cf. The rewrite reuses the invite cursor
and confirmation UI, rechecks a nearby human and requires a matching
pending proposal for acceptance. The existing worker stamps the
32-byte interaction with hero/peer at +8/+12 and action at +20.
Declining dismisses locally. Exact cursor art and refusal behavior
have not been compared.

MsgServer 0x47620d builds packed 1015 strings. The two sessions confirmed
command 6 at +8, local identity +4 and one spouse name. Apply it only to
that character and update the next world snapshot. A server announcement
alone never changes spouse state. Marriage and divorce both changed the
two clients' character data without relogging. The supplied Marriage Stone
did not offer 600090. Its 600089 links to 1000013. Stars 600055 at
(73,173) offered divorce via 1214900, 1214910, 1214940 and 1214950–55,
checking 1088001 and 1088002 before action type 1024. The client shows
the materials there and preserves the server's confirmation order.

## Follow-up on gates, projectile targets and NPC choices

Rechecked the executable hashes above. Conquer 0x4e5fdb puts type 26 on
the terrain path, reads the direction from appearance modulo ten and
uses the packed name when present. The common tail applies maximum and
current HP. The terrainnpc.ini entries 24/25 and 27/28 point at the two
states of wall-l and wall-r. Server tasks 5030121 and 5030140 use
251 and 241, and 5030186 and 5030200 use 287 and 277. The rewrite now
places the same health label used by the pole above the gate sprites.
The fallback text “Gate” and exact vertical placement are local choices.
The existing terrain hit mask still controls hover. No collision change
is inferred from the sprite shape or a local zero HP reading.

For 1105 playback 2, the tracking path at 0x492b93 needs a live target
position. The client now refreshes a structure tile index from each
NPC snapshot. This fixes the earlier loss of projectiles aimed at
structures outside the moving actor list. A synthetic test covers
arrival and removal in flight. It does not establish that every spell
can hit structures on the server.

The following hints use the supplied cq_action and cq_itemtype tables
and the existing 2031/2032 path through MsgServer 0x482f8e and 0x4836c9.
All choices keep their server link. None of the hints grant rewards.

* 302516–526 and 5036012–6045 check final professions 15, 25, 45, 135
  and 145. Only the first rebirth route for 135 uses the level 110
  exception. The second still checks 120. The display also reports the
  available bag slots. The trial stage is not inferred from level.
* 40131 and 50710/30/60/80 reference Meteor 1088001. The last Archer
  promotion sets profession 44 before 40131. The hint describes the
  material, without implying a particular failure outcome. 40160,
  50820, 50850, 50900 and 50950 remove by the Moon Box name 月光宝盒.
  The hint counts the 32 matching IDs from this snapshot, in the bag only.
* GeneralChan 8901286 leads to 8901265/67 for levels 15 through 20.
  8901275 checks 410302 and 8901277 offers the turn-in. 8901280 removes
  the blade and 8901281 adds 32,000 EXP. Label and bag tests cover this
  branch. Only the separate delivery branch was exercised live.

## Composition slots

Rechecked MsgServer 0x42373f using Docker REA 7.1.0. It calls 0x451c30
and returns true for categories 4 and 5. In the equipment branch of
0x46ad54 the first gem check starts at +5 and the weapon predicate
selects the second gem check. See [Compose materials](dec16-combat-crafting-quests.md)
for Conquer 0x41b2eb and 0x41b6b4 and the independent stone path.
The 2036 action 0 validator and both UI input methods use the same
equipment gem count. Image511 and the two control positions now follow
that count. Replacing the main item clears excess selections only.
These are UI and validation tests. No additional live composition,
rebirth, gate destruction or reward transaction was performed.

## Ranking messages and gate repairs

The follow-up rechecked the hashes at the top of this file. Docker REA
7.1.0 shows MsgServer 0x44f983 iterating ranked entries 1 through 5,
formatting STR_TOP_LIST_dsd from ini/Cn_Res.ini and sending 1004 via
0x458669 as SYSTEM to ALLUSERS. The first message uses channel 2108,
subsequent messages 2109. Keep their order and text. Neither a list
of local hits nor a guild roster establishes the score.

Conquer 0x4d3bc3 calls 0x4c774e to clear on 2108. Both channels append
via 0x4c77a7 and reset the display timestamp. 0x4c77fa draws yellow
text at screen width minus 300, starting at y=5 plus one row, with
five pixels of spacing and a 60,000 ms inclusive lifetime. The rewrite
uses the 12px chat font and removes stale rows on transfer or timeout.
Only the native SYSTEM/ALLUSERS pair is treated as a ranking. The tests
cover reset, order, bounds and timeout. Live war scoring, font match
and the interaction with the minimap still need comparison.

Gate NPC responses go through the existing 2031/2032 link check.
Tasks 5030150–157 and 5030210–216 check ownership via their callers,
leader rank and 100,000 guild silver. The rewritten confirmation makes
the price explicit. Tasks 402770–771 and 402790–791 delete the damaged
gate and create a closed gate at (163,210) or (223,177). The replacement
1109 supersedes an old gate at that tile even if the old despawn is late.
The old ID is no longer a combat target. Both the initial projectile
estimate and the tracked flight use the structure tile when present.
See the [missile evidence](dec16-combat-crafting-quests.md) for 0x492b93.
Server tasks 5030160–161 and 5030220–221 use an open appearance and
100 life after damage. Do not assume zero HP is the new appearance,
change collision from an estimated hit or charge the guild locally.

## Rebirth, composition and sharing follow-up

* First rebirth options 9519141–144 lead to the two branches and help.
  9519153 and 9519163 lead to 5100100, which checks two free spaces.
  5100101 checks item 721259. 5100110–151 check final promotion and
  level, with 110 for job 135. Ordinary 303650 checks three spaces.
  The display distinguishes both and preserves the offered link on the
  confirmation. Actions 5100245–251 recheck the stone and perform the
  equipment selection server-side on the tested script path. This pass
  inspected the scripts without performing a live blessed rebirth.
* In MsgServer 0x46ad54, the non-weapon branch compares both equipment
  subtypes via 0x4513ae (item ID modulo 1,000,000 divided by 1,000).
  The bow check 0x426736 and 0x4285e1 with 0x45134b further restrict
  main families 500 and 421 respectively. The restrictions are directional.
  Stones bypass the subtype check. Both UI confirmation and the session
  use the same validator before submitting 2036. Client comparisons
  at 0x41b2eb and 0x41b6b4 are documented in the composition notes.
* The mentor panel now respects explicit 2066/6 removal even when
  2066/1 still lists a positive share. The roster fallback is limited
  to an online mentor. A late 2065/16 for a different mentor cannot
  remove the current fallback icon. See [sharing](nobility-social.md)
  for Guide 0x100010f8 and Conquer 0x4c7d66. No combat bonus is applied
  locally. Verification in this pass used packet fixtures only.
