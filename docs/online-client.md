# Online and offline launch modes

Moving creatures/remote-player records and initial combat paths are now
implemented; see [actors and combat](actors-combat.md) for native packet evidence,
explicit disposable probes and remaining acceptance gaps. Real creature spawns,
melee/kill results, Phoenix and Aegis4 have been observed. Remote-player sessions,
manual spell confirmation, complete death/revive and interactive visual parity
remain unfinished; this is not complete online combat.

The top-left world label now follows the native English server/coordinates/ping/
FPS/date/weekday/time format. Native 1033 time updates and 1009/27 ping replies
are handled by the shared transport; ping scheduling stays on its worker, separate
from movement and rendering. Unknown ping/time stays unknown, and the server
calendar advances monotonically across map changes. See [world UI](world-ui.md#top-left-world-information)
and [the packet catalog](protocol-packets.md#world-info-clock-and-ping-december-5).
This adds compatibility RTT measurements, not complete heartbeat/anti-cheat or
modern production security. The December 5 encrypted loopback tests remain
synthetic and do not log in to an occupied owner account.

The configured private compatibility bridge supplies a missing calendar from its
server-side UTC clock before the account redirect. Account admission accepts up
to three calendar preludes under the shared 15-second deadline and keeps the
receive cipher continuous; game admission no longer erases the received clock.
This fixes live dashes without a client-PC clock fallback. Unmodified remote
servers that supply no calendar still show unknown time. See
[server clock configuration](server-lab.md#compatibility-server-clock).

December 4 input follow-up adds native-style inventory controls/quality effects
and item tooltips, right-click use/equip/unequip, dragging between inventory,
equipment and the floor, and native unequip ordering. Unfocused rendering
continues while movement/input is canceled. Recorded-snapshot input checks and
the scoped focus test are documented in [world UI](world-ui.md#original-client-interaction-evidence);
they are separate from live consumable/equipment transaction verification.

December 3 additions: silver shops, warehouse items/savings, inventory/equipment
transactions, consumables, floor drops/pickup, attribute spending, battle-power
breakdown and editable shortcuts. Native disposable-fixture receipts and explicit
limits are in [world UI](world-ui.md#npc-services-and-inventory). They do not change
the saved owner character or SQL baseline. Combat and remote actors remain pending.

**Online is the default.** `--offline` explicitly selects the existing local
login/creation/world preview. Both modes use the same executable and original
native Rust interface. There is no automatic preview fallback after a failed
login, disconnect or timeout.

## Explore a saved character offline

Use a private world capture with the same format as `--check-online-world`.
For example, on a machine with the existing Twin City capture, run one of
these commands from the repository root.

```powershell
./scripts/windows/run.ps1 -Offline -OfflineSnapshot private-validation/protocol/native-actors-town-01.json
```

```bash
bash scripts/linux/run.sh --offline --offline-snapshot private-validation/protocol/native-actors-town-01.json
```

This opens the world directly. The capture supplies the map, position, facing
and character, so omit map, spawn and body overrides. Add `-CheckAssets` or
`--check-assets` for a headless startup check. Regular offline creation and
`--offline --scene` still use their own preview characters.

The preview reuses the existing 1006 character, 1008 item, 2030 NPC and
1014 actor decoders described in [the packet notes](protocol-packets.md)
and [actor evidence](actors-combat.md). Recorded skill rows supply the
skill list when present. Nearby models use recorded spawn positions and
local animation. Movement, zoom, the minimap and panel inspection are local.
Twin City can also use the optional population cache below. No session starts and no account, item or quest
changes are saved to the capture. Settings, shortcuts and chat caches use
the separate `offline-snapshots` directory under the UI cache.

Left-click a recorded creature to approach and preview a swing. Ctrl-click
repeats it and Space stops the approach or future swings. Right-click with
an eligible skill selected to preview its caster and ground effects. The
preview uses the swing and cast cues described in [actor evidence](actors-combat.md).
Here a local click replaces the online request as the trigger. No hits,
damage numbers, drops, target effects or stat changes are generated.
Clicking an ordinary recorded NPC stops movement without opening a dialog.

This is a local inspection mode. It does not replay server decisions, NPC
replies, combat outcomes, purchases, map transfers or progression. The original
server has no role in this mode. Keep captures private.

### Twin City population

After building the tools and preparing UI assets, generate the local cache
with the following command on Windows. The same subcommand works with the
Linux client-tools binary.

```powershell
dist/tools/windows-x64/client-tools.exe export-offline-town server/baseline/cq.sql assets/ui/5065
```

Only offline map 1002 reads the resulting ignored `offline-town.json`.
The December 18 baseline supplies 50 cq_npc and four cq_dynanpc records.
Their IDs, coordinates, looks, types and sorts use the existing 2030 display
path and original npc.ini names. A recorded spawn takes precedence by ID.
When a model cannot load, the offline preview draws the cache's baseline
name above the NPC's tile. The client does not need SQL access at runtime.
For the three missing client sections with [matching original server
profiles](content-coverage.md), both the preview and online scenes now use
the installed meshes, textures and motions. Type 873 uses the optional
[5721 compatibility files](content-coverage.md#5721-comparison) for
ZhangChenjun when the original client profile is absent.
With these files the December 21 Windows offline check for map 1002
loaded 51 distinct appearances for 54 NPCs with zero label-only entries
across all four player body types.
At 1366×768 and 100% zoom, the Windows offline scene viewed from
(420,382) showed ZhangChenjun's model and name together at (413,381).
The private server snapshot from (444,453) included GhostMaster,
TCCaptain and Conductress only. Its successful replay leaves the online
appearance of NPC 4450 unverified in that earlier run.

On December 26, the [Phase 7 online run](remaining-phases.md#phase-7-online-checks)
reached Twin City (416,383) and captured NPC 4450 with a model and
name in the Windows GPU client. The server returned separate empty
equipment and reward pages. This uses the approved installation
fallback and leaves the original 5065 profile assignment unresolved.

The [guard types](monster-names.md) come from cq_monstertype 900, 910 and
911. The 27 single-cell cq_generator rows use their exact tiles. The other
three rows supply rectangles with maxnpc values 105, 91 and 100. For preview
only, populate each rectangle to capacity on separate walkable tiles.
Existing guards on matching fixed posts are retained. The local identities,
initial facings and distribution within rectangles are preview choices.
Guards animate in place. These counts describe the baseline at capacity,
without predicting live patrol routes, respawns or current server population.

## Verified connection boundary

The shared `sandbox-net` crate owns a cancellable worker with real TCP sockets,
bounded packet reads, timeouts, classic account encryption, redirect/account
acknowledgement, DH/Blowfish-CFB64 exchange, admission and user-info reception.
It then sends the original ordered world-entry requests: general actions
74, 75, 76, 77, 78, 97 and 130, retaining the server's initial map, coordinates
and facing. Initialization has an absolute 30-second deadline; unrelated packets
cannot keep it pending indefinitely. Later acknowledgements must match the
character identity and expected stage. Duplicate/out-of-order replies cannot
advance the sequence. The native type-74 receiver substitutes its own character
identity, so that reply's actor field is deliberately not used as an identity check.
The offline cryptographic verifier uses the same Blowfish implementation.
Passwords and tokens are not logged or saved in account history. Online and
offline histories are separate ignored files in the UI cache.

The December 2 Windows and Linux Rust transport probes authenticated through the loopback
proxy to a separate Docker copy of the supplied native server. It received
**Test[PM], level 130, profession 15 (Trojan)** with valid encrypted user-info.
This real admission result is separate from the synthetic socket checks.

The subsequent native Windows and Linux probes completed that entry sequence and received
map **1002 (Twin City), (444, 453), facing 0** for Test[PM]. Transport reports distinguish
`nativeWorldEntryObserved` from `nativeAdmissionObserved` and
`onlineWorldPlayable`.

After synchronization, a background asset worker prepares the **server-backed
scene**. It uses the received map/coordinates/facing,
character name/body/profession/hair, equipped armor/dye and weapon slots. Asset
failure returns to online login with an error; it cannot fall back to the local
profile or relocate a blocked server spawn. Cancellation discards pending asset
results. This stage is implemented and checked headlessly against native data;
the updated interactive scene still needs visual verification.

The native Windows/Linux probes decoded all **36 item records**, including main
club 480339, off-hand sword 420339 and armor 130109 with Black Tulip dye 2. This
is the preserved server inventory, independent of the offline level-120 loadout.
The Linux connection remained open for a 30-second post-entry observation.
Initial item add/update records are bounded to 512 distinct IDs; mode-4
other-player equipment is excluded. Full native packets retain unknown fields.

Nearby **static NPCs** now have native type-2030 spawn/update decoding, type-1010
subtype-132 despawn handling and a server-owned visibility store. At the current
position the Windows probe received GhostMaster (437,444), TCCaptain (435,438)
and Conductress (435,440). Their catalog models, textures, standby motion tracks
and finite animated vertices pass the same headless snapshot check.

NPC state is coalesced separately from the UI event queue, capped at 512 visible
IDs. Duplicate packets do not change its revision. Background model preparation
caches at most 256 appearances per session; names are cached per entity and
removed on despawn. Rendering uses the original npc.ini, 3DSimpleObj.ini, C3
catalogs and Action.dat timing, with the shared skinning influence rule. It adds
NPC shadows/names and keeps their geometry in scene zoom and map painter order.
Each actor receives a fresh local mesh depth buffer while retaining the color
buffer. This avoids unrelated actors occluding each other through local Z values.
These rendering changes still need interactive visual/performance verification.

The initial renderer deliberately supports ordinary alpha-blended NPCs with
FixDir=0 and no separate NPC effect. Other appearance profiles log one failure
per cached appearance and are omitted; no player model is substituted. NPC
name/visibility rules, fixed direction, additional blends/effects and full pose
parity remain incomplete. Monsters/guards, remote players, drops and their
movement use other packet/model profiles and are not implemented by this work.
Server map transfers now reload the destination scene; see the interaction section below.

**Online walking, running and jumping are enabled.** Left-click selects a route;
holding the button and moving the cursor changes the goal. `/` toggles walk/run,
Ctrl+left-click queues a jump, and Space cancels future movement. Routes use the
existing map collision/A* planner; jump landing uses the same distance/elevation
checks as the offline preview. Native server responses remain authoritative.
Shift+left-click turns in place online and offline. Ctrl+F2 disconnects and returns to login;
Escape opens the world exit panel. Cancellation/closing shuts down the owned
socket. Offline guild/rank and health values are never used online. Maximum HP
is not present in user-info, so its bar is hidden until authoritative maximum HP
updates are implemented. Face/headgear appearance parity is still incomplete:
the supplied armet catalog has no 117/118 family, so earrings/coronets currently
retain the server hairstyle; their native visibility rule remains unverified.
Preview timers cannot advance online login into creation or the world.

The network worker schedules movement on real monotonic time with the authored
foot-clip durations, independently of redraws and incoming traffic. The UI only
submits a bounded, coalesced intent; it never performs socket writes. The worker
services that intent while polling reads and during fragmented packet reads,
preserving one continuous negotiated transmit cipher. Routes have at most 256
cells, replacement plans must start at the currently committed endpoint, and
stalls do not cause a catch-up burst of walk packets. The renderer samples the
current step's time/progress directly, including the existing jump arc, facing,
left/right foot actions and movement sounds. Offline simulation stays separate.

Native type-1010 subtype 108 cancels the route and interpolation, advances a
correction epoch and replaces position from words 16/18. The client replies with
138 using packed coordinates at 12 and current facing, as the original does.
Queued intents from the old epoch cannot resume movement. Own jump echoes (133)
confirm a destination without starting a second jump; same-map location actions
are applied as corrections. Out-of-map positions fail explicitly. Focus loss,
Space and exit modals stop future steps while the already transmitted step ends.

The December 2 Windows and Linux native probes verified a walk, a run and both jump
directions through fresh admission after every action. Test[PM] returned to
(444,453), and item identities/types/slots/dyes were unchanged. These are real
native-server position observations, separate from synthetic forced-correction
tests. Exact native timing parity, long-session/heartbeat behavior and interactive
visual/input verification still need comparison work.

NPC conversations, portal transitions, online creation, continuing local attributes,
inventory/equipment and supported NPC services are implemented. Combat and
moving entities still need further verification.

## Disconnects during play

When an established session disconnects, the player returns to login and
must sign in again. A brief stall can leave the same session alive.
The [two-client interruption checks](item-lock-team.md#connection-loss-during-follow)
cover both outcomes against the supplied server.

Static evidence from Docker REA 7.2.0 on the frozen 5065 binaries follows.
The original client was not run live for this comparison.

- In `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`),
  the frame update calls the receive loop at `0x469967`. The loop at
  `0x4ba05d` handles a missing connection or a failed
  socket check at `0x4bbb06`. It sets state `0x44c`, loads resource 100116
  from `ini/StrRes.ini` at `0x4ba24f` (“Please login again”), and calls
  `0x4ba37e` to release the connection.
- The UI dispatcher at `0x46a49d` handles `0x44c` by showing an error and
  restoring state 1000. It shows the login window through `0x4322e6`
  or forwards the error to the existing frontend through `0x4320e6`.
  Login setup at `0x431aaf` supplies `CURSERVER`, `LOGINUSER` and saved
  account names from `ini/GameSetup.ini`. This path waits for user input.
- In `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`),
  the heartbeat logic at `0x41eb1c` can issue `STR_CONNECTION_OFF` for
  a failed tick check. The client handles the return to login.

In the Rust client, `Event::Failed` resets the world and session, then
`return_login` clears the password and selects the login page. The
[one-time admission retry](inspection-trade.md) applies before the initial
character arrives. It cannot rejoin a disconnected world session.

If the 64-event channel stays full for the worker's entire final retry
window, the worker may exit without delivering its reason. The app now
distinguishes a disconnected event receiver from a temporarily empty one.
It handles a queued failure first, otherwise a closed channel returns the
player to login. Polling stops immediately on session reset or load failure.
This protects the Rust worker boundary and requires no new server packet.

The [registration reply](protocol-packets.md#registration-replies-and-continuing-attributes)
on channel 2100 can reject a pending name while leaving the session usable.
The client now clears loading state and invalidates the form before setting
the reason. Calling `edited()` afterwards used to erase it in the same frame.
The [Phase 9 checks](remaining-phases.md#phase-9-recovery-checks) cover
rejection, dismissal and a successful retry against the supplied server.

## Run the client

```powershell
./scripts/windows/run.ps1
./scripts/windows/run.ps1 -Offline
./scripts/windows/run.ps1 -Offline -Scene
```

```sh
bash scripts/linux/run.sh
bash scripts/linux/run.sh --offline
bash scripts/linux/run.sh --offline --scene
```

Raw executable arguments include `--assets assets/5065`. No mode flag means
online; `--online` is also accepted explicitly. `--scene` and frontend
export/benchmark options require `--offline`. Headless asset checks open no sockets.

Online loads the repository's **server/Server.dat**, located next to the imported
assets tree; offline uses the frozen assets/5065/Server.dat. Override with
`-ServerCatalog <repo-file>` / `--server-catalog <file>`. Groups, display names,
wire realm names and endpoints remain data-driven. Authentication uses ServerNameN.

The local catalog targets account 127.0.0.1:9958 and explicitly sets
GameIp1=127.0.0.1 / GamePort1=5816. Both optional override fields must appear
together. Original catalogs omit them and follow the returned address on native
port 5816; the account reply's trailing port is not silently used. Legacy mode
uses numeric IP endpoints, while `--modern` also accepts DNS hostnames (such as
`auth.felixco.com` / `server.felixco.com`) for TLS 1.3 SNI verification.

`--modern` uses TLS 1.3 (`rustls` + `rustls-graviola`, 0-RTT disabled, verified
server identity via `--tls-ca <ca.pem>` or `webpki-roots`), plain length-framed
packets without legacy `AccountCipher`/RC5/DH/Blowfish/footers, strict UTF-8
across all wire text packets, and full Unicode/emoji UI. Adding `--websocket`
(which requires `--modern`) upgrades both account and game TLS 1.3 connections
to RFC 6455 binary WebSocket (`wss://`, with optional endpoint paths such as
`felixco.com/auth`), while omitting `--websocket` uses direct raw TLS 1.3.
Without `--modern`, the default legacy profile preserves the unchanged 5065
protocol and GBK encoding.

The game has no original-client loopback/self-IP rejection. It accepts
127.0.0.1, LAN addresses and other configured IPs; the verified Docker test used
127.0.0.1. Only the separate hardcoded-admin lab probe restricts its destination
to host loopback. Docker forwarding and the original Flash client's address
checks are separate from the rewritten client's endpoint handling.

`sandbox-net` embeds the verified standard Blowfish initial P/S constants and
does not require `Conquer.exe` at runtime in either online or offline mode; it
accepts the two verified 512-bit DH groups and generator 5. The six admission
bytes use the native helper's empty, zero-initialized value; other
producers/policies for that field remain separate research work.

## Isolated Docker server

These commands create fresh named copies from the repo baseline. Existing names
are refused rather than replaced. They do not redeploy the working VM.

```powershell
./scripts/windows/interactive-server.ps1 -Action Start -ContainerName preservation-co-online -LabPath private-validation/server-lab/online-client
# Wait for the backend log to report ready, then:
./scripts/windows/private-port-bridge.ps1 -Action Start -BackendContainerName preservation-co-online -ContainerName preservation-co-online-bridge -LabPath private-validation/server-lab/online-client -AccountPort 9958 -GamePort 5816 -NoCapture
```

```sh
bash scripts/linux/interactive-server.sh start --name preservation-co-online --lab private-validation/server-lab/online-client
# Wait for readiness, then:
bash scripts/linux/private-port-bridge.sh start --backend preservation-co-online --name preservation-co-online-bridge --lab private-validation/server-lab/online-client --account-port 9958 --game-port 5816 --no-capture
```

Docker Desktop suppresses effective publishing on this internal network;
requested HostConfig bindings alone do not prove host access. The fixed-target
Rust proxy verifies actual loopback bindings, disables IP forwarding and connects
only the native account/game ports. The server retains its sole internal network
without a default route. Normal online setup disables wire capture.
Capture is enabled only by the literal value `LAB_CAPTURE_GAME=1`; `0` or an
absent flag disables it. Explicit debug captures use per-run filenames so a
proxy restart cannot overwrite or collide with previous evidence.

Stop/resume existing copies without deleting their state:

```sh
docker stop preservation-co-online-bridge preservation-co-online
docker start preservation-co-online
docker start preservation-co-online-bridge
```

Check readiness and that the bridge's destination still matches the backend IP.
The research proxy currently expires after four hours; restart the existing
proxy container to resume host access. That expiry is not an address restriction
or an automatic offline fallback in the client.
Preserve and inspect existing containers if their baseline, address or labels
differ. Fresh preparation and existing player progress are separate operations.

## Verification

```powershell
./scripts/windows/network.ps1 -OutputPath private-validation/protocol/socket-smoke.json
./scripts/windows/network.ps1 -Action Probe -OutputPath private-validation/protocol/native-admission.json
```

```sh
bash scripts/linux/network.sh smoke private-validation/protocol/socket-smoke.json
bash scripts/linux/network.sh probe private-validation/protocol/native-admission.json
```

Use new report paths. Smoke opens temporary loopback fixtures for success,
rejection, partial account input, bad game footer and cancellation. It checks
directional state, account acknowledgement, the complete ordered initialization
exchange, fragmented reads, coalesced frames and socket
cleanup. Probe is an explicit private admin/admin experiment restricted to host
loopback; credentials are not command-line arguments. Linux runs that probe as a
native tool so loopback reaches host-published ports.

Synthetic reports retain nativeServerVerified=false. Real probes can set
nativeAdmissionObserved=true and nativeWorldEntryObserved=true while
onlineWorldPlayable remains false. Neither
certifies portals, reconnect state, combat or modern production security.

For an explicit headless asset replay, first create a new native probe report
with raw character/item fields, then run:

```powershell
./scripts/windows/run.ps1 -CheckOnlineWorld private-validation/protocol/native-equipment.json
```

```sh
bash scripts/linux/run.sh --check-online-world private-validation/protocol/native-equipment.json
```

The check calls the same online world/appearance loader, validates weapon slots
and attachment hands, rejects offline guild/health leakage, and loads/animates
NPCs when the private report includes their raw packets. It opens no
sockets, audio devices or GUI. Passing a recorded snapshot does not prove a
live interactive scene. Reports contain private character/inventory data and
stay excluded from source packages. The native probe tool accepts an optional
final observation duration of 0–30 seconds; this is a transport liveness check,
not an ongoing gameplay test.

For a reversible native movement check, first verify a walkable **adjacent**
target using a recorded snapshot with `-CheckOnlineWorld` / `--check-online-world`.
Ensure the admin character is not being used by another client. Then use a new
private report path (example target 445,453 assumes the recorded start 444,453):

```powershell
./scripts/windows/network.ps1 -Action Movement -TargetX 445 -TargetY 453 -OutputPath private-validation/protocol/native-movement.json
```

```sh
bash scripts/linux/network.sh movement private-validation/protocol/native-movement.json 445 453
```

This explicit loopback-only admin fixture probe walks out, runs back, jumps out
and jumps back, verifying positions by fresh logins and comparing item signatures.
It restores and verifies the starting tile, never imports SQL or resets player
stats/inventory. Completed checks record restoration and attempt a bounded return
after a failed stage when still on the same map. Early connection/setup failures
can return before writing a receipt. These actions must not be part of ordinary startup.

## NPC conversations and portals

Click a rendered nearby static NPC to send native type 2031. Type 2032 text,
choices, input and portrait records accumulate until finish action 100 publishes
a complete page. The nonmodal in-game panel uses the original `DialogTask.dds` painted
bounds and `NpcFace.Ani` portraits; `~` becomes a space. Click an offered choice,
use Enter for a text input, use local pages for longer choice lists, and close with
Escape or the native X. All outcomes, charges and destinations remain server-owned.
The panel is horizontally centered at the top and only captures pointer input within its bounds. Movement, minimap clicks and zoom work outside it; clicking an input row focuses typing, clicking outside releases it. Escape closes the NPC panel before opening the world exit panel. Press/release must hit
the same choice; stale or unoffered choice IDs are rejected.

December 18 owner clarification for the existing 2031/2032 flow
([packet evidence](protocol-packets.md#native-npc-conversations-2031--2032-and-portal-requests),
[server dispatch](dec16-combat-crafting-quests.md)). Contact alone creates
no panel or hit area. Only a finished page with text, choices or input opens
the panel. A portrait alone or an empty finish stays hidden. Unanswered
initial contacts expire silently on the worker after eight seconds, or
three seconds for a gate with no fragments. This local cleanup sends no
reply. Any server-supplied NPC ID follows the existing system chat path
independently of the page. The client neither infers privileges
from the character name nor generates an ID or timeout message.

Shop/warehouse/trade and other special windows are still separate work.

The network worker checks portals between completed movement steps, independently
of redraws and before advancing the next route cell. Detection uses the current
cell and eight neighboring cells from the
loaded DMap. Native general action 85 contains the **entrance cell coordinates**
in packed data and the actor's current coordinates in x/y; it never supplies a
destination map ID or DMap portal index. The request pauses new movement for up
to eight seconds. Walk away and re-enter to retry an unanswered entrance.
An arrival latch prevents immediately bouncing through an entrance at the spawn.

Server action 86 (or post-entry 74) clears old NPCs, conversation, commands and
movement, increments the movement epoch and starts background destination loading.
Only server coordinates are used. Input resumes when destination assets are ready;
unsupported maps fail explicitly to login. The renderer still supports flat PUL
maps, so this does not add layered PUX rendering. There is no invented 114/146
map-ready acknowledgement: native 114 clears an interaction context.

The synthetic Windows socket check now exercises fragmented/coalesced dialog
pages, input replies, duplicate/unoffered choices, cancellation, entrance 85,
transfer 86, retained equipment and clearing old NPC/movement state. This does
**not** establish native portal traversal. The native Windows Conductress probe
received her text, portrait and seven choices and cancelled without selecting
a gameplay choice; the character stayed at (444,453). No SQL/player reset was used.
The later [live team check](item-lock-team.md#five-player-formation-recruitment-and-portal-checks)
verified ordinary portal travel from 1002 to 1004 and back. On the
[second route](item-lock-team.md#recruitment-order-and-a-second-portal-route)
between 1002 and 1006, Follow cleared when the captain left view.
The member crossed separately in both directions. [Team Follow](item-lock-team.md#follow-at-the-portal-entrance)
now stops before the first route cell in a portal's nine-cell trigger area.
The member must move through manually. Both players retain their team.
Interactive dialog appearance and input remain separate checks.
The headless panel export was inspected for painted bounds and text confinement;
it is a design check, not an original/rewrite parity comparison.

Explicit private dialog protocol probes (ensure the admin account is free):

```powershell
./scripts/windows/network.ps1 -Action Dialog -NpcId 10080 -OutputPath private-validation/protocol/native-dialog.json
./scripts/windows/run.ps1 -ExportNpcDialog private-validation/protocol/npc-dialog.png
```

```sh
bash scripts/linux/network.sh dialog private-validation/protocol/native-dialog.json 10080
bash scripts/linux/run.sh --export-npc-dialog private-validation/protocol/npc-dialog.png
```

The probe only opens/cancels; it selects no reward, spending or travel option.
The PNG command opens no sockets, audio or GUI and requires a new output file. Its image is rendered at 2x resolution for clearer 14px in-game text. Description words wrap together, and choices form a separate column below the text and portrait.

December 2 interaction checks: all 163 workspace tests, formatting, Clippy with
warnings denied, Windows MSVC checks and Windows GNU/Linux executable builds pass.
Five socket scenarios pass on Windows and in the Linux build container, with
NPC pages/input/cancellation and portal/map-transfer checks in the success case.
Conductress open/cancel also passes against the native private server from both
Windows and the Linux container sharing the existing bridge network namespace.
These are headless transport checks; no native portal traversal or live dialog
visual parity is claimed. Both platform entry scripts were syntax-checked.

The Windows game executable now declares the GUI subsystem for both debug and
release builds, so launching it directly does not create a console window.
CLI tools retain their console subsystem. Headless game commands still return
exit status and can write to explicitly redirected output/error files.

NPC panel correction: the panel now sits 12 reference pixels below the viewport
top, uses 2x-rasterized 14px word-wrapped text, and places the choices below both
description and portrait. The panel captures pointer input only within its bounds;
world movement/minimap/zoom continue outside it, and only focused NPC text input
captures typing. The socket success case now sends and verifies a walk while an
NPC page is still open, before selecting a choice. All 164 workspace tests,
Clippy, Windows checks and Windows/Linux builds pass. The actual Windows PE
subsystem was read back as GUI (2); the launcher explicitly waits for GUI exit.
The new portrait/text/choice export was inspected; live visual parity remains a
separate comparison.

## Live loading and movement follow-up

The December 2 205008 owner recording shows a nearly complete bar waiting for
world assets. Account/world-entry phases now cover the first 45% only. The
background job reports map, character and initial-view texture preparation (including all animation frames within the conservative renderer visibility bounds); a bounded
four-image channel streams decoded textures to the UI. Each event-loop pass
uploads at most two textures, yielding after four milliseconds. World entry waits
for both worker completion and the closed/drained texture channel. Cancellation
closes that receiver, so a blocked old worker cannot publish into a later session.
The screen shows the original bar, pulsing tip and transparent Loading lettering.
Stage and count details stay internal. The dots loop independently of progress
at the authored 30 Hz, with ten frames per dot state, and
there is no added preview timer or fabricated online success. Existing skipped
map/non-image resources remain skipped and are cached as unavailable. Required
character assets still fail explicitly. Headless `--check-online-world` now runs
the same bounded preparation stream without GPU/audio/sockets before its asset
and appearance checks.

The 205800 native NPC recording is the color reference: description text is
yellow, ordinary choices are white and only the hovered choice is red. Hover is
recomputed after scrolling/page arrival and does not turn every exit link red
when the footer is hovered. The panel remains nonmodal.

Movement presentation no longer inserts an idle action while waiting a few
milliseconds for the worker's next step. The worker explicitly clears the step
when a route stops. Completed finite motion/attachment clips hold their last
frame; subtracting f32::EPSILON from a frame count could round back to that count,
which C3 then wrapped to zero. Idle animations and independent Super effect loops
remain elapsed-time animations. The recording evidence and these regression
checks do not establish complete original movement parity.

The final recorded Twin City initial-view check prepared 71 texture records
(18.2 MiB decoded) in 10.81 seconds on the Windows debug build, compared with
1,406 records / 318.0 MiB / 19.13 seconds for the full-map trial. Startup now
prepares the initial viewport using the same conservative visibility bounds as
the renderer, rather than decoding the whole map. These are CPU preparation
measurements; they are not live GPU frame-time or native-client parity claims.
All 168 workspace tests, formatting, Clippy, Windows checks and Windows/Linux
builds pass. Windows socket checks pass with the new step-clearing behavior.
The exported dialog was inspected for yellow description and white choices;
red hover behavior has a regression case and uses the shared pointer transform.

Linux-container regression checks also pass: five encrypted socket scenarios and
the recorded initial-view preparation (71 records, 18.2 MiB, 18.54 seconds in that
debug/container environment). Timing is environment-dependent and excludes GPU
uploads. Interactive loading smoothness and motion still require owner testing.

Loading-lettering follow-up: all 169 workspace tests, Clippy, Windows checks and
Windows/Linux builds pass. The headless preview now exports four online loading
frames with progress held at 75%; consecutive images must differ. Pixel checks
originally found zero changes across the stationary bar and changes in each
lettering crop. The December 14 correction restores the seven-frame light
at the end of the fill even while progress is stationary. See
[the frontend notes](frontend-preview.md) for the role.dat layers and timing.

## Progress and scene stutter follow-up

The visible bar now eases toward actual progress with an 80ms response time;
it never advances beyond completed work. Its presented completion now also gates
the final world handoff described below. It resets
on a new loading stage. The original dot animation remains independent, with
no status details drawn. Loading PNGs are decoded on a background prefetch job
rather than first decoding each visited progress frame while drawing the bar.

Online movement retains the preceding committed step and presents motion with
a 20ms buffer. Small socket-polling delays preserve the prior step deadline
(instead of adding a pause to every cell); larger delays reset the schedule,
with one emitted step per poll and no catch-up burst. Corrections/map changes
clear the history and apply immediately. Tests cover continuous position through
207/416ms polling at 200ms clip durations, stopping and authoritative corrections.
Authored walk/run/jump durations and protocol authority are unchanged.

Once the online world is prepared, the asset reader moves to a bounded scene
texture worker: 64 queued requests, four decoded results, duplicate suppression
and nonblocking requests. The renderer uploads at most two results per draw,
yielding after two milliseconds, and prefetches nearby sprite frames. New scene
images are no longer decoded synchronously on the render thread as the camera
moves. Initial required character/viewport textures still gate entry; offline
preview loading retains its separate behavior. There may still be short upload
costs or missing art while a new texture is pending; complete frame-time parity
is not established by these checks.

The encrypted loopback fixture now measures steady 200ms steps without incoming
server traffic. Windows received intervals of 205/205/201ms; Linux received
199/192/196ms. These are socket cadence checks, not GPU or native-server visual
measurements. All 173 workspace tests, formatting, Clippy and Windows checks
pass; both clients build. Live movement/loading smoothness still needs testing.

The final Windows headless check prepared the recorded initial view and
successfully decoded an actual scene texture on the background worker using
the transferred asset reader. The original loading-screen export (including
stationary-bar dot animation) still passes. These checks do not measure live GPU
frame-time distribution; the owner should retest the reported stutter.

## Completed-bar and world handoff

CPU asset completion no longer switches directly to the world page. Preparation
includes decoded movement audio and minimap images. NPC models start preparing
during loading. The renderer warms the actual world geometry, labels, minimap,
six action families and rendering pipelines into an offscreen target. Entry
waits for known NPC models (or explicit unsupported results), an idle texture
queue, and completion of the GPU submission. Newly arriving NPCs or textures
invalidate that gate. The eased bar then reaches 100%; a successful presentation
of that full frame must occur before world input is enabled. Cancellation and
resize invalidate the pending handoff. Offline preview timing remains separate.

System fonts are shared across frontend, dialog and world labels. Previously a
new NPC name could enumerate all installed fonts synchronously in a world draw.
The native trace caught a two-second actor/label preparation draw during loading;
repeated font scanning is now removed. Slow scene draws above 50ms are logged
internally with component timings, never displayed on the loading page.

The optional native startup check requires the existing isolated Docker lab and
its loopback bridge (9958/5816), with the admin/Test[PM] account free:

```powershell
./scripts/windows/run.ps1 -ServerCatalog server/Server.dat -CheckOnlineWarmup private-validation/protocol/new-warmup.json
```

```sh
bash scripts/linux/run.sh --server-catalog server/Server.dat --check-online-warmup private-validation/protocol/new-warmup.json
```

Create the private report directory first and choose a new filename each time.
This explicit check logs in the fixed private fixture, opens a real GPU window,
records readiness and five seconds of idle CPU draw/frame interval timings, and
exits. An empty route checks that input is accepted without moving the character;
no inventory grants, SQL changes or movement are performed. It is separate from
headless snapshot checks and does not verify walking/jumping smoothness or impose
a hardware-independent performance threshold. Linux GUI execution still requires
native desktop validation.

The final December 2 Windows debug run (`world-handoff-native-04.json`, private)
confirmed all readiness gates, full-bar presentation and immediate input
acceptance. Offscreen warm-up took 2.11 seconds after CPU preparation; the next
five seconds recorded 719 frames, 7.14ms p95 CPU draw, 19.76ms maximum CPU draw
and 19.99ms maximum frame interval. No post-entry draw exceeded the 50ms log
threshold. This was an idle native-server/GPU startup check, not a movement test.
All 175 workspace tests, formatting, Clippy and Windows checks pass; Windows and
Linux executables build. PowerShell parsing, Bash syntax and the 256-file public
source package also pass. A focus-lost check trial was stopped and superseded by
the final report; ordinary unfocused gameplay still suspends rendering.

## December 3 creation, character updates and native HUD

Online NEW_ROLE opens the shared native creation pages. Registration validates
name/body/profession, shows server rejection without losing the selection, and
on success performs a fresh account/game admission. Credentials remain transient;
existing characters never receive an automatic registration request. Cancellation
returns to login. This fresh-admission strategy is not evidence of an identical
socket sequence in the original executable.

A fresh disposable Docker fixture created RustAuditArcher (body 2002, profession
40, level 1), received registration acceptance, and completed native world entry.
A separate authenticated snapshot probe also passed. The main server, Test[PM],
its inventory and the repository SQL baseline were not changed. The encrypted
synthetic fixture separately covers name rejection, retry and fresh admission.

Local 1017 attributes and 1008 item additions/updates now feed a bounded,
coalesced snapshot. Body/hair/equipment changes prepare on a worker without map
reload. Unknown values/padding are retained; complete item-action/removal and
status-icon handling remain pending. See [world UI](world-ui.md) for status,
settings and HUD support and [content coverage](content-coverage.md) for gaps.
The live portal checks cover all five entrances in the Twin City DMap,
including [three additional round trips](item-lock-team.md#additional-twin-city-round-trips).
Full interactive parity remains unverified.

The December 3 native Windows GPU check also received live attributes and exported
HUD/status/settings art for inspection against the owner recording. GUI.ini's
commented section headers are now parsed correctly. The final measured startup
check presented the full bar, accepted input immediately, and recorded 721/722
idle frames over five seconds (maximum interval 11.60/13.28ms across two checks).
These are idle debug runs, not movement, full UI or hardware parity results.
Fresh-Archer snapshot replay separately prepared map 1010 and 16 textures without
sockets/audio/GUI. The frozen 7,780-file reference manifest remains unchanged.

### HUD and direct-transfer correction

The December 5 follow-up checked the frozen Conquer.exe and MsgServer.exe with
REA 7.0.0. Client action receiver 0x4c06dd's subtype-86 branch loads the map
before applying coordinates/facing; the worker can publish that new location
before the UI consumes its queued World event. Redraw defers old-map movement
in that interval instead of validating destination coordinates against the old
map and returning to login. Player presentation also guards map identity;
invalid coordinates on the installed map still fail. A regression covers both.
The native server action dispatcher 0x45d64a retains its subtype-85 checks and
server-owned routing; no destination, extra map-ready packet or SQL change was added.

Transfers retain the prepared character/audio only when its applied server
appearance revision remains current, and skip decoding/uploading texture paths
already resident on the GPU. Unchanged character actions need one destination
offscreen pass and GPU completion, rather than warming every action again.
Initial entry still warms every action and presents its full loading bar.
ANI catalogs and fixed scenes now have bounded per-load caches, avoiding repeated
parsing for thousands of map objects. Handoff logs include CPU preparation time,
which earlier GPU-only timings omitted.

The saved Test[PM] snapshot's CPU-only Windows replay measured 13.87s initial /
11.284s resident preparation before the ANI cache, versus 2.05s / 0.779s after it.
These are debug asset replays, not live portal latency or a one-second guarantee.
`--check-online-world` exercises initial preparation and a resident replay without
sockets/audio/GPU; it verifies no repeated successful texture decode or character/audio load.

Native portal loader 0x48cc76 reads 12-byte DMap portal records, projects each
coordinate and calls 0x486cf5 with `Exit`, persistent lifetime -1. The new
world-effect renderer uses its C3 model 10 (`c3/effect/exit.C3`), texture 1
(`c3/effect/exit.dds`), native alpha blend and 33ms motion frames. It shares scene
projection, zoom and painter ordering and prepares textures through the bounded
worker. The six exported frames show the cyan swirl from the owner's recording.
`wave` and `flying` instead decode to a fountain and petals; neither is substituted
for a portal. This supports DMap portal markers only: general map effects,
transformed effects and trap packets remain separate work. Exact native effect
delay/loop-gap/offset parity and interactive placement still need comparison.
The supplied street.DMap (Market 1036) has no portal records; no exit is invented
there. The owner's recording demonstrates the Twin City doorway and checkered
destination, rather than proving a Market portal definition.

Evidence and exports are private under `private-validation/rea-ui-state/` and
`private-validation/ui-review/portal-transfer-03/`. The frozen 7,780-file corpus
was verified unchanged. No owner login, player-state mutation or English-dialog
desktop test was performed. The reported live NPC trip and timing require an
interactive retry; static analysis and replay do not establish that round trip.

Following the owner's December 5 014523 recording and still, in-world map changes
now show a black frame with centered white italic
"Connecting to the server... Please wait..." during destination CPU/GPU preparation,
then switch to the ready world. At least one transfer frame must actually present;
there is no fixed delay or loading bar. This supersedes retaining the previous
map throughout the transfer. They never enter the login loading page. Initial login
retains its full-bar/GPU gate. Input stays paused during destination preparation.
The handoff regression test covers the different gates; live native portal travel
still needs an interactive comparison.

The restored HUD now follows the original draw order and atlas rectangles; see
[world UI](world-ui.md). Its glossy frame is layered above the gauges, and a
gourd contributes to HP/MP capacities while remaining excluded from battle power.
The earlier 7585/0 calculation was caused by that omitted equipment slot; it did
not establish a problem with stored player values. Top-only centered end caps
replace the old bottom-corner mask. Native nobility reception and the original
battle-power components now supply the status badge instead of an empty circle.

## Action panel and F1–F10

The Action footer control opens the native ten-action panel. Actions and usable
inventory items can be dragged onto F1–F10, then activated with that key or a
right-click. Ctrl+F1 through Ctrl+F10 activate occupied slots only.
Social actions use the movement worker and native
1010/81, finish an already sent step, and clear future movement. The ten native
server echoes passed on the separate RustAuditArcher fixture without movement or
item changes. Consumables retain the existing server-authoritative item-use path.
See [actions and shortcuts](actions-hotbar.md) for cache behavior, original-client
button findings and verification limits. Shortcut cells keep the normal cursor;
only the action-panel buttons use the pointing hand.

NPC dialog presentation update: choices now use two columns and at most six rows,
with content-sized height and local paging for excess server links. This supersedes
the earlier wheel-scroll instructions above. There is no Close [Esc] footer;
Escape/native X and a no-options See you later fallback cancel the dialog. Hover
and picking use the same dynamic placement; the panel takes input priority over
other overlapping world panels. The CP Mall uses native shop ID 2888 and 1009 buy
requests without requiring a nearby NPC; a live purchase remains unverified.

Item transactions now use the bounded worker command queue without the former
shared 500ms UI rejection timer. CP purchases carry one bounded quantity at 1009
wire20 after the original quantity and total-cost confirmation pages. Right-click
bag use/equip remains use/equip while a shop is open; selling is an explicit drag
into a silver shop. See world-ui.md for native evidence and remaining live checks.

Live lab `1033` server clock: the local `preservation-co-online-bridge` container
now runs with `LAB_SERVER_CLOCK=1` (`lab-port-bridge 172.21.0.2`), injecting native
`1033` UTC calendar packets during login (`lab-login-probe test1` observed
`Compatibility server UTC calendar received: 12/12/2026 Saturday 20:05`). On the
client side, `sandbox-net::session` evicts remote actors, NPCs, and ground items
whenever Chebyshev distance to the hero reaches `OUT_OF_RANGE_DISTANCE = 19`
(`Conquer.exe 0x482396` / `0x488258` / `0x4c9ac5`), while `sandbox-net::actors`
preserves initial `fade_started` across repeated fade flags until revive.

Native `MsgTick` (`1012`) heartbeat (`Conquer.exe 0x4ea274`, `MsgServer.exe 0x41eb1c`):
`MsgServer.exe` disconnects non-PM characters (`STR_CONNECTION_OFF`) if no `1012`
reply arrives within `25,000 ms`, or if the client tick is `0`, regresses, or
exceeds server elapsed time. `sandbox-net::telemetry::tick_reply` and
`sandbox-net::session` now respond to incoming `1012` packets with the native
32-byte reply carrying `identity ^ client_ms` (`client_ms >= 1`, monotonic real-time
elapsed ms), 16 random bytes, and the native GBK name checksum (`0x9d4b_5703` if
`< 4` bytes, else `(name[0] ^ 0x23) | ((name[1] ^ 0x98) << 8)`).

## NPC Profiles, Headgear Visibility, Map Layers, Audio & Weather (December 13)

REA 7.1.0 on frozen `GameData.dll` (`f9201b407c2b278b4210d2323418e00be058df9ad0f524424814bdccfb09d4d2`), `RoleView.dll` (`bc675ae6f15b2723063a15f8c924e806a7426211081c11094516f5942cec3fc9`), and `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`):

- **NPC `FixDir`, `Effect`, and `ASB`/`ADB` (`GameData.dll 0x100036a6`, `npc.rs`, `renderer/entities.rs`)**: Removed early rejections for `FixDir != 0`, `Effect != "none"`, and non-`(5, 6)` `ASB`/`ADB` blends. NPCs now apply `Blend::from_d3d(asb, adb)` (`depth_write = (asb == 5 && adb == 6)`), fixed facing `0` when `FixDir != 0`, and optional looping `3DEffect.ini` attachments in the NPC's `depth_group` (warning and skipping missing effect entries without failing the NPC).
- **Headgear & Garment Visibility (`RoleView.dll 0x10001c76` `SetArmet` & `0x100029ab` `Draw`, `character.rs`)**: Replaced the provisional `117/118` rule with `resolve_head_key`: armor/garment `(kind / 1000) % 1000 == 137 && (20..=90).contains(&(kind % 100))` or `(kind / 10_000) % 100 == 18` suppresses both armet and hair; garment `(kind / 10_000) % 100 == 19` forces hair; armet families `117/118/177/178/141/142` and `112x8x` fall back to hair.
- **PUX Multi-Layer Ground, Parallax, DMap Effects & Audio (`map.rs`, `world_effects.rs`, `world_audio.rs`, `audio.rs`, `renderer/frame.rs`, `renderer/overlays.rs`)**: Removed the flat-PUL restriction so PUX `cell_layers`/`texture_groups` and `DMap.additional_puzzle_layers` (`ParallaxLayer`, `parallax_origin`) render; `world_effects::load` loads `DMap.effect_objects` and `DMap.transformed_effect_objects` (skipping missing `3DEffect.ini` names); `WorldAudio::update_ambient` plays `DMap.sound_objects` with `ambient_gain` proximity & `interval_ms` scheduling on a background decode worker; `MovementAudio::combat` plays remote actor attack/death SFX with 19-cell `remote_gain` attenuation (capped at 4/frame); `1016` (`CMsgWeather`) drives `Renderer::draw_weather`.

Automated tests verify `resolve_head_key`, `npc::Model` loading with `FixDir`/`Effect`/`ASB`/`ADB`, `parallax_origin`, `ambient_gain`, `remote_gain`, and `1016` weather decoding/clearing; live interactive visual/audio parity checks remain pending.

## Bridge `.msk` Textures & Lab Localization/Rates (December 13 Follow-Up)

- **`.msk` Map Object Textures (`assets.rs`, `MapScene.ani`)**: `Assets::image` resolves `.msk` paths (such as `data/map/mapobj/plain/plain/bridge05.msk`..`bridge07.msk` for Twin City bridges) via their sibling `.dds` / `.tga` / `.jpg` / `.bmp` texture in `data.wdf` (`msk_map_object_textures_resolve_sibling_dds`).
- **Playtest Lab Rates & English City/Conductress Dialogs**: In the live `preservation-co-online` lab (`private-validation/server-lab/online-client-8a0e9ca21d55`), `cq_disdain` (`exp_factor`/`xp_exp_factor`) and `cq_magictype.need_exp` were scaled 10x further, `weapon-exp-10x.enabled` was set to `1000`, Conductress dialogs (`11361`/`11360`/`11362..11369`/`11366`/`11411..11462`/`16000`) and 185 `cq_action` rows were updated to canonical English city names (`Phoenix Castle`, `Ape City`, `Desert City`, `Bird Island`, `Mining Cave`, `Market`, `Twin City`), and `tools/localization/english-overrides.json` was updated to match.

## December 14 Transfer Speed & Guild/Twin City Server Text

- **Same-Map Relocation & Faster Cross-Map Transfers (`app/network.rs`, `online_world.rs`)**: `Event::World` relocates in-place without reloading when `self.map.id == world.location.map` (instant same-map Revive). Cross-map transfers use `sync_channel(64)`, a `64`-texture / `24 ms` per-frame drain budget (`16` / `8 ms` on initial login), a `1024.0` non-ground sprite preload margin (leaving far offscreen sprites to background streaming), and skip remote NPC model blocking and the `33 ms` draw throttle in `update_world_handoff` when `!gate.requires_loading_frame && gate.animations_warmed`.
- **Guild & Twin City `cq_action` Cleanup (`preservation-co-online`)**: Backed up live MySQL to `cq-before-guild-text-fix.sql`, updated 184 `cq_action` rows replacing `Twin Dragon`/`Twin Dragons`/`Twin Long City` with `Twin City` and standalone `gang`/`gangs` with `guild`/`guilds` (preserving `GangStation*`, `Gangnam~Region`, and `gangwoods`), and added `"帮派": "guild"` to `tools/localization/english-overrides.json`.
- **Desert City Conductress & Monster-Kill CP Rewards (`preservation-co-online`)**: Backed up live MySQL to `cq-before-desert-npc-and-cp-rewards.sql` (leaving `server/baseline/cq.sql` untouched). Renamed `cq_action 11413` (`Bird~Island. 10363`, which teleports to Mystic Castle entrance `1000 85 323`) to `Mystic~Castle. 10363` and replaced `"London"` in `11434`/`1212777` with `Mystic Castle`. Verified in `MsgServer.exe 0x4466ab`/`0x448729` (`type = 1001`, `e_money += N`) that `cq_monstertype.action` awards CPs (`attrib 30`) directly to the killer on death and chains via `id_next`; added `cq_action` rows `1950000000 + id` awarding `25..=100` CPs scaled by monster level (`1..=130`) across all 432 `attack_user = 3` monsters while preserving their prior `id_next` actions.

## December 26 Job Center GreatMerchant

The supplied server baseline has six static NPCs on 1004 and no 4999.
The playtest shop below uses lookface 1390, which the original client
labels GreatMerchant via Npc.ini NpcType139. Its type 1 opened the shop
interface directly. The custom [dialogue migration](../tools/server-lab/great-merchant.sql)
keeps the same appearance, tile (52,50), eight items and live CP prices.
It sets type 2, sort 0 and task 9599001. The original catalog remains
available for older type 1 servers.

The two pages use native 2031 contact and 2032 choices. See the
[client option mapping](protocol-packets.md#alternate-npc-choices-december-18)
and [server dispatch](dec16-combat-crafting-quests.md#npc-exchanges).
Like the supplied 9600023 / 9600190 merchant path, each confirmed order
checks one free slot (508), checks and debits CPs (1001) and grants one
item (501). A failed grant branches to a refund. These are sequential
server actions, not an atomic transaction.

Apply once after provisioning the playtest shop, with players logged out.
Back up NPC 4999 and confirm the reserved action and task range is free.
Restart MsgServer and NpcServer to load the scripts. Do not rerun the
old shop setup over the dialogue. The isolated server test used the same
scripts beside a fresh character on 1010 and verified page navigation,
DragonBall confirmation, Back and rejection of a Meteor with zero CPs.

## December 14 Bridge Depth Sorting, Mall Garments & Job Center PromoMerchant

- **Bridge `C2DMapTerrainObjPart` Child Sorting (`Conquer.exe 0x48b224` / `0x4908a3` / `0x49070d`, `map.rs`, `renderer/mod.rs`, `renderer/frame.rs`)**: `MapScenePart` sprites are marked `scene_part: true` (distinct from cover `TerrainObject`s `scene_part: false`). In `order_world_objects`, actors, NPCs, floor items, and effects whose rounded tile satisfies `InMyBase` (`0x4908a3`: `x > tx - bw && x <= tx && y > ty - bh && y <= ty`) are attached into that `scene_part`'s `children` list (`0x49070d`) and rendered immediately after the bridge deck sprite so players never clip through bridges (`scene_part_bridge_renders_before_actors_in_its_footprint`).
- **Shopping Mall Garments & Job Center `PromoMerchant` (`tools/server-lab/playtest-shops.sql`, `item_catalog.rs`)**: Added the 35 missing Shopping Mall (`ownerid = 2888`) garments from `Shop.dat` into `cq_goods`, added `PromoMerchant` (`id = 4999`, map `1004` at `(52, 50)`, `idxserver = -1`, `type = 1`, `sort = 1`) selling all 8 class promotion items (`1072031` @ `250`, `1072050` @ `300`, `1080001` @ `600`, `1088001` @ `13`, `721080` @ `1500`, `1088000` @ `215`, `721258` @ `135`, `721259` @ `150` CPs) with matching supplemental client catalog `4999`, renamed `35016` to `WuxingOven`, and updated WuxingOven's `5059000..5060477` dialog tree to match `Redux 3.05` (`[35016] WuxingOven.cs`) / `FelixCo 5721` English wording while preserving Enchant, Compose (`+1..+9` & `+9..+12`), and Craft Items (`+1 Stone`).
