# Movement and sound

Online now supports local player walking/running and jumping through the native
game connection. The network worker owns real-time step scheduling; redraws only
sample its presentation. Left-click selects a path, holding/moving changes the
goal, `/` switches walk/run, Ctrl+left-click queues a jump and Space stops future
steps. After an attack, Space also requests a [stationary battle stop](actors-combat.md#stopping-an-adjacent-melee-attack-december-21).
The current step finishes because its packet is already sent. Focus loss
and exit dialogs also cancel planned movement. See [online scope and verification](online-client.md).

Online paths use the collision planner and authored foot durations,
with a 256-cell bound per queued plan. Path Finding chains plans for longer
routes. Jump validation/arc uses the existing limits below. Server
correction 108 snaps to the supplied coordinates, clears the old plan/progress,
invalidates stale input and sends acknowledgement 138. Own jump echoes confirm
the sent jump rather than playing it twice. Server map changes suspend input
until the destination is ready.
There is no silent fallback to offline movement after an error. Native position
round trips are verified; native speed calibration and interactive comparisons
remain separate.

### Live route corrections

The December 26 check used the supplied 5065 MsgServer.exe
(`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`).
Docker REA 7.2.0 identifies the walk handler at 0x41c359. After calculating
the next tile it checks the map via 0x42dad6, which requires a zero result
from the map's cell query. On refusal, 0x41c486 calls 0x425390. When
0x4269e3 permits a correction, 0x425390 builds action 108 via 0x45d589
with the player's current coordinates. The action dispatcher at 0x45d64a
handles 138 (0x8a) and compares the returned pair with those coordinates.
The [client receive path](protocol-packets.md) in Conquer.exe
(`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`)
uses 0x4c06dd and 0x4c060c. The correction uses x/y at wire 16/18.
The reply packs x/y at 12/14, zeroes 16/18 and retains local facing at 20.

The private Windows probe supplied an intentionally stale walking plan on
Birth Village map 1010. Each plan contained a blocked cell and one further
step. The ordinary planner would avoid the blocked cell. The worker sent
normal steps to an isolated server with unchanged collision data. The probe
logged the actual received correction and outbound acknowledgement fields
in `private-validation/server-lab/route26/b/log.txt`.

| Start | Rejected step | Corrected tile | Discarded next step | 138 packed data | Facing |
| --- | --- | --- | --- | ---: | ---: |
| (60,108) | (56,104) | (57,105) | (55,103) | 6881337 | 3 |
| (61,109) | (66,114) | (65,113) | (67,115) | 7405633 | 7 |

In both sessions the worker and displayed player agreed, both movement
epochs advanced from zero to one, and current step, previous step and goal
were empty. After the first correction a fresh ordinary route reached
(61,109). SQL and the next sign-in confirmed that position. After the
second correction the character signed out without further movement.
SQL and a third sign-in both showed (65,113) with no pending movement.

### Twin City warehouse route

The [Bird Island return](server-english.md) on map 1002 is (232,190).
The [Path Finding menu](world-ui.md#world-hud-controls-system-notices-chat-limiter-broadcasts-and-path-finding-december-12)
uses MapDestination.dat's Deposit/Withdraw entry for NPC 8. Its target
(409,353) is two tiles from the keeper at (409,351). Create warehouse pw
is a different entry for NPC 1061.

The 256-cell limit belongs to the Rust movement worker. The native client
uses [one 1005 packet per step](protocol-packets.md) at Conquer.exe
0x4dcad5 and 0x4a78af. Before the fix a redraw could observe no current
step while the next plan was still queued. It would then submit the
following section from the wrong starting cell. Validation rejected that
nonadjacent move and discarded the destination while the accepted section
kept running. Run67 reproduced that loss on the password route immediately
after step 256, with no correction.

The client now checks both the pending intent and worker movement under
the same locks before advancing. It reuses a saved section only at the
expected endpoint with the same movement epoch. A same-map correction or
early stop at a changed gate causes a fresh search from the current tile.
Space clears the destination as well as queued movement. The existing
1010/108 correction and 138 acknowledgement are unchanged.

Run69 used an isolated Windows Rust client and the supplied server with
original NPC positions. Starting the Deposit/Withdraw command directly
produced 558 run steps (256 + 256 + 46), crossing (488,154) at step 256.
The warehouse panel opened after the last step at about 114 seconds from
selection. The movement epoch stayed at zero. After disconnect, cq_user
recorded map 1002 at (409,353). This checks arrival and panel opening,
without making a deposit or withdrawal. The regression tests validate
the installed route and simulate repeated redraws before worker pickup.

### Jump destination and feedback

Docker REA 7.2.0 on the [frozen 5065 binaries](actors-combat.md#lifetimes-xp-countdown-and-status-page-corrections)
shows the Ctrl-click branch at Conquer.exe 0x46b88a passing the tile from
0x48208c to 0x4a64f3. Mode 1 of 0x481da6 compares squared distance against
the midpoint between successive squares. At the 16-tile boundary this accepts
272 and rejects 273 or more. A click 16 across and four up stays on the
clicked tile. Five up instead triggers StrRes.ini 100032 on channel 2005.
The planner and worker use the same integer check before sending 1010/133.
MsgServer.exe 0x45d64a case 0x85 independently checks timestamp and distance
below 19 before applying the server position.

The height check at `0x4a81bf` (`CHero::CheckJumpHeight`) checks `highest_alt - start_alt <= 200`
using `CHero::m_nMaxJumpHeight` (`+0x1df0`, initialized to `200` at `0x4a55d2` and `0x4a5dae`).
The rewrite uses this relative `200`-unit limit (`MAX_JUMP_HEIGHT`) rather than an absolute
elevation cap, so high-elevation stairs and platforms in maps like `AncientMaze` (`1001`,
`d_antre01.DMap`, `elev = 1520..1862`) remain jumpable while `220+` castle walls stay blocked,
returning `100022` on violation. An unsuitable landing now returns 100023 without moving
to a shorter destination. Online, 0x4c964c supplies the role at the clicked
tile and 0x4a64f3 allows the dead flag 0x20. Rust also recognizes a received
death motion before the status update. The check uses the latest visible
actor positions. Occupancy can change before the server receives a request.

In the world, scroll up to magnify the scene around the character and scroll
down to return to the original 100% view. Per `Conquer.exe` `0x479435`
(`CMyShellDlg::OnMouseWheel`) and `0x4823dc`, each wheel notch adds 12.5
percentage points (`32 / 256`), up to 200% (`512 / 256`); fractional touchpad
input is supported. Zoom never goes below 100%. The title displays the current percentage. The HUD, minimap, cursor
and dialogs keep their normal sizes. Walk/run and jump targets use the inverse
zoom transform; simulation speed and animation timing are unchanged. Wheel
zoom is inactive on frontend pages, while unfocused or while a modal is open.

### Screen Movement and wheel routing, December 18

Rechecked Conquer.exe and MsgServer.exe against the hashes in
[PK and chat](pk-chat.md). Docker REA 7.2.0 resolves the two calls to
Conquer 0x481933 at 0x469676 and 0x4c0cf8. The former is in the frame
routine 0x469599. It tests the high bit of GetKeyboardState byte 0x12
(VK_MENU, Alt) and the flag at 0x56c610. Both must be active for the third
argument to enable edge movement. The other call sets that argument to zero.
The [Check46 control](world-ui.md) posts 0x464 with selector 0x1e via
0x437cdc. The handler at 0x46ba10 stores the flag and calls 0x48192a
when disabled to zero both offsets. Releasing Alt alone holds the view.
This is local camera and window input. MsgServer receives no camera request.

The camera accumulates offsets at +0x58 and +0x5c. Within 120 pixels
of an edge, speed is six minus the integer distance divided by 20.
The bottom edge uses height minus 50 as its reference and truncates
division toward zero even below that line. The clamped range at default
scale is ±356 horizontally and −172 to +192 vertically, before ordinary
map bounds and camera shake. The limits use 0x55f440 (256) divided by
the scale from 0x4823c8. The initializer at 0x480868 writes 100 to +0x218
and passes 256 to 0x4823dc for +0x20c.

The rewrite keeps wheel magnification independent of this native scale.
It uses the same 38 Hz recording estimate as the chat notice pulse and
retains fractional displacement between draws. A redraw advances up to
100 ms and skips gaps over one second. These timing choices and the
guards for focus, pointer capture, modals and transfer are local policies.
Wheel events go to the NPC page or Help first. The minimap image blocks
wheel zoom but passes clicks and held movement through to the scene.
Its two buttons, other HUD controls and coordinates outside the window
still block movement picking.
Tests cover band boundaries, both limits, suspension and matching travel
at 30, 38, 60, 144 and 240 FPS. Exact native elapsed speed remains open.

The hidden offline Windows check in private-validation/pan-gpu-18
captured six GPU frames on map 1002 at 1366×768. A wheel notch over
the minimap body, its expand button or outside the viewport left zoom
at 100%. Over open ground it reached 110%. At (1,1) with Screen Movement
enabled, a 50 ms update without Alt left the camera centered. Holding
Alt produced a rounded offset of (−11,−11). Releasing Alt, losing focus
and regaining focus preserved the offset. Disabling Screen Movement
returned it to zero. This used programmatic events and the minimap
pass without a full HUD or server connection.

The skeleton uses the main client's left/right step actions: walk 110/111,
run 120/121 and jump 130. Each accepted tile step alternates feet. Motion
selection and Action.dat timing use the same paired-action fallback as the
main client. Movement progress drives each step or jump pose.

Each walking/running step now uses that foot action's authored clip duration.
Fixed simulation steps and interpolated rendering keep movement, held input
and action events independent of redraw frequency. Options sets the rendering cap
for comparison. See [the timing audit](movement-timing.md) for the evidence,
frame-stall/focus policy and remaining original-client calibration work.

ActionSound.ini selects sounds using the body, weapon family and action.
The equipped weapon tuple takes precedence over the authored 999 tuple.
Missing entries stay silent. Audio is decoded once through Rodio, the same
backend as the main client. Local sounds are centered, at the default 80%
effects volume. Missing files or an unavailable device do not stop the game.

The local foundation was taken from the main client's movement, appearance,
action-sound catalog and native audio code. The shared Rust networking worker
now supplies online movement timing/state without changing that offline path.
No sound files are included in this repository.

## December 21 server movement check

The isolated visual20 lab initially reported Game offline during startup.
After world entry succeeded, the Windows asset check confirmed that the
adjacent tile (445,453) was walkable on map 1002. The Rust movement probe
walked there from (444,453), ran back, jumped there and jumped back. Each
leg sent one movement packet. A fresh login after each leg confirmed the
requested position. Both jump echoes matched and the original position and
item signature were preserved.

The Windows client separately replayed the initial server snapshot with
36 items, two equipped weapons and three NPC models. This headless check
covered map and minimap loading.

A separate private Windows build exercised the online planner after
world entry on the isolated fixture. From (444,453), targeting (460,458)
sent zero movement packets. Targeting (460,457) sent one jump and received
the exact landing in the server echo. A second jump returned to (444,453).
A fresh admission confirmed that position and 36 items. This exercised
the planner directly. Physical Ctrl-click picking remains a manual check.

The follow-up used Windows mouse move and left-button messages posted to
the hidden test window. The harness supplied focus and Ctrl through winit
events. At 1366×768 the displayed scene picked (460,448) from (1355,560).
The client rejected that jump with no movement sent. A click at (875,544)
picked (452,455) and the return click at (491,224) picked (444,453).
The server echoed both landings, one movement packet per jump. A fresh
login confirmed the original tile. This covers the Windows mouse message
path and the displayed camera transform.

The owner then used a visible Windows client on the disposable fixture.
Physical Ctrl-clicks produced action 130 jumps with 25 frames and a base
interval of 33 ms. From (444,453) to (458,453) the duration was 1400 ms.
The next jump to (472,448) took 1725 ms and the short hop to (473,449)
took 825 ms. Clicks inside the expanded minimap exposed the previous
image-wide movement block. See the [corrected input checks](world-ui.md#input-over-an-expanded-map).
