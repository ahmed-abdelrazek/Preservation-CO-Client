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
No HP loss was confirmed for either structure. Active siege scoring,
damage refresh, destruction, collision, repeated attacks, ownership changes,
alliances and prizes remain unverified or incomplete.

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
snapshot. Status icon 44 and actual damage benefit remain unverified.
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
