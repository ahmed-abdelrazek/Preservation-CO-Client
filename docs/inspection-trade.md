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
| 4, 5 | Terminal window notifications | 0x48c38d, 0x48b361 |

0x48b52a checks balances and items. Displaying an offer or agreement
does not transfer anything. Incoming 1008 mode 2 belongs to the peer
offer only. Inventory and balance changes still come from the server.
The client compares the displayed offer with session state before queuing
agreement. This cannot detect changes still in flight.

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
Live cancellation, portrait availability and delivery of mode-4 items
remain to be checked online.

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
The packet order and live two-player appearance still need confirmation.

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

Both sides of the shop use the inventory quality filters and eight
100 ms light frames behind the visible page's items. Conquer 0x43efc6
and 0x465658 establish the shared quality mapping and draw order.
The booth application follows the requested presentation. Server 1108
and seller 1009 acknowledgements provide the item data.

## Verification limits

Headless UI exports use synthetic peer data derived from a saved local
snapshot. They exercise presentation independently from online delivery.
The automatic approach, exact stall direction, icon assignments, help
topic for inspection, and some modal placements are reconstruction
choices. Two connected players still need to verify acceptance, rejection,
item and balance reconciliation, trial expiry, selling, buying, hawking
and the moving inspection portrait. No live account changes are required
to run these regression checks.
