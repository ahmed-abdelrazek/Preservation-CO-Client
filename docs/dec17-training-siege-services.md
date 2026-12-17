# Training, gates and services on the isolated server

The SHA-256 checks for Conquer.exe, MsgServer.exe and Guide.dll matched
[the frozen binaries](dec17-multiplayer.md). This pass reused the existing
REA evidence and collected new server replies with a disposable character.
These tests staged prerequisites and used the Rust network worker without
the graphical client. They do not measure visual or audio fidelity.

## Training

See [the stake test](dec17-training-combat.md) for physical training.
On map 1039 a melee request at (515,460) left magic target 100219 at
(514,460) at 3,895 of 10,000 after 2.1 seconds. One level-zero Thunder
request then produced repeated hits, reaching 3,839 after 13 seconds.
Jumping back to (522,461) stopped the hits for the remaining three
samples. Mana stayed at 150 and Thunder EXP at zero, also after logout.
This does not establish a general prohibition on physical damage,
an experience formula or a mana exemption for every spell.

## Guild War

For the [gate profiles](dec17-gates-trials.md) and MsgServer tasks
5030220–221 we staged the closed right gate at 1 HP before server startup.
The session at (224,178) saw 1109 identity 105151, look 277 and max HP
10,000,000. A 300-point hit produced 1022/14. The previous client kept
the closed appearance and zero health. Reentering revealed look 287 and
100 HP. A further attack revealed two 36-byte 1017 packets for that ID.
The first carried attribute 12 with 287, the second attribute 0 with 100.
Identity is at +4, count at +8, attribute at +12 and value at +16.

After restoring the staged starting conditions the worker applied both
changes within the first 600 ms sample without reentry. Gate orientation
drives movement, visual aim and dialog invalidation. Health never opens a
gate by itself. Only known orientations at the two gate tiles are accepted.
The left gate uses the corresponding 241/251 mapping from 5030160–161.
Packet tests cover both rotations and late updates after removal. No live
crossing, owner repair, capture, score or reward was exercised here.

## Combat presentation

The [observed death and ghost transitions](dec17-multiplayer.md) can
replace flag 0x20 with 0x400. Keep the hero down through both until both
clear. Earlier attack, pickup and reaction events cannot set a new life's
pose. See [the revive and missile analysis](actors-combat.md) for Conquer
0x4a8294, MsgServer 0x45d64a and Conquer 0x492b93. Caster facing now uses
the same structure tile as the projectile, retaining facing when the
target disappears and the packet has no coordinates. Existing missile,
RapidFire and cue tests use synthetic clocks. Boss AI, transformation
timing, particle coverage and precise audible range remain open.

The fresh CombatAssets report checked 1,828 files and 651 skill records.
Of 811 role-effect references and 662 sound references, 12 Bolt records
lack a hitlight mapping at +1120, four Pervade records lack tj-s at +792
and four ArrowStorm records lack sound/zf2-e324 at +856. These are the
same three unresolved names as in the earlier audit. No art or audio
was substituted. The split-hit test compares each scheduled RapidFire
sound with the recipient and timing of its damage number.

## Promotion and crafting

NPC 10022 on map 1004 offered Promotion (link 0) at level 40,
60 Strength, 25 Agility and 25 Vitality. Following 10751–56 and
80001069, the server changed profession 11 to 12 and awarded 410075.
The two completed pages use the ProfessionalName.ini title VeteranTrojan
and preserve the actual links. No outcome is inferred from a click.

At Market NPC 300500 (298,217), a level 120 TrojanMaster with a
server-created Celestial Stone followed the blessed path through
9519141, 9519153, 9519163, 5100100, 5100116 and 5100200. We chose Warrior
and small build, then confirmed the equipment blessing. The test harness
tried to answer the closed page again and the client rejected the stale
revision. After logout the database showed level 15, profession 21,
rebirth count 1, skill 5100 and item 410077. The stone was gone.
No gear was equipped, so this verifies the rebirth transaction only.
See actions 5100245–251 and 5100276 for equipment selection and Aegis1.
The translated prompts match complete observed pages at this NPC.
Other class pairs and completing all stages of the second trial remain open.

At (262,221) in Market the server's native item factory supplied a
410003 with one empty socket, a 700001 and two 730001 through temporary
test tasks. The 1027 requests at artisan 35 changed gem 255 to 1 and
back to 255. Removal did not return the gem. A 2036 request consumed
both stones and increased the same item's plus from zero to one.
The stored item agreed after logout. See [the transaction evidence](dec16-online-transactions.md).
Creating a new socket, normal material acquisition and UI drag gestures
were outside this test.

## Relationships

The offline mentor's 2066 roster entry had zero share. A 2065/16
departure now dismisses that peer's outstanding mentor prompt.
Late 2066/4 student lists require a current direct apprentice.
See [Guide.dll dispatch](mentor.md). The existing [two-client marriage
test](dec17-multiplayer.md) verified 1015 command 6 for the hero.
Use it to update matching cached whisper spouse fields while retaining
appearance data. These cache changes were tested with packet fixtures.
Live 2066/6 changes, damage benefit and daily accrual remain open.

After the probes the disposable character, inventory, magic list and
gate were restored, temporary tasks removed and the test server stopped.
