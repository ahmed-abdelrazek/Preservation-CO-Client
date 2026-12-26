# Mentor and apprentice windows

December 16, Docker REA 7.1.0. SHA256 rechecked before using addresses.

| Binary | SHA256 |
| --- | --- |
| Conquer.exe | `97CCC3276D46D46BB91AD62E758D1FB622C036F6224EED5EA7C121A80E550A89` |
| MsgServer.exe | `38C676E1DB7E9918CA354CD1372D87E77CE0EDD28373A2524E04689A709E8351` |
| Guide.dll | `35373748CA2A55322FA77140C3B818D79E7C4C1CDED85ADD70CFC73417C58761` |

Guide.dll 0x1000b618 registers 2065–2067. Offsets include the header.
GUI.ini 312–316, 319, 320, 322, 323 and 325 and Control.Ani
Dialogteacher, btn-shoutu, btn-dismiss, btn-dssy, dssy-lqgxBG and
dssy-zxgx provide the roster and reward controls.

The world input check uses the same full-viewport rectangles as the Mentor
controls, including card, student list, reward and ranking backgrounds.
This is local input routing. The server receives no movement request from
a click inside these panels. The UI export checks containment before
press and release, and checks that adjacent ground remains available.

## Shared Battle Power

December 21, Docker REA 7.2.0, hashes above rechecked. Guide.dll
0x10004ae2 applies a configured percentage and cap to the positive power
difference. MsgServer.exe 0x4291f5 uses 0x455e7c and 0x455ee9 to send
two ordered entries of type 37 in local user attributes (1017). The type
words are at +12 and +24. The first value (+16) is the share in points.
The second (+28) is mentor power for StatusTips.ini 44 via 0x4cf734.
Treating these entries as a dictionary would lose the actual share.

Conquer.exe 0x4e7f2c handles a positive leading 37 by setting word 1
mask 4 (0x4b4c14) and icon 44. It reads the previous share at hero+0x1100
via 0x4aff6a, adjusts hero+0xc34 by the difference via 0x4b7954 and
0x4b797f and saves the new share via 0x4b02e8. A nonpositive value
removes the contribution and clears the mask via 0x4b4c01. 0x4aac39
copies the subtotal to hero+0x1090 and includes it in hero+0xc30.

Guide.dll 0x100010f8 sends 2066 action 6 via 0x1000d71c with mentor
and pupil at +8/+12 and share and mentor power at +20/+24. Conquer
0x4c7d66 gates score changes on 0x4b4c34(4,1). The rewrite tracks an
active grant separately from roster and tooltip data. Action 6 can
replace an active share, including with zero. Changed points use
StrRes 100244 on channel 2005. Relationship removal clears the grant
(0x4e1bac, paths at 0x4e23df and 0x4e255f). The other direct writer
found for this subtotal handles nobility (0x4b8028). No separate guild
contribution was identified in these paths.

The rewrite also guards against reordered messages. A grant received
before the first valid mentor roster is associated with that mentor when
the roster arrives. A zero sender ID on an update preserves the known
identity. Replacing that mentor discards the old points and tooltip and
reevaluates icon 44 from the new roster. This is a compatibility rule
covered by synthetic packet tests. The December 17 online observations
establish roster values only, without verifying that delivery order.

## Relationships

Conquer 0x4e1b39 builds a 24-byte 2065. Action at +4 selects recruit
(1, 0x4ae36e), ask (2, 0x4b00d0), leave (3, 0x4b0050) or dismiss
(4, 0x4ae2db). Guide 0x1000bfdc checks presence, level and relationships.
Conquer 0x4e1bac, 0x4b018a and 0x4ae1a9 handle invitations and answers.
Responses to 6/8/9 preserve the peer at +8 and recipient at +12 and put
the decision at +16. The client matches the outstanding invitation.
Action 16 removes the relationship.

Conquer 0x4c7d13 sends 72-byte 2066 requests for mentor (1),
apprentices (2) and an apprentice's students (4, target at +8).
Guide 0x10006122 uses 0x1000716f and 0x10006a46 to provide roster data.
Guide 0x1000d71c and Conquer 0x4c7d66 use mentor/student IDs +8/+12,
look +16, share +20, date +28, level/profession +32/+33, PK +34,
presence +48, contributions +56 and packed names +68. Action 6 supplies
the separate [battle power update](nobility-social.md).

### Presence changes on December 26

The paired journey1226pair clients reproduced a stale apprentice on
staggered login and a stale mentor on logout. Friend status changed
before Guide presence. A 2066 query returned the correct presence in
both cases. Logs under private-validation/social26/finish predate the fix.

As a compatibility measure, after applying a [1019 friend event](nobility-social.md)
the worker requests 2066/1 for a known mentor or 2066/2 for a known
apprentice on a change of friend presence (12 or 13). Duplicate events,
deletions and unrelated contacts do not trigger queries. The 2066 reply
still owns the displayed presence. Friend events never grant or remove
shared power. This trigger is a rewrite decision. The original request
format and Guide handlers are documented above. A relationship without
friend presence notifications still relies on normal Guide updates and
tab refresh.

**Paired retest, December 26.** The instrumented Windows client was
rebuilt with the refresh change. On the isolated journey1226pair
server the level-120 mentor saw the apprentice offline, online,
offline and online. The level-1 apprentice then saw the mentor go
offline and return. Both Guide rows agreed with the corresponding
friend rows without a manual list command. The two characters were
friends throughout. Logs are in private-validation/social26/round5.

## Contributions

Conquer 0x4c8602 builds 40-byte 2067 packets. 0x439002 requests 2066/2
and 2067/4. 0x440bb7 requests 2067/5. Guide 0x1000bbaf dispatches
1 to 0x10004e31 (EXP), 2 to 0x10004fd2 (blessing), 3 to 0x1000519b
(stone), 4 to 0x10006643 (balance) and 5 to 0x1000685b (today).
Conquer 0x4c864c receives the balance and daily reset/row/end (6/5/7).
EXP is u64 at +24, blessing and stone units are u16 at +32/+34,
and names start at +36. Display conversions use 0x441a03 (600 units
per EXP Ball), 0x440949 (blessing) and 0x440aa3 (100 units per stone).

The rewrite asks for confirmation before claims and departures. A claim
invalidates the balance until refreshed. Only server updates grant rewards.
Packet fixtures and synthetic exports cannot verify live relationship
changes, eligibility, reward delivery or exact visual placement.
