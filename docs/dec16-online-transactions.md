# Combat, guilds, progression and transactions

## Graphical journey and trade recovery, December 26

Two hidden Windows GPU clients ran against the isolated journey1226pair
original 5065 lab described below. The private harness entered values in
the graphical frontend, submitted Login, selected the Warrior card,
confirmed both new names and waited for the world. It drove app movement
and session requests directly in the world. Sign-out reset the session
and returned to Login. Each fresh login required a separate command.
This covers graphical transitions and server state. It does not establish
physical input, every button path or the production transport.
Private captures and logs are under `private-validation/accept26`.

TryAster and TryBirch started at (60,108) in Birth Village. They used
425 and 10010, equipped the starter weapons and armor, formed a team,
jumped and ran to the Pheasants. TryBirch gained 1 EXP while TryAster
attacked. Both died and revived at (430,380). A premature pickup failed
the tile check. After another fight and revival, TryAster reached
(438,465), picked up floor ID 22 and gained six silver. Both bought
type 1000000 from shop 3 for five silver each.

After TryAster agreed to an offer, TryBirch added another item. Both
clients still showed the first agreement. TryBirch cancelled and no
items moved. In a new trade the two purchased potions switched owners.
Only TryAster passed through (401,388) to 1004. TryBirch stopped at
(403,388) with Follow cleared, crossed manually, then followed to
(51,67). TryAster signed out first. TryBirch lost both the team and
Follow state. Both signed back in with closed trades and no team.

| Fresh login | Map and tile | Level | EXP | HP | Silver | Received potion |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| TryAster | 1004 (51,66) | 2 | 134 | 108 | 101 | 771002 |
| TryBirch | 1004 (51,67) | 1 | 1 | 93 | 95 | 771001 |

Read-only cq_user and cq_item queries matched both snapshots, including
all 14 identities, types, owners and slots. Additional checks followed.

- TryBirch formed a new team as captain, invited TryAster and dismissed
  the team. A separate declined invitation left only the captain.
  No live transfer of captaincy within an existing team was exercised.
- TryBirch disconnected with items offered and only TryAster agreed.
  TryAster's trade closed. The potion owners remained unchanged through
  subsequent logins and the final database check.
- Both sides confirmed a transfer of 80 silver from TryBirch. Balances
  became 181 and 15. A request for 35 potions yielded one. Thirty-four
  further single purchases filled TryAster's bag to 40.
- TryBirch offered 771001 to the full recipient. Neither client showed
  it as an accepted item in the offer. Both agreed to the empty exchange.
  Re-login and SQL confirmed 40 and 5 bag items, 6 and 15 silver, and
  unchanged owners of 771001 and 771002. This checks rejection at offer
  time. A bag filling between offer and settlement remains untested.

### Scaled movement and display checks

The second run used the application's left-button handler with scripted
focus, Ctrl and cursor coordinates. At 800×600, with the expanded
minimap covering all three points, a walk from (464,329) to (467,332)
survived a 480 ms render stall, a run reached (470,334), and a Ctrl
jump reached (473,337). An unfocused press towards (476,340) did
nothing. At 1024×768 a Ctrl jump reached (469,333), and at 1366×768
a run reached (465,329). At 1920×1080 a click on the shop opened its
panels. After closing them and moving to an open area, a Ctrl jump
through the minimap reached (435,375) and a run reached (438,365).
SQL confirmed the final tile. These tests do not cover a physical mouse.

The separate offline HUD replay checked 30 controls per viewport,
including suppression and restoration under NPC coverage. The gems-mall
fixture lacked the items for the optional item input subtest. The mixed
actor replay exported 64 samples per appearance for nine appearances
including transforms 2070011003 and 2670011003. These are model checks,
not original-client frame comparisons. Exact tooltip positioning, crowd
occlusion and animation phase need matching original captures.

## Two-player online journey, December 26

A private Windows harness drove two independent Rust sandbox-net sessions
from the working tree based on 40d664c. The isolated journey1226pair lab
used the original MsgServer.exe (SHA-256 prefix 38c676e1db7e) and
NpcServer.exe (6d2761ac6a5b), the repository SQL baseline and the
database-backed compatibility account service. The lab's punishment-off
setting was active. Only test login accounts were provisioned. The game
server created and advanced the characters. Redux was not involved.

The first pair tested recovery. Alpha's Pheasant kill (409759) gave
64 EXP. Picking up floor ID 21 raised silver from 100 to 191. Alpha
then died and returned at (430,380) with 1 HP on a fresh login. After
buying type 1000000 from Twin City shop 3, Alpha had 186 silver and
Bravo had 95. Both clients showed both team members. Their purchased
items 770972 and 770973 switched owners through direct trade. SQL and
fresh logins confirmed the exchange. This pair had extra logins while
the harness was extended to load Birth Village and refresh pathing after
map transfer.

The second pair started fresh. Cedar and Delta both received NEW_ROLE,
registered warriors and entered map 1010 at (60,108). They walked to
General Yang (425), completed his training dialogue, used NPC 10010
to enter map 1002 at (440,390), and equipped 410301 and 132004.
Cedar ran 79 steps to (435,469). Two 1022/14 results for Pheasants
410251 and 400005 took Cedar to level 2 with 9 EXP. Floor item 40 at
(435,470) became inventory ID 770986, type 721274. Cedar then ran
141 steps to (464,329) near shop 3.

Delta arrived at (465,329). Each bought one potion for 5 silver. Both
players saw team members 4983958 and 4983959 after create, invite and
accept. Each saw the other player's offered potion before both agreed.
Cedar offered 770987 and received 770988. Delta received 770987.
The trade closed, both sessions logged out and new client sessions
authenticated independently. No additional logout was needed between
the second pair's post-registration world entry and trade completion.

| Character | Level | EXP | HP | Silver | Saved Twin City tile | Items including gear |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| JrnAlpha | 1 | 64 | 1 | 186 | 464,329 | 7 |
| JrnBravo | 1 | 0 | 93 | 95 | 465,329 | 7 |
| JrnCedar | 2 | 9 | 117 | 95 | 464,329 | 8 |
| JrnDelta | 1 | 0 | 93 | 95 | 465,329 | 7 |

The final pre-logout snapshot, fresh login and read-only queries of
cq_user and cq_item matched for every row above and all 29 item IDs,
types, owners and slots. Both fresh pairs had empty teams and closed
trade windows. Private evidence is in private-validation/journey1226,
private-validation/journeyfull and private-validation/server-lab/journey1226.
The 1023 and 1056 sequences agree with the [team](item-lock-team.md)
and [trade](inspection-trade.md) evidence. These were headless online
sessions. There was no side-by-side original client run, graphical input
test, post-trade portal crossing or server restart.

## December 16 investigation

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

## Combined actor and item checks on December 22

Build 8fec1c5 with local changes. The separate run45 Docker lab used a
fresh disposable database, the supplied server under Wine and four
test characters (4983956–4983959). Private inputs and logs are in
`private-validation/server-lab/look45`. The lab changed character setup,
NPC positions, funding and task chains. NPCs 48351 and 48352 at (47,64)
on 1038 used server tasks 501 and 1001 to issue items and CP. Alpha
received 15 IDs 770960–770974 and 50 CP, confirmed again at login.
No direct item rows were needed. These checks do not establish ordinary
acquisition or quest travel. Transactions used scripted online sessions.
Only the appearance checks below used paired GPU captures.

### Observer during equipment changes

Docker REA 7.2.0 with the [verified binaries](sash-training-combat.md).
MsgServer 0x46e2bc and 0x46e39c supply the player spawn. For 1014,
Conquer 0x4ea441 reads the following fields through the listed handlers.
Coordinates are at +52/+54, hair at +56 and dyes at +84/+86/+88.

| Field | Handler | Equipped ID | Type | Slot |
|---|---|---|---|---|
| +24 garment | 0x4b5207 | 770973 | 181305 | 9 |
| +28 helmet | 0x4b50a8 | 770972 | 111009 | 1 |
| +32 armor | 0x4b502f | 770971 | 131009 | 3 |
| +36 sword | 0x4b5119 | 770969 | 420009 | 4 |
| +40 shield | 0x4b513d | 770970 | 900009 | 5 |

Alpha (look 11003, hair 810) and Beta (11004, 510) began near (47,64)
and (51,64) with WaterLord 8500 and NPCs in view. Both Windows sessions
used 1366×768 and muted audio. Compare Beta's sorted frame indices
1, 4, 5, 6, 7, 10, 13 and 15 in `lookb-frames` and `afterb-frames`
(`gear.jpg` and `updated.jpg`). Before the fix Alpha disappeared during
rapid swaps despite retained actor records. In the repeat capture Beta saw
the shirt during loading, gold armor, helmet, sword with a red effect,
shield, white garment and sword alone. Shadows, labels and overlapping
transparent actors were visible. These samples are not synchronized
comparisons with the original renderer.

The temporary shirt is a Rust rendering workaround. Only an already
loaded unequipped body with matching player, uninterrupted visibility,
look and hair can fill a spare model slot. Ghosts and transformations
are excluded. Exact models take priority. A failed load, view exit or
cache pressure ends reuse. Sounds and gameplay still use exact state.
An actor first seen fully equipped may still wait for its assets.

Times below are milliseconds from each session's own handoff. Do not
subtract clocks to estimate latency.

* In `aftera.err` shield removal and replacement succeeded at 13472 and
  15723. In `afterb.err` the shield was absent at (48,65) at 17564
  and present at (49,66) at 19745. Alpha also initiated a WaterLord attack.
* Separate to (62,64) and (36,69). Beta lost Alpha at 27703 and saw
  Alpha again at (47,64) at 30656 with equipment
  [0,111009,131009,420009,900009]. The garment appeared at 33848.
  Transfer through 48353 removed Alpha by 37222. Fresh login retained
  all five item IDs.
* In the earlier `looka.err` run a stale revision prevented shield
  replacement. Beta lost Alpha at 37406 on transfer and saw Alpha at
  41414 after return through 48354 with [181305,111009,131009,420009,0].
  The two runs had different accepted equipment.

See [paired death and revival](actors-combat.md#team-casts-and-buffed-death).
Other transformations, matched original motion frames, scenery occlusion,
name colors, [gem effects](gem-effects.md), audible transitions and
[missing assets](content-coverage.md) still need comparison.

### Market crafting on run45

In `issue.txt`, `craft.txt`, `relogin.txt` and `storage.txt`, verify
the received bag first. A stale revision was rejected locally and an
upgrade attempt away from the artisan on 1038 left the blade unchanged.
Transfer via 48353 placed Alpha at (261,222) on 1036 near artisan 35
at (261,220), lab-positioned 10019 at (259,217) and warehouse 8 at
(264,217). The same blade **770960** persisted throughout.

| Operation | Consumed ID and type | Result |
|---|---|---|
| Initial blade | None | 410003, sockets 255/255 |
| 1027 insert | 770961, 700001 | First socket 1 |
| 1027 remove | No item returned | First socket 255 |
| Enchant | 770962, 700011 | Extra HP 51 |
| Compose | 770963 and 770964, both 730001 | +1 |
| 1009/20 level | 770966, 1088001 | 410013, +1 and 51 retained at login |
| Insert Super Dragon | 770974, 700013 | First socket 13 |
| 1009/19 quality | 770965, 1088000 | 410016, +1, extra HP 51, sockets 13/255 |

The final database row agreed. Locking the blade in `reset.txt` persisted
on subsequent logins. The enchant value is the observed roll.

### Storage and purchases

* Alpha deposited and withdrew 100 silver at warehouse 8. A 3000000
  request failed. Potion 770968 went into storage and returned with
  the same ID. Use raised HP from 700 to 770. Repair of undamaged
  111009 was rejected. See [earlier paid repair](#items-and-economy).
* In `settle.txt` the client exited immediately after queuing a deposit
  of 321. Next login and SQL showed 2000000 carried and zero stored.
  Delivery before exit is unknown. In `balance.txt` and
  `withdrawcontrol.txt` a later deposit of 200 survived logout.
  Withdrawal restored 1999995 carried and zero stored after a 5-silver buy.
* The purchased potion 770975 went into sash 770967 (1100003) and
  returned after refresh. Compare `sashcheck.txt` and `sashlive.txt`
  with the [reply fix](sash-training-combat.md#sash-reply-type-on-run45).
  Dropping it created floor object 21 at (47,64). Pickup restored 770975.
  A direct request to Mall 2888 bought two 730001 for 8 CP each,
  producing 771009 and 771010. This item is absent from the original
  Mall menu. See [the listed Meteor offer](#mall-cancellation-on-run48).
  SQL confirmed 34 CP remaining. Beta's zero-CP request granted nothing.
* In `fill.txt`, `full.txt` and `capacity.txt` NPC 48355 supplied
  33 separate potions. After a purchase, two queued uses of the same
  ID consumed one potion and raised HP from 600 to 670. Shop 3 supplied
  one item for a quantity-seven request. Another single buy reached 35.
  Five paid buys reached 40. Two further requests returned “Inventory
  is full” and the final balance stayed at 960 silver. Separate IDs do
  not establish stack merging or splitting.

### Promotion and points

* Gamma on 1004 at (45,33), level 15, strength 28, agility 10 and
  vitality 10, selected link 0 “Promote me” from 10022. Fresh login
  and SQL confirmed profession 10 → 11 and skill 1015 level 0.
  HP remained 354 (`promote.txt`, `promoted.txt`).
* Delta at level 121, profession 15, assigned one strength point.
  The immediate snapshot still showed the old values. Fresh login and
  SQL confirmed strength 20 → 21, points 3 → 2 and HP 900
  (`spend.txt`, `spent.txt`). Alpha's level 110 request was rejected.
* See [proficiency](actors-combat.md#scored-xp-and-stalls) and
  [training settlement](sash-training-combat.md#positive-training-settlement).
  [Two level boundaries](attribute-points.md#two-trojan-level-boundaries-on-run46)
  were subsequently checked in a fresh database.

### Identical potions on run46

On December 22 in a separate database, Alpha bought type 1000000 twice
from shop 3 for 5 silver each. The balance fell from 2000000 to 1999990.
IDs 770961 and 770962 remained distinct after dropping and picking up
one potion and logging in again. Both rows had amount and limit 1.
Depositing both in warehouse 8 and refreshing yielded two rows. Removing
only 770962 and refreshing left only 770961. SQL after logout agreed
with the client, showing 770961 at owner 8 position 201 and 770962 at
owner 4983956 position 0. The private logs are `separate46.txt` and
`separateBank46.txt` in the look45 folder. This confirms independent
instances for this potion. A split request needs separate evidence of
a supported item and operation.

### Interrupted bank writes on run47

December 22, isolated original-server database, Alpha on map 1038,
transfer 48353 to Market, warehouse 8. The private Windows probe in
`private-validation/server-lab/check47` used a copy of the normal session
worker. It matched a 24-byte 1009 with NPC 8 at +4, amount 321 at +8
and action 10 or 11 at +12. Immediately after the complete 32-byte
socket write including the trailer, the same worker shut down both
directions and stopped before reading a reply or sending the queued
balance refresh. Exit 47 was the expected probe stop. No automatic
retry or change to the shipping transport was involved.

| Operation | Before, carried / stored | After, carried / stored | Private logs |
|---|---|---|---|
| Deposit 321 | 2000000 / 0 | 1999679 / 321 | cutDeposit, readDeposit |
| Withdraw 321 | 1999679 / 321 | 2000000 / 0 | cutWithdraw, readWithdraw |

The write alone cannot establish delivery. For each direction SQL after
disconnect and a fresh unmodified session opening warehouse 8 agreed
on the final balances. The total stayed at 2000000. In contrast, the
earlier run45 exit immediately after queueing left the deposit unapplied.
On an unknown outcome, refresh both balances before considering a retry.

### Delayed repair on run47

NPC 48351 used action 501 to create blade 770960 (410003) at 700/1599.
This tests an already damaged item. Wear during combat is still open.
On 1038, attempting repair at unavailable shop 8 produced a local error
and no write. Shop 3 accepted the request. The private worker paused
for three seconds after writing 1009/14 for 770960. At the first sample
about 1350 ms after submission the client still showed 700 durability
and 2000000 silver. After processing resumed it showed 1599 and 1999957.
Repeating repair at full durability produced a local error without a
second write. SQL and fresh login confirmed the same ID and values.
See `slowRepair.txt` and `relogRepair.txt` under check47. This is a
client-side processing delay, independent of the server's response time.

### Mall cancellation on run48

December 22, fresh lab database. NPC 48351 issued blade 770960 and
50 CP through server tasks. The first attempt to open an offer for
730001 stopped before the dialog. Shop.dat section Shop25, ID 2888,
MoneyType 1 lists 67 items and omits that type. Item1 is Meteor 1088001
at 13 CP in the server item table.

The Windows UI probe loaded a live character snapshot, opened shop 2888
and used the 1366×768 pointer handlers. Right-click Meteor, select two,
then press Cancel. Repeat with one Confirm to reach the final prompt
before pressing Cancel. Each release cleared the pending order and
returned `Command::None`. The session still held the blade and 50 CP
after 1800 ms. SQL after logout and a fresh login agreed. This was
scripted input without a physical mouse or visual frame check.

As a separate control, the normal session submitted one direct order
for two Meteors. Both the session and SQL showed 24 CP, unchanged
2000000 silver and new IDs 770961 and 770962 alongside the blade.
Private logs under `private-validation/server-lab/check47` are
`fund48.txt`, `meteor48.txt` and `control48.txt`. The regression
`mall_cancel_discards_quantity_and_confirmation_without_buying`
also checks that reopening starts at quantity one.

### Combat wear and repair pricing

December 22. Docker REA 7.2.0 on the [hash-checked 5065 binaries](sash-training-combat.md)
confirmed the ordinary attack path through MsgServer 0x452254 and hit
test 0x452aa0. See the [original repair checks](dec16-combat-crafting-quests.md)
for the client’s raw 1008 durability at +12 and the broken equipment branch.
For positive durability below maximum, 1009/14 goes through MsgServer
0x47f079 to 0x46449d. It requires a positive price from 0x451128 before
deducting silver. The helper uses two successive rounded MulDiv calls.

1. Multiply the base price by three times the missing raw durability
   and divide by four times the maximum.
2. Multiply that rounded result by 11, 12, 13 or 15 for item type
   endings 6, 7, 8 or 9 respectively, otherwise 10. Divide by 10
   and round again.

The request carries the item ID and no client price. A one-point loss
can therefore produce different outcomes on different blades.

Both disposable databases used server task 501 from NPC 48351, one
level 110 warrior and a WaterLord on 1038. The headless Windows probe
used a small combat-area movement grid and a 957 ms attack clip.
The private logs are under `private-validation/server-lab/check49`.
Item IDs are local to each database. No durability was edited in SQL.

On run49, blade 770960 (410003, price 102) began at 1599/1599 in slot 4.
`bladeFight.txt` recorded eight 1022 action 2 results against 415146,
including two zeroes. The last session snapshot still showed 1599.
No 1009/17 or 1009/25 update was observed. SQL after logout and the next
1008 agreed on 1598. After 1009/6 returned the blade to the bag, shop 3
repair left 1598 and 2000000 silver unchanged (`repairAfterCombat.txt`).
The first MulDiv rounds 306/6396 to zero. Do not infer a wear rate or
decrement durability locally from the number of hits.

On run50 the test warrior started with blade proficiency 11. NPC 48351
issued a new 770960 (410219, price 58000). The equip acknowledgement
put it in slot 4 at 7099/7099. In `secondFight.txt` the probe rechecked
the chase every ten seconds. Ten 1022 action 2 results against 415145
included nine ones and one zero. The last snapshot at 40 seconds still
showed 7099. As on run49, the first observed reduction was in SQL after
logout and in the next login row, this time to 7096/7099.

In `paidRepair.txt`, 1009/6 named 770960 and slot 4. The blade
returned to slot zero. Shop 3 repair then returned a 1008 row for
770960 at 7099/7099. The first rounding gives 18 from 522000/28396,
then the quality multiplier gives 27. Silver fell from 2000000 to
1999973. SQL and another login (`paidRelog.txt`) confirmed the repaired
bag item and balance. This verifies settlement across logins. Neither
fight crossed the [notification threshold verified on run52](#live-durability-updates-on-run52).
The regression `worn_blade_stays_damaged_until_the_server_replaces_its_bag_row`
also injects a late slot update and a duplicate repair row.

### Arrow packs on run51

December 22, Docker REA 7.2.0 on the [verified binaries](sash-training-combat.md).
The native client calls 0x4b0942 for new 1008 mode 1 bag entries
(0x4e9035, call at 0x4e98d4) and equipment returning to the bag
(including 0x4bc317 and 0x4bc43b). It checks for room and a new identity.
0x4abd40 requires category zero and subtype 50000 via 0x4b2934 and
0x4b293e, which delegate to 0x4b2a3b and 0x4b2afb. In the supplied
catalog this identifies arrows. For a partial incoming pack the scan
compares type at object +0xc and amount/limit at +0x46/+0x48. It selects
the smallest matching partial pack. 0x4b0a02 calls 0x4b233f, which calls
0x4bbf16 at 0x4b236c. The 24-byte 1009 request carries the incoming
ID at +4, donor ID at +8, action 8 at +12 and clock XOR player ID at +16.
No action 7 caller was identified in the cross-references to that writer.

MsgServer 0x47f079 dispatches 7 to 0x463e66 and 8 to 0x463ef6.
Eligibility at 0x45207d checks a limit over one and 0x421b38, whose
category/subtype checks (0x451c30 and 0x45134b) are broader than the
client arrow filter. A merge looks up both owned IDs, requires matching
types and rejects a suspicious donor (0x451e11, attribute 18). When
the sum fits, the donor disappears via 1009/3 and the recipient gets
1009/25. Otherwise both get 1009/25, donor remainder first. Splitting
requires a free slot and an amount at +8 below the pack's current amount.
0x45124c divides the quantity across the original and a new item.

On run51 a level 110 archer received a bow and partial 1050001 packs
from NPC 48351 using task 501. Private Windows session logs are in
`private-validation/server-lab/check51`. The initial requests below were
explicit lab probes. All quantities came from received rows or saved SQL.

| Probe | Result |
|---|---|
| split12 | 770962 held 45. Splitting 12 persisted 33 on 770962 and 12 on new 770963. The 1350 ms snapshot still showed 45. |
| join12 | Fresh login showed both rows. Merging into 770962 removed 770963 and immediately reported 45. |
| splitLong | Repeating the split created 770964. Even after two further NPC grants the original count still read 45 in-session. Relog showed 33 and 12. |
| overflow | 770967 and 770970 combined to 90. Adding 33 from 770962 filled 770967 to 100 and left 23 on 770962. SQL agreed. |

The shipping session sends only automatic merges for new owned bag rows
and packs returned from slot five. It leaves ordinary swaps alone and
waits for authoritative replies. It skips malformed, protected or mismatched
packs, active trade and own-booth state. Equal amounts use the first ID
in the ownership map. A burst can select a donor before an earlier reply
arrives. The client does not retry or assume consolidation in a single pass.
Manual splitting stays out of the UI because no matching client gesture
was found and the lab did not receive the new row until login.

With the updated library, `autoLogin` preserved 144 arrows across five
packs. The next login in `equipReturn` showed 100 and 44. Returning a
full pack left those amounts unchanged. In `shootReturn`, bow fire
reduced equipped 770967 to 98. Unequipping it automatically moved two
arrows from 770969. The client and SQL agreed on 100 and 42. These
are headless session checks. No original-client pointer input was used.

### Live durability updates on run52

December 22, Docker REA 7.2.0 on the [verified 5065 binaries](sash-training-combat.md).
MsgServer 0x4650f7 looks up the equipped slot via 0x427401, skips slot 9,
missing equipment and items matching 0x421b38, and writes the new raw
amount with a floor of zero. It sends **1009 action 17** via 0x47f00d
at 0x4652a3 when the old and new amounts differ after integer division
by 100, or when the result is below one. There is no fixed hit count
or elapsed time in this notification condition.

Conquer 0x4bc08c resolves the slot at wire +4 through 0x4152f1 and
reads the raw amount at +8. A positive result updates item +0x46.
The Rust receiver updates bytes 12–13 of the matching equipped row and
the tooltip divides both amount and limit by 100. The separate native
low and zero branches reference StrRes 100106 and 100105 respectively.
The zero branch can trigger EquipBroken. This run exercised positive
amounts above those warnings.

The fresh run52 server used the run50 setup with task 501 issuing blade
770960 (410219) at 7000/7099. The private Windows headless observer
used the same small movement grid, a 957 ms clip and a six-second chase
recheck. Times below are session milliseconds. Logs are under
`private-validation/server-lab/check52`.

* In `boundary.txt`, 1008 reported 7000 at 3573 ms. Action 5 placed the
  blade in slot 4 at 4913 ms. Two WaterLord 415145 attack results arrived
  at 59785 and 61113 ms. Immediately before the second result the observer
  received 1009/17 with slot 4 and amount 6999 at 61113 ms. The live
  snapshot and SQL after logout both showed 6999. The visible durability
  calculation changed from 70/70 to 69/70.
* In `sameBand.txt`, a 60-second chase produced seven attack results
  between 3415 and 10674 ms. No further slot update arrived. The client
  retained 6999. SQL after logout and the 1008 in `relogin.txt` at
  451 ms showed 6996. Both amounts yield 69/70. No client decrement
  or inventory polling is needed.

The regression `combat_wear_updates_the_equipped_blade_tooltip_without_reloading_its_model`
checks the tooltip text, inventory revision, stable appearance revision,
duplicate delivery and an out-of-range amount. It does not capture GPU pixels.

### Map transfer during an appearance load

On December 22, run53 used two fresh characters on the isolated original
server. The Windows observer used the normal renderer with a private barrier
after CPU decoding of PlayAlpha's sword and before audio preparation and
publication. The barrier and scripted NPC contacts are test instrumentation.
The [native transfer order](online-client.md#hud-and-direct-transfer-correction)
still applies. Docker REA 7.2.0 on the frozen binaries confirms Conquer.exe
0x4c06dd applies the map before coordinates for action 86. MsgServer.exe
0x45d64a handles action 85 validation. The NPC routes below are server tasks.

* PlayBeta saw PlayAlpha (4983956) unarmed on 1038. At 5830–6200 ms the
  observer had sword 420009 in the spawn and drew the previous unarmed body.
  Exact model and sound lookups both returned empty.
* NPC 48353 transferred Beta to Market (1036, 261,222). At 7144 ms Beta
  had no Alpha record, model or prepared sound. The Market frame had no
  Alpha label. Releasing the sword worker left those lookups empty at 9592 ms.
* Alpha unequipped the sword and equipped armor 131009. Beta returned via
  48354. At 10204 and 11857 ms the same ID had only armor, an exact model
  and prepared sound. SQL confirmed sword 770960 in the bag and armor
  770962 in slot 3. Both players were at 47,64. Their labels overlapped,
  preventing independent visual confirmation of the armor. Audio was muted.

Private evidence lives under `private-validation/server-lab/check53/` in
`observer.err` and `frames/`. The regression
`transfer_detaches_pending_gear_and_handles_missing_assets_on_return`
uses the same scene reset, then an invalid asset root. The returning record
survives without a stale body, sound or repeated load. Leaving view clears
the failed key. See also the [Market profile gap](content-coverage.md#market-npc-430).

### Separated return and remote sound

The next two run53 checks moved Alpha to 51,64 while Beta returned to
47,64. In `check53/observer55.err` the cold return had exact armor 131009
and prepared audio at 12484 ms. Frame 2645841830 shows Alpha's label and
shadow before the body. The next sample, 2645842141, shows black and gold
armor, orange trousers and empty hands. The gap was at most 312 ms between
these observer samples. WaterLord also appeared after its label. The delay
needs comparison with native frames. Sword 420009 appeared only after a
new equip request, visible in 2645844832.

With music and ambient loops silenced in the private observer, Windows
reported a process peak below 0.000001 before combat. After Alpha attacked
WaterLord 415141, Beta's remote `sound/sword_m01.wav` voice advanced to
209.52 ms. The session peak reached 0.06468 during sword playback.
Unequipping switched subsequent swings to `sound/boxing_m01.wav`, with
439 ms playback and peak 0.05172. See `check53/peaks55.log` and
`observer55.err`. This measured mixer output without recording the desktop
or checking physical speaker volume.

### Body texture on the first frame

Docker REA 7.2.0 on the frozen 5065 pair confirms that MsgServer.exe
0x46e39c builds 1014 with identity at +4 and the string table at +90.
Conquer.exe 0x4b5962 checks the actor's virtual +0x50 and calls 0x4a42e3
before the ordinary name path at 0x4b5d53 or the expanded one at 0x4b64f3.
The inner draw also checks the model pointer at +0x3ec. These calls establish
order but leave the exact native result during a cold texture load unknown.

The Rust renderer previously drew a shadow and name from the CPU model
even when the GPU had none of its textures. As a compatibility measure,
visible remote actors now wait for their first part's texture before drawing
the shadow, meshes, pick bounds and name. Character assembly puts the body
first for both players and creatures. The stream queues equipment alongside
the body. A pending accessory alone cannot delay an actor. A full queue
retries on the next frame. A recorded decode failure retains the previous
missing-texture fallback. Corpse shadows can still outlast the body fade.

The run53 retest repeated the held sword load and Market round trip.
In `private-validation/server-lab/check53/observer58.err`, Beta had no
Alpha record or sound at 9120 and 11962 ms in Market. At 12571 ms on 1038
the CPU model matched armor 131009. The renderer deferred one draw while
`c3/texture/003131300.dds` loaded. Hair `003000810.dds` became resident
one draw after the body. Frame 2647645095 has no isolated Alpha shadow
or label. The next capture 2647645346 shows Alpha at 51,64 with armor,
hair, label and empty hands. These samples are 251 ms apart. They do
not measure the exact texture delay or the original client's timing.

### Original observer at Twin City re-entry (December 22)

The supplied private recording `social-1213-part-2.mp4` shows Test[PM]
returning to Twin City with test1 beside the steps. This is an observer
reload with a remote player already in range. It does not time a player
crossing the visibility boundary while the observer stands still.

Decode at 1368×802 from 283.333333 s, sample at 30 fps, then crop 156×208
at (620,248). In private `phase4-111/return-1.png`, read the six columns
left to right starting at one. The loading screen ends at sample 3.

| Sample | What the observer sees |
| --- | --- |
| 4 | Empty steps |
| 5–8 | Both white names and the observer's guild rank, with neither body visible |
| 9 | Both bodies, with the remote green shirt and bare scalp |
| 10 | Green hair on test1 and red hair on the observer |
| 11 | Gold weapon light and the guild name alongside the rank |

The remote name leads the body by four samples (about 133 ms). Hair
follows the body by one sample (about 33 ms). These intervals measure
the decoded video. They do not establish fixed engine delays. On the
repeat view after the jump at 285.8 s the green hair remains present
and the shadow is visible under test1 (`phase4-111/land-1.png`).

Compare the [Rust return captures](#hair-and-helmet-on-return) below.
Observer58 also showed a one-draw gap. Observer59 and observer60b
deliberately hold a cold player until the body and visible head are
ready, avoiding a bare scalp or a floating label. Keep that presentation
choice. Both tests use server-supplied appearances. The recordings do
not establish packet arrival order or identical cache conditions.

### Hair and helmet on return

Docker REA 7.2.0 on the same frozen binaries confirmed the 1014 writer
in MsgServer 0x46e39c and the Conquer receiver 0x4ea441. Garment, helmet,
armor and hair come from +24, +28, +32 and +56. RoleView.dll 0x10001c76
selects hair for garment family 19 and certain helmets. Draw at 0x100029ab
checks the clothing exclusions before drawing the armet attachment.
See the [headgear rules](online-client.md) for the item families.

The Rust assembly uses the existing resolved `ini/armet.ini` entry for
`v_armet`. When a new body needs decoding, the texture stream now requests
that attachment first. Both use the same FIFO decoder. Weapons and effects
remain behind the body. Outfits that hide the head skip the extra request.
A resident body stays visible during later equipment changes. This scheduling
choice does not guarantee simultaneous arrival when another actor already
queued the same body.

On run53 the private Windows observer repeated the held sword and Market
transfer. In `check53/observer59.err` the first draw of Alpha after return
had both armor `003131300.dds` and hair `003000810.dds` resident. Frame
2648184880 shows the empty tile and 2648185157 shows both parts with the
correct label. The previous observer58 trace had hair one draw later.

In `check53/observer59b.err`, helmet 111009 occupied slot 1. The first
draw had both `002111300.dds` and the armor resident. Frame 2648255041
shows the empty tile and 2648255314 shows the helmet and armor. Removing
the helmet restored the hair. After logout SQL showed helmet 770963 and
sword 770960 in the bag and armor 770962 in slot 3. These runs verify the
rewrite on the supplied server. Original first-frame timing remains open.

### Shared armor and different heads

Run60 placed PlayAlpha, PlayBeta and PlayGamma on 1038. Beta entered
Market through 48353, then returned via 48354 after Alpha and Gamma
equipped armor 131009. Only Gamma wore helmet 111009. SQL confirmed
both slot 3 rows and Gamma's slot 1. The observer delayed only the
`002111300.dds` decode by 1300 ms in the private build. The server
and the armor texture `003131300.dds` were unchanged.

In `private-validation/server-lab/check53/observer60.err`, 48 draws
of Gamma had the shared armor and no helmet. Frame 2648804908 shows
Gamma bareheaded. Frame 2648806219 shows the helmet. Requesting the
head before the body was insufficient once another player had queued
the same armor.

The renderer now checks the actor's own head before first presentation.
It uses the last successfully presented actor bounds, ID and visibility
start time to distinguish a player already drawn from a new arrival or
a reused ID. Pending head changes on a visible body can still stream.
Missing textures retain the existing failure handling. This is a local
presentation rule based on the 1014 and RoleView findings above. It
introduces no network waits or fixed delay in the game.

On the repeat run Beta returned to 47,64. Alpha moved to 51,64 to keep
the players separate. Gamma remained at 45,66. With the same 1300 ms
test delay, `observer60b.err` records zero Gamma draws with a missing
helmet. Frames 2649037550 through 2649038431 show Alpha in armor with
hair while Gamma waits. Frame 2649038868 shows Gamma with armor and
helmet together. These are three live sessions on the supplied server.
The delay tests ordering and does not measure typical load time.
