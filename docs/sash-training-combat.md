# Sash, training and combat input

Static evidence from Docker REA 7.1.0 and the supplied 5065 data. SHA-256 values

* Conquer.exe `97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
* MsgServer.exe `38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`
* Training.dll `97597087a5da64d807d053d6172eb23cd624c592c3d9653fb02621d0a35d2ee9`

## Sash

Conquer 0x474d34 recognizes item types 1100003, 1100006 and 1100009.
The itemtype table and 0x4138ba / 0x41398c give 3, 6 and 9 cells.
GUI 277 and Dialog53 use the three DialogBag frames and a 42 px grid
starting at (16,38). The rewrite anchors this panel in the existing left
service column instead of the GUI file's default x=430, y=0.

0x4b445b, 0x4e28e0 and 0x4e293a use MsgPackage 1102. The 40-byte request
carries the sash instance at 4, list/deposit/remove at 8 (0/1/2), storage
type 30 at 9 and item identity at 12. List responses carry a count at 12
and 24-byte rows from 16. MsgServer 0x484fe8 dispatches type 30 through
the storage interface separately from types 10 and 20. No bank request
or NPC proximity gate applies. The client checks ownership, capacity,
inventory revision, trade and booth state, and rejects nested sashes
(StrRes 10441, 10445, 10446). Inventory and contents change on replies.

## Offline training

GameServer adapter_cfg.ini Module1 registers Training.dll. The main
0x433115 factory alone does not describe this protocol. The adapter registers
2044 at 0x100011de. Its packet writers 0x10002d6b and 0x10002e75 match
Conquer 0x4e09b6, 0x4e0a11 and the 2043 receiver near 0x4e4ab4.

* Exit button 1463 at 0x41e00c checks blessing and calls 0x4aaabb. Type
  2044 requests are 12 bytes, with u16 action at 4 and u32 data at 8. Action 0 asks
  for time. Training 0x100016fb caps the accumulated units at 90 and
  multiplies by ten minutes. Client 0x41e3eb shows the returned time.
* Explicit confirmation sends action 1 (0x4aaa5c). Server 0x10001a21
  checks eligibility, records training time and returns action 1 on
  acceptance or 5 on denial. Only a pending start plus acknowledgement
  returns the rewrite to login.
* OfflineTGAdmin 3836 on map 601, task 1214000, uses action 1046 data 44.
  Client 0x4c1244 and 2044 action 2 call 0x4aab5f to request a calculation
  (action 3). Training 0x10001632 supplies a 2043 with u16 trained
  minutes, remaining minutes and projected level at 4, 6, 8, plus u32
  fractional level in ten-millionths at 12. Client 0x44514f compares that
  result with level plus current EXP divided by required EXP.
* Accepting sends action 4 via 0x4aab0d. Training 0x100018ab rechecks
  training, computes rewards, updates remaining time and relocates the
  character. Cancel sends nothing. No client-side XP grant or CP purchase.

December 17 isolated server check. The live 2044 start offer was 16 bytes
and the 2043 preview was 20 bytes. Both have four trailing bytes beyond
the earlier 12 and 16 byte fixtures. Accept those two sizes per type with
an exact header length check. The server returned 900 minutes, acknowledged
start and placed the character on 601 after reconnect. Contacting 3836
returned a projection of level 100 plus 7379798 ten-millionths with zero
trained minutes and 900 remaining. Confirming returned the character to
1002 (397,393) with EXP unchanged at 50471869. A positive award still
needs a longer run.

GUI 285 uses PublicInfoBG, ExeConfirm01, ExerciseHelp01 and ExeCancel.
Control 1665 at 0x41e334 calls 0x4aaa5c. Control 1664 cancels.
GUI 284 uses ExerciseBG, the clock, Emoney, ExeBlessBG and the dedicated
button frames. The CP balance comes from attribute 30. The server time
and projected level remain read-only. The panels use their own centered
viewport transforms and share positions between rendering and hit testing.
The outer extent allows for artwork extending past the GUI file width.
0x41e461 and 0x445498 request help topics 47 and 46. A help round trip
retains the offer only while it is still valid for the active session.
Controls 1180 and 1478 use 0x4450d7 (StrRes 11003), 1465 uses 0x44510a
(collection), and 1479 uses 0x445122 (0x464 selector 0x79, argument 3).
Continue returns to login without requesting settlement. The exact OS
window transition still needs comparison.

## Team targeting and RapidFire

0x478bb2 tests sort 6, team membership and a visible actor under the portrait
lookup. The rewrite uses the current portrait hit and requires target bit 1
so self-only skills cannot redirect to another player. Targeting still uses
the normal cast checks and server request. 0x4c4c9e uses actor coordinates
for sorts 1 and 6. See [combat evidence](actors-combat.md) for server 1105
and presentation rules. At 0x4e6e34 cast action 800 splits the first target
into level + 2 events spaced 150 ms apart. MagicType 8000 gives hitstar and
sound/bow2.wav. Their delays use the same schedule as damage numbers.
Action 800 uses bow clip 620 from 3DMotion.ini (body families 1 through
4, weapon family 500). Scatter 801 uses 401. Positive RapidFire portions
restart hit presentation on the first target, with one local interruption
per arriving hit. Late frames use the latest arrived hit. A sent cast
never awards damage. The session rechecks ghost state, the 20-second
window, movement and blessing before action 94. 0x4a8294 also consults
bit 0x2000 of DAT_0056c88c. Its source remains unresolved. The server
dispatches through 0x45d64a to 0x41e34c, which checks the rebirth timer
for a nonzero request. The server owns the resulting location and flags.

Coverage is limited to packet fixtures, synthetic input and headless rendering.
Live transfers, training settlement and multi-client combat remain unverified.
