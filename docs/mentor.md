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
