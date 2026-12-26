# Native Super gem combat effects

## Super gems, damage reduction and revival (December 26)

Docker REA 7.2.0 reconfirmed MsgServer 0x417672 and 0x4178cb on the
frozen hash below. Aegis selection uses the sum across slots 1–9 and
replaces recovery when applicable. It arrives as 1015 command 10.
The four Aegis definitions mix additive and alpha layers, with 8, 12,
12 and 14 meshes. Aegis3 changes textures 9004/9001 to 9008/9009
relative to Aegis2. Aegis4 adds object and texture 9012. All four
play once at 33 ms per frame with zero delay and a sampled track
duration of 3.333 seconds.

Revival uses a separate path. MsgServer 0x45d64a handles 1010 action
94 via 0x41e34c. Conquer.exe (97ccc327) 0x4b7305 observes removal of
0x20, posts pose 180 and adds `bless` for the local hero with a role
holder. Rust waits until both dead and ghost bits clear for the same
identity, avoiding a premature burst on transition to ghost. Object
and texture 7310 supply three additive meshes, zero delay, a single
play and 33 ms frames over 1.683 seconds. Gear reduction is irrelevant.

The installed-asset diagnostic sampled 12 evenly spaced times and
compared the frame with highest total alpha against the same frame
with clockwise mesh faces removed. Ribbons and particles were preserved.
The table uses mean alpha over visible pixels on transparent black.
Quarter-scale rows fit long rays on the canvas. The gameplay scale is
1.0 throughout. All sampled DDS mip counts were zero. Additive preview
alpha represents light coverage and cannot establish live brightness.

| Effect | Time (ms) | Sample bounds (px) | Current | Cull CW |
| --- | ---: | ---: | ---: | ---: |
| Dragon (¼) | 915 | 237 × 142 | 30.3% | 25.6% |
| Phoenix | 841 | 448 × 396 | 59.1% | 46.5% |
| Fury (¼) | 385 | 476 × 336 | 80.2% | 69.0% |
| Rainbow | 505 | 526 × 429 | 38.4% | 38.4% |
| Kylin | 900 | 389 × 431 | 37.4% | 27.0% |
| Violet | 216 | 309 × 753 | 23.2% | 15.3% |
| Moon (¼) | 711 | 348 × 246 | 55.8% | 55.8% |
| Tortoise | 416 | 268 × 417 | 46.3% | 46.3% |
| Aegis1 (¼) | 138 | 220 × 399 | 13.0% | 13.0% |
| Aegis2 (¼) | 138 | 376 × 399 | 16.2% | 16.2% |
| Aegis3 and Aegis4 (¼) | 138 | 564 × 588 | 13.7% | 13.7% |
| Revival bless | 631 | 197 × 533 | 25.9% | 23.3% |

Only revival changed the sampled bounds, to 196 × 531. These are
software comparisons from `effect-review-1226` (gems.txt, widegems.txt,
revival.txt). The Current column is the pre-change baseline. Dragon,
Phoenix, Fury, Kylin and Violet now reject clockwise mesh faces after
projection. Dragon retains all eight ribbon parts and Phoenix keeps
both particle systems. Rainbow, Moon, Tortoise, Aegis and revival retain
their existing rendering. The server still selects every proc.

## Actor replay coverage (December 22)

The Docker `--check-actor-assets` replay of `native-actors-town-01.json`
decoded Guard1 and Pheasant. Its independent effect pass produced visible
pixels for all 20 names in `private-validation/phase4-74/actors/combat-effects.json`.
Dragon, Phoenix, Fury, Rainbow, Kylin, Violet, Moon and Tortoise had
3, 2, 1, 1, 1, 2, 2 and 1 visible samples respectively. The checker
samples the start, middle and last millisecond, then searches up to
64 additional times if necessary. A load error or no visible sample for
any of the eight now fails the command after writing the reports.
This verifies standalone rendering. The replay does not trigger server
procs or measure occlusion in a live scene.

This is a static audit of the supplied original 5065 server and client assets.
It does not implement combat, grant gems or change the database. Super armor's
Cool burst and constant Super weapon effects are separate systems; see
[weapon effects](weapon-effects.md).

## Native selection and names

The frozen MsgServer.exe SHA-256 is
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
REA 7.0.0 routine 0x417672 enumerates equipped slots 1 through 9. It skips missing
items and items whose native current-amount field 4 is zero, then collects both
socket values, fields 8 and 9, unless a value is 0 or 255. The supplied cq_item
schema names these fields amount, gem1 and gem2 respectively.

It samples one entry from the occupied socket list. Normal/refined or unrelated
selected gems can produce no visual. It does not display an effect for every
equipped Super gem simultaneously.

Collector helper 0x473801 appends an entry without checking for duplicates.
Consequently k matching sockets among N occupied sockets give selection weight
k/N after the caller's chance gate. Repeated gems are not collapsed to one type.

| Socket value | Gem | Native effect | Selection path |
| ---: | --- | --- | --- |
| 3 | Super Phoenix | phoenix | Offensive |
| 13 | Super Dragon | goldendragon | Offensive |
| 23 | Super Fury | fastflash | Offensive |
| 33 | Super Rainbow | rainbow | Offensive |
| 43 | Super Kylin | goldenkylin | Offensive |
| 53 | Super Violet | purpleray | Offensive |
| 63 | Super Moon | moon | Offensive |
| 73 | Super Tortoise | recovery | Defensive, subject to the blessed-gear override below |

Every name has an original 3DEffect.ini definition with C3/texture bindings. The
Moon string at native address 0x4f7bb4 was directly read as moon; Ghidra had not
named that string. Use fastflash for Fury: Redux's lounder1 mapping is different.

## Trigger gates

The caller supplies an offensive/defensive selector. Native call sites 0x46a872
and 0x4713da explicitly pass 1; 0x41804f explicitly passes 0. Instruction bytes
were checked because the decompiler omitted these stack arguments in some calls.
Other references occur at 0x417bd8 and 0x417e38.

Observed callers gate the attempt with 0x4a3606(10) equal to 3 or 7. The helper
returns `(rand() + rand() * 32768) % n` for positive n: roughly a 10% gate in those
paths. It then samples the occupied socket list with the same helper. This is a
context-specific attempt gate, not a promise that 10% of all clicks, attacks or
spells display an effect. Positive-damage guards and a weapon socket guard occur
in the recovered callers; preserve the ordering of these combat paths.

The path around 0x417bd8 and defensive path around 0x41804f have positive-damage
checks. The offensive weapon path around 0x46a872 checks that its weapon has a
nonempty socket before its chance gate. The skill path around 0x4713da also has
a chance gate. Do not copy Redux's `2 + distinct Super gem types` probability or
its socket bookkeeping. Its imported EquipmentManager uses Gem1 when adding a
Gem2-only Super entry. Emulator code is comparison evidence, not the native rule.

## Separate blessed-gear defense effect

In defensive mode, native helper 0x4178cb sums field 14, reduce_dmg, across equipped
items with nonzero current amount. It selects:

| Sum | Native effect |
| ---: | --- |
| 1–17 | Aegis1 |
| 18–29 | Aegis2 |
| 30–41 | Aegis3 |
| 42 or more | Aegis4 |

A selected Aegis replaces an earlier recovery name in this routine. Blessed gear
can therefore supply a shield visual even when no Super Tortoise was selected.
Do not mislabel every Aegis as a gem proc or play recovery on every attack.

## Packet authority and remaining rewrite work

For a nonempty selected name, the server calls 0x47620d with command 10, the name
and actor identity, then uses the actor's broadcast path. The constructor sets
packet type 0x3f7 (1015). The server therefore issues the role-effect notification.
Exact packed-string/allocation bounds need separate wire-layout verification;
do not copy an emulator allocation size or infer a native broadcast radius from
Redux's comments.

The rewrite now consumes bounded native 1015/10 role-effect events and prepares
named effects on workers; see [combat](actors-combat.md). The common C3 loader
now includes SHAP/SMOT ribbons, including goldendragon's previously missing tails.
Named asset/geometry replay passes for all eight listed gem effects and Aegis4.
This does not establish live proc probabilities, spatial audio or visual parity.
The original research sequence below is retained as context; native visual and
long-session verification remain outstanding:

1. Recover and bound native 1015/10 strings, retaining unknown fields.
2. Queue server-issued events by actor/map/session without client proc RNG.
3. Prepare original named C3/particle profiles on bounded workers and honor delay,
   cycle count, blend, root placement and actor lifetime.
4. Compare native offensive/defensive, repeated-socket, non-Super selection,
   broken-gear and blessed-override cases using saved combat records.

The Cool renderer provides reusable effect support, not proof of gem procs,
attacks, magic or remote actors. Private REA receipts are under
private-validation/rea-gems. Source resources were unchanged; the frozen
7,780-file client baseline was verified after this audit.
