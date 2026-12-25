# Nobility, contacts and the message board

The references below use the supplied 5065 binaries. SHA-256 hashes checked before REA 7.1.0 analysis were

- Conquer.exe `97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89`
- MsgServer.exe `38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351`
- GameServer/Peerage.dll `94393C86E96ABC392C3A7B84ACE70FA1F5972AC8466E4F2E06A8D7F19BB2251D`

## Donations and ranking

GUI.ini 309 starts at (200,150). Control.Ani supplies checont_exploitbead and
the checont controls. Help uses page 54. The owner's December 13 recording
shows repeated names on the same page. Preserve the order and duplicates.

Conquer 0x4e2fff and 0x4e303b build 24-byte 2064 requests with the action
at wire 4 and value at 8. 0x4e2f20 binds strings at 16. 0x4e307e receives
the following operations. Peerage.dll routes these at 0x100012d2 and 0x10006018.

- Action 1 donates silver. Peerage 0x100018d4 checks level 70 and at least
  3,000,000 silver. Insufficient silver can trigger a CP charge using integer
  division by 50,000. The rewrite adds a confirmation because of this fallback.
  0x10002b3c and 0x10005d6c handle the update and receipt. Client 0x4b8557
  parses five unsigned values (32, 32, 64, 64, 32 bits). A receipt requests
  a fresh first page. Currency and rank still come from server updates.
- Action 2 requests a zero-based page. Peerage 0x10001a12 and 0x10005e10
  return up to 50 leaders, ten per page. The page and page count are words
  at 8 and 10. Byte 16 counts length-prefixed rows. Client 0x4b85e9 reads
  identity, two numeric appearance fields, name, 64-bit total, rank and signed
  position. Interpreting the first appearance field as gender is provisional.
- Action 3 reports the actor identified at 8. Keep peer changes separate
  from the hero's battle power.
- Action 4 asks about a higher rank. Peerage 0x10001e57 calculates the
  cutoff less current total plus one with a 3,000,000 floor. 0x10005f09
  returns a 64-bit amount at 8.

## Rank effects

MsgServer 0x46e39c writes spawn data at payload 0x40. Conquer 0x4ea441
reads wire 68 of 1014 and calls the setter at slot 0xe0 (0x4b88a3).
0x4b8028 maps ranks 1, 3, 5, 7 and 9 to InsigniaNoble02s through
InsigniaNoble06s. Rank 12 uses SynKings or SynQueens. Female bodies
are 2001 and 2002. Equipment and inspection portraits retain only the
static badge seen in social1213-410. Client references include 0x43f76b
and 0x44d3d5. Live promotion timing remains unverified.

The role vtables at the references to 0x4b88a3 use 0x4b6029 in slot
0xac. This binds the looping effect at actor +0xddc. Conquer 0x4b64f3
draws the hover face at a base width of 32 pixels, measures the name,
then draws that same effect at 0x4b67fb. The name's end plus 10 and
the asset's OffsetX of 10 give a 20-pixel horizontal center offset.
The icon mappings in 0x41f2cd belong to a different UI path.

In the 1024 by 788 trade recording at 330.90 to 331.50 seconds, the
32-pixel face appears left of the name and the luminous King effect
spans roughly 40 pixels on the right. Both disappear on hover exit.
The crown has no fixed opaque edge. The renderer fits the animated
geometry once per effect and keeps the fit when frames change.
Other titles share the same footprint pending individual measurements.
The hover icon is separate from the finite world effects. Conquer
0x4c98e3 iterates remote players, checks 0x4b8967 and sets the actor's
played flag at 0x4b895a. The male rank-12 path uses letter7 and coronet4,
the female path letter6 and coronet3. For ranks 1/3/5/7/9 the corresponding
sets are letter2 + coronet6, letter3 + coronet7, letter1, letter5 and
letter4. Local promotion uses 0x4b8028. The rewrite starts the world
clock once the actor and its effects are available. It also plays on
first receipt of a positive local rank. At unit scale the exported King
script covered 157 pixels compared with about 198 in the supplied
images. The world effects use a measured 1.25 times that before scene zoom,
which is 0.9375 of the authored size.
The hover fit allows extra space for the transparent particle bounds.
These sizes are visual approximations. The letter offsets follow
3DEffect.ini, including -145 for King and -167 for Queen. Equipment
previews have no world effects. Exact live size and timing remain to be
compared at the same zoom.

### Who sees the title and floor effect

Peerage.dll 0x10006018 dispatches action 3 to 0x10001d1b, which retrieves
the actor's standing and sends the response built by 0x10005e6d. It writes
2064, action 3 at wire 4, actor ID at 8 and a packed identity, donation,
rank and position string. This supplies rank data. Each client decides
when to play its own effects.

Conquer 0x4e307e routes the local ID to 0x4b8028 and other IDs to the
visible actor's slot 0xd0. For the hero, 0x4b8028 compares the previous
unsigned rank at actor +0xdec with the newly parsed rank. The King pair
requires the hero identity, a strict increase and a live effect target
at 0x56e8fc. A first update from zero to 12 qualifies if that target is
ready. An unchanged rank does not replay the pair. Login ordering relative
to target creation remains unverified. A nearby observer has a separate
one-shot flag at 0x4c98e3, so another player arriving does not by itself
trigger a replay on the owner's screen. The rewrite waits for assets and
can also replay when changing to a lower positive rank.

The original 0x4b8028 starts paired assets together. Both letter7 and
coronet4 specify a single loop, zero delay and 33 ms frames in
3DEffect.ini. Their individual durations differ. The rewrite now caps
paired world layers at the first (title) layer's end per owner feedback.
This shared cutoff is a presentation decision. The hover insignia and
server 2064 rank lifetime remain independent.

### Mentor status and guild labels

The additional Guide.dll SHA-256 is
35373748CA2A55322FA77140C3B818D79E7C4C1CDED85ADD70CFC73417C58761.
Guide 0x1000b618 registers 2066. 0x100010f8 sends action 6 through
0x1000d71c with mentor and student IDs at +8/+12, shared power at +20
and mentor power at +24. Conquer 0x4c7d66 uses those last two values in
reverse order for StatusTips.ini 44. GuideBattleEffect uses effect.ani
frame 0. The rewrite hides the icon when mentor power clears. The owner
requested rank immediately after Heaven Blessing and sharing before
training. This ordering affects display only. See the
[1017 grant and 2066 updates](mentor.md#shared-battle-power) for scoring.

Human 1014 spawns carry a guild ID and rank at +20. Missing guild names
use the same 1107/6 request as the hero (Conquer 0x4c9da6, MsgServer
0x481491 and 0x47620d). Requests are deduplicated per session with a
256-ID cap. Labels use the matching guild only, suppress ordinary member
rank on peers and lift the guild line on hover to clear the portrait.
This layout follows the supplied screenshots.

Friends masks covered status cells for rendering and input. Uncovered
nobility cells 36 through 43 open the ranking. Make Friends uses the
system notice area. The whisper strip skips controls covered by Dialog22
while Actions is open. These are local presentation and input changes.

## Friends and enemies

Conquer 0x42a0bd and 0x427854 correspond to GUI.ini 160 and 269.
The profile panels use 209 and 270 (0x429560 and 0x427ee3).
0x429860 handles the badge and trade relationship. The recording and
Help 5 show offline rows in red. Check uses equipment inspection (117).
Opening a whisper from the portrait is a client convenience.

MsgServer 0x457cd5 builds 36-byte 1019 packets. Identity is at 4,
action at 8, presence at 9, additional role values at 12 and 16,
and name at 20. 0x457d7c matches reciprocal action 10 requests before
action 15 confirms membership. Actions 14 and 18 remove a friend or enemy.
0x45d64a checks membership for 1010 subtype 140 (friend) or 123 (enemy)
with target at 12. 0x48388b supplies the 2033 profile including lookface
at 8. The client can also use 1015/26 whisper profile information.

December 16 follow-up to the 0x429860 profile path. Unknown guild IDs in
2033 trigger a 1107/6 name lookup (MsgServer 0x481491 to 0x47620d).
Friend and enemy cards use the shared guild cache when the target belongs
to a different guild. See [Mentor](mentor.md) for the second tab.

## Messages

See [the packet paths](pk-chat.md) for Dialog37, GUI.ini 240, 1111 and
1004. Conquer 0x43037e and 0x42fe4b handle the board. The handlers around
0x43027f and 0x430298 step by eight entries and 0x4302b1 resets to zero.
Help uses page 32. The client separates a requested body from ordinary
chat and matches its author and category. Posting and confirmed self-deletion
request updated lists from the server.

The December 13 recording shows the board controls around the editor.
The compose and reading views keep those controls visible while restricting
actions to the active view. The headless export includes a compose sample.

Headless previews and packet fixtures do not establish live delivery.
Testing real donations, promotions, two-account contact changes, inspection
and message posting or removal requires a dedicated online session.

### Guild names during login and hover (December 21)

Docker REA 7.2.0 on the frozen client confirmed the name cache lookup
at 0x4c9da6 and the 1107 action 6 request on a miss. MsgServer 0x481491
dispatches it to 0x47620d. The client now shares the outstanding request
between the hero's 1106, nearby 1014 players and friend profiles. A new
membership can still query its own name at the 256-ID peer limit. The
overhead label suppresses the rank until the guild name arrives.

On the isolated server, two headless sessions on 1038 independently
resolved guild 1 as 天下 with rank 50. The member's 1106 arrived before
the name. The observer used the packed guild ID and rank from 1014.
In the Windows label export the default face returned glyph zero for
both characters. A cached system font covering the guild name provided
distinct glyphs. The fallback is limited to unresolved Han text in guild
labels and leaves wire encoding, player-name alignment and the optional
Unicode renderer unchanged. It requires a suitable installed font.
Member, leader and hover exports are in the ignored directory
`private-validation/server-lab/revive21/guild/`. They exercise the label
renderer separately from the online sessions.

### December 15 layout

Conquer 0x4b64f3 places a 32-pixel portrait beside the player name
and suppresses member rank 0x32. The requested hover layout aligns
the guild with the player name beside the portrait and hides the rank
while hovered. Leadership titles remain visible at rest. Dialog 309
uses its original relative control positions within a centered 448×510
rectangle, overriding the configured origin (200,150) per owner request.
These are presentation changes only. Server guild and contribution
data and transaction rules are unchanged.
