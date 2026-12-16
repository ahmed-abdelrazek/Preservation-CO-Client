# Combat, guilds, progression and transactions

See [the December 17 lab results](dec17-multiplayer.md) for subsequent
combat, siege, promotion, rebirth, housing and relationship checks.

The supplied executables were rechecked against the SHA-256 values in
[the December interaction notes](dec16-interactions.md). The project
REA 7.1.0 image supplied fresh decompilations of MsgServer 0x467b25,
0x468c22, 0x42cbe2 and 0x4393b8. Other paths reuse the evidence linked
below for the same binaries.

## Combat presentation

The [1105 receiver and playback evidence](actors-combat.md) covers
Conquer 0x4e6e34, role effects at 0x4921e2 and projectile arrival at
0x492b93. Iterate the received list, including rows beyond index 15.
The count at byte 16 is bounded at 82, with twelve bytes per target
from offset 20 and a twelve-byte tail. The renderer budgets one full
packet of visible target numbers per frame. Missing actors consume
no numeric display slots. The overall effect budget stays at 128.
RapidFire retains its special first-target split. This changes only
presentation of server results. The 82-target regression uses synthetic
actors and does not establish crowded PvP performance.

## Guild Director and first Trojan promotion

The existing [Director flow](inventory-settings-guild.md) sends 2031
contact, then 2032 replies using the offered link and input size.
On NPC 10003, action 10291 offers task 10061. Row 10371 requests a
15-byte name for task 10062, which reaches 10373 type 704. The
label now reads “Transfer leadership”. Creation, dismissal, contribution
and member-name prompts use local English descriptions. Link IDs and
authority are unchanged. The test guild was created by a level 100
fixture with enough silver for action 10330. An invitation was accepted
and both clients reported two members. The second member went from rank
50 to 90 to 50, then to 100 after transfer. The first member returned
to 50. Both saw the new leader after 1107/12 refresh.

NPC 10022 on map 1004 at (44,33) starts task 10260. Actions 10700–10712
check profession 10 and level 15. Task 10261 uses 10720–10724 to check
Strength 28, Agility 10 and Vitality 10 before changing profession to
11. Action 10726 teaches skill 1015. The client adds unmet requirements
using received attributes 16, 17 and 15. A disposable character with
the prerequisites selected the offered promotion and received profession
11 and skill 1015 in the same session. The new hint is a local convenience.
The level-up notification resets on fresh initialization. Rebirth state
and level reductions have synthetic coverage only.

## Items and economy

* [Inventory services](dec16-combat-crafting-quests.md) use 1009 with
  equipment at +4, material at +8 and action at +12. Both 0x467b25
  (19, DragonBall 1088000) and 0x468c22 (20, Meteor 1088001 or 1088002)
  call 0x42cbe2 with NPC type 6 and maximum axis distance 20. The
  level path also calls 0x4286c1. The session checks the currently
  visible NPC set before queuing. At the type-7 socket artisan, both
  Improve requests previously left all items unchanged. Beside NPC
  10019 they consumed the corresponding materials and changed type
  410003 to 410013 and then 410016. These observed results are not
  guaranteed for subsequent attempts.
* [Socket and training notes](dec16-interactions.md) describe 1027.
  At NPC 35 in Market, server updates changed slot one from 255 to
  1 and back to 255. Removal did not return the gem. Enchantment
  added 13 HP. Composition consumed two +1 stones and set the same
  item to +1. The enchantment persisted through both Improve steps.
* [Warehouse messages](protocol-packets.md) retain 1102 for inventory
  and 1009 actions 9–11 for savings. Opening storage and requesting
  the balance now reserve queue space together. Deposits and withdrawals
  reserve their refresh the same way. This does not guarantee delivery
  after disconnect. A shop purchase cost five silver. Both 100-silver
  banking directions and storage and retrieval of the same item passed.
  At Twin City shop 1, a 1009/14 repair restored the same test item's
  durability from 700 to 1599 and reduced the balance by 43 silver.
* [Booth purchase](inspection-trade.md) uses 1108 for the listing and
  1009/24 for submission. MsgServer 0x4393b8 checks both balances,
  seller ownership and fewer than 40 bag entries. The client rechecks
  available currency and capacity before submission. The server still
  owns the price at purchase. Separate sales for 500 silver and 30 CPs
  moved the exact listed IDs to the buyer and cleared the seller's
  listings. Both balance changes matched the respective prices.

## Test boundary

Two disposable Rust sessions used the private loopback lab and supplied
MsgServer under Wine. Only the disposable database received fixture
positions, levels, attributes, funding and test NPCs. Early direct item
rows did not appear in inventory, and Market login redirected to Twin
City. The successful runs used the server's item factory and map transfer
through lab-only NPC tasks. These fixtures exercise the transaction paths,
without verifying ordinary travel, acquisition, or graphical interactions.
The working server, its accounts, the SQL baseline and original binaries
were left alone. No guild war, live rebirth or alliance change was exercised.
