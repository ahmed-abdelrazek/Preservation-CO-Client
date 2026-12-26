# PK and chat, December 14

The two owner recordings are 1026×788 including window chrome. Coordinates below
refer to the 1024×768 client area. Docker REA 7.1.0 evidence is in ignored
`private-validation/rea`. SHA-256 checked before using addresses:

- Conquer.exe `97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
- MsgServer.exe `38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`

## Targeting

The PK recording at 00:51 shows PK, Team, Peace, Capture above the strip at
y=674. Control.Ani Button47/48/49/412 are PkFree/Group/Safe/Arre. The
recorded messages at 00:26–00:45 describe the target rules. Live monsters
remain eligible. For players, PK permits anyone, Team excludes teammates,
Peace excludes everyone and Capture checks flashing, red or black status
(existing mask 0xc001). Per the owner's follow-up, only PK and Team show
the attack cursor for eligible targets. Capture and Peace keep the normal
cursor even over live monsters. This local hover rule leaves clicks and
server validation unchanged.

### Summoned and city guards, December 26

Docker REA 7.2.0, both hashes above, with local instruction checks in
`private-validation/check1226`. Conquer 0x4b528e classifies 700001–799999
as pets. MsgServer 0x477dad calls 0x48281c and sends the summoner 2035.
The 36-byte packet carries ID at +4, look at +8, a configuration value
at +12, tile words at +16/+18 and a 16-byte name at +20. Conquer
0x4e4d7c registers the pet through 0x4aa7fa. The local lookup at
0x4a5086 uses 0x4aa891. The rewrite accepts a visibility update (1014)
on either side of 2035, keeps ownership through a refresh and discards
it when the actor leaves. A later 1014 alone cannot establish ownership.

MsgServer 0x425a8e checks the owner via 0x47c1d9 before the PK mode
branches and tests team membership via 0x42b46c and 0x45cff0 in Team.
The rewrite suppresses attacks and pursuit of a known local pet in every
mode. Other players' pets follow player eligibility in Peace and Capture
as requested. Capture checks the pet's own 0xc001 mask (Conquer 0x4b7885).
1014 (MsgServer 0x46e39c, Conquer 0x4ea441) supplies no verified owner
ID for the Team check, so the server can still reject a teammate's pet
after an approach. The client never infers ownership from a name or look.

City guards such as Guard1 (403950) require Ctrl-click in free PK mode.
Conquer 0x46b1ff tests mouse mask 8 (Ctrl), passing 1 at 0x46b207
or 0 at 0x46b283 into 0x4a734e. Although 0x4a7147 admits ordinary
creatures in Peace and Capture, 0x4a7512 then checks the name for
StrRes 100028 (0x186bc, `Guard`) below ID 1000000. Without Ctrl or
outside mode 0 it displays 100029 and returns before the attack.
The rewrite uses the same English substring and exempts pets and human
players from this name rule to honor the requested owner distinction.
Native Peace admits pets at the first check and a failed Capture check
can initiate movement. Suppressing those approaches for pets follows
the requested interaction.

MsgServer 0x4173ed stops on a true result from 0x425a8e. For a
400001–499999 creature, Peace needs virtual +0xc4. Capture accepts
either +0xc4 or +0xd0. In the monster table 0x4da1e4 these resolve to
0x47cabe (neither bit 8 nor 16 via 0x423caa and 0x423e14) and 0x47c127
(mask 0x2004 clear for ordinary creatures). The monster field at index
21 is attack_user. The local baseline gives 15 for Guard1 type 900,
55 for Guard2 type 910 and 8242 for type 911. All three fail both
tests, so these modes also fail the server check.
For a pet the latter virtual consults the owner. These are static and
regression findings pending a live summoner and observer comparison.

Client 0x4a9a72 sends 1010 action 96 with the choice at wire 12 and waits for
0x4c06dd to apply the reply. MsgServer 0x45d64a case 0x60 branches on 0–3,
stores a byte at role+0x7c8 and calls virtual +0x144 and +0x148 for the reply
and notice. The displayed order is 0, 2, 1, 3. The server decides attack outcomes.

## Notice colors

PK recording 00:25 and 00:51–00:54 shows a magenta tag and red body above
the icons. At 0x4d3bc3, Talk passes color at wire 4 and style at wire 10
to 0x47c9cd. Channel 2005 keeps its supplied color through 0x47dc9a.
0x47ac60 uses green for the default tag and magenta when sender, recipient
or body contains the hero name. Style bit 2 or an identical active notice
starts a three-second pulse. The native red component steps by 8 per draw,
clamped at 119 and 255, then returns to 255. 0x47c29f walks the slots
backwards, subtracting font height plus two per line. The rewrite uses
the measured y=50, 36, 22 and a time-based 38 Hz approximation from the
recording. Simultaneous flashes use independent phases instead of the native
shared direction flag. The synthetic export shows the steady colors.

Channel 2011 (`0x7db`, `[GM]`) routes through `0x4d3bc3` → `0x47c9cd` into a
dedicated single-slot center queue (`this + 0x3c0`, `iVar9 = 1`) rather than the
bottom-left chat queue, preserving `talk.color` (`0x47dc9a`) and expiring after
15 seconds (`0x47c29f`, centered at `x = 100`, `y = (height - 142) / 2 - 14 * lines`).

## Composer and speech

Chat recording 00:09 and 00:24 show a vertical menu. GUI.ini 145-1544 and
145-1542 are the name and message fields. Control.Ani Button50 through Button55
and ad_channel show Talk, Whisper, Team, Guild, Friend, Service and Broadcast.
Client 0x456e86 draws the strip. 0x47b74e maps 2014 to StrRes 100157
([Service]). MsgServer factory 0x433115 constructs 1004 via 0x4585ad.
Handler 0x45877c reads the packed strings and dispatches by channel, including
2000, 2001, 2003, 2004, 2009 and 2014. Count is at wire 24, strings at 25.
GBK names have a 15-byte limit. The one-byte message length allows up to 255
encoded bytes. A successful socket write displays a local line. One matching
echo per sent line is suppressed for five seconds (bounded compatibility rule).
This presentation does not confirm delivery.

01:05 and 02:22 show the yellow wrapped speech above and left of the actor.
The six-second lifetime and translucent shape are estimates. The highlight at
02:10 uses Alt per the owner's correction. Alt-clicking another sender fills
the recipient and preserves the selected channel, as in the later trade
recording. The row outline and sender selection use the same filtered rows.
Saved names turn red at 03:01 and the list at 03:12
shows two names. The rewrite stores up to 20 names alongside local preferences
by character ID. Adding or removing one sends no friend request. The storage
format and limit are local choices. At 03:20 the recording shows the yellow
Delete? prompt with OK and Cancel. Confirmation applies to the captured name.
Text cursors, key repeat, keeping focus after Enter, and selecting a sender
are local input behavior and require no MsgServer request.

At 03:40 the face picker has eight columns and four rows. Conquer 0x47b563
calls CMyBitmap::ShowEmotionStringEx. Docker REA on graphic.dll (SHA-256
2d138a9c6aaae796135c0527657bda6afb20e002b5a65c1140446a9d32e21b86)
at 0x10009b00 checks # followed by two decimal digits and indexes IDataIcon.
Native animation uses (timeGetTime() / 200) modulo frame count at y minus 4.
ini/EmotionIco.ini and ani/EmotionIco.ani supply ICON0 through ICON61.
The picker inserts ordinary message text, preserving the 1004 packet path.
The rewrite uses a local monotonic animation clock. Picker help is approximate.

ini/Font.ini supplies Courier New 12 for Latin chat. By owner request,
English and Arabic chat and Help use one bundled Vazirmatn Medium face.
See [Unicode text](unicode-text.md) for coverage and emoji handling. The
owner requested Arabic presentation in normal chat input and speech bubbles.
Mixed Arabic runs use shaping and bidirectional layout on the client. Native
GBK restrictions still apply. Snapshot exports exercise the UI without
sending a message or establishing two-player delivery.

## Broadcast

December 26 paired verification on the isolated journey1226pair server
used two scripted Windows sessions. At level 120 and zero CP the client
refused a broadcast. A temporary NPC action 1001 awarded 10 CP through
the server. Two channel 2500 sends left 5 then 0. The third was refused.
Both sessions received FirstCheck and later SecondCheck in that order.
The second was absent at 105 seconds on the sender clock and present
at 128 seconds, after submission at 52 seconds. These samples bound
delivery without measuring the exact queue tick. Another server reward
left 10 CP after fresh login and after logout in SQL. The lab NPC action
was restored. Logs are under private-validation/social26/finish.

At 00:31 the original asks for confirmation and shows 5 CPs. Client 0x445c3e
uses StrRes 11043. 0x4aaf1e checks at least 5 CPs and at most 80 encoded bytes,
then calls 0x4c8cd6 with action 3 and argument 0. 0x4c8bbd binds the string
packer at wire 12. Type 2050 has a byte action at 4, argument at 8, one
packed string and a 15-byte base plus packed string data. The level 50 gate
follows StrRes 11035. 0x4d3bc3 routes incoming 1004 channel 2500 to 0x4ab121.
Display the latest received broadcast above the slider and retain the viewer.

The GameServer adapter_cfg.ini loads Module0=Pigeon.dll (SHA-256
`F4D35ADA92C7020B0D7269371DCCBB92CB3DC9F8817C32566798C23A49867017`).
This explains routing outside the inspected MsgServer 0x433115 factory.
Docker REA shows 0x100023f0 checking level 50, 1–80 bytes, 5 CPs and
fewer than five pending messages for the sender. The server handles payment.
It can release immediately with an empty queue and an open time gate, or
return 2050 action 3 with rank at wire 8 (Conquer 0x4c8d38). The server
checks elapsed seconds >59 at 0x10003470 / 0x10003b50. Queue processing at
0x10003640 / 0x100037f0 leads to 0x10003970 sending 2500 to ALLUSERS.

Conquer 0x4d3bc3 → 0x4ab121 posts 0x46a. Handler 0x479658 calls
0x45621d for the effect and 0x448943 for the queue. The rewrite refreshes
an open pending tab on delivery or rank receipt. Only a new received
2500 message ID starts the one-shot Pigeon effect. 3DEffect.ini maps
9105–9107 to C3 and DDS files under c3/effect/other/Pigeon. The shared
renderer samples two mesh and two particle layers at the authored 45 ms
interval over 2.925 seconds. Conquer.exe `0x455d84` draws it at (text left,
text top − 20), at 100%
([screen effects](actors-combat.md#effects-placed-on-the-screen-december-25)).
The silent review of the owner's 231353 recording shows the flight and
sparks at 00:13–16 and the queue notice at 00:22.5.

## Communication windows

The December 13 UI recording and December 14 trade recording supply the
visual references. The UI export includes settings, history, board, broadcast,
private chat and blacklist samples. The December 14 REA checks below use the
two hashes above.

- Conquer 0x447913 and 0x448943 query the two pending lists with actions
  1 and 2. At 0x4c8c9c the 15-byte type 2050 request has action at 4
  and a 32-bit argument at 8. At 0x4e4b8d the 2051 receiver clears on
  zero at 8, reads count at 10 and steps 112 bytes from 12. Sender starts
  at row+12 and text at row+32. It passes the value at 4 to the window.
  Conquer 0x4490b8 divides by ten. The argument and response +4 identify
  a zero-based page. Pigeon.dll 0x10002e00 and 0x10003341 build personal
  and public lists. 0x10007760 writes page, fragment offset and count.
  0x100077b0 writes the message ID, position and owner ID at row+0/4/8
  and points at +28. The released tabs filter received 2500 history.
- December 16 recheck with Pigeon.dll SHA256
  `F4D35ADA92C7020B0D7269371DCCBB92CB3DC9F8817C32566798C23A49867017`.
  GUI.ini 294 controls 1906–1908, Control.Ani ad_* and StrRes
  250205–250210 supply the priority controls and prompts. Conquer 0x46d81c
  and 0x46d862 send 2050/5 and /4 with the message ID at +8. Pigeon
  0x10007280 dispatches to 0x10002830 (up five places, 5 CP at 0x10002973)
  and 0x10002be0 (first, 15 CP). Conquer 0x4c8d38 handles acknowledgements.
  Confirmations retain ID and position and recheck ownership and funds.
  Delivery still waits for 2500. The flight ends after 65 × 45 ms.
  Flight placement remains approximate. No paid live requests were made.
- GUI.ini 240 and Dialog37 drive the board. Client 0x4e5d30 builds type
  1111 with index at 4, category at 6, action at 8 and packed count at 9.
  0x4efdb0 counts the length-prefixed strings and count byte. Calls at
  0x4c5855, 0x4c5ac2 and 0x4c5bec request lists (2), bodies (4) and
  deletion (1). Body and deletion use index zero and the author name.
  The latter requests the list again. 0x4e5da2 passes action 3 to
  0x4c5920 for groups of author, preview and date. MsgServer 0x48414c
  binds the string area and 0x484208 checks guild membership on 2204
  before forwarding. MsgServer 0x45877c checks level and guild context
  for 1004 channels 2201 through 2205. The [client page handlers](nobility-social.md)
  step by eight. Category order and matching replies still need online confirmation.
  Sending a post never inserts a local board entry.
- GUI.ini 139 uses Dialog36, Check360 through Check366 and the separate
  ChatImg and BlackImg overlays. LogBk and Log*.bmp are local artwork.
  The channel palette, friend filter and log handling are local choices.
  Record defaults off. Enabling it stores up to 1,000 subsequent chat rows
  in plaintext beside preferences by character ID, using the server calendar
  when available. Delete applies to the selected date and channel. Delete All
  clears that character's log. No server operation is needed for these filters.
- CHATGUI.ini 2232 and chat.ANI supply the private window, 64px chatFace
  portraits and three pages of emoticons. Threads use the existing 1004
  channel 2001 send, receipt, echo suppression and local blacklist paths.

## Cross-map whispers and conversation controls

At MsgServer 0x45877c channel 2001 resolves the named recipient via
vtable +44, writes the sender's packed appearance at payload +16 (wire 20)
and sends via +144 to that recipient. Ordinary nearby speech uses +140.
Conquer 0x4d3bc3 feeds (appearance / 10000) % 1000 to 0x4a31c2,
posts 0x450 and writes a row. The sender path at 0x4a6778 excludes
2001 from bubbles. The receiver can also reach nearby actor speech through
0x4c9576 / 0x4b4972. Per owner preference, both sides suppress private
bubbles in the rewrite. The sender sees the local row upon a successful write.

The received raw u32 travels with each message. Each thread also retains
the last nonzero received value across replies, map changes within the
session and eviction from its 100-message history. No nearby actor lookup
or friendship is required. A zero or missing appearance can use known
friend or team data. The rewrite uses initials for an unknown shortcut
and leaves the large portrait empty. Typing a recipient's name alone does
not supply an appearance. Outbound 1004 keeps wire 20 clear.

Chat.dll SHA-256
`C7DCBBBA0B676E02B9DABC97D1909013EFBD503DBB9AD6F2444A7C5C70F08DCA`.
Docker REA shows pointer offset capture at 0x10002a98, X hiding the window
at 0x10006981 and Close tearing it down at 0x10006b1a. Conquer 0x408933
sets up CSConceal (0x408b77) and CSMore (0x408bc7 → 0x4a32a2 for the
conversation list). 0x408645 iterates slots and 0x408d5b draws a 32px
portrait or TeamIcon with CSSashGloom and a small 300 ms unread movement.
These controls affect conversations independently of the static footer.
The 231353 recording shows the sender row at 01:03, unread shortcut and
opening at 01:17–27, Close at 01:37–39, dragging at 01:46–53 and X at
01:54. X keeps a read shortcut. Close clears its draft and shortcut until
another incoming message or explicit reopening. Both preserve session history.

The 32-peer cap, list layout, drag bounds and pulse alignment are local
choices. Team chat shortcuts and exact visual timing remain unverified.
Checks use synthetic packets and saved snapshots.
No paid submission, live queue timing or two-client cross-map delivery
was tested in this pass.

## Whisper profiles, addressing and Help (December 15)

The Docker REA checks used the Conquer, MsgServer and Chat.dll hashes above.
MsgServer 0x433115 constructs 1015 through 0x476151. At 0x476330, command
26 reads packed string zero and looks up the named online player through
the player manager at +0x44. Missing or empty names can yield no reply.
The server appends a string through 0x4762dd and sends to the requester
at +0x144. Format string 0x5033e4 is `%u %d %d #%s #%s %s %d %d`.
Conquer 0x4dd546 case 26 reads string one with format 0x562c6c and
passes it to 0x4a3191. Fields are identity, level, maximum battle power,
guild, secondary group, spouse, rank and gender. The server clears the
secondary group buffer. Keep that value separate from the guild.

The rewrite requests a profile on opening a conversation. It uses the
existing 1015 allocation convention (command at 8, count at 9, strings
from 10, two trailing bytes) with a zero identifier and one GBK name.
This request timing and zero identifier need live confirmation. The
session cache holds up to 32 profiles by name, independent of friendship
and nearby actors. A late reply updates only its named profile. Details
uses the peer ID with the existing equipment viewer (MsgServer 0x45d64a
case 0x75, 1010 action 117 and 1008 mode 4). The server decides whether
to return equipment. The chat portrait still comes from 1004.

Chat.dll 0x100055d4 uses the profile level at +0x24, power at +0x28,
rank at +0x30 and gender at +0x34. Rank 1/3/5/7/9 selects the Guard,
Nobility, Uncle, Marquis and Father bitmap pairs in chatContribute.Ani.
Rank 12 selects Infante when gender is 1 and Infanta otherwise. The
owner requested no title when unranked. CHATGUI.ini 2232 controls
2008, 2010, 2011, 2013, 2014 and 2015 place the guild, power, title,
level, spouse heart and badge. The owner screenshots guide text insets,
spouse tooltip and button behavior. Avatar and tooltip placement may
differ with font fallback.

Conquer 0x4784c6 formats Help%d.htm at 0x55f154, centers the viewer
and calls 0x42c61c. The native control starts at (10,80) and ends 15 px
from the right and 10 px from the bottom. The local reader uses the
716×460 data/main/HelpBk.bmp with Close.bmp and HelpMore.bmp,
Help/images/index_03.jpg and the English page bodies. Dialog49 is the
separate smaller Instant Help window. Topics include
Trade 14, Chat 30, Black List 31, Board 32, Emoticons 40, Whisper 50
and Broadcast 52. More opens the bundled Help.html overview. Rendering
supports text, basic colors, wrapping and scroll controls. Complex HTML,
embedded controls and links are outside this reader. Topic assignments
beyond the supplied screenshots are based on the page titles.

The requested Alt selection on the received broadcast and Shift-click
on another player both reuse local recipient entry. Shift-click also
uses the existing movement worker's 1010 action 79 to face the selected
actor's latest tile from the current step destination. This owner-requested
combination skips coincident tiles and unchanged directions. MsgServer
0x45d64a case 0x4f reads the facing word at wire 20, calls +0xf0 and
shares the +0x140 broadcast path. Ground Shift-click retains the normal
cursor-to-tile projection. Neither gesture sends chat or adds a friend.
The footer text moves right three pixels for names and one for messages,
with both raised two pixels. Black List input
uses the visible field inside Image37. Help and text layout are local UI
operations with no server transaction. Live profile responses, remote
equipment and interactive visual parity still require verification.

## Movement and interface audio

At 0x445a93 the original dialog show/hide path plays Sound/DlgOpen.wav or
Sound/DlgClose.wav through DXPlaySound at 100. The rewrite compares visible
panels and overlays and plays BtnClick.wav on eligible button releases.
These UI cues are local. The shared mixer applies the user's sound setting.
ActionSound.ini maps the fallback 999 families to walk.wav (110/115),
runL.wav and runR.wav (120/121 and 125/126), and jump.wav (130/131).
The rewrite checks the equipped family first and uses 110 for an unmapped
right walk 111. Timing follows the displayed local movement sequence, with
no additional network request. Exact step timing, button coverage and
perceived volume still need listening checks.
