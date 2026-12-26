# Native packet field catalog

## Weapon proficiency and removal (December 5)

Frozen MsgServer.exe 0x47d891 constructs type **1025** with a 12-byte payload,
16 bytes including the header. ID is u32 at wire 4; level is u16 at 8; bytes
10..12 are reserved and retained; EXP is u32 at 12. Do not use Redux's 22-byte
allocation. Native 0x4ca80b routes type/100 == 4 to one-hand, == 5 to two-hand,
and other types to the remaining list. State is bounded to 128 records and is
cleared on a fresh user initialization. Native CSV catalogs supply names/EXP.

Conquer.exe 0x4c06dd checks local identity at wire 8 before subtype **109** calls
magic removal 0x4c47f3, or **110** calls proficiency removal 0x4ca853. Both use
the ID dword at wire 12. Duplicate removals are harmless; another actor's action
must not remove local skills. UI selection reconciles against the received list
and current requirements. See [combat documentation](actors-combat.md) for hashes,
private evidence and the live verification boundary.

## World-info clock and ping (December 5)

Client 0x469599 formats the English line as
`[%s] (%03d,%03d) Ping: %04d; Fps: %02d; %02d/%02d/%d %s %02d:%02d`.
English selects month/day/year and named weekdays. Its native FPS is an averaged
frame-period estimate; the rewrite reports measured successfully presented frames
over its existing half-second title-bar window, as an integer.

Client 0x4e7569 reads the native 1033 calendar profile:

| Wire offset | Width | Meaning |
| --- | --- | --- |
| 0 / 2 | u16 / u16 | Declared 36-byte size / type 1033 |
| 4 | byte + 3 opaque bytes | Subtype; only zero changes the calendar |
| 8 | u32 | Years since 1900 |
| 12 | u32 | Month, zero based |
| 16 | u32 | Year-day; retained but not used as weekday |
| 20 / 24 / 28 / 32 | u32 each | Day of month / hour / minute / second |

The original constructs a CRT tm, calls mktime, stores the resulting base through
0x4ab796, and anchors timeGetTime through 0x4ab7c2. Getter 0x4ab7a3 adds elapsed
whole seconds. The Rust transport retains the full raw record, normalizes bounded
calendar fields (including native day zero), computes weekdays and advances with
Instant. It preserves the server's wall-calendar fields across Windows/Linux;
the host clock/timezone is not a substitute. Missing or unsupported clock data is
displayed as unknown. The synthetic 1969 example comes from the owner's still,
not from a fixed live-game date. Native MsgTime.cpp/2034 is a separate message;
its name alone is not evidence for the 1033 layout.

Client 0x4e7546 confirms type 0x409 (1033). The configured Rust compatibility bridge
adds this record before a successful native 1055 account redirect when none was
supplied, sampling its server-side UTC clock. The account receive stream is
continuously re-encrypted; client uploads and game traffic remain unchanged.
The rewrite accepts bounded calendar preludes using one account deadline and
preserves the calendar into game admission. Native MsgServer construction of
this clock has not been established; this adapter is documented separately in
[the server lab](server-lab.md#compatibility-server-clock).

Latency uses native 24-byte MsgItem 1009 action 27, with the request stamp at
wire 16. Original client handler 0x4bc08c subtracts that echoed stamp from
timeGetTime into 0x572450. Native server 0x47f079 routes action 27 directly to
its send path. The Rust worker sends zero unused identity/parameter fields and
matches replies against its one outstanding timestamp, measuring monotonic RTT.
It polls at most once every five seconds and expires a pending probe after eight;
late/unsolicited echoes do not create a new sample. This scheduler is independent
of redraws, focus, movement pacing and item-use queues. These replies never mutate
inventory or balances. Last measured RTT is not a claim of current connection
health, complete heartbeat/anti-cheat support or production security.

Unit checks cover calendar rollovers, leap years, ignored subtype/year-day,
malformed sizes, timestamp wrapping/stale replies and burst suppression. The six
encrypted synthetic loopback cases additionally send fragmented clock records and
echo interleaved pings alongside movement/dialog/portal exchanges. The success
case supplies time only before the account redirect, verifying admission retains
it; creation also exercises a game-stream clock. This verifies
transport integration, not a new native owner-account session.

## Item, storage and Status transactions (December 3)

These layouts combine static native evidence with disposable-server round trips;
they do not imply complete gameplay compatibility. All sizes include the header.

| Type | Wire layout |
| --- | --- |
| 1009 item action | 24 bytes; identity u32 at 4, parameter u32 at 8, action u16 at 12, timestamp u32 at 16; buy quantity u32 at 20 |
| 1024 allocation | 8 bytes; Strength, Agility, Vitality, Spirit byte deltas at 4..8 |
| 1102 warehouse request | 40 bytes; NPC u32 at 4, action byte at 8, storage type 10 at 9, item/value u32 at 12 |
| 1102 list/add reply | 16 + 24*N bytes; count u16 at 12, complete rows at 16; row identity/type at 0/4 |
| 1102 remove reply | 16 or 40 bytes; item identity at 12 (native withdrawal echoes the 40-byte request) |
| 1101 floor item | 20 bytes; identity/type u32 at 4/8, X/Y u16 at 12/14, color u16 at 16, action byte at 18; retain byte 19 |
| 1106 guild attributes | At least 37 bytes, bounded to 128; guild ID u32 at 4, rank byte at 20, bounded leader name at 21; retain unknown tail |

1009 actions used: 1 buy, 2 sell, 3 drop, 4 use/equip, 5 equip acknowledgement,
6 unequip, 7 split (lab only), 8 [merge arrow packs](dec16-online-transactions.md#arrow-packs-on-run51),
9 savings balance, 10 deposit silver, 11 withdraw silver, 17 slot
durability, 18 remove equipped, 25 item-ID durability. For [combat wear](dec16-online-transactions.md#live-durability-updates-on-run52),
17 carries the equipment slot at +4 and raw amount at +8. The server
reports whole-unit crossings and zero. Drop parameter is
`(X << 16) | Y`: wire 8 is Y and wire 10 is X, unlike action/jump coordinates.
Original 0x4b0c40 searches nine nearby cells, excluding blocked cells, actors and
existing floor items. Client 0x4bbff1 writes size 24; server 0x47f00d's allocation
of 20 excludes the four-byte wire header.

1101 action 1 adds, 2 removes; outgoing 3 picks up. Incoming 3 describes an actor
pickup animation, not floor removal. Native pickup requires standing on the tile.
1102 actions 0/1/2 query/store/withdraw. Constructors 0x4dce50, 0x4e28e0 and
0x4de339 establish floor/storage/allocation widths. Server storage constructor
0x484f0b allocates payload 12+24*N; add the header, not a short row.
Guild receiver 0x4e6c39 does not establish full guild membership/name operations.

Requests validate ownership, proximity, revisions, capacity and bounds, and are
rate limited. Native replies alone update inventory, equipment and balances.
Allocation persisted but did not notify the open session; fresh admission verified
it. See [world UI](world-ui.md) for receipts and unsupported services.

This is stage-3 static evidence for the frozen original client and supplied
native server. It is not a live session specification. All offsets below are
from the beginning of a plaintext packet, including its four-byte header;
the transport's eight-byte direction marker is excluded. Integers are little
endian. Reports and raw inputs remain private.

The exact binaries and hashes are listed in [protocol.md](protocol.md).
REA 7.0.0 complete Function dossiers, including instructions, were saved under
`private-validation/protocol/static-client` and `static-server`. Address queries
inside constructors were resolved to their containing entry points.

## Redirect and admission are separate contexts

Client redirect handler **0x4e3f9b** reads packet words at offsets 4 and 8. A zero
first word selects login rejection; its error branches recognize second-word
values 1, 10, 11, 12, 20, 21 and 22, plus a fallback. A nonzero first word is
saved in global 0x56eecc and later passed into character creation.

The handler reads the endpoint string at offset 12 and calls connect with
literal **5816**. It does not read the port field at offset 28 in the lab's
32-byte type-1055 reply. That trailing port is emitted by the Rust account
fixture; do not infer its use by this original-client branch. Another redirect
handler exists at 0x4e42bf and remains to be reviewed before generalizing this
behavior to every configuration.

Before closing its account connection, this handler constructs a **28-byte
type-1052 account acknowledgement** via **0x4e3e81**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 28 |
| 2 | 2 | Type 1052 |
| 4 | 4 | Redirect identity word |
| 8 | 4 | Resource value read from res.dat, initially zero |
| 12 | 16 | NUL-terminated text; this caller supplies res.dat |

After connecting to the game endpoint it uses **0x4e3ef1** to construct a
different **28-byte type-1052 game admission**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 28 |
| 2 | 2 | Type 1052 |
| 4 | 4 | First redirect word / identity |
| 8 | 4 | Second redirect word / admission token |
| 12 | 2 | Protocol version; this caller passes 123 (0x7b) |
| 14 | 2 | Language bytes from GameDataSetQuery |
| 16 | 6 | Opaque client bytes supplied by 0x4e3de6; exact producer not yet traced |
| 22 | 2 | Not assigned by this constructor; retain as unknown |
| 24 | 4 | Resource value read from res.dat |

**123 is the native protocol value, not version.dat's patch number 5065.**
Server admission handler **0x4a1c20** checks a version below 123 and compares
two language bytes. Its decompiler misrecovers the function signature; field
reads were also checked in the instruction dossier. The complete parser/body
binding and native token admission policy still need review.

There is also a **28-byte type-1052 account IPC admission** handled by native
**0x4978c0**. The lab account fixture supplies identity/token/text `6 0` there.
It is neither of the two client messages above. A length and packet ID cannot
select the correct interpretation without connection role and session state.

## Character creation

Constructor **0x4cb666** writes **60 bytes, type 1001**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 60 |
| 2 | 2 | Type 1001 |
| 4 | 16 | Account field after helper 0x4eccb9 |
| 20 | 16 | Requested character name |
| 36 | 16 | Credential field after the same helper; redacted in reports |
| 52 | 2 | Appearance/body selection |
| 54 | 2 | Initial profession |
| 56 | 4 | Redirect identity saved in 0x56eecc |

Each fixed string is a native byte string with at most 15 non-NUL bytes.
Do not assume UTF-8 or reuse the account-login RC5 transform for these fields:
the creation helper's transform remains unverified.

Caller **0x4549a9** constructs body values 1003/1004 or 2001/2002 from the UI
selections. Its class selection pairs map to professions 100, 10, 40 and 20;
these are the values sent during creation, not promoted professions. This does
not yet prove every creation-result/error response or the transition to loading.

## Walking and general actions

Walk constructor **0x4dcad5** produces **12 bytes, type 1005**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 12 |
| 2 | 2 | Type 1005 |
| 4 | 4 | Actor identity |
| 8 | 1 | Direction byte; actual direction is byte modulo 8 |
| 9 | 1 | Movement mode byte |
| 10 | 2 | Not assigned by this constructor |

Caller **0x4a78af** adds eight times the result of helper 0x4ec40c(31,0)
to the facing byte, and selects mode 0 or 1 in different movement branches.
The upper five bits cannot be treated as an invalid direction. Wrapper
**0x4dcb44** also explicitly uses modulo 8 and forwards the packet to the
ordinary send path. Timing and remote/server walk handling remain separate.

General action constructors **0x4c0578** and **0x4c060c** produce **24 bytes,
type 1010**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 24 |
| 2 | 2 | Type 1010 |
| 4 | 4 | Timestamp; timeGetTime unless the second constructor gets an override |
| 8 | 4 | Actor identity |
| 12 | 4 | Action-specific data; second constructor writes low/high u16 values |
| 16 | 2 | X field |
| 18 | 2 | Y field |
| 20 | 2 | Facing/direction field |
| 22 | 2 | Action subtype |

Client receive handler **0x4c06dd** reads subtype at offset 22. Its subtype 74
branch loads a map using data at offset 12 and reads coordinates at 16/18.
Its subtype 133 branch reads destination coordinates from the low/high halves
of data at 12/14, rather than assuming 16/18 always hold the destination.
Caller 0x4a78af sends 133 through the packed constructor. Keep the raw data and
both coordinate pairs until each subtype's semantics are recovered. Unknown
subtypes are not malformed packets merely because this catalog lacks a name.

## Online movement and correction integration (December 2)

The shared transport now sends canonical 12-byte walks (mode 0 walk / 1 run)
and 24-byte jumps through the same negotiated transmit context used by admission
and entry requests. Original client caller **0x4a78af** passes its current x/y
into jump fields 16/18 and the destination into packed data 12/14, with subtype
133. The runtime preserves that distinction. Rendering does not send packets;
the socket worker services a coalesced, bounded plan during its 10 ms read polls,
including while a packet is fragmented. Foot clip durations govern walk/run
cadence. A stalled worker sends one step and resumes pacing rather than emitting
all overdue steps in a burst.

Original receive handler **0x4c06dd**'s subtype-108 branch reads correction x/y
from 16/18, clears local movement and replies through **0x4c060c** with subtype
138: packed corrected coordinates at 12/14, zero 16/18, current local facing at
20. The runtime follows this exchange, cancels the old route/jump, invalidates
queued input by correction epoch and snaps presentation. Known/duplicate own
jump echoes confirm a destination without playing the movement twice.
After world entry reaches 130, the session worker handles 74 and hero 86
before the movement fallback. It takes the map from data, checks for a
nonzero map and facing 0–7, pauses movement, resets local map state and
publishes the destination to the renderer. A different map triggers a new
load. A same-map relocation can reuse the existing scene. See
[the interrupted transfer check](remaining-phases.md#phase-9-recovery-checks).

Windows and Linux native probes each verified walk out, run back, jump out and
jump back through **fresh admission after every action**. Test[PM] was restored
to (444,453), map 1002; item identities, types, slots and dyes matched throughout.
Private receipts state `nativeMovementObserved=true`,
`originalPositionRestored=true` and `fullGameplayVerified=false`. Native probes
do not reset SQL/player state and are never part of ordinary startup. Forced
108/138 corrections and stale-intent cancellation are tested with a fragmented,
encrypted synthetic socket peer; this is distinct from inducing a correction
on the native server. Native speed/animation parity, long-session heartbeat,
portals, remote movement and complete reconnect handling remain separate checks.

## User information (1006)

Native server builder **0x453705**, its setup **0x453625**, client setup
**0x4e9dbf**, type check **0x4e9e7b** and receive handler **0x4e9e9e** establish
the fixed layout and its two packed strings. Server builder offsets are relative
to a payload pointer (`this+0x0c`); the client pointer includes the four-byte wire
header. Thus server `+0x2e` corresponds to wire `+0x32`, not an incompatible
attribute layout. The server strings begin 0x43 bytes into its payload, matching
wire offset 0x47 (71). Do not serialize the server C++ object's DWORD metadata
as the wire header or misread decompiler pointer units as byte offsets.

All offsets below include the four-byte wire header and exclude the footer.
Names for conventional gameplay fields are corroborated by the compatible Redux
HeroInformation reference; the native routines establish offsets and widths.
Unknown fields remain raw rather than receiving guessed gameplay meanings.

| Offset | Width | Field |
| --- | --- | --- |
| 0 | 2 | Declared length, including the packed string list |
| 2 | 2 | Type 1006 |
| 4 | 4 | Character identity |
| 8 | 4 | Lookface/appearance |
| 12 | 2 | Hair |
| 14 | 4 | Money |
| 18 | 4 | Conquer Points |
| 22 | 8 | Experience; preserve both DWORDs |
| 30 | 20 | Unassigned fields, retained as raw bytes |
| 50, 52, 54, 56 | 2 each | Strength, Agility, Vitality, Spirit |
| 58 | 2 | Free attribute points |
| 60, 62 | 2 each | Health and mana |
| 64 | 2 signed | PK points; client sign-extends this value |
| 66, 67 | 1 each | Level, profession |
| 68 | 1 | Unassigned byte |
| 69, 70 | 1 each | Rebirth count, show-name byte |
| 71 | Variable | Packed character/spouse strings |

Server writer **0x4a5519** uses a byte string count, followed by a byte length
and that many bytes for each string. The server builder adds character name
then spouse. Client **0x4efd40** reads indices 0/1 into 16-byte buffers and
requires each string length to be **less than** 16. These strings have no
on-wire NUL terminator. The strict `user-info` profile requires exactly two
strings of at most 15 bytes, allows empty names, rejects embedded NULs and
trailing bytes, and preserves legacy text as hex rather than assuming UTF-8.
Its bounded packet size is 74 through 104 bytes. This is the recovered profile,
not permissive parsing for every later patch's extra string fields.

The independent OpenSSL fixtures now carry user-info/walk/action server frames
and admission/walk/action client frames through both exchange modes. This
verifies these synthetic packets survive ciphering, encrypted footers and
fragmented replay. It does not implement a world entity or prove live login.

## Initial world-entry actions

Original client SHA-256 `97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`:
user-info receiver **0x4e9e9e** sends type-1010 subtype 74 using the character
identity from user-info, independently of the account ID. General-action
receiver **0x4c06dd** handles replies in order:

| Reply subtype | Result and next client request |
| --- | --- |
| 74 | Load map from dword 12, x/y from words 16/18, facing from word 20; request 75 |
| 75 | Request 76 |
| 76 | Request 77 |
| 77 | Request 78 |
| 78 | Request 97 |
| 97 | Request 130 |

The 24-byte request constructor **0x4c0578** supplies a timestamp at 4,
character ID at 8, and zero data/coordinates/facing for these initialization
requests. Type-74 reception overwrites the reply's identity at 8 with the local
character identity before dispatch. This field therefore cannot be treated as
an independently authenticated server actor ID for this subtype.

The shared transport now implements this sequence with continuous negotiated
encryption, encrypted directional footers, ordered acknowledgements and a
30-second initialization deadline. Completion means that request 130 was sent
after reply 97; it does **not** claim a separate server acknowledgement of 130.
December 2 Windows and Linux probes against the prepared native Docker server
both completed the sequence and received map 1002, x=444, y=453, facing=0.
The synthetic socket fixture independently validates every outgoing request
and fragments every reply. Unit cases reject truncated action packets and
prevent wrong-identity, duplicate and out-of-order replies advancing entry.

Initial equipment decoding and scene loading now follow the profile below.
Nearby entities, movement, continuing state updates, map transfers and
reconnection remain separate work.

## Initial item information (1008)

For MsgServer SHA-256
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`,
REA **0x4862d5** builds a 40-byte payload and type 1008. The transport adds its
four-byte header, making **44 bytes before the encrypted footer**. The
constructor copies record data from **0x47dfdd**. As with user-info, constructor
payload offsets are four bytes below wire offsets. The native Windows and Linux
probes decoded 36 such packets before entry completion. Redux's 52-byte
item-info buffer is not this native wire length and is rejected.

On map 700 the supplied lottery service also produced a 48-byte 1008
mode-3 notification after a valid 44-byte mode-1 prize addition. The
observed identity, type and durability at +4 through +15 matched, but
the words at +20 and +40 differed. Their meaning is unknown. The session
ignores this notification only for an already owned matching bag add on
that map with bytes 16–19 equal to 03 00 00 00. It never interprets the
longer packet as an item or uses its color. The ordinary decoder remains
strict. See [lottery evidence](gameplay-followup.md).

The same service also sent a 28-byte 1010 with the local identity at
+8, data 6 at +12, value 1 at +20, subtype 242 at +22 and four trailing
zero bytes. On map 700 after admission the session skips this length and
subtype only for the hero. Its effect is unknown. The ordinary 24-byte
action parser still rejects it. The prize comes from 1008.

| Wire offset | Size | Initial appearance use |
| --- | --- | --- |
| 4 | 4 | Item identity; bounded snapshot keyed by this ID |
| 8 | 4 | Item type, including quality digit |
| 16 | 1 | Mode: add 1 / update 3 retained; other-player equipment 4 excluded |
| 18 | 1 | Equipment slot: head 1, armor 3, main 4, off 5, garment 9; inventory 0 |
| 40 | 2 | Native dye field; 0 preserves catalog texture, 2–9 selects dye |

The runtime retains all 44 bytes, including uninterpreted fields. Item IDs/types
must be nonzero for retained records, at most 512 distinct identities are kept,
and duplicate visual equipment slots fail asset preparation rather than choosing
an arbitrary record. The socket fixture checks fragmented/coalesced item frames,
same-ID replacement and exclusion of another player's equipment. Unit cases
reject every truncated prefix, wrong type and the larger emulator profile.

The online loader uses the initial snapshot; it does not yet apply later
equipment/attribute messages or expose inventory controls. Current native
character gear is a level-130 club in main and sword in off, independently of the
offline preview's level-120 sword/main and club/off. The correct native visual
hand rules are preserved. Coronet/earring visibility and face variants still
need native parity evidence; see [online limits](online-client.md).

## Nearby static NPCs (2030)

Native MsgServer constructors **0x482ce2** and **0x482d7c** write a 15-byte
payload followed by the packed string table. The wire header adds four bytes;
the count byte is therefore at **19**, not the offset 18 used by Redux's padded
48-byte spawn structure for the ordinary NPC profile. Named shop booths
(kind 14) use a separate +18 pack and one allocation byte at the end,
as verified in docs/inspection-trade.md. Empty-name native packets are
20 bytes. The second
constructor can add a name, used by the native booth construction assertion
at **0x4fb9c8**, which also documents `(look/10)*10 + direction`.

| Wire offset | Size | Field |
| --- | --- | --- |
| 4 | 4 | NPC identity |
| 8 / 10 | 2 each | Map x / y |
| 12 | 2 | Lookface: catalog appearance in tens, direction in units |
| 14 / 16 | 2 each | Native kind / sort; preserved without inventing interaction behavior |
| 18 | 1 | Unknown byte, retained |
| 19 | 1 | Packed string count: zero or one |
| 20 onward | variable | When present: one byte length and GBK name bytes |

The runtime requires the exact declared length, nonzero identity and complete
bounded names. All bytes are retained; the byte-length encoding bounds a named
packet to 276 bytes. Wrong counts, truncated/extra bytes and embedded NULs are
rejected. Empty names fall back to the authored NPC catalog in presentation.
The unpadded native profile was observed on three NPC packets in the private
Windows probe; named NPC framing is currently tested with synthetic packets.

Type-1010 subtype **132** removes the identity at offset 8. Original client
receiver **0x4c06dd** routes it to the entity removal path. The bounded visibility
store coalesces updates by identity without sending one UI event per spawn.
The socket fixture fragments/coalesces NPC spawns, updates and a removal with
the encrypted initialization stream; the final visible set is checked separately
from admission/world-entry success. This is not monster/player synchronization,
NPC dialogs, combat or full map lifecycle support.

## Offline decoder and verification

The maintained Rust command is `inspect-packet`. It requires an explicit
`account-ack`, `admission`, `creation`, `user-info`, `walk` or `action` profile and exactly one
plaintext packet without its footer. It rejects mismatched type/length, every
incomplete prefix and unterminated fixed strings. Legacy text is represented
as hex bytes; the creation credential field is redacted. No sockets are opened.
The `account-ack` profile does not inspect or certify account IPC traffic.

```powershell
./scripts/windows/protocol.ps1 -Action Packet -Profile admission -InputPath private-validation/protocol/admission.bin -OutputPath private-validation/protocol/admission-report.json
```

```sh
bash scripts/linux/protocol.sh packet admission private-validation/protocol/admission.bin private-validation/protocol/admission-report.json
```

Independent byte-literal regression cases check endian order, distinct contexts,
full-width values, upper direction bits, native text bounds, and credential
redaction. These are synthetic vectors checked against static layouts, not a
captured successful game exchange. Every report states `fullSessionVerified:
false`. The next gates are negotiated-stream vectors, complete native admission
policy, spawn packets, map transitions and reconnect sequence.

The 2026-11-30 follow-up passed all 87 workspace tests, formatting, Clippy with
warnings denied, the Windows MSVC type check and Windows GNU tools build.
Native CLI checks decoded synthetic admission and noisy-direction walk packets
and rejected a wrong packet type without producing a success report. Both
platform wrappers passed syntax checks. No VM session or server mutation was
performed for this field-catalog work.

The December 2 `user-info` cases check wide unsigned balances, 64-bit experience,
signed PK points, raw unknown bytes, legacy names, all truncated prefixes, invalid
string counts/lengths and appended transport footers. Select `user-info` instead
of `admission` in the commands above to inspect one plaintext type-1006 packet.

## Native NPC conversations (2031 / 2032) and portal requests

Native MsgNpcInfo request 2031 is 16 bytes: NPC UID at wire 4, data at 8,
event u16 at 12 and kind u16 at 14. A normal contact zeros the latter fields.
MsgTaskDialog 2032 uses data u32 at 4, id/input limit u16 at 8, link u8 at 10,
action u8 at 11, **string count at 12**, byte-length strings beginning at 13,
and **three trailing bytes**. Empty packets are 16 bytes; nonempty packets are
16 plus their encoded string-table payload. Deriving the string offset from the
empty size would incorrectly put the count at 15. The native Conductress reply
has been observed with this layout; a regression fixture keeps that shape.
Unknown fields and trailing bytes are preserved in the raw record.

Actions 1/2/3/4 supply text/choice/input/portrait. Action 5 is also a choice.
Action 100 finishes a page.
Answers use action **101**, selected link at 10, and optional GBK input in the
same string table. The native receive buffer requires fewer than 128 input bytes.
The client only accepts offered links on the current page; 255 cancels.
Page staging is capped at 128 packets, 8192 text bytes and 32 choices.

### Alternate NPC choices, December 18

REA on the two binaries identified below shows the same client row
type for 2032 actions 2 and 5. Conquer 0x4e5215 copies the label and
link into a type-1 row in both cases. The panel at 0x458bba counts it
as a choice. The response builder 0x4cbace calls 0x4e51a7 with 101.
The rewrite preserves the original received kind in the decoded packet
and uses the same offered-link, revision and proximity checks for both.

MsgServer 0x43fb65 handles script type 111 at 0x43fc8d. It reads two
unsigned operands followed by the label, registers the pair at 0x4870c4,
and passes action 5 and the resulting index to 0x48350d at 0x43fd41.
The server resolves reply 101 at 0x4836c9 via 0x487114. The client
returns the offered index at wire +10. It never submits the script
operands as the answer or treats the second operand as an input limit.

The disposable `npc-silent18/choice5` lab temporarily set Conductress
action 11362 to type 111 with `10351 0 ReviewMenu`. The headless client
received seven choices at revision 2, selected ReviewMenu using link 0,
received seven choices again at revision 4 and cancelled. Position stayed
unchanged. This verifies a staged server round trip, without establishing
which unmodified NPCs offer action 5 or how the panel looks in game.

### Silent NPC contacts, December 18

REA 7.2.0 with Ghidra 12.2, verified SHA-256 inputs

- `assets/5065/Conquer.exe` `97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
- `references/conquer/TQServer/GameServer/MsgServer.exe` `38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`

Conquer click sites 0x46b811 and 0x476d50 call 0x4cbb39 with the NPC ID.
For a nonzero ID this builds 2031 at 0x4e065c with event, data and kind
zero and sends via 0x4ba628. There is no waiting page in this path.
The 2032 receiver 0x4e5215 reads the action at wire +11. It appends
records via 0x4cbbf0. Finish 100 appends its marker, sets the ready
flag at +0x13a8 via 0x4cbb2e, then dispatches 0x3f9 via 0x4a3387
(window message 0x464). The panel code at 0x458bba retrieves records
via 0x4cbabc and 0x4d8803, concatenates text and counts choices and
inputs. The local eight-second cleanup is a rewrite
policy. This analysis did not establish a native timeout duration.

MsgServer handles 2031 at 0x482f8e. Event zero checks the living user,
nearby entity (0x42cd7c with 0x14), NPC interface and map before
0x44e557 delegates to 0x48a06f. That routine clears previous response
lists and records the NPC identity at user +0x5e0. It iterates the
available tasks, checks eligibility with 0x486e56 and dispatches the
first eligible task through 0x43f4b5. Empty or exhausted lists return
false and the contact caller returns without a fallback page. The
separate 0x483451 constructs a 2032 object and 0x4836c9 handles replies.

The action interpreter calls the user interface slot +0xc0 at 0x43f59d.
In tables 0x4d847c and 0x4d998c this resolves to the PM check 0x4266c7.
The adjacent +0xbc check at 0x42668f accepts GM or PM. When +0xc0
succeeds, 0x43f5f9 uses format 0x4fbff8 to report the action ID,
success and failure links, type, data and parameter. 0x43f62b supplies
channel 2000 to 0x458669. This diagnostic requires an executing action.

Disposable tests in `private-validation/server-lab/npc-silent18`
(`pm3`, `gm3`, `plain3`) used a headless Rust session, private bridge,
original MsgServer and NpcServer, and separate copies of the prepared
en18-final-validation data. Each copy cleared NPC 2001's sole task before
startup and confirmed all eight task fields were zero. Over ten seconds
no dialog, new chat or NPC ID notice appeared for Test[PM], Test[GM] or
TestLab. The unrelated login blessing notice was already present.
Each then opened NPC 10080 with seven choices in 81–111 ms and cancelled.
Only Test[PM] received ten channel-2000 action traces starting at 11361.
This tests an empty task list. Other scripts may send their own messages.
No original GUI session was run. The working server was untouched.

REA on the frozen client, `004a83c0` calling `004c060c` at `004a84c7`, shows
portal detection across nine cells. General action 85 packs the entrance x/y at
wire 12/14; wire 16/18 is the actor's current x/y. The destination is server-owned.
The renderer acknowledges asset readiness internally after received map action
86/74, without fabricating an emulator-specific surroundings action.
`004c34fd` sends action 114 when clearing interaction state; the native server
`00427d8e` clears that context. Do not label it a map-ready handshake.
Synthetic encrypted socket checks cover transfer lifecycle, independently of
native portal travel and interactive visual verification.

## Registration replies and continuing attributes

Native Talk (1004) has its string count at wire 24 and strings at 25. The
supplied server adds three allocation bytes after the packed strings; retain them.
Login SYSTEM/ALLUSERS replies use channel 2101; registration uses 2100. Handle
NEW_ROLE, rejection/retry and ANSWER_OK in their own contexts. ANSWER_OK alone
never establishes world readiness. Native client 0x4549a9 calls bounded copy
0x4eccb9 for the registration credentials: no 5721 password translation is used.
Registration is 60 bytes: account[16] at 4, name[16] at 20, credential[16] at 36,
body u16 at 52, profession u16 at 54 and redirected identity u32 at 56.

Native server attribute constructor 0x455e7c and append 0x455ee9 establish a
12-byte entry (type u32, value u64) and 12 trailing allocation bytes. Wire layout:
UID at 4, count at 8, entries at 12; total 24 + 12*N. The decoder also accepts
exact unpadded 12 + 12*N records, preserves the native trailer and rejects other
lengths. A real native count-one packet is 36 bytes. Batch validation precedes
mutation; updates for another UID cannot alter local state. Max HP/MP remain
unknown until supplied. Unknown attribute types stay available as 64-bit values.

For HUD display only, the client now has a separate classic capacity calculation
using received attributes and local 5065 itemtype/ItemAdd data. It does not insert
calculated values into the authoritative attribute store. Explicit 1017 maxima
always override it. See world-ui.md and the native gourd correction
in online-client.md; derived capacities are not a captured native maximum.

## Native nobility and derived battle power (2064)

Static client constructor 0x4e2f20 registers the packed string table at wire 16.
The info receiver 0x4e307e uses mode u16 at 4, actor u32 at 8, then the first
string. Parser 0x4b8028 reads identity, donation u64, bonus and ranking i32; its
accepted bonuses are 0/1/3/5/7/9/12. Identity must agree in header/text and with the
local character before its state is replaced. Unrelated modes/actors cannot
change local battle power. The bounded decoder preserves raw bytes and accepts
only explicit unpadded or 3/7-byte allocation-tail profiles. The native Windows
session verified the local 12-point bonus and a 282-point derived total.

Local 1017 can contain two consecutive type 37 entries starting at index
zero. Preserve their order for [mentor scoring](mentor.md#shared-battle-power).
The second value supplies tooltip data only.

Original 0x4aac39 sums level, rebirth*5, quality, sockets, Super gems, upgrades
and other bonuses. Bottle slot 7 is excluded here; main backswords/two-handed
weapons double their contribution and suppress off-slot contribution. The gourd
is included in vitals instead: original maximum-health 0x4a8058 iterates nine
slots. See world-ui.md for exact HUD rectangles, gauge registration and limits.

## Social actions and shortcuts

The ten original GUI-140 actions use type 1010 subtype 81, with the action ID in
wire offset 12 and current actor coordinates/facing in the normal 24-byte layout.
The original panel initializes Cool=230, Kneel=210, Sad=170, Happy=150, Angry=160,
Lie=270, Dance=1, Wave=190, Bow=200 and Sit=250. These IDs were separately echoed
by the supplied native server using the dedicated RustAuditArcher fixture on
December 4. Own echoes preserve the current animation start time. Server
corrections, moves and transfers supersede the pose. See
[actions and shortcuts](actions-hotbar.md) for evidence and coverage limits.
F-slot binding is local presentation state; consumable activation uses the
existing native item-use request with a currently owned item identity.

## Server-issued gem effects

Native MsgServer 0x417672 selects offensive/defensive gem and blessed-gear visual
names, then uses 0x47620d to construct type 1015 with command 10 and actor identity.
The rewrite consumes these notifications via RoleEffect::decode_with in
session/world_packets.rs. See
[gem effects](gem-effects.md) for IDs, caller gates, socket selection, Fury's native
fastflash name and the separate Aegis override.

## Weather, Social, Team, Guild, Trade, Booth & Chat Packets (December 13)

See [inspection and trading](inspection-trade.md) for the December 15 corrections to packet directions, currency actions, trial time and booth ownership.

REA 7.1.0 on frozen `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`, master factory `0x433115`) and `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`):

| Type | Native handler / layout | Rewrite module |
| --- | --- | --- |
| `1016` (`CMsgWeather`, 20 B) | MsgServer `0x485b62` sends `+4 weather_type: i32`, `+8 intensity: i32`, `+12 direction: i32`, `+16 appearance: u32`. [Conquer `0x4e7814`](actors-combat.md#weather-drawing-december-24) accepts types 1–11 except 6, intensity 0–1022 and direction 0–359. Invalid packets leave state and the update counter unchanged. | `sandbox_net::packet::Weather`, `State::weather` |
| `1019` (`CMsgFriend`, 36 B) | `0x457cd5`: `+4 id: u32`, `+8 action: u8 (10..=19)`, `+9 online: u8`, `+12, +16 role data: u32 each`, `+20..36 name: [u8; 16]` | [FriendPacket and profile requests](nobility-social.md) |
| `2033` (`CMsgFriendInfo`, 40 B) | `0x48388b`: `+4 id: u32`, `+8 lookface: u32`, `+12 level: u8`, `+13 prof: u8`, `+14 pk: i16`, `+16 syn_and_rank: u32`, `+20..36 mate: [u8; 16]`, `+36 is_enemy: u8` | `sandbox_net::friends::FriendInfo` |
| `2046` (`CMsgTradeBuddy`, 32 B) | `0x456ef2`: `+4 id: u32`, `+8 action: u8 (0,1,2,3,4,5,7,8)`, `+9 online: u8`, `+10 minutes_left: u16`, `+12 extra: u32`, `+16..32 name: [u8; 16]` | `sandbox_net::friends::TradeBuddyPacket` |
| `1023` (`CMsgTeam`, 12 B) | `0x47fbd6`: `+4 action: u32 (0..=14)`, `+8 player_id: u32` | `sandbox_net::team::TeamPacket` |
| `1026` (`CMsgTeamMember`, `8+28*n` B minimum, single-row builder sets 144 B) | `0x480a6b`: `+4 action: u8 (0/1)`, `+5 count: u8 (<=5)`, `+8..` rows `[name: 16, id: u32, lookface: u32, max_hp: u16, hp: u16]` | `sandbox_net::team::TeamMemberPacket` |
| `1056` (`CMsgTrade`, 12 B) | `0x484494`: `+4 param: u32`, `+8 action: u16 (1..=16)`; partner items arrive via `1008` `mode == 2` | `sandbox_net::trade::TradePacket`, `State::trade` |
| `1107` (`CMsgSyndicate`, 12+ B) | `0x4813ff`: `+4 action: u32 (1..=12)`, `+8 param: u32`, optional packed string | `sandbox_net::guild::SyndicatePacket` |
| `1108` (`CMsgItemInfoEx`, 52 B) | `0x483ced`: `+4 item_id`, `+8 owner_id`, `+12 price`, `+16 item_type`, `+20 amount`, `+22 limit`, `+24 mode (1=Silver,3=CP,4=ViewEquip)`, `+25 ident`, `+26 pos`, `+32..38 gems/plus/bless/enchant`, `+44 color` | `sandbox_net::booth::BoothItem` |
| `1004` (`CMsgTalk` outgoing) | Strict GBK `sender` / `recipient` (`<= 15 B`), `message` (`<= 255 B`), channels `2000/2001/2003/2004/2009/2104/2105` + 3 trailing bytes | `sandbox_net::creation::Talk::encode` |
| `1010` / `1009` actions | `1010/94` (`Reborn`), `1010/137` (`Ghost`), `1010/140` (`QueryFriendInfo`), `1010/111,114` (`Booth`), `1009/21,22,23,24,29` (`Booth` query/add/remove/buy) | `sandbox_net::session::Session` |

Round-trip, bounds, strict GBK rejection, `1008` `mode == 2` routing, blacklist filtering, and map-transfer cleanup are covered by automated tests in `sandbox-net::tests::social_windows` and `state::tests::weather_1016_decode_and_map_clear`. Live multi-client server verification remains pending.

## Crafting & Open-Dialog Packets (December 14)

REA 7.1.0 on frozen `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`) and `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`):

| Packet / Action | Native handler / wire layout | Rewrite module |
| --- | --- | --- |
| `1010/116` (`0x74`), `data = 1091` | `Conquer.exe 0x4c06dd`, `MsgServer.exe 0x44670f`: opens `Dialog55` (`Enchant`) | `sandbox_net::state::OpenDialog::Enchant` |
| `1010/126` (`0x7e`), `data = 1/2` | `Conquer.exe 0x4c06dd`, `MsgServer.exe 0x44670f case 0x2d`: opens `Dialog51` (`Compose`, `1`) or `Dialog54` (`Craft Items` / `Fuse`, `2`) | `sandbox_net::state::OpenDialog::{Compose, Fuse}` |
| `1009/19`, `1009/20` | `MsgServer.exe 0x467b25` (`Improve`), `0x468c22` (`UpLevel`), `0x451d66` (`IsNeedRepair`): `identity = equip_id`, `parameter = db_or_meteor_id`; `Conquer.exe 0x42dd4f`/`0x42def1`/`0x4b1e56`/`0x4b1f48` warn with `10373` on channel `0x7d5` if `(cur/100) < (max/100)` | `sandbox_net::items::{improve_quality, upgrade_level}` |
| `1009/28` | `MsgServer.exe 0x46c7af` (`Enchant`): `identity = equip_id`, `parameter = gem_id` | `sandbox_net::items::enchant` |
| `1028` (`0x0404` `CMsgFuse`, `12+4*n` B) | `MsgServer.exe 0x486556 -> 0x46c2d0`: `+4 npc_id: u32`, `+8 fuse_type: u16 (0)`, `+10 count: u16 (1..=20)`, `+12.. item_ids: [u32]` | `sandbox_net::items::fuse_items` |
| `2036` (`CMsgDataArray`, `8+4*n` B) | `MsgServer.exe 0x48223f` action `0`: `+4 action: u8 (0)`, `+5 count: u8 (3..=5)`, `+8.. item_ids: [u32]` | `sandbox_net::items::compose_items` |
