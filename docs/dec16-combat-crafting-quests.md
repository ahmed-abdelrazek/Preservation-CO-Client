# Combat, crafting and housing exchanges

December 16 static checks used the repository's REA tools and these SHA-256 values.

- Conquer.exe `97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89`
- MsgServer.exe `38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351`

## Follow-up checks

The same binary hashes were rechecked before this work.

- **Remote combat.** As documented in [actor timing](actors-combat.md),
  Conquer 0x4be685 handles 1022 action 14 as a death command on the
  victim at wire 12. Preserve the attacker's current animation and
  clock. Actions 2 and 25 still start swings. MsgServer 0x476bd8
  handles the attack requests. The regression covers a hit followed by
  death, without changing damage, XP or server removal.
- **Enchanting.** For 1009 action 28 the equipment ID is at wire 4 and
  gem ID at wire 8. MsgServer 0x46c7af resolves both bag items.
  0x4286c1 accepts categories 1 through 8 from 0x451c30, excluding
  garments. 0x451fa7 tests category 9 and subtype zero via 0x45134b.
  Restricting inputs to the eight supported gem families with grades
  1 through 3 is the existing socket and composition policy. The
  server's category test alone is broader. The UI and submission path
  now agree. No local item mutation or live enchantment was performed.
- **Quest materials.** In the supplied cq_action rows, GeneralChan
  (30112) gives 721134 at 330125. Private (30113) checks for 721135
  and 721134 at 330130 and 330133, then offers a path to 330142
  granting 721135. ChiefWu (30114) checks both at 330161–162 and
  consumes both at 330152–153 before granting 721133 at 330154.
  GeneralChan takes 721133 for 410057 at 330115–116. Counts are
  local hints only, using the existing 2031/2032 dialog flow.
- **Housing.** The existing [placement evidence](dec16-interactions.md)
  covers Conquer 0x4e06dd, 0x4a9d29, 0x486d50 and MsgServer
  0x482e0c. Picking is local. The terrainnpc.ini direction, scene
  parts and current ANI frame determine the texture. A worker stores
  one bit per pixel for nonzero alpha, capped at 256 KiB and 256
  masks per appearance. Unmasked resident frames retain rectangular
  picking. The exact native alpha threshold remains unverified.

### Disposable two-client check

Two new characters used independent Rust sessions against a fresh
private MsgServer lab. Four cycles verified receipt of a 2001 whisper,
team creation, invitation and acceptance, reciprocal membership, removal
after member disconnect, fresh admission and rejoin, and team dissolution
after leader disconnect. The probe used 1023 actions 0, 4 and 3, waited
for the invitation before accepting and checked both snapshots. Both
lab containers were stopped. These were short network sessions without
the GUI. They do not establish long-session stability, combat timing,
crafting outcomes, quest completion or housing visuals.

## Casting and sound

Conquer 0x4c48e8 and 0x4c4c9e resolve ground and actor targets. The range
comparison uses both absolute tile differences against object +0x50
(MagicType.dat record +68). Use the target tile for actor casts. After
1022 action 21 the client starts the intone visual (record +468) and calls
0x4c4c2c with the sum of object +0x94 and +0x40 (record +136 and +52).
The timer stores start, duration and active state at +0x1dbc through +0x1dc4.
The Rust worker reserves a pending cast and starts shared recovery on write.
Thunder level 0 has range 9 and FastBlade has range 10. Both give 500 ms
client recovery. MsgServer 0x41e013 still decides acceptance using server data,
including the separate FastBlade delay of 600 ms.

See [combat evidence](actors-combat.md) for ActionSound.ini and 0x4be685.
Local basic swings use the outgoing event. Remote swings use incoming
1022 actions 2 and 25 at the actor's current tile. Action 14 schedules
death audio with the existing presentation delay (immediate for players,
otherwise the matched DieDelay or fallback). Aligning sound to the fall
is a presentation choice. Exact original mixer timing remains unverified.

## Item checks

MsgServer 0x47dfdd maps attribute 0x12 to cq_item.plunder (+0x44).
0x4862d5 writes this word at payload +0x20, wire 36 in 1008. SpecialFlag
is separate at wire 38. Conquer 0x4e9035 tests the word for nonzero,
0x4b3505 stores the boolean at item +0x151 and 0x4b3512 reads it.

- 0x426b84 and 0x426caa check the gem on insertion. 0x426f92 checks the
  equipment on removal. Recheck when confirming the request.
- 0x42dc23 and 0x42dcd4 check Improve inputs. The repair test compares
  whole durability units after division by 100 (0x42dd4f, 0x4b1e56,
  MsgServer 0x451d66).
- Other callers include Compose 0x41b2eb and 0x41b6b4, use 0x4b10ec,
  lock 0x417b78 and tooltip 0x46fdfa. See StrRes 11160, 11161,
  11167–11176 and 11199. Applying the guard across crafting services
  including Fuse and Enchant is conservative. Individual server rejection
  paths remain untested. The flag supplies no expiry date.

## NPC exchanges

See [online dialog handling](online-client.md) for 2031/2032. MsgServer
handles initial contact at 0x482f8e. The 2032 dispatch at 0x433115
uses constructor 0x483451. At 0x4836c9 reply kind 101 uses
0x487114 to resolve an offered link. Kind 102 takes 0x486fba.
The client sends only offered choices and rechecks proximity on reply.
The initial contact timeout stays active until a page arrives. After a
choice, the page closes and subsequent server pages can reopen it.
Some cq_action branches end after checking, consuming and granting items
(0507, 0506, 0501) without another text or link action (0101, 0102).

These optional display counts are a local extension based on the supplied
server scripts. They count bag entries by type and use catalog names.
They do not indicate server eligibility or create rewards.

| NPC | cq_action | Required types | Reward |
| --- | --- | --- | --- |
| 30158 MarketCraftsmen | 410120–122 | 5 × 1072010–1072059 | 721171 |
| 30159 Carpenter | 410150–152 | 10 × 721171 | 721172 |
| 30159 Carpenter | 410160–162 | 10 × 721172 | 721173 |
| 30157 ChiefOfHousing | 410200–202 | 5 × 721173 | 721170 |
| 30157 ChiefOfHousing | 410320–322 | 10 × 721176 | 721174 |
| 30160 Stonesmith | 410350–352 | 12 × 1072020–1072029 | 721175 |
| 30160 Stonesmith | 410370–372 | 10 × 721175 | 721176 |

The synthetic NPC export checks the layout. Server exchanges, multiplayer
sound playback and full quest progression still need live verification.

## Moving projectiles and world rendering

REA 7.1.0 confirms that Conquer 0x492b93 re-queries the primary actor
through 0x4c95e5 on each update. It converts the new point with 0x481226,
adds 50 to target Y, computes the heading with 0x491a82 and advances from
the stored point at +0xc/+0x10 using 0x491a08. Drawing subtracts 50 from Y.
The original destroys the missile on a missing target or on arrival.
The latter branch processes the listed hits and sound. See
[playback 2](actors-combat.md) for the 1105 layout and MagicType.dat
mapping. The server already specifies caster, targets and results.

The scene tracks one trajectory per retained event sequence and receipt
time. It uses the local hero pose or the interpolated remote ground pose,
falling back to the remote tile while its model loads. A lost primary
target ends the flight. A landed missile cannot restart if its target moves.
Hit visuals, reactions, floating numbers and impact audio share the arrival
time. No server state is deferred or recomputed. The 33 ms cadence and
interpolation are approximations. Catch-up steps use the latest target
position. Exact pitch and live visual timing remain open.

## Broken equipment

Conquer 0x4e9035 uses the equipment predicate at 0x4b34a7 and writes
item +0x150 via 0x4b3520 when the raw durability word at 1008 wire 12
is zero. The tooltip at 0x46fa94 reads that flag through 0x4b3519 and
uses StrRes 11046. The dialog at 0x422bf7 distinguishes insufficient
Meteors (11052) and confirmation (11053). MsgServer 0x47f079 dispatches
1009 action 14 to 0x46449d. Positive durability takes the silver branch.
At exactly zero it requests five items of type 1088001 through 0x46a8aa.
The Rust client reuses the existing confirmation panel and notice system.
It checks bag contents, revision and shop again on confirmation. The
network request carries no price. Only server updates change ownership,
durability or silver. No live Meteor spending was performed.

## Additional quest material counts

These counts use the same read-only display extension as the housing
exchanges. Other quest prerequisites and random outcomes remain server-owned.

| NPC | cq_action | Bag requirement | Output type |
| --- | --- | --- | --- |
| 30111 | 330020, 330045–057 | 5 × 721132 | 900006 with a server-selected variant |
| 421 | 5001200–202, 5001215–221 | 5 × 721262 and 1 × 721263 | 721261 |
| 3601 | 5031181, 5031190, 5031210–211 | 3 × 722722 | 722721 |
| 3601 | 5031182, 5031220, 5031240–241 | 3 × 722726 | 722728 |
| 3601 | 5031183, 5031250, 5031270–271 | 3 × 722729 | 722730 |

For 3601, display only material types already in the bag. This keeps
the unrelated empty stages out of the text. Item time limits remain
unresolved. StrRes 11074 alone cannot supply a reliable expiration date.

## Multiplayer verification

The paired state tests exercise 1023 creation, leave and dismissal, 1026
counted roster rows and mirrored 1056 silver, CP, agreement and completion
messages. See [team](item-lock-team.md) and [trade](inspection-trade.md).
They use locally constructed packets and separate client states. They
do not exercise sockets, server settlement or disconnect detection.

## Transformation and movement

The additional GameData.dll SHA-256 is
`F9201B407C2B278B4210D2323418E00BE058DF9AD0F524424814BDCCFB09D4D2`.
REA 7.1.0 shows 0x10002127 reading ini/TransForm.ini into nine words
starting with Jump, AddSize, Scale and Look. MsgServer 0x416dd7 encodes
the transform as a multiple of 10,000,000 plus the original lookface.
Conquer 0x4ea441 extracts the quotient and 0x4a4e6f assigns the form at
role +0x4c. At 0x4a64f3 a zero first word in the RoleDataQuery result
prevents a jump command. Missing forms fall through. Client 0x4a78af
serializes action 133. MsgServer 0x45d64a still checks timestamp and
range. The local gate uses the current status to reject a blocked jump
before it can be deferred behind a swing, and checks again on resumption.
This does not reproduce every native movement timing check.

## Compose materials

For packet 2036 action 0, MsgServer 0x48223f calls 0x46ad54.
0x451e11 checks suspicious status and 0x451a98 checks SpecialFlag
bits 1 and 2 independently on sacrificial items. A locked main item
is allowed. See client 0x41b2eb and 0x41b6b4 for suspicious checks
and StrRes 10410–10416, 11170 and 11189 for the error cases.
0x451c30 supplies the broad equipment group and 0x46cb77 distinguishes
composition stones. The main bonus must be below 9 and the two minor
bonuses positive and at least as high. The client reads the main and
equipment bonuses at 1008 wire 28 and uses the supplied stone types
730001–730008 for stone levels. At +5 and above it requires one gem
for armor and two for weapons. The UI checks before clearing slots.
The session checks current inventory again before sending. Additional
subtype rules and highest battle power protection remain server decisions.

## Flower quest

In the supplied cq_action rows, NPC 3610 offers the turn-in at 5032157.
5032160–161 check items 722732 and 722736. 5032170–172 consume them and
grant 722740. The separate cq_itemtype use actions for stems 722735 and
722739 are 5032130 and 5032110. Each branch checks a stem, a matching
center and six petals before consuming them and issuing a flower.
The optional local dialog hints count only inventory slots. Once the
flower is received, its ingredients disappear from the hint. No automatic
item use, reward or synthetic dialog choice is performed.

## Placement, loading and interface

See the [furniture evidence](inventory-settings-guild.md) for 2031 event 5,
Conquer 0x4e06dd, 0x4a9d29 and 0x486d50, and MsgServer 0x482e0c.
The scene worker now reads nonzero masks at scene offset minus column
and row, preserving gaps and the NPC anchor. Preview and submission
check these cells against walkability, visible NPC anchors and prepared
furniture shapes. Using fixed-scene mask semantics for furniture is a
compatibility choice. Pending or missing neighboring models contribute
their anchor only. This check does not change movement or the server map.

Actor appearance keys are cached by identity on snapshot replacement.
Stable key sets skip repeated model discovery after the worker finishes.
Only successful models count toward the 64-model budget. Failure records
remain bounded by the visible actor set. Effects continue polling independently.

The local Help reader exposes separate chapters 110, 130, 150 and 220.
Pages 270 and 290 link directly past the navigation-only page 280.
Team options and nested unlock confirmation visibility feed the existing
[dialog audio transitions](pk-chat.md) from Conquer 0x445a93 using
Sound/DlgOpen.wav and Sound/DlgClose.wav. These are local UI changes.
Their exact original sound coverage has not been confirmed in a live session.
