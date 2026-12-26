# Player inspection, trade and market booths

December 15, 2026. This supplements the December 13 UI and packet notes.
Static evidence uses the repository REA 7.1.0 tools and the supplied 5065 files.
SHA-256 for Conquer.exe is
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`.
SHA-256 for MsgServer.exe is
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
Offsets below include the packet header. The UI references are the supplied
December 13 social recording and December 14 trade recording. Local frame
numbers refer to the sampled JPEGs under ignored private-validation.

## Inspect

Conquer.exe 0x4393da posts 0x464 with selector 0x5e. The handler at
0x46ba10 selects cursor mode 0x14. The supplied client frame social1213-255
places Control.Ani Dialog42 at the right edge, 100 pixels below the game
origin. GUI.ini group 258 maps slots 1 through 9 to controls 1376, 1378,
1382, 1381, 1379, 1377, 1380, 1385 and 1386. Controls 1384 and 1383 close
the panel, 1667 opens help, 1389 and 1618 label name and spouse.
Control 1464 toggles the adjacent battle-power panel (social1213-257).
The shared Conquer.exe 0x4aac39 equipment calculation excludes bottle
slot 7 (1385) and counts boots slot 8 (1380). The level and total come
from the peer profile. An unexplained remainder shows dashes for the
rebirth and other components. No values come from the inspecting hero.

MsgServer 0x45d64a case 0x75 reads 1010/117 from a payload pointer
at object +0x41c. Payload +8 is wire +12, the inspected player ID.
The server overwrites the requester at wire +8. Subtype is at wire +22.
0x460ab4 walks the nine equipment pointers and calls 0x4862d5 in mode 4.
The mode-4 1008 packet carries the inspected player ID at +4. All nine
items can share that value. The client checks the target and replaces by
slot (+18), preserving color (+40) and raw item data. A delayed different
target or closed panel ignores the packet. An independent 1015/26 query
supplies available profile data. The animated portrait uses the remote
actor's resident model with its own fit, scissor and depth group. A missing
actor leaves that region empty. A profile alone cannot supply a full model.

### Equipment changes during inspection, December 20

Docker REA 7.2.0 on the same hash-verified binaries shows MsgServer
0x46e39c writing the visible garment, head, armor, main hand and off hand
in 1014 at wire +24 through +40, with colors at +84, +86 and +88.
Conquer 0x4ea441 consumes those values for the remote actor. MsgServer
0x460ab4 calls 0x4862d5 only for occupied equipment pointers. An empty
slot has no corresponding mode-4 record to remove a previous icon.

In the two-client lab, removing sword 410003 changed the world model and
the animated portrait but left the old slot 4 icon until another inspection.
Re-equipping the sword with the empty panel open showed the inverse.
The Rust client now requests a fresh 1010/117 for the open target when
a repeat 1014 changes visible gear or colors for that player. It clears
the previous slots first, retains the profile and consumes the normal
mode-4 replies. This automatic request is a compatibility choice. The
original client's automatic refresh behavior has not been established.
Changes that do not affect the visible 1014 fields can still require
manual reinspection.

Two muted Windows clients on map 1038 inspected one another through
scripted session commands. With the panel open, removing the sword
cleared slot 4 and the portrait weapon. Re-equipping returned mode 4
with the inspected player's ID and restored the icon and portrait.
The inspecting player's bag stayed empty. Both portraits animated in
successive frames. Walking from (51,64) to (53,65) retained the inspected
sword. A second removal and re-equip with both panels closed left them
closed. Private logs and frames are in `private-validation/server-lab/inspect24`.

## Player trade

Frame trade1214-137 shows the Dialog15 request prompt. Frame trade1214-149 shows Dialog14 and GUI.ini group 137, anchored at
(0,65) below the title bar, inventory on the right. Each grid shows two
rows of three items. Buttons 1385, 1386, 1387 and 1572 scroll the offers
independently. Controls 1570 and 1573 edit silver and CPs. Control 1145
confirms funds and 1139 agrees to the trade. See also the original drag
path at Conquer.exe 0x473444.

MsgServer 0x484494 constructs 12-byte 1056 with parameter +4 and action
+8. The handler at 0x4844ce processes requests, validates item offers
and forwards confirmation replies. The direction matters.

| Action | Meaning | Server evidence |
| --- | --- | --- |
| 1, 2, 3 | Request or reply, cancel, open | 0x4844ce, 0x46658c |
| 6, 11 | Submit item, reject by item ID | 0x4844ce |
| 7, 8, 9 | Submit silver, peer update, submitting player's reply | 0x466750, 0x4844ce |
| 13, 12, 14 | Submit CPs, peer update, submitting player's reply | 0x466822, 0x4844ce |
| 10 | Agree and notify the other player | 0x4668f7 |
| 4, 5 | Successful exchange (4), cancellation (5) | 0x48c38d, 0x48b361 |

0x48b52a checks balances and items. Displaying an offer or agreement
does not transfer anything. Incoming 1008 mode 2 stays in the peer offer
until server confirmation. Inventory and balance changes still come from the server.
The client compares the displayed offer with session state before queuing
agreement. This cannot detect changes still in flight.

### Direct trade items and CPs, December 20

Docker REA 7.2.0 on the same hash-verified pair shows Conquer 0x4d8cfe
processing the outgoing list at +4 and the partner list at +0x2c.
On cancellation it returns the outgoing items. On success it disposes
of outgoing entries and passes incoming items to 0x4b0942, which checks
the 40-slot bag limit and existing item identities. MsgServer 0x48b52a
validates the trade and 0x48c38d sends 1056 action 4 with parameter zero.

The Rust client keeps outgoing items in the bag until settlement. With an
open trade and both agreements, 1056/4 removes the outgoing bag identities
still on offer and converts incoming mode-2 records to owned bag records.
It preserves the raw fields except for mode at +16 and keeps any newer
owned records. Cancellation and rejection do not remove inventory.
CPs follow absolute 1017 attribute 30 updates. Applying the offer again
at completion would double-count the payment.

Two muted Windows clients on the isolated server started with 50 CPs each.
The buyer offered seven CPs and the seller offered sword 410003 (ID 770960).
After one agreement, cancellation produced action 5 on both clients and
left ownership and balances unchanged. On completion, both received
attribute 30 (43 and 57) before action 4. Before the fix, the sword stayed
in the seller's displayed inventory even though fresh logins confirmed the
buyer owned it.

With the fix, the same pair reversed roles. Cancellation after one
agreement preserved 43/57 and the sword. A completed exchange returned
both balances to 50. The buyer received 1008 mode 2 for the sword during
the offer. Neither player received an extra inventory add or removal
for that item at completion. The first post-trade snapshots and both
rendered bag panels showed the transfer, and fresh logins matched.
The new owner then equipped the same ID in slot 4. The private harness
used session commands with live world rendering. Logs and captures are
under `private-validation/server-lab/trade23`.

### Direct trade silver, December 20

Rechecked the two hashes above and used Docker REA 7.2.0. MsgServer
0x48c38d sends both participants 1056 action 4 with parameter zero.
The cancellation path at 0x48b361 sends 5. Conquer 0x4e7dbe reads the
action at +8 and routes 8 and 9 through 0x4bd204 and 0x4bd256 with the
amount at +4. The peer and own silver fields are at trade offsets +0x5c
and +0x54. Actions 4 and 5 call 0x4bd0e6 with 1 and 0 respectively.
At 0x4d8cfe success adds the peer silver to 0x56eed4, cancellation
restores the player's own offer, and both paths clear the offer fields.

Two disposable Rust sessions on the isolated original server saw actions
8 and 9 for seven silver, agreement 10 and completion 4. Neither received
a separate 1017 silver update during six seconds of observation. Before
the fix both still showed 100, while fresh logins showed 93 and 107.

The rewrite keeps the full balance during the offer and applies the net
change only on server completion. This differs from the original's
reservation and refund timing. An outgoing 7 alone cannot authorize a
debit. The open trade needs both agreements and the server's 9 reply
for submitted silver. The state revision publishes the balance and
closed window together. A subsequent absolute attribute 4 replaces the
result. Inventory Dialog12 draws that attribute at (874,386). CP and
item settlement are outside this silver check.

The patched sessions rendered the trade and inventory panels from live
state. A seven-silver payment changed 93/107 to 86/114 as both panels
closed the trade, and reconnect confirmed both balances. Cancelling
another seven-silver offer left 86/114 unchanged. Exchanging seven for
twelve then produced 91/109 in both live state and fresh logins. These
checks used scripted session commands and offscreen UI rendering.
Interactive input and full world rendering were not exercised.

### Locked equipment in direct trades and booths

Conquer 0x4b344e tests both low lock bits. For a direct trade 0x473444
checks the counterpart through 0x4bd1fd and the partner list through
0x4c012a. Remaining minutes at 0x4bfd35 must have reached zero.
Otherwise the ordinary client selects dialog 0x2d (StrRes 11185).
The trade flag read by 0x4bd1a2 is set near 0x4bd18a from 0x4b89aa on
either name, which checks for a [PM] or [GM] suffix.

MsgServer 0x4844ce dispatches 1056/6 to the trade object's slot +8.
0x48c5e0 and the opposite side at 0x48ca77 test both lock masks
through 0x451a98. The relationship lookup 0x421003 must return a
record with zero at 0x457b61, or one party must pass virtual +0xbc
(0x4d8538 and 0x4d9a48 point to 0x42668f, checking [GM] and [PM]).
Thus the owner's PM character is exceptional. The rewrite keeps
direct trade server-authoritative, including removal by 1056/11.
It does not infer permissions from character names or block direct
offers from possibly stale partner minutes. The preflight denial dialog
for direct trade is not reproduced.

For booths, 0x46cf4d selects dialog 0x2f. Conquer 0x41ce12 dispatches
it to 0x41d9ab (StrRes 11187), sets the window text and shows the dialog.
MsgServer 0x439115 and 0x439126 reject either lock bit before the price
check for both currencies, without the partner exception. A read-only
check of the owner's inventory confirmed a +12 type 480339 with
SpecialFlag 1 and then 3 after requesting an unlock. The other +12
equipped club had flag 0. No sale or item change was performed by the agent.

The December 15 owner screenshots show StrRes 11184 in red after durability,
and 11192 with the item name and decimal year, month and day below
the bonuses during unlocking. Client references are 0x46fd03 and
0x4b33ba. Use 1008 byte 38 and update from owned 2048 responses,
including the server date. Keep the warning until actual completion.
The local date never changes the item's eligibility.

SpecialFlag is a bitmask. 0x451a98 tests a mask and 0x451aaf sets
attribute 0x13. The lock paths write 1 at 0x465684, 3 at 0x465565
and 0 at 0x416ff7 when the contract matures. Mask 2 alone is a test
for pending unlock, not a fourth normal state observed in those writes.
Action 2 of packet 2048 is separately a date lookup. Conquer 0x4b9dbe
writes ID at +4 and action at +8 in a 16-byte packet. MsgServer 0x475dd3
reads the contract via 0x4654e9 and responds with action 2, flags 3 and
the date at +12. The rewrite queries once on a newly pending owned
1008 and ignores a stale reply after cancellation. See [Item Lock and Team](item-lock-team.md)
for explicit changes. The original client's exact lookup timing remains unverified.

## Trade partners

MsgServer 0x456ef2 constructs 2046. The handler 0x456f89 accepts a
reciprocal request (0), decline (1), delete (4) and trial query (7).
It sends 5 for actual list entries, initially with 0x10e0 minutes.
0x42122e computes remaining time using 259200 seconds divided into
minutes, sends the list and signals completion with 8. Presence changes
use 2 and 3 (also 0x411f5f). Only the completion message triggers the
login review. Rows use server minutes and refresh on selection. See
trade1214-011, -013 and -016. GeneralBG and GeneralShuxingBG1 draw the
list and details. Friends and trade partners remain separate.

### Login confirmation

Per the December 16 owner clarification, open the reminder only at
initial partner list completion (2046/8) when a trial or pending unlock
exists. The first snapshot may already include that completion. Subsequent
1008 and 2048 changes update inventory and any open review without opening
another reminder. The login trigger is a client presentation rule.

GUI.ini 333 and Conquer 0x45293d use RegisterBG, Collude, ItemBG and
HeadBG. Groups 2192 and 2219 provide nine checkboxes per column.
Controls 2257 through 2260 page each side. MsgServer 0x42122e fills
2046/5 wire +12 from an online peer. Retain the portrait across presence
updates and fall back to other known portraits. The recording shows a
blank frame when no portrait is available.

The OK callback at 0x4519f2 calls 0x45288d to check both vectors at
+0x88 and +0xa0 before closing. There is no separate continue request
in this path. Cancellation uses 2046/4 for partners or 2048/0 for items.

MsgServer 0x451a98 checks item attribute 0x13. 0x47dfdd and 0x4862d5
copy it from record +0x46 to 1008 wire +38. Bit 2 (mask 0x02) indicates
a pending unlock. Only owned items enter the review. 0x475d71 builds
16-byte 2048 with ID at wire +4, action +8, flags +9 and date +12.
0x475dd3 and 0x465520 process lock changes. 0x416f1e emits action 3
for an expired unlock, then action 4 with the player's ID to end the scan.
The [live item lock checks](item-lock-team.md#live-item-lock-checks-december-20-2026)
cover cancellation and expiry on login. The partner check below covers
portrait availability. Delivery of mode-4 items remains unverified.

## Admission interruption

MsgServer 0x4a1c20 validates the game admission and can explicitly
reject it on 2101. 0x49bf3f can return ANSWER_OK before user data.
Conquer 0x46a49d handles the system reply separately from world entry.
No unique duplicate-login reason was established in the available
traffic. The rewrite uses a bounded compatibility retry if the initial
game connection times out after eight seconds or closes/resets before
character receipt. It closes the old writer, waits one cancellable
second, obtains a fresh redirect and performs the handshake once.
Explicit denials, character creation, post-registration admission and
already initialized characters do not enter this path. Server eviction
and eventual admission have not been exercised with an occupied account.

### December 20 market fixture diagnosis

Both muted clients entered map 1038 with their original zero CP balances.
They saw each other, logged out and rejoined on the same server with
normal timeouts. Changing only PlayAlpha's `cq_user.emoney` to 50 while
disconnected reproduced the timeout before character receipt. PlayBeta
still entered with zero CPs. Restarting the isolated server with those
same balances reproduced the split. MsgServer logged `m_setStatus`
(User.h 1308) and `IF_NOT(pUser)` (MapGroupKernel.cpp 252). The earlier
two-player failure also left two players counted after disconnection.

The [native character loader](attribute-points.md) at MsgServer 0x456102
checks CP balance integrity. A direct balance-only edit leaves the
record inconsistent. This explains the fixture-specific failure. The
two log messages alone do not identify the cause of other timeouts.
For CP tests use a server reward through an isolated lab task. The
supplied database contains type 1001 `e_money` rewards in actions
500083 through 500088. Check the resulting balance after a fresh login.
The diagnostic run inspected these actions without executing them.
The [live follow-up](#live-cp-purchases-and-locked-offers-december-20-2026)
used a temporary reward task and verified normal admission with CPs.

🟢 **PASSED** — Restoring PlayAlpha's original balance and restarting
the isolated server cleared the failure. Both clients entered map 1038
and saw each other without an admission retry. After logout both CP
balances were zero, silver remained 86/114 and PlayBeta still had
the unlocked sword equipped. Logs are in the ignored
`private-validation/server-lab/partner26` directory.

## Market

MsgServer 0x45d64a dispatches 1010/111 to 0x414a0d. It looks for
kind 16 at the player's x minus two and same y. The request specifies
the desired stall position and facing. The successful reply puts the
allocated booth ID at +12. 0x438e25 and 0x438e75 reach 0x439b58,
which emits 2030 via 0x482d7c with kind 14, look 400 plus facing and
the owner name. The client uses npc.ini types 108 (ShopFlag) and 40.
For named kind-14 booths, MsgServer 0x482c26 binds the packed-string
buffer at object +0x1a via 0x4a559d. Payload starts at object +0x0c,
so the count is wire +18. 0x4a5519 writes length at +19 and name at
+20. 0x4a5624 includes the count in the packed size. 0x482d7c adds
15 payload bytes and the wire header, leaving one unused trailing byte.
Conquer 0x4e0390 reads string zero via 0x4efd40. Treating the length
as the count previously made a valid booth spawn fatal. Keep the ordinary
NPC profile intact. This explains a disconnect path, without a live trace
from the reported session.

Trade requests use a system notice, with right-click cancellation shared
with inspection. Trade and inspected gear use the existing quality
animation frames behind the item, based on the visible trade page and
the inspected server slots. The inspection off-hand control 258-1379
always has Image160. These layout choices follow the supplied images.
Contribution controls share the original 309 dialog coordinate space
on wide viewports.
0x439cf6 emits removal via 0x482f40, 2031 action 2 at +12.
1010/114 clears the owner's interaction. Closing a buyer view is local.

### Owner presentation and movement (December 15)

Rechecked the frozen executables against the hashes in the project evidence.
Conquer 0x4c06dd dispatches 1010/111 and 113 to 0x4c330e. The request
includes packed stall coordinates at +12 and x, y, direction at +16/+18/+20.
A successful local reply stores the assigned ID and calls 0x4a7711 with
action 250 (Sit). MsgServer 0x45d64a uses 112 for temporary removal and
113 for reappearance. Use 114 (0x427d8e) to leave.

The active check at Conquer 0x4363aa calls 0x4c38fc (map bit 0x10 and
vending state). The 0x45fb55 control uses Magic.Ani XpSkillType2, 50x50
at the right edge, 173 pixels up from the bottom. The rewrite keys the
control to confirmed ownership. It uses the existing booth close command.
The movement worker discards routes, jumps, combat and automatic portals
while vending, preserving the action panel. These restrictions follow
the owner request. The exact set of native blocked inputs is unverified.

NpcType40 maps through SimpleObjID 19 to 9990115, motion 999115100
and texture 9990115.dds. Draw this mat on the ground before actors.
When an owner receives the acknowledgement first, use the returned ID,
position and facing to display the mat pending 2030. A complete spawn
takes precedence in either order. This is a compatibility measure.
The live two-player check below covers mat placement. The relative order
of the acknowledgement and spawn remains unverified.

MsgServer 0x47f079 handles 1009. Query 21 and buy 24 use booth ID
at +8. Buy uses item ID at +4. 0x4399ee sends 1108 via 0x483ced
with mode 1 for silver or 3 for CPs. 0x43909f checks owner submissions
22 and 29 with a 20-listing limit. 0x4392cd emits removal 23 with the
item ID and booth ID. 0x4393b8 handles purchases. Buyer confirmation
rechecks the complete received listing before sending. The request
does not carry a price guarantee. GUI.ini 233 and 234 share the
Dialog34 six-entry layout. Frame social1213-092 shows the seller price
window.

### Shop confirmation, listings and hawking (December 15)

Verified Conquer.exe SHA-256
`97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89`
and MsgServer.exe SHA-256
`38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351`
before checking the following paths with REA 7.1.0 and static call sites.

Conquer 0x4a7d8d reaches 0x4c330e in the action completion path.
The requested order is to confirm the selected ShopFlag first, then
approach and revalidate the tile before requesting 111. Cancel discards
the selection. The shop's X, Close and Escape hide the owner panel.
Clicking the owner's mat shows the current listings again. The right-edge
button alone requests 114. These window interactions follow owner feedback.
The native teardown at 0x4c3574 clears the booth ID, active state and
hawk text and sends 114. Hiding a panel has no server state change.

Conquer 0x4c3614 calls 0x4bbf16 on submission. The 24-byte 1009
contains item identity at +4, positive price at +8, silver action 22
or CP action 29 at +12 and the clock XOR player ID at +16. The rewrite
uses its monotonic session clock. The two price fields share one amount.
Switching currency clears the previous amount and selecting the same
currency preserves it. MsgServer 0x47f079 passes one price
and a zero in the other currency to 0x43909f. Both prices below one
fail. The server also checks the item, duplicates, capacity and a
minimum derived using integer division by five and currency conversion.
Only success reaches the seller echo at 0x47f716. The other branch
of 0x4c3614 transfers the acknowledged item from the visible bag
to the booth list. The rewrite preserves ownership, hides the listing
from bag cells and restores it on withdrawal or leaving. After eight
seconds without confirmation the client warns and drops the pending
marker, with no automatic retry or speculative sale. This timeout is
a local usability choice. A late acknowledgement remains valid while
the booth is active.

Conquer 0x42c48a calls 0x4c3838 with the advertisement (64 encoded
bytes maximum). It sends 1004/2104 to 大家 (GBK B4 F3 BC D2) and
copies the message to 0x56ece8. MsgServer 0x45877c checks for an active
booth through 0x45bc85 and stores the validated text via 0x45bc6d at
booth +0x34. Conquer 0x4d3bc3 handles incoming 2104 by sender name,
storing text on the actor at +0xc38. The nonempty check near 0x4b7102
and the random check before the speech call show local replay. The
rewrite uses six seconds visible and fourteen seconds hidden as an estimate,
with ordinary speech taking priority. No periodic chat packets are sent.
The store branch returns without broadcasting to existing viewers.

The booth editor and the session validate the same trimmed advertisement
using the selected wire profile. Legacy keeps the original 64-byte GBK
limit. The optional modern profile allows 192 UTF-8 bytes on channel 2104.
This is a client extension for compatible servers. The editor retains its
64-character limit in both profiles.
In MsgServer 0x45d64a, action 115 looks up the seller by player ID
at wire 12 and calls 0x439d9e. This returns a nonempty 2104 message
only to the requesting viewer. The worker pairs nearby seller tiles
with the mat one tile east. It asks for missing hawks every three
seconds, then checks for changes every ten seconds, limited to four
requests per second total. These are compatibility intervals, not
verified native scheduling. In-range delivery needs a live check.

### Market visibility and facing

MsgServer 0x439b58 broadcasts 2030 when creating a booth. Its separate
0x438f32 visibility path sends the viewer an extended 1109 through
0x483eed and 0x484083, followed by channel 2104 when a hawk exists.
The two extra dwords at wire 8 and 12 come from the first two listing
records. Preserve them in the raw packet. Type 1109 carries ID at 4,
x/y at 16/18, look at 20, kind at 22 and sort at 24. Packed names begin
at 26 with a count, then length and bytes, plus one allocation byte.
Conquer 0x4e5fdb branches on kind 14, looks up look / 10, reads name
zero via 0x4efd40 and adds the role via 0x4c8f63. Both packet forms
share the NPC store, removal, culling, model and picking. Other extended
NPC kinds are limited to known layouts. ShopFlag kind 16 can now use
the same extended packed-name layout via the generic role branch at
0x4e5fdb. This is compatibility coverage based on the field layout.
The extended flag fixture is synthetic. Only a real server kind 16
can start an approach.

MsgServer 0x414a0d queries the flag and requested tile with 0x42c8b1.
The constructor 0x438e75 can return success even when 0x439b58 skips
insertion because an object of type 0x1200 already occupies the mat
tile. The rewrite checks the actual mat before prompting, approaching
and submitting. A seated remote player on the seller tile also blocks
setup while visibility catches up. This is a client precaution and
cannot atomically reserve a tile across sessions. The server remains
authoritative.

During the approach the client rechecks the flag, seller and mat against
the current entity store. Any known NPC on the requested mat blocks setup
(the 0x1040 check in 0x414a0d). A confirmed wire mat takes precedence
over a local placeholder for an accepted setup in either arrival order.
Competing wire spawns remain server-owned. The client rejects listings
when another mat occupies the seller's space, and closes a buyer's view
when its mat leaves visibility. These safeguards cannot guarantee atomic
reservation on an unmodified server.

Conquer 0x4a7db5 requests the booth through 0x4c330e, then 0x4a7de6
builds action 79 from the player tile. For facing 6 the direction table
at 0x535ed8/0x535ef8 places the mat one tile east. MsgServer 0x45d64a
uses action 79 to update and broadcast facing at +20. Action 81 sets
the social pose separately. Conquer 0x4c06dd applies 79 via 0x4a4fe9.
Shift-click while vending retains the pose and its clock. The mat keeps
its original orientation.

### Item backgrounds in direct trade and Market (December 26)

Static REA 7.2.0 on Conquer 97ccc3276d46 and MsgServer 38c676e1db7e
distinguishes the controls. Direct trade updates at 0x475a07/0x475a17
call 0x45b1ca/0x45b380. Both lists bind the same effects as inventory
through 0x464b72, including GoldenLight for 700001–700063 and YellowLight
for the special item types in [world UI](world-ui.md). The 1056 trade
flow uses the item type supplied by 1008.

Market dialogs 233 and 234 at 0x435d7b/0x435d97 correspond to members
+0x3dfe8/+0x40614 constructed at 0x435025/0x435035. Their page binders
(0x43a4c8/0x43a802/0x43af8c and 0x43d355/0x43d728/0x43da50) exclude
700000–800000 and types at least 1000000. They map final digits 6–9 to
effects 4–1 and otherwise pass zero to 0x466122. Neither side assigns
gem or special lights. Rust limits that filter to the booth slots so
the bag keeps its own animation. Server 1009 listing acknowledgements
and buyer query 21 (0x4399ee to 1108 via 0x483ced) supply listing
data. Light selection is local.

The December 26 Windows headless seller and buyer exports in
`private-validation/check1226/hud-sound` show plain slots for
700011/700012/700013 alongside a lit 480339. The export checks one
frame for unlit listings and eight varying frames for graded ones.
These are synthetic listings, separate from the live purchase below.

### Two-player Market check, December 20

Two muted Windows clients used the isolated original server. A temporary
travel NPC moved both players into Market (1036) because direct login at
the saved Market position redirected them to Twin City. The supplied
kind-16 flag 50 was at (118,217). Both clients saw the seller sit at
(120,217) facing 6 and the kind-14 mat at (121,217).

The seller listed sword 410003, ID 770960, for 25 silver. The buyer saw
the price and the hawk “Sword for 25 silver” above the seller with the
shop panel hidden. Withdrawal cleared both lists. Relisting updated the
seller immediately. The buyer's open list stayed empty until another
query. Docker REA 7.2.0 on the hashes above shows MsgServer 0x47f079
dispatching query 21 to 0x4399ee. Adding through 0x43909f returns to the
seller acknowledgement. The client does not poll for new listings.

The purchase cleared both lists and moved the sword into the buyer's
bag. Buyer and seller balances went from 86/114 to 61/139. Fresh logins
confirmed both balances and the same item ID. Reversing the roles and
selling it back restored 86/114 and the original owner re-equipped it.
The clients used scripted session commands and captured the rendered
windows in `private-validation/server-lab/booth25`.

Both closures removed the mat and hawk. The seller's client cleared Sit
while the observer still saw the seller seated. An experimental observer
reset failed when equipping a weapon restored the seated pose on the
next actor update. Rechecked Conquer 0x4c34fd (including 0x4c3574) and
MsgServer 0x427d8e. The client's teardown sends 1010/114 and the server
releases the booth. No separate stand request was found in that teardown.
The movement worker now discards pending intents on closure but preserves
the seller's active social pose until movement or another action replaces
it. This follows the observed server state without sending an extra action.
In the final run, closing with the sword still listed removed the mat,
hawk and buyer panel. Both clients retained Sit. Equipping the returned
sword produced a fresh 1014 with action 250 at wire +59. Both views
then showed the seller leave Sit when walking to (120,219).

## Online trade partner check (December 20, 2026)

Two muted Rust clients used scripted commands against the isolated
original MsgServer on map 1038. Both partner lists started empty.
PlayBeta saw PlayAlpha's name in the invitation. Declining cleared the
prompt and left both lists empty. Accepting a second invitation added
one online partner on each side with 4,320 minutes remaining. Neither
client opened the login review on acceptance. A 2046/7 query returned
4,319 minutes. Both friends lists stayed empty.

With both clients disconnected, the test aged only the two new
`cq_business.date` values to leave 165 seconds of the trial. Neither
clock changed. Both clients reopened with two minutes remaining and a
single review row. PlayAlpha saw a blank portrait frame (lookface 0)
and PlayBeta saw PlayAlpha's portrait (11003). OK left the review open
until the partner checkbox was selected on each client. A later query
returned one minute on both sides. Captures and scripted observations
are under `private-validation/server-lab/partner26`.

MsgServer 0x456f89 divides the remaining seconds by 60 and calls
0x457b65 when fewer than one whole minute remains. During that final
partial minute, a 2046/7 query changed both clients from one minute to
zero. Both database dates became zero while the partnership remained.
PlayAlpha saw PlayBeta go offline on disconnect. After fresh logins
both clients showed the partner online with zero minutes and no review.
PlayAlpha's 2046/4 removed both entries. A database check after logout
confirmed zero partner rows for these accounts.

## Market regression checks (December 20, 2026)

The [December 16 transaction checks](dec16-online-transactions.md)
already recorded a live 30-CP booth purchase with both balances and
ownership verified. That check used scripted sessions.

The buyer session test now exercises a 25-CP listing with exactly
25 CPs and no silver. With 39 bag items and an equipped weapon, it
queues 1009/24 with the item and booth IDs and leaves the balance,
ownership and listing unchanged pending a server response. Changing
the listing currency before confirmation or filling the 40th bag
slot prevents submission.

The Windows headless UI export presses and releases the displayed
controls for silver and CP confirmation, partner timer queries,
both review checkboxes, OK and inspection targeting. The checks cover
the selected currency, query identity, incomplete review and switching
inspection on and off. They do not exercise operating system input or
selection of another character in a live world.

The initial December 20 market retest could not reach the world. The account
service accepted login and the bridge connected to the game server,
but character data never arrived. The previously successful partner
client also timed out with the original fixture. A private build with
a 45-second first admission deadline timed out through its retry.
The [controlled follow-up](#december-20-market-fixture-diagnosis)
isolated a balance-only fixture edit. The normal deadlines are unchanged. Both
lab balances, the equipped unlocked sword and the original startup
SQL were verified after cleanup.

## Live CP purchases and locked offers (December 20, 2026)

Two muted Windows clients used the original isolated MsgServer with
normal admission deadlines. Temporary lab NPCs invoked type 1001
`e_money += 50` and type 1003 travel to Market (1036, 120,217).
The original starting balances were 86/114 silver and zero CPs each.
Both clients and the database showed 50 CPs each after the rewards.
Fresh logins retained them. The private harness sent session commands
for travel, booth setup, listing and query. For the clicks and drags
below it called the client mouse handler with press and release events
at 1024×768. Evidence is in `private-validation/server-lab/market29`.

🟢 **PASSED** — PlayBeta clicked the trade prompt and dragged sword
770960 into the offer. PlayAlpha saw the sword and offered seven CPs
through the session. Clicking OK on one side and Close on the other
cancelled the trade. Ownership and both balances stayed unchanged.

🟢 **PASSED** — Both clients received a mode 3 listing for 25 CPs.
PlayAlpha clicked Buy and confirmed the price. Both listings cleared.
The sword moved to PlayAlpha and the balances became 25/75 CPs.
Fresh logins agreed. The reverse booth purchase returned the same ID
to PlayBeta and restored 50/50 CPs. Silver stayed at 86/114.

🟢 **PASSED** — With both players disconnected the lab set the sword's
lock flag to 1. The clients had no trade partnership. Neither dragging
the sword nor submitting a direct offer left it in the trade. Dragging
it into the booth displayed the locked equipment warning. The buyer's
query found no listing. The lab restored the flag after logout.

🟢 **PASSED** — A temporary type 501 task supplied the buyer's bag
items. At 39 items the seller's direct offer included 770960. After
cancellation and filling slot 40, the same offer did not remain in
the trade. With the full bag, confirming a 25-CP booth purchase
displayed the client's inventory warning. The listing stayed visible
on both sides, both balances stayed at 50 CPs and PlayBeta kept the
sword. This tested the client guard before purchase submission.

🟢 **PASSED** — Clicking Inspect and then PlayBeta opened the live
equipment panel with the equipped sword. The harness opened the
partner tab directly. Clicks on Add and the target produced a named
request. Declining left both lists empty. Accepting a second request
added the partner on both sides. Clicking the timer opened details.
After reconnecting, both clients checked the trial row and clicked OK.
Delete and its confirmation removed the partnership from both lists.

After logout the lab removed only the 40 temporary items (770961–771000).
The server deducted the reward through type 1001 before the final
reconnect. Both clients returned with zero CPs and empty bags. The
database confirmed 86/114 silver, the original unlocked sword equipped
in slot 4, and no partnerships. The temporary NPCs, tasks and actions
were removed and the startup SQL restored.

## Mature partners and the seller price dialog (December 20, 2026)

🟢 **PASSED** — The two disposable players formed a partnership through
session commands. Both received 4,320 minutes. With both disconnected,
the lab aged just those two new records past three days and set the
equipped sword's lock flag to 1. On login MsgServer cleared both dates
and both clients reported zero minutes. PlayBeta unequipped sword
770960 and offered it to PlayAlpha. Both players agreed. The database
and fresh client sessions showed the same sword in PlayAlpha's bag
with the lock intact. The reverse trade returned it to PlayBeta, still
locked. Both balances stayed at 50 CPs. The players ended the partnership
before the lab restored the original lock flag while disconnected.

🟢 **PASSED** — After opening the booth by session command, PlayBeta
dragged the sword into the empty listing slot, selected the CP field,
entered 25 through the UI text handler and clicked OK. Both clients
received item 770960 at price 25 in mode 3. PlayAlpha clicked Buy and
confirmed. The listing disappeared on both sides. Fresh logins showed
PlayAlpha owned the sword and the CP balances were 25/75. Repeating
the same dialog and purchase with the roles reversed restored 50/50
and PlayBeta re-equipped the sword. Silver remained 86/114.

The private harness simulated window focus during scripted mouse events
at 1024×768. An earlier invitation click in a hidden window left the
prompt open. Evidence is under `private-validation/server-lab/market30`.

## Verification limits

Headless UI exports use synthetic peer data derived from a saved local
snapshot. They exercise presentation independently from online delivery.
The automatic approach, exact stall direction, icon assignments, help
topic for inspection, and some modal placements are reconstruction
choices. The live checks used scripted commands and client mouse
handlers. Physical desktop input and uninterrupted real-time observation
of the entire three-day trial remain unverified.
