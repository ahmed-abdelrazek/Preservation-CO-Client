# Inventory, Settings, Guild and Help

December 16, 2026. Frozen SHA-256 identities checked before using the
repository's REA 7.1.0 results and executable MFC message maps.

* Conquer.exe `97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89`
* MsgServer.exe `38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351`

## Inventory

Conquer 0x43b3af binds 1561 and 1562. The handler bytes at 0x43bc8c
and 0x43bcae post 0x464 selectors 0x19 and 0x1a to 0x46ba10.
Silver enters 0x41ce12 mode 5 (StrRes 10006). Original 0x4bd892
checks map flag 0x400, a minimum of 100, funds and nearby free space.
0x4bbff1 sends 24-byte 1009 with amount at +4, Y at +8, X at +10 and
action 12 at +12. MsgServer 0x47f079 case 12 checks distance below
10 and amount above 99 before 0x463cd0 handles funds and floor placement.
The rewrite adds confirmation, shares the owner's randomized 3x3 drop
policy and waits for server changes. Map restrictions remain server enforced.

The CP control resolves the OEM/Common.ini Emoney URL (0x4ebd64).
It opens a web page. There is no game purchase packet on this path.
The rewrite pins the supplied HTTP URL, warns first and passes only the URL
to the system opener. The site's ownership and availability are unverified.

## Settings

138-1532 Button102 leads through 0x455726 (warning 10042), 0x40a289
(warehouse code 10476) and 0x4a99e5. The 24-byte 1010 has identity +4,
code +8, X/Y +12/+14, facing +16 and subtype 95 +18. MsgServer 0x45d64a
case 0x5f checks the code via 0x427017 before persistent deletion.
The rewrite requires explicit numeric input even for zero and checks the
character again on submission. It leaves shared local settings intact.

138-1082 Button108 opens Furniture via 0x455923 selector 0x47 and
0x46ba10. 0x44565b uses GUI 255, Dialog40 and buttons 401, 402, 3, 4
and 5. Lay at 0x4457bd returns immediately. Help35 describes using an
inventory item. The rewrite opens inventory and guidance for Lay.
Delete at 0x4457be selects 0x5d, target
mode 19. MsgServer 0x482f8e handles 2031 branch 3 (ID +4, action +12),
checks eligibility at 0x44fdba (attribute 27 bit 0x20) and ownership at
0x44f1ef. Mapping the bit to received NPC sort remains provisional.

## Guild

The December 13 UI recording around 115, 132 and 138 seconds and Conquer
0x44a739, 0x44aba6 and 0x44b42b establish GUI 133, Dialog8, Dialog28
at (20,48), Image80 at (34,57), Image81 at (20,48), Button80 through
Button89 and Button810. 0x44b317 selects a join target (selector 0x2e,
10066). 0x44b1c1 handles rank-dependent controls and the leave threshold.
0x44b7dd selects donation, 0x44b811 edits the bulletin, 0x44b94c and
0x44ba78 show allies and enemies. The roster Invite shortcut is an
addition. Alliance, enemy and rank displays use server data. No promotion
or diplomacy mutation packet was inferred from display controls.

* 0x4e6c39 reads 1106 guild ID, donation, fund, count, rank and leader
  at +4/+8/+12/+16/+20/+21. 0x4dd546 handles 1015/21 and /22 names.
* 0x4c7934 and 0x4dd325 request 1015/11 (12 bytes, cursor +4 initially
  0xffffffff, command +8). Server 0x476330 checks membership and forwards.
  0x4dd546, 0x4c7a52 and 0x44bce2 handle returned cursor, count +9,
  packed name/level/online rows +10 and two trailing bytes.
* 0x44bc20 calls 0x4c78bb for Talk 1004 channel 2111 to 大家.
  MsgServer 0x45877c checks membership and rank at least 90.
* MsgServer 0x4813ff and 0x481491 handle 1107 action +4 and parameter +8.
  Actions 1 and 2 pair application and recruitment. Action 3 requires a
  nonleader with at least 20,000 donated. Action 4 needs the target ID,
  leader authority, matching guild and at least 100,000 guild funds.
  The rewrite resolves nearby players and named online profiles. Action 6 handles
  guild names, 11 donates positive available silver via 0x474d46 and 12
  refreshes via 0x473bf8. The server decides each outcome.

## Help and verification

Conquer 0x44bbf9 and 0x43bc6a request Guild 8 and Inventory 13 via
0x464/0x35. The local More index uses the supplied Help HTML topics,
including ordinary shop 12, shortcuts 25, selling/buying booths 28/29,
Furniture 35, Mall 45 and trade partners 56. It runs no page scripts
and needs no server transaction. The index is a local navigation choice.

Session fixtures check packet fields, permissions and malformed member
rows. The headless world UI export exercises placed controls at wide
resolution, confirmation, cancellation, topic selection and roster rendering.
These checks use synthetic data. No live account deletion, currency change,
guild management, external purchase or house operation was tested.

## December 16 follow-up

The same binary hashes apply. REA results and the MFC handler tables
were checked against the supplied executables. SQL references below use
the original lab baseline, without running any player actions.

### Guild Director

Guild Help 8 describes viewing allies and enemies. In the server's
0x481491, unrecognized 1107 actions bypass the mutation handlers.
The management actions belong to the Guild Director. The supplied
cq_npc row 10003 points to task 10030 on map 1002 at (398,392).
NPC appearance 150 maps to NpcType15 in npc.ini. The December 18
client removes the locally added Director title shortcut and its click
target. Contact the NPC in town through 2031. The existing 2032 path keeps the
server's link byte, input limit, page revision and text submission.

Guild GUI 133 uses the same bounds for its background and status icon
occlusion. The 2D KnightIcon artwork (Conquer 0x4ab2dd and 0x4ab4e4,
effect.ani) previously drew after the windows. It now blends underneath
the HUD like the GPU status effects. See [status icons](world-ui.md).
The editable announcement field uses the text cursor, following the
owner's request. These are local display and input changes. The original
0x44b811 edit and 0x44bc20 submit paths and MsgServer 0x45877c
permission checks described above still apply.

| Director action | Offered choice | cq_action row and type |
| --- | --- | --- |
| Appoint deputy | 10292 | 10383 / 705 |
| Dismiss deputy | 10293 | 10393 / 706 |
| Declare enemy | 10301 | 10403 / 711 |
| Remove enemy | 10302 | 10413 / 712 |
| Form alliance | 10303 | 10423 / 713 |
| Dissolve alliance | 10311 | 10433 / 714 |

The alliance text continues at 80001041 and asks for both leaders.
The rewrite relabels matching English choices at that NPC. Availability
and acceptance depend on the configured tasks. No direct synthetic 1107
action is sent to promote, demote or change diplomacy.

Selecting a roster member requests 1015/26 as documented in pk-chat.md.
For an off-screen player the returned profile must match the guild name.
The selected name must still be an online roster member and the requester
must be the leader. A profile reply never submits a kick. A second,
explicit confirmation issues 1107/4 with the resolved ID. MsgServer
0x481491 looks up an online player by ID via the player manager at
0x40ad85, slot +0x48, then checks rank and guild identity. Offline removal
is unavailable. A missing profile or guild name prevents a distant kick.

### Furniture

Help 35 describes right-click item use, pointer placement, left-click
commit, right-click cancel, and deletion as the only change after placement.
For example, item 721181 invokes 410480 in cq_action. The script checks
map type 1024, owner, house level and furniture count before 410485
(401) asks for lookface 51, kind 25, sort 32. Rows 410490 and 410491
create the object and remove the item on the server.

Conquer's receiver at 0x4e06dd routes 2031 event 5 (+12) using kind
(+14) and appearance (+8). 0x4a9d29 sends terrain appearances through
0x486d50 at the pointer tile. The quotient and remainder on division by
10 select terrainnpc.ini NpcType and Dir. The rewrite handles 25/26
and prepares the referenced map scene parts and ANI frames on a bounded
worker. Only a pending, stationary offer on the same movement epoch
allows placement. The 18-cell bound, clear floor check, translucent
preview and Escape cancellation are local choices.

0x4e05a3 writes a 20-byte 2030 with X/Y +8/+10 and appearance +12.
MsgServer 0x482e0c passes the five words at +8 through +16 to the
pending script, including the last two zero words. No inventory or NPC
state changes locally on submit. For received furniture the renderer
uses 2030 and supports the extended 1109 layout from 0x484083 as a
compatibility case. Actual house traffic, scene offsets, occupied tile
collision and selection through transparent sprite pixels need live
verification. Deletion uses the earlier 2031/3 path with confirmation.

### Help navigation

The shortcut panel now has a Help control for page 25. The reader
recognizes local help-number links in the shipped HTML, including
300/310 and 330/340/350. Additional chapter keys are internal only.
The More directory links to the introduction and topic pages. Rendering
uses the shared chat font, so glyphs differ from the original embedded
browser. The client never executes scripts or navigates to external URLs
from the Help viewer. These controls have no server protocol.
