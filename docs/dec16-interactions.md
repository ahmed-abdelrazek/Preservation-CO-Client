# December 16 interaction checks

The reference binaries checked for this pass were Conquer.exe
`97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89`
and MsgServer.exe
`38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351`.
The comparisons below use static evidence and local tests. They do not
establish live acceptance, timing or visual equivalence.

## Gem sockets

Conquer.exe 0x4b2042 and 0x4b20f7 call 0x4e26d0 for insertion and
removal. The 20-byte MsgGemEmbed packet has type 1027 at +2 and little
endian fields as follows.

| Offset | Width | Value |
| --- | --- | --- |
| 4 | 4 | Player identity |
| 8 | 4 | Equipment identity |
| 12 | 4 | Gem identity, zero on removal |
| 16 | 2 | Socket number 1 or 2 |
| 18 | 2 | Insert 0 or remove 1 |

MsgServer.exe 0x433115 dispatches through 0x48597f. The handler at
0x485a09 calls 0x464b47 for insertion or 0x464ed4 for removal.
Insertion checks the gem via 0x451fa7 and requires an existing empty
socket (255). Removal rejects 0 and 255. The server sends equipment
updates through 0x4862d5, type 1008 mode 3. Read socket bytes at
+24 and +25 from the returned item. Never award a gem on removal.
The original warning is in StrRes 10380/10381. Control.ani maps
Dialog29 and Dialog30 to DialogEmbed.dds and ImageGem.dds.

Click ArtisanCloud in Market (261, 220). The client opens the bag and
the Socket A Gem window for a nearby server NPC of type 7. The NPC row
is 35, look 350. The display name comes from npc.ini NpcType35.
See [Market corrections](market-npcs.md) for the deployment override.
The local opening route follows the Improve interaction and the supplied
NPC configuration. The exact original dispatch branch remains unverified.

GUI.ini dialog 229 anchors at (0, 65). Control 1688 accepts equipment.
Conquer.exe 0x42690d populates sockets 1689 and 1685 in that order,
using item kind 700000 plus the installed gem code. Drop gems into empty
sockets. Button290 (1686) calls 0x426f15, submitting staged gems in
socket order. Clicking a staged gem clears it (0x426ed1, 0x426e8d).
Select an installed gem and use Button291 (1687) to remove it.
The native handler 0x426f79 checks the selected slot and requests
confirmation. Help 1667 routes to page 24 at 0x426ff3.

The session rechecks proximity, socket bytes, identities, item types
and bag ownership. Two requests are admitted to the queue together.
Each response is authoritative separately. The client does not clear
server sockets or erase owned items on submission. See the
[suspicious-item checks](dec16-combat-crafting-quests.md) for StrRes 11173 and 11174.
Ordinary bag swaps retain their existing behavior. Enchant, upgrade,
fusion and composition also check distinct bag inputs before sending.

## Communication and social actions

[Chat evidence](pk-chat.md) covers channels and Pigeon.dll. Conquer.exe
0x479658 and 0x45621d replace the flight on a new channel 2500 message.
The rewrite uses one row origin for picking, paint and effect placement.
Scaling the flight down below 1024 pixels is a presentation choice.
Ctrl+1 through Ctrl+7 follow the channel menu in the rewrite. They preserve
the chat draft and leave other editors, including warehouse amounts, focused.
The client consumes the chord so its digit cannot enter the focused field.
Channel selection sends no packet. Submission uses the existing
[MsgServer chat handlers](pk-chat.md).

These bindings are a convenience in the rewrite. In the frozen 5065
Conquer.exe, REA 7.2.0 shows the keyboard hook at 0x46dec5 forwarding
modified digits to 0x478fd2. That routine adds 200 for Ctrl alone to the
virtual key and searches the 70 entries at 0x56c4f0. The profile reader
near 0x475ede loads HotKey entries with a fallback of -1. This path
does not establish a fixed original Ctrl+1 through Ctrl+7 channel mapping.

Unread peers move to the visible end of the strip in message order,
retaining their identity and last known appearance. Wrapping measures
the complete shaped line when mixing emoticons with text.

[Guild and housing evidence](inventory-settings-guild.md) covers
Conquer.exe 0x44b1c1 and MsgServer.exe 0x481491. The officer threshold
for notices and invitations is 90. Removal requires rank 100 and
100,000 guild funds. Deputy appointments and diplomacy still go
through Guild Director 10003 and the offered 2031/2032 dialogue.
[Partner requests](inspection-trade.md) follow MsgServer 0x456f89.
Declines require the matching prompt. Queries and removals require a
current roster entry. Friends and enemies retain separate identity
and name checks. [Mentor rewards](mentor.md) and board deletion now
reserve space for their refresh in the same local queue operation.
This only guarantees admission to the queue. A disconnection can
still interrupt transmission.

## Furniture

The placement path in Conquer.exe 0x4e06dd, 0x4a9d29 and 0x486d50
and MsgServer.exe 0x482e0c is described in the housing evidence above.
The preview and submission both require a current placement offer,
a tile within 18 cells on each axis and no NPC anchor at that tile.
The [multi-tile occupancy check](dec16-combat-crafting-quests.md)
uses prepared scene masks and visible NPC anchors. It falls back to
the anchor for neighbors still loading. The map supplies walkability and
the server checks ownership, house level and furnishing limits via
action 410480. Failed local checks retain the offer. Placement and
deletion still wait for server entity updates.

## December 16 follow-up

Both executable hashes above and the [Training.dll hash](sash-training-combat.md)
were rechecked. The following changes use the same supplied server and client.

* **Combat.** A fresh REA 7.1.0 decompilation of Conquer 0x4921e2 shows
  the target effect after MagicType +1116. The calls to 0x4d47b6 that
  display numbers follow the second timer check at +1116 plus +1580.
  Role damage now shares the reaction delay. Projectile tracks still
  wait for arrival and the volley offsets are relative to impact.
  [Server damage and target rows](actors-combat.md) still come from 1105.
  This is a presentation change. No damage is calculated locally.
* **Quest exchanges.** The supplied cq_npc and cq_action rows connect
  Tinker (30120) to 406025–026, YourMajesty (30122) to 406133–134 and
  Rain (30124) to 406230–231. The paired 0502 and 0501 actions exchange
  721152 for 721153, 721155 for 721156 and 721153 for 721150 respectively.
  These local bag hints appear only while the input is carried.
  [Dialog choice validation](dec16-combat-crafting-quests.md) is unchanged.
* **Map rendering.** NPC model discovery can stop once a scan schedules
  no work. Replacing the snapshot invalidates that result. The furniture
  scan also tracks the requested preview. Kinds 25 and 26 have their own
  scene loader and no longer pin unrelated models at the 256-entry limit.
  Actor polling and active workers still run. This only changes local
  scheduling for the [existing NPC lifecycle](online-client.md).
* **Guild.** See [roster and diplomacy evidence](inventory-settings-guild.md).
  The five-row ally and enemy views now page over received 1015/21 and
  /22 names using Button382 and Button383. This navigation is a local
  extension. Only roster paging uses 1015/11. A smaller list clamps the
  page. A guild change clears the previous selection and lost officer
  permission closes bulletin editing. Guild Director actions stay with
  the server scripts.
* **Team.** A 1023 leave identifying the current captain clears the
  team. A conflicting map in a captain's 1010/101 invalidates the old
  location. These are defensive state checks. MsgServer 0x42bd10
  normally sends only to same-map members. See [team evidence](item-lock-team.md).
* **Training.** As detailed in [training](sash-training-combat.md),
  2044/0 supplies available time and 2044/1 acknowledges a start.
  Late time replies no longer supersede a pending start. A local queue
  failure restores the explicit confirmation and never resends it.
  Both training panels use the shared DlgOpen and DlgClose transition
  cues. This is a local audio choice pending original playback comparison.
* **Live lab.** With two disposable characters, both sessions opened
  an empty 1056 trade and observed cancellation. Both received the
  trial partner entry and removal after reciprocal 2046 requests.
  The trial query was sent without measuring the returned duration.
  Two separate team runs checked whispers every 20 seconds for two
  minutes and one minute respectively, followed by member disconnect,
  readmission, rejoin and leader disconnect. A third run sent subtype
  106 in each direction and checked that each client received the
  other character's identity in its location sample. Both characters
  were on the same map. The probe called the session API directly,
  so it did not exercise portrait hovering or marker drawing.
  No currency or items were
  offered. These short sessions do not measure crowded maps, extended
  uptime, live training settlement, guild war or quest completion.
