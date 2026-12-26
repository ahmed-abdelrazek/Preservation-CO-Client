# Native world HUD, status and settings

See [Inventory, Settings, Guild and Help](inventory-settings-guild.md) for
the December 16 control mappings, protocol evidence and verification limits.

## Character shadows, December 16

The Conquer hash is recorded in [the December evidence](inventory-settings-guild.md).
GUI.ini 138-1072 and 138-1077 correspond to the MFC entries at
0x531ba8 and 0x531bc0. Handlers 0x455841 and 0x45584c set 0x560f48
to 2 or 1 respectively. The render path tests for 1 at 0x4a4490
and passes the mode to the model at 0x4a476d. This is a client-only
preference with no server transaction.

The default remains Simple using data/pic/Shadow/simpleShadow.dds.
Full projects the currently animated opaque character meshes onto the
ground plane using the inverse of the actor camera tilt and a fixed light
direction. A separate depth group prevents overlapping triangles from
stacking opacity. Actors retain ground anchoring through jumps and
ghosts have no shadow. NPCs retain their existing simple shadows.
The [character shadow opacity rules](actors-combat.md#character-shadow-opacity)
use separate native multipliers for Simple and Full. The projected light
direction remains approximate. Lighting and performance in crowded scenes
still need live comparison.

## Top-left world information

The build-credit banner is replaced by the original English status line:
`[Lab5065] (422,370) Ping: 0047; Fps: 20; 12/31/1969 Wednesday 16:42`.
That example is a synthetic reproduction of the owner's December 5 still.
Live rendering uses the selected Server.dat name, network-worker tile coordinates,
matched native ping replies, actual presented client FPS and received server time.
Offline preview uses local tiles/FPS but has no fabricated server ping or clock.
Missing values show dashes until supplied. Nothing sets a fixed 1969 date or reads
the host wall clock to impersonate server time.

The private server bridge now supplies an otherwise missing calendar from its UTC
clock during account login. The client retains it through game admission, then
advances it monotonically. This is a compatibility-server addition, not proof of
the original MsgServer sending time. See [configuration](server-lab.md#compatibility-server-clock).

Conquer.exe 0x469599 supplies formatting, yellow italic text and English weekday
selection. Its FPS is a frame-period estimate; the rewrite shares the measured
half-second title-bar FPS. The banner bitmap/GPU texture changes only when the
formatted content changes, and fonts remain shared/cached. Native server calendar
and ping layouts, raw-byte retention and the bounded worker scheduler are in
[the packet catalog](protocol-packets.md#world-info-clock-and-ping-december-5).

The world-UI export writes world-info-synthetic.png for visual comparison with
references/recordings/world-info-original-023652.png. Unit calendar/formatting
checks, 249 workspace tests and Clippy passed, as did Windows/MSVC/Linux builds.
Six encrypted synthetic session cases additionally checked fragmented calendar
updates and ping replies interleaved with movement, dialogs and transfers.
These tests opened no owner account and changed no server/database state; they
do not establish a new native live-session latency measurement or clock sample.

The reference is the imported Recording 2026-12-01 222414.mp4, its cropped
frames, and static REA on the frozen 5065 Conquer.exe. Original Control.Ani DDS
art and GUI.ini bounds are used directly. The client does not run Flash.

The native action panel and draggable F1–F10 action/consumable bindings are
described in [actions and shortcuts](actions-hotbar.md), including original-client
findings for Help, Shopping Mall, Mentor Reward and Item Lock. The shortcut cells
keep the normal Conquer cursor; action-panel buttons use the pointing hand.

## Panel layout and equipment

Inventory anchors to the viewport's right edge; the Status/equipment frame stays
at the left edge. Battle power opens as an independent nonmodal Dialog60 beside
Status (native child origin 262,95), with its own Close/Help controls. Drawing,
picking and tooltip placement share these anchors, including odd viewport widths.
Tooltips are composited after panel placement, so moving the left frame cannot
cut an item tooltip into separate pieces. Modal drop confirmations dim the full
viewport above all panels while leaving their contents visible underneath.

Equipment uses the common Status frame/tabs and native Dialog16 slot bounds.
It adds an animated idle portrait from the actual character's C3 meshes, textures
and hand bindings. The GPU draws the idle tracks and attached Super mesh/PTCL
effects using elapsed simulation time, independently of world movement and FPS.
One camera fit samples the idle cycle and stays fixed across redraws; equipment
appearance changes invalidate it. Actor-local depth, native blend modes and a
panel scissor keep the body/effects contained. The portrait draws above native
slot frames/icons; tooltips and modals remain above it through separate cached HUD layers. Closing Equipment
stops portrait submissions. Normal redraws perform no portrait bitmap
rasterization or HUD texture uploads solely for animation. Explicit headless
exports use software rendering of the same geometry and add six timed frames
plus equipment-preview-sequence.png; they do not prove original motion parity.
The owner's original 04:55.232 equipment-panel still supplies the frontal camera
and placement comparison: the portrait faces forward with no world-camera pitch,
in a 140x195 viewport at (51,160). Mesh and particle projection share that camera;
the world's facing and isometric projection are unchanged.

Equipment-slot quality is a separate animation behind each item icon. Native
0x43efc6 maps quality digits 9/8/7/6 to FireLight/RedLight/BlueLight/RoyalBlueLight;
ordinary slots exclude the native quest/non-equipment families, with the original
slot-7/9 exceptions. The setter 0x466122 resets its timer. Draw 0x465658 selects
an authored effect.ani frame every 100ms, cropping the 64x64 source to each control's
extent before drawing its item icon. The renderer caches eight composed native
slot patches per animated control and advances those textures on the GPU. Slot
changes invalidate the patch cache; animation alone never reuploads the full HUD.
Headless exports add equipment-quality-0.png through equipment-quality-7.png.

### Inventory effects and carrying items, December 26

Docker REA 7.2.0 on the [verified client and server](pk-chat.md#targeting)
shows an additional inventory path. Conquer 0x43baa5 sends effect 5
for 700001–700063 inclusive to 0x464b72. The check includes normal,
refined and super gems in range. It excludes the 70007x family.
Effect 6 covers 1088000–1088002, 1100003, 1100006 and 1100009.
0x465658 selects GoldenLight and YellowLight respectively from
ani/effect.ani, eight frames each at 100 ms. This uses the server's
1008 type at +8 and needs no proc or special server effect packet.
Direct trade shares this mapping. [Market booth controls](inspection-trade.md)
use equipment grades only. NPC shop initial and page binds in Conquer
0x43e3a9/0x43e49f/0x43e517 pass zero for the effect to 0x464b72,
including graded equipment and gems. This applies to the offer grid.
The bag stays animated. MsgServer 1009 action 1 at 0x47f079 routes
purchases to 0x462d9b and does not select a light.
The Windows headless export in `private-validation/check1226/hud/inventory.png`
shows the gold background behind 700011, 700012 and 700013 and a plain
slot behind 700073. This synthetic still checks placement and selection.

Conquer 0x4b108b returns on status bit 0x20 before use/equip,
including recovery potions. 0x4b192c also checks that bit before
unequip. 0x473444 calls 0x4b0c40 for floor drops. Its 0x400 test
is on the map via 0x482572. MsgServer 0x47f079 checks the role
through virtual +0xb4 before dispatching 1009 actions 3, 4 and 6
(identity +4, parameter +8, action +12). The rewrite keeps its
dead/ghost session guard for all three. In player table 0x4d847c
this resolves to 0x422f31, which requires positive HP (virtual +0x2c)
and a clear low bit in the result of the primary interface's +0x48.
The UI suppresses local use feedback before hotbar activation.
Floor-drop rejection during the
short pre-ghost interval has not been compared live.

By owner request a latched bag item survives footer navigation and
character tab clicks, including GUI 130-1503 and 131-1506. This is
a local input choice. The eventual equipment drop still checks the
original item bytes and sends only the slot request. A held drag
and a click on a shortcut retain their own drop handling.
The input regression lifts a 410003 blade, clicks Status and Equipment,
and checks that dropping on GUI 135-1677 emits action 4 for slot 4.
The test runs without sockets.

Double-clicking an owned item uses/equips it or unequips its current
slot. Armor/headgear icons use registered color-prefixed ItemMinIcon.Ani entries,
including received black dye, rather than falling through to the default flower.
Warehouse icon colors come from native row byte 23 (wire byte 39).

Received chat lines anchor at the viewport's left edge and stack upward above
the orb controls. Clearing the visible messages remains local to the client.

## XP, stamina and EXP

Native initialization 0x435590 and drawing 0x436338 distinguish three controls:

| Control | Source and bounds at a 1024x768 reference viewport | Value |
| --- | --- | --- |
| XP ring | Progress42, 92x92 at 0,677 | Received attribute 28, capped at 100 for drawing |
| Stamina | Progress46, 8x70 at 42,685 | Received attribute 9, base range 0..100 |
| Bonus stamina | Progress47, 8x35 at 42,679 | The portion above 100, through 150 |
| Level EXP | Native four-row gold fill at 99,724, width 398 | Received 64-bit attribute 5 / native level requirement |

The ring and stamina use the original bottom-up bitmap cropping from 0x4670d8.
They are independent of HP/MP and have separate hover labels. Incoming changes
invalidate the HUD cache even while all panels are closed; headless exports
exercise that update path. No counter is advanced by redraws or fabricated.

The original 0x4a96ce loader reads ini/LevExp.dat through a file object seeded
with 1234. Its 128-byte MSVC-rand key, XOR and indexed right rotation are separate
from the fixed-key item DAT codec; 0x4ef027 confirms the transform. The bounded
reader lives in sandbox-data and preserves 64-bit thresholds and the third field.
The supplied table has 137 sequential records and a terminal zero requirement.
The different LevelExp.dat file is not used for this display.

## Region music and application icons

World music reads the original MusicRegion.ini map rectangles, title tracks,
playlist entries, declared times and delays. Entry/exit follows the player's
current map and cell; unmapped space is silent. Decoding runs on a bounded worker,
with one shared movement/frontend output device and the Music setting controlling
world playback. Returning to the frontend stops world music. The headless music
report decodes the referenced MP3s and checks selection samples without opening
an audio device; it does not prove audible timing parity for every region.

The build extracts the original executable's 16/32-pixel icon variants using a
bounded Rust PE resource reader. Windows links the original icon group into the
EXE; the window uses the small variant and the taskbar uses the 32-pixel variant.
The runtime carries the generated icon bytes and does not require the original
executable for icons. Linux supplies the compiled 32-pixel image to winit; desktop
integration on every compositor remains a separate runtime check. Build with the
repository-local original inputs to include this artwork. Source packages contain
the reader/build logic, excluding the generated proprietary icon and executables.

## Original HUD composition

Native draw function 0x436338 draws Progress45 backing, HP/MP, then Dialog4 over
them. The final alpha layer contains the frame and glass sheen. Putting the
colored fill above it removes that sheen. Its four atlas rectangles are:

| Frame | Source x,y,w,h | Destination relative to HUD origin (0,627) |
| --- | --- | --- |
| Dialog4 frame 0 | 0,112,256,144 | 0,-3 |
| Dialog4 frame 0 | 0,0,256,54 | 256,88 |
| Dialog4 frame 1 | 0,0,256,54 | 512,88 |
| Dialog4 frame 1 | 0,64,256,54 | 768,88 |

Native 0x456e86 draws the four Dialog5 chat-strip tiles at 256-pixel intervals,
two pixels above its GUI.ini origin. These complete the strip's artwork; chat
submission/history are still unavailable. Native buttons retain their images and
explain unavailable actions. No solid color is painted over authored glass or art.

The HUD controls keep a 1024-pixel reference width, bottom centered on wider windows,
scaling down on smaller ones. The decorative footer continues to both window
edges by continuing the actual composed right-hand blue pattern and gold trim,
at their original size. Each native row is preserved; reflected repeat boundaries
share identical edge pixels. This avoids square texture-patch seams, vertical
repetition and any use of the owner's example image. Status is anchored to the viewport's left edge;
settings remain centered. Drawing and picking share these transforms. Scene zoom
never scales the UI. The full-width footer has straight, square outer edges.
There is no artificial corner clipping; this supersedes the earlier centered
panel's rounded end caps. The gauge retains its native circular frame.

When the gauge is exposed away from the window edge, its missing left rim is
completed from the six exposed native gold right-rim columns (Dialog4 frame 0,
94,156,6,100), constrained to the circular rim. The panel/hotkey joint below
the circle is excluded, and the original left-side pixels are not overwritten.
It extends six logical pixels into the left gutter; icons, glass and the gauges are not mirrored. These are
centered-layout adaptations and do not modify any imported source texture.
The full-width patterned band occupies the bottom 73 reference pixels. Drawing
and input share its bounds: clicks and wheel input on it cannot move/zoom the
world, while the scene above the band remains available. Control positions and
their native sizes do not change with the gutter width.

## Gauges and server values

Native initialization 0x4355f9..0x435674 and SetImageSize 0x467999 use 74 rows,
36-pixel HP width, 86-pixel full-health width and 34-pixel MP width. Preserve these
registrations, including transparent padding. Draw 0x4670d8 selects Frame2 for
full health. The zero-maximum-mana mode uses the whole red HP sphere; positive
mana uses the red HP half and blue MP half. Both halves have current/max tooltips;
when the right half represents health, its tooltip also represents health.

Explicit server maxima take precedence. Otherwise stat/promotion, equipment base,
+N health and enchantment bonuses are used. Native maximum-health function
0x4a8058 traverses all nine equipment slots: the gourd supplies health/mana bonuses.
The earlier 7585/0 discrepancy came from incorrectly excluding it, not proof of
bad stored character values. Unrecognized capacities remain unknown. These are
display calculations; no server attributes or database fields are rewritten.
Transforms, expiry flags, every status modifier and delayed damage-fill animation
still need broader native comparisons.

## Status and battle power

Status shows the received name, level, profession title, PK points, mate, four
attributes and free points. Empty/None/Chinese no-spouse sentinels use the same
`--` placeholder as unavailable guild/position. Native guild ID/rank/leader updates
are decoded; a missing guild name uses `Guild <id>` rather than an invented name.
Combat details derive base attack/defence and magic values from original item and
upgrade tables, including offhand attack and Dragon/Phoenix gems. Unknown metadata
displays `--`; transformations, expiry and all temporary modifiers are not covered.
Allocation uses the recovered eight-byte type-1024 layout, bounds the spend against
received free points and preserves first-life fixed-stat caps (Water Saint: 110;
others: 120). Server authority remains final. The owner subsequently requested
the original immediate allocation feedback: native client 0x4a8948 adjusts its
local values before sending 1024 (constructor 0x4de339). Status now projects
queued deltas immediately and consumes their local free-point budget. Confirmed
network state stays separate, and received values/fresh admission reconcile it.
Plus buttons stay usable until all available points are allocated. Allocation
uses the bounded worker command queue. As a local UI choice, stale
snapshot revisions and a full queue silently discard rapid allocation
and item use/equip/unequip clicks. A click after the last reserved point
is silent too. Only queued requests project points or play item sounds.
There is no automatic retry. Server messages remain visible. The existing
disposable native-server item-attributes-03 receipt confirms persistence:
Strength 74->75 and free points 10->9 after a fresh admission. That receipt is
server evidence; the immediate display behavior is established by client REA.

Native 0x4aac39 computes battle power from level, five points per rebirth, quality,
sockets, Super gems, upgrades and other bonuses. It excludes the bottle and arrow
contribution and doubles the qualifying main backsword/two-handed weapon while
excluding its off slot. This is deliberately separate from vitals, which include
the gourd. Local item updates and level/rebirth changes refresh the displayed total.

Native peerage receiver 0x4e307e and parser 0x4b8028 supply the nobility bonus.
Type 2064 uses its packed strings at wire 16 and info mode 3; both the header and
text identity must match. The four ASCII fields are identity, donation, bonus and
ranking. Accepted native bonuses are 0,1,3,5,7,9,12. Bounds and native padding are
retained; another player's update cannot change local battle power. The native
fixture supplied a 12-point bonus and the derived total was 282, agreeing with
the original recording. A separate breakdown window now lists the supported
contributions. Some equipment-expiry rules remain incomplete.
Item removal and equip/unequip acknowledgements update it.

### Battle Power badge digits, December 21

Docker REA 7.2.0 on the [hash-verified client and server](inspection-trade.md)
shows Status 0x449f3a calling 0x44a106 with local power from 0x4b78f8.
Dialog42 inspection 0x43ebf1 calls 0x43f8fe, which reads the peer value
via 0x4ad9d7 at +0xe70. Both use 0x4a2f33 and 0x4a2fdb with scales
0.30 and 0.25. GUI.ini 131-1464 and 258-1464 are the click targets.
These are local draw calls. The existing 1015/26 profile and 1010/117
inspection paths supply remote data without additional server requests.

In 3DEffect.ini the local CountB0–9 use texture IDs 8000–8009.
Inspection uses CountK0–9, IDs 8022–8031, which 3dtexture.ini maps to
CountR0–9. Both use 3DEffectObj.ini object 8000, CountB/Count.c3.
The 33 ms interval advances between two identical bone matrices with
zero morphs and no particles. The HUD caches the fitted digits at load.
The separate battlelevstar effect (0x4b7d4f, 0x4b7fb3, 0x4b7f52)
belongs to the overhead star comparison with StrRes 100161–100165.

### Status, inventory and Battle Power controls, December 21

The 222414 recording frames 10 and 13 show slanted white values. On
the frozen Conquer.exe, REA 7.2.0 traces Status through 0x44d9df,
0x44dbb4 and 0x44de0b and inventory through 0x43b5c9 and 0x43b74f.
Both use 0x47e722 and 0x47ea62 with StrRes 10049 (Arial). The recording
informs the italic styling. The rewrite fits unusually long values within
their available space. GUI.ini 153-1127 and 153-1129 place silver and CPs
at local x 120 and 118. The values still come from attributes 4 and 30.

Dialog60 (286) initializes five Button601 controls at 0x4155f5.
0x41592d supplies level and rebirth descriptions (StrRes 10083 and
10500) beside their point contributions. It enables Other Bonus details
only for a positive contribution. The WM_COMMAND entries at 0x5286b8
through 0x528718 route controls 1466–1470 through 0x415e5f–0x415e97
to 0x415282 with categories 1–5. Dialog61 (287) opens beside the
evaluation at (519,95). 0x414317 draws it and 0x4145ef fills the rows.
0x4145a8 selects Help 49. Closing the detail page leaves the evaluation
open. The view uses the existing local player snapshot without requests.

The equipment rows follow slots 1, 2, 6, 3, 4, 5 and 8, with a grey
second main hand for a qualifying double contribution. The native 1008
records supply type, durability, sockets and upgrade at wire offsets
8, 12, 24–25 and 28. Scoring shares the summary rules above. Labels
follow StrRes 10075–10080, 10493–10499 and 11055. Other Bonus uses
the validated 2064 bonus and titles 11100–11106. The second row at
0x4145ef uses StrRes 100243 (Share Percentage) and displays the
[confirmed mentor points](mentor.md#shared-battle-power). The replay
combines synthetic 12-point nobility and 9-point mentor contributions,
then removes each in turn. The detail page closes when both are gone.
The December 21 recorded character had seven contributing
items and 14 Super Gems. Long descriptions wrap within the narrow value
column for readability, a deliberate layout adjustment.

## Settings and checks

Options support music/effect volume, name visibility, 800x600/1024x768 windows,
borderless fullscreen and the existing exit dialog. Settings contain no credentials
and live only in ignored assets/ui/5065/settings.json. See the December 16
updates for shadows, Furniture and character deletion. Five editable letter shortcuts
default to I (inventory), C (Status), E (equipment), O (Options), R (walk/run).
Duplicate assignments swap bindings; Reset restores defaults. Windows are
nonmodal; Escape closes an open panel before the exit confirmation.

### Display options

Open Options (O by default). The Hz readout shows the current monitor's
configured refresh rate, rounded to the nearest Hz when available. It updates
while Options is open. Changing the FPS limit leaves the desktop mode intact.
The readout does not indicate whether variable refresh is active.

- **V-Sync** selects synchronized FIFO presentation. Clearing it requests
  wgpu AutoNoVsync, which can fall back to synchronized presentation where
  required by the surface. Disabling synchronization can cause tearing.
- **FPS limit** snaps to 30, 60, 70, 90, 120, 144, 165 or 240. Dragging
  selects a cap immediately and clears Unlimited.
- **Unlimited** removes the software cap and keeps its last value dimmed.
  Clear the checkbox to restore that value. V-Sync still applies independently.
  FPS limits are changed only in Options.

Each running window applies changes independently. Windows using the same
settings file share saved defaults on restart. Older profiles start with
V-Sync and Unlimited checked and 144 remembered on the slider. The local
keys are `vsync`, `unlimited` and `fps_limit`. Unsupported saved caps
fall back to 144. Only changes to synchronization reconfigure the surface.

These controls extend the native dialog documented below. The extra 56
logical pixels reuse Dialog10, MusicSwitch and Slider0 above the original
Help/Close footer. There is no server request or change to movement timing.
An isolated Windows offline check on map 1038 at 1366×768 showed 144 Hz,
measured 165 and 240 FPS with V-Sync disabled and returned to 144 FPS
with it enabled. This checked game presentation on one system. It did
not test high-refresh display hardware beyond 144 Hz or VRR engagement.

### Music switch and volume sliders, December 21

Frame 6 of the private 222414 review shows the check beside Music.
On the [frozen 5065 client](online-client.md), REA 7.2.0 resolves
Conquer.exe 0x454e4e binding GUI.ini 138-1566 to dialog offset 0x2f0.
0x455121 initializes Control.Ani MusicSwitch there. Frame 0
(MusicEnable.dds) shows a cross and frame 1 (MusicDisable.dds) a check.
The WM_COMMAND table at 0x531cf0 points to 0x455aff for control 1566.
REA did not disassemble that handler. Inspection of the mapped bytes
shows calls to 0x460e7f and 0x486c03, which writes the flag at 0x55f7e1.
0x43849a loads MusicSwitch with default 1 and 0x437f07 saves it
independently of MusicRecord and EffectRecord. This is a local audio
preference with no server packet or character state change.

The English Dialog10 background places the start of Sound under the
right edge of MusicSwitch. To keep the entire label readable, the rewrite
draws its original 45×16 pixel region six pixels farther right. Both
controls keep their GUI.ini positions. The world UI replay compares
the rendered label with the source pixels for both switch states.

0x455121 sets travel to 80 and range to 100 for both sliders via
0x47e441 and 0x47e450. 0x47e56d computes the thumb offset using integer
division. The rewrite retains the full 92-pixel clickable tracks and
limits motion to 80 pixels. Old settings files default to music enabled.
Disabling music sets the shared frontend and region music gain to zero
and leaves the slider and effects level intact. This preserves playback
position for active tracks. Native pause and resume timing is unverified.

The December 21 Windows offline check used an isolated profile at
Twin City (420,382), MusicRegion001, with 8% music and zero effects.
Two-second per-process Windows audio peak readings went from 0.0451
to below 0.000001 when switched off. After restart the session stayed
below 0.000001. Re-enabling restored a peak of 0.0495 with the same
saved levels. Some posted mouse messages did not register during the
test. The restore check was repeated from the saved muted profile and
confirmed the setting changed on disk. This measures mixer output only.

### Effects volume, focus and output device, December 24

Static REA 7.2.0 and disassembly of Conquer.exe 5065 and NDSound.dll
`9e5bb8fcac7423a4400c4a4c13f96125b6a627c720a4140ec9158617d1be98a1`.

**Verified.** 0x438580 passes a slider's 0–100 value to NDSound; effects default
to 80 and music to 50. Effects (0x10001ed0) combine it with the sound's own
volume and take off 0.5 dB per step below 100. 0x100055f0 starts no one-shot when
either is under 20. Music (0x10002e90) takes off 0.3 dB per step and is silent at
0. Effect buffers are created (0x10001d30) with flags 0xe0, without global focus,
so DirectSound mutes them while the window is not focused. The client never calls
the pause and continue exports.

The rewrite uses both slider curves, silences every effect (one-shots, loops,
ambient and login cues) when unfocused or below 20, and leaves music playing.
Full sliders sound as before. Saved values are unchanged.

**Hypothesis:** music played through DirectShow keeps playing when unfocused.
**Compatibility choices:** loops also stop below 20; each sound's own level is
still applied linearly; when the output stream dies, the rewrite opens the new
default device, retrying every three seconds without further log lines. The
original is not known to recover. With no device at startup the client stays
silent.

**Checked:** tests for both curves, focus, every effect voice at volume 0 and
back, login music against cues, and the handling of a lost stream. The Options
panel was rendered headlessly at 800×600, 1024×768, 1366×768 and 1920×1080.
**Not checked:** listening, alt-tab and unplugging a real device.

The explicit native GPU warm-up check exports private HUD/status/settings and
gauge-tooltip PNGs beside its report. Clearly named synthetic gauge fixtures
exercise partial mana and zero-mana fallback in memory, without sending packets
or changing the live snapshot. This opens no original-client VM and does not run
English-dialog tests. See online-client.md for live check receipts and limits.

## Latest comparison receipt

The final native Windows check retained initial-login full-bar/GPU readiness and
exported the panels for comparison with the original recording. It displayed
8093/8385 health, 800/800 mana and battle power 282 with a received 12-point
nobility bonus. The gourd correction restored both capacities without altering
SQL or character values. An alpha check across the lower panel interior found
zero transparent or partially transparent pixels. Real current/max tooltips and
the separately named synthetic zero-mana fallback were visually inspected.

190 workspace tests, formatting/Clippy, MSVC checking and Windows/Linux builds
pass. Six synthetic encrypted session cases and PowerShell/Bash syntax checks
pass. Native battle-power receipt and GUI checks are distinct from unit tests;
they do not establish all character configurations, badge animation, every bonus
source, movement or native portal parity.

The latest footer adaptation completes the gauge's exposed gold left rim and
continues the native right-edge pattern/trim across both gutters, with no
vertical patch repetition. The owner's example image is not a runtime asset.
The owner subsequently requested square corners for this full-width design;
all artificial corner clipping has been removed. Seam equality, native control
placement, opaque corners and footer input bounds pass regression checks.
190 workspace tests, formatting/Clippy, Windows checking and Windows/Linux
builds pass. These decorative changes do not modify server/player data.

## NPC services and inventory

Click nearby shop NPCs to open their original Shop.dat catalog. Silver-only offers
support paging and right-click purchase. Right-click bag items to use/equip;
selling requires dragging an owned bag item into the shop. Drag an offer into
Inventory to buy. CP offers use the quantity/confirmation flow described below. Silver-shop Repair selects damaged bag equipment
and submits a native request; a live repair round trip remains unverified.
Warehouse NPCs open item storage and savings; right-click
an inventory item to store it or a stored item to withdraw it. Dragging between
the two panels performs the same actions. The invented Buy/Sell/Store/Withdraw
item buttons are removed; currency Deposit/Withdraw controls remain. Enter a
positive silver amount for Deposit/Withdraw. Moving away closes the service.
Other NPCs retain native quest-dialog pages and offered links; this is not a quest
journal or proof that every quest action works.

Inventory uses Dialog12, the native 40-cell grid, grouped silver/CP balances,
currency artwork and Help/Close controls from GUI.ini group 153. Owned item icons
use the same native animated quality backgrounds as Equipment. Item tooltips
have an icon column, translucent backing, italic text and colored requirements,
base stats, sockets, upgrade/blessing/enchantment and description lines. Their
layout follows the owner's December 4 132839 recording; unsupported item-specific
modifiers and specialized use dialogs are not complete native parity.

Right-click and double-click dispatch use/equip/unequip; right-click equip chooses
the normal slot rather than inferring automatic off-hand placement. Drag an
inventory item to a compatible equipment slot, equipped gear back to Inventory,
or an inventory item onto the floor. A six-pixel threshold distinguishes dragging
from clicking. Invalid targets, focus loss and changed/removed source items cancel
the gesture. Main-hand removal requires an empty off hand and inventory space.
Server acknowledgements alone change ownership or slots. Transactions remain
serialized/rate-limited. Recovery items do not dispatch use when their known
capacity is full. Ordinary recovery/unenhanced equipment drops are immediate;
valuable, enhanced and unclassified profiles retain an in-viewport confirmation.
This is conservative for native special flags not yet mapped completely.

Drops choose a free cell in the player's surrounding 3x3 neighborhood, including
the occupied-by-self center. Cursor distance/direction does not select the tile.
Collision, static NPCs and existing floor items exclude cells; the server
validates the final request. Other moving actors remain unsupported. The owner's
December 4 155920 recording demonstrates nearby drops and stable bag positions.
Native 0x4b0c40 confirms the nine-cell boundary and legality checks, but includes
a directional preference before a fixed fallback. Random free-cell selection is
the owner's requested placement policy, not a claim of native uniform randomness.
A newly shown floor item plays its [native drop clip](actors-combat.md#drop-impact-hit-death-and-ko-audio-december-24).
Floor items use MapItemIcon art. One click approaches the item's tile and sends
one pickup request after the last movement step completes. Item disappearance,
changed coordinates/map/epoch, new movement, focus loss, modals and a 30-second
timeout cancel the intent. The original pickup.ani supplies the animated hand
cursor with its native hotspots/sequence/jiffy timing. Pickup actor animation and
sounds remain incomplete. Incoming server notices appear above the footer; outgoing chat,
the F-key item bar, sash and complete social windows remain pending.

Bag cells are separate presentation state from the server's ID-sorted ownership
map. Pickup fills the first empty cell. The owner's subsequent clarification
requires removal/equipping to shift every later cell forward by one, preserving
their current order rather than sorting/grouping by item type or identity.
Dragging between bag cells moves or
swaps them without a server transaction. A normal left click does not select
or highlight an item; shop/warehouse selection remains service-specific.
When a partial arrow pack enters the bag, the online client can request
an [automatic merge](dec16-online-transactions.md#arrow-packs-on-run51)
with the smallest matching partial pack. The server supplies both resulting
quantities or removes the emptied pack. There is no manual split control.
Layout currently lasts for the admission and resets on disconnect.
Ground artwork is centered horizontally and vertically on its map tile, as
native renderer 0x493a94 does; the old bottom alignment with +8px was incorrect.
Hit testing uses the same centering. Pickup waits for both worker arrival and
the presented character position to reach that tile, including interpolation.
Shift-click sends native action 79 via the movement worker after its current
step; it cancels queued steps and changes facing without relocating the player.
Item class requirements use the exact ProfessionalName.ini promotion title
(e.g. TrojanMaster), without a numeric code or basic-class fallback.
Per the owner's subsequent clarification, footer buttons (Status, Items,
Friends, Guild, Options and the other bottom-panel buttons) have no tooltips.
Health/mana, XP/stamina/EXP and item tooltips remain enabled. The native chat-emote button is
Button513/TalkBtnAct at GUI 145-1096; the control and tooltip are restored.
Emote selection/chat submission remain unavailable with the other unfinished
outgoing chat controls; this does not claim a working chat composer.

The supplied native TQ table includes type 1060039, absent from the English
installation's itemtype.dat. Its original ItemMinIcon/MapItemIcon ANI entries
alias 1060100. A display-only compatibility entry translates 虚空传送符 as
VoidTeleportScroll and reuses the English corpus's registered scroll artwork;
the original description identifies a Serpent-area bridge at (535,558).
It is a translation, not an asserted official English item name. Existing English
records are never replaced, and no database/item grants or frozen inputs change.
The HUD Friend control uses Button41/SkillBtn (the English Friend caption),
not Button54/TalkBtnH, which belongs to a chat-channel control.

December 4 pickup/bag verification: containerized workspace tests, formatting,
Clippy, MSVC checking and Windows/Linux builds passed. The Windows headless
inventory-pickup-02 receipt verifies single-click neutrality, local bag swapping,
successive point reservations and free-point-only acknowledgement using a
recorded snapshot and explicitly synthetic attribute updates. All 36 recorded
item records have known names and decoded icons, including the two 1060039
scrolls. Three original pickup cursor frames and their authored sequence/rates
decoded successfully. The HUD export was inspected for the Friend artwork.
These checks opened no sockets/audio devices and made no live player changes;
live pickup/drop, allocation acceptance and interactive cursor parity still need
an owner test. The REA7 server query at client address 0x4de339 failed and is not
server evidence; the verified allocation constructor/sender are in Conquer.exe.

## Original-client interaction evidence

December 4 interaction follow-up: workspace tests, formatting/Clippy, MSVC
checking and Windows/Linux builds passed. The private native-interactions-01
export exercises 23 consecutive synthetic allocation clicks, all four native
shop/storage commands through right-click and drag, stale stored-item drag
cancellation and HUD hover placement. Recorded item metadata resolves 130109
and 118109 to TrojanMaster; 130065 requires Trojan. New movement/pickup tests
cover action79 after a current step and waiting for the presented pickup position.
The intermediate hud-tooltips-gpu-05 offline window rendered the Status tooltip
and restored emote art before the owner clarified that footer-button tooltips
must be disabled. It exited normally and opened no server session. Its title
reported about 145 FPS; this is a short offline observation, not a sustained
online performance claim. No owner character or server SQL was changed. Live
facing/pickup/service/allocation acceptance still needs owner verification.

Additional frozen-client REA: 0x493a94 centers floor icon width and height about
the projected cell; its MapItemIcon string is at 0x55fc34. Store helper 0x4b467b
passes action1 and the item identity into native package constructor 0x4e28e0.
The existing native-server persistence receipt is reused for allocation; no
further gameplay commands or English-dialog tests were sent to the live server.
After the owner's button-tooltip clarification, native-interactions-02 passes
with footerButtonTooltipsDisabled=true. Health/right-gauge, stamina, XP/EXP and
item-tooltip exports remain available. The final Windows/Linux builds, MSVC
check, workspace tests, formatting and Clippy pass without the temporary trace.

The repository-local reference is Screen Recording 2026-12-04 132839.mp4,
sampled under private-validation/video-review/inventory-native-132839-01.
Static REA uses the frozen Conquer.exe SHA-256
97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89.
Pseudocode is analysis evidence, not recovered original source.

| Feature | Original evidence |
| --- | --- |
| Use/equip dispatch | 0x4b108b sends native item action 4 with the ordinary equipment slot or consumable parameter 0; recovery items check current/capacity first. |
| Unequip ordering/capacity | 0x4b192c refuses main slot 4 while slot 5 is present, checks inventory count below 40, then sends action 6. StrRes 100052/100053 supply the native notices. |
| Off-hand visibility | Local panel binder 0x44cbcc enables it for professions 11..15, 21..25 and 40..45. An unexpectedly received off-hand item remains accessible for removal. Image160 supplies its native frame. |
| Drag/drop | 0x473444 dispatches inventory/world drag operations; 0x478203 (query 0x478414) distinguishes ordinary direct drops from rare/special confirmation. 0x4b0c40 chooses an adjacent cell and performs its bounded fallback search. |
| Inventory layout | GUI.ini 153-1126/1127/1128/1129/1561/1562/1667 and original Dialog12/Button120/Button121/EmoneyNavigation art. |
| Tooltip styling | Equipment and inventory hover frames in the owner's recording: icon at left, italic stat column, white base values, green sockets, purple upgrades and colored blessing/enchantment. |

StrRes 10402 and native 0x471ae4..0x471aea confirm Attack Rate uses
100000 / attack interval, rather than displaying the interval itself.

Unfocused windows continue receiving redraws and advancing the presentation clock;
focus loss still cancels pointer gestures and future movement. This is the owner's
requested rewrite behavior. A scoped native-window WM_KILLFOCUS/WM_SETFOCUS check
compares two equipment-portrait captures; it is separate from real Alt-Tab,
minimization, driver/compositor throttling or original-client background parity.

The reviewed input follow-up passed 225 workspace tests, formatting/Clippy,
MSVC checking and GNU Windows/Linux builds. inventory-native-reviewed contains
the visual exports and item-input-checks.json: recorded-snapshot right-click,
drag equip, protected-drop confirmation, stale-drag cancellation and unequip
ordering passed without sockets or live player changes. Missing fixture content
is reported as inapplicable rather than a successful interaction test.
inventory-focus-gpu-01 compared two portrait captures after scoped focus loss;
the portrait changed, the window reported 143.2 FPS / 6.98 ms, and confirmed exit
returned zero. This does not retest a live consume/equip/drop round trip, special
item dialogs, every native protection flag, actual Alt-Tab or minimization.

Disposable native-server receipts under private-validation/protocol cover
item-shop-03, item-equipment-04, item-warehouse-03, item-attributes-03 and
item-use-drop-06. They verify native item/currency round trips and a fresh
admission for allocation. They use RustAuditArcher, not the owner's Test[PM], and
do not promote a new baseline or run original-client English-dialog tests.
Headless `--check-world-ui <saved-probe.json> <new-directory>` exports the panels
without sockets, GPU or audio; synthetic layout fixtures are named explicitly.
These exports are distinct from interactive original-client visual parity.

December 3 verification: 206 workspace tests, formatting/Clippy, MSVC checking,
GNU Windows and Linux builds passed. Six synthetic encrypted session cases passed.
PowerShell parsing and separate Bash syntax checks passed for changed wrappers.
The frozen manifest verified 7,780 files / 1,303,934,126 bytes with no changes
(manifest SHA-256 de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1).
Private services-final-01 exports were inspected for inventory, shop, Status
details, item tooltip, warehouse and shortcuts. These are composited UI exports,
not a new interactive GPU/server session. Source packaging includes the new Rust
modules and excludes the private reports, assets, player SQL and binaries.

December 4 follow-up: 215 workspace tests, formatting/Clippy and MSVC checking
passed. The Windows executable built and its headless hud-followup-04 exports
were inspected for right-edge inventory, independent battle power, equipment
portrait and contiguous tooltips, left-edge chat, and partial XP/stamina fills.
The counter fixtures exercise received-value cache invalidation without changing
the live character. The music report decodes all seven referenced MP3s across
194 configured regions and distinguishes Twin City castle and hunting-area
selection samples. Compiled window-icon bytes and the linked Windows executable
resource both match the original icon group. These checks do not establish
audible transition parity, animated portrait effects or an interactive GPU
comparison. The portrait was a cached static idle pose in this receipt; the
subsequent animated implementation and its checks are described above.

The animated-portrait follow-up passed 219 workspace tests, formatting/Clippy,
MSVC checking and GNU Windows/Linux builds. The --check-creation check sampled
all 16 class/body idle portraits and attachments without GPU/audio devices.
Private equipment-animation-01 exports include six distinct timed frames of
Test[PM]'s recorded equipment. A separate offline native GPU check captured
equipment-gpu-01/equipment-a.png and equipment-b.png with changing idle/effect
frames, contained rendering and slot occlusion; closing Equipment removed the
portrait. The window reported 145 FPS / 6.90 ms with the preview open on this
machine, then exited through confirmation with code zero. This was an offline
rendering check, without logging into or changing the live character, and is
not a claim of motion parity with the original equipment preview.

The subsequent facing/quality correction passed 221 workspace tests,
formatting/Clippy, MSVC checking, Windows/Linux builds and all 16 class/body
portrait checks. The owner supplied the original 04:55.232 still; compared
equipment-quality-02 exports face forward with the body aligned below the
title area and native quality animations behind the item icons. All eight
quality exports have distinct frame hashes. Static REA receipts for 0x43efc6,
0x466122 and 0x465658 are under private-validation/rea-ui-state. The isolated
offline equipment-quality-gpu-01 capture verifies the frontal GPU portrait,
clipping and clean exit; it reported 144.2 FPS / 6.94 ms. This offline scene has
no server-owned inventory and therefore does not establish a live quality-slot
round trip. Original motion comparisons beyond the supplied still remain open.

## December 4 shop and above-chat follow-up

GUI152 uses Button203/Button204 paging arrows, Button121 footer Close,
Button444 Help and Button110 Repair. The invented text arrows and Shop X are
removed. Original initialization 0x43dfee constructs these controls; renderer
0x43e21c draws Repair only when 0x4bcbfa's shop currency flag is zero, and uses
Dialog58 instead of Dialog11 for the other shop profile. Repair clicks are also
guarded by this flag in 0x43e46b. CP purchase support is described in the later quantity follow-up.

Silver-shop Repair toggles item-selection mode, shows the original Fix.cur over
inventory items, and submits 1009/14 for a damaged, unequipped owned item.
Right-click cancels this mode without selling or consuming anything. The client
checks ownership/revision, bag location and NPC proximity; the server owns price,
silver balance and resulting durability. Synthetic UI dispatch and packet checks
passed; a native repair transaction has not yet been observed. Never describe the
synthetic damaged-item fixture as a repair on the owner's inventory.

Hovering a visible NPC now selects original Npc.ani using the same model hit test
as clicking it. Picking runs on pointer changes, without redraw-frequency mesh
scans. UI, minimap and modal priority is retained. Shop offers use the normal cursor;
F1–F10 shortcut cells still keep the normal cursor.

Help, Shopping Mall, Mentor Reward and Item Lock entry artwork is now visible at
the original above-chat coordinates, within the centered HUD reference column.
The owner requested these visible entries after reporting them missing. Help
opens usage guidance. See [Mentor Reward](mentor.md) for the contribution panel
and server claim requests. Mall support is described below. No fake notification blink
or VIP condition is added. The native pending-help and Mall visibility conditions
still require further compatibility work; see actions-hotbar.md.

The private shop-cool-followup-01 headless export was inspected against the
owner's shop comparison. shop-followup-checks.json verifies native control art,
Close/Repair dispatch, cancellation, currency filtering and four entry hitboxes.
The damaged item is synthetic; the export opens no sockets/audio/GPU and changes
no live player data. Interactive cursor and repair round trips remain pending.

Final receipt: workspace tests, formatting/Clippy, MSVC checking and GNU
Windows/Linux builds passed. shop-cool-followup-05 includes the inspected native
shop/footer/entry layout, successful synthetic repair/cancellation checks, decoded
five-frame Npc.ani and Fix.cur, and the finite original armor burst sequence.
The sixteen class/body Cool asset checks passed. The frozen original client
baseline verifies all 7,780 files unchanged. No desktop input, combat, owner login
or live player/database mutation was performed for these final checks.

## Content-sized dialogs and CP Mall follow-up

NPC pages now center horizontally at the viewport's top and fit their text/portrait and
choices. Choices use two columns with a maximum of six rows. Longer server pages
retain every offered link through local Previous/Next pages, reserving the sixth
row for navigation. Wheel scrolling and the Close [Esc] footer are removed. Pages
without choices offer See you later, which sends cancel rather than a gameplay
choice. Description text is yellow; options are white and red on hover. The native
small X and Escape close the panel. Panel picking takes priority over overlapping
Status/Inventory; world input still works outside it.

Shopping Mall opens the original gold Dialog58 using Shop.dat catalog 2888 and
MoneyType 1, without a nearby NPC. Conquer.exe's root-window command 1099 opens
this same ID through 0x437af5. Only this global catalog bypasses NPC proximity;
ordinary shop transactions keep their existing ownership/revision/proximity
checks. Purchases use native 1009 buy requests, with server-owned CP deductions
and item results. CP prices come from ItemType field 36; CP shops reject sales
and do not expose silver repair. The [run48 Mall checks](dec16-online-transactions.md#mall-cancellation-on-run48)
cover both cancellation stages with scripted pointers and a separate
server-backed purchase of two Meteors through the session API.

Inventory, warehouse balances/entry and shop prices share comma grouping for
money and CPs. Trade remains unimplemented; its eventual typed amounts must use
the same formatter. Visible bag, storage and shop items retain the normal
cursor, as do F1-F10 slots. Equipment previews now draw above slot
frames and quality backgrounds, with tooltips and modals still composed last.

The headless world-UI check additionally writes npc-short.png, npc-six-rows.png,
npc-paged.png, npc-paged-last.png, npc-fallback.png, npc-layout-checks.json,
shopping-mall.png and mall-catalog-checks.json. These synthetic/saved-snapshot
checks open no sockets and cannot prove a live purchase or visual parity.

Verification receipt: 237 workspace tests and Clippy passed, with MSVC checking
and GNU Windows/Linux builds. The dialog-mall-six-rows-02 saved-snapshot exports
were inspected for the six-row layout, gold Mall/edge composition and grouped
balances; the equipment preview layer export was also inspected. Overflow checks
preserved all 32 synthetic server choices. These checks used no live account or
socket and establish neither a native Mall purchase nor complete visual parity.

## Quantity purchase and item input correction

### Inventory hover placement on December 26

The 15:23:10 recording at 3:46.60 shows LuckyArrow on the fifth row.
By 3:47 the pointer is on CruelArrow one row higher. The border moves
about one 43 px pitch and remains fixed through motion inside that cell.
The Super bow at 8:39 also starts below the hovered slot. The capture
includes the window frame. Compare offsets relative to the inventory.

Docker REA 7.2.0 on Conquer.exe (SHA-256 prefix 97ccc3276d46),
0x46fa94, draws text at +0x8ff44, reserves the icon to its left,
draws the border one pixel above +0x8ff48 and checks screen height.
The rewrite fits these samples by aligning the text with the placed
slot's left edge, reserving its 72 px icon gutter and starting the
box at the bottom of the slot. Edge clamping is a compatibility choice.
Only inventory item hover uses this anchor. Hover sends no server
request and changes no inventory state. Private frames and the REA
report are in private-validation/social26/finish.

### Silver and CP behavior rechecked December 26

Docker REA 7.2.0 on Conquer.exe (`97ccc3276d46`) and MsgServer.exe
(`38c676e1db7e`) confirms the distinction. Conquer 0x4bbf7d places
the fourth argument at +20 in the 24-byte 1009. MsgServer 0x47f079
dispatches action 1 to 0x462d9b. When 0x48a4a2 selects CP pricing,
the server checks capacity and total cost using the requested count
and loops over it. The silver path calls 0x48a4fa and creates one
item via 0x46144e. It has no equivalent loop.

This explains shop 3 returning one potion for both seven and 35
requested, while the CP Mall returned two for two. Keep the existing
`offer_command` currency check. Only CP shops expose the quantity
dialog. Do not turn a silver purchase into repeated paid requests.

The owner's 222115/222153 originals show GUI290's quantity page. Static REA on
frozen Conquer.exe verifies initialization at 0x4189b2, quantity setup at
0x41912a, total-cost page at 0x4194ab and two-stage acceptance at 0x41960e.
The client limits purchases to min(CPs/unit CP price, 40 - occupied bag slots).
2/5/10 replace the input; Max uses that limit. Original 0x419839 sets edit text
rather than adding to it. Confirm first shows total CP cost; a second confirmation
sends one native 1009/1 with quantity at wire20, as constructed by 0x4bbf7d.
No local CP deduction or item grant is performed. Both limits are rechecked against
current state at final confirmation; the server remains authoritative.

Panel item hover now keeps the normal cursor. Click an inventory/shop/storage
item to carry it without holding the mouse, then click its destination; traditional
held dragging remains supported. Right-click or Escape cancels carrying. Original
identity/raw-data checks still invalidate stale carried items. Inventory right-click
uses/equips even while a shop is open. Selling requires dropping into a silver
shop; CP shops do not buy items. Warehouse right-click still stores/withdraws.
This corrects the path that sold Vanilla instead of requesting healing. The former
shared 500ms item-request rejection timer is removed; commands retain their bounded
16-entry worker queue and server-owned item/stat results.

The owner's 223218 recording was copied into references/recordings and sampled
under private-validation/video-review/sale-tooltip-01. It shows a yellow Sell at:
33333 line for the full-durability club. Original tooltip 0x4726be calls 0x4b2948:
(price * current durability / maximum durability) / 3, or zero when maximum is zero.
Bag tooltips in silver shops now show this amount with comma grouping. Unknown
metadata does not acquire a guessed price. Native object restriction byte +0x150
can force zero; its wire mapping is still unverified, so special-item eligibility
and the final amount remain server-owned.

The headless world UI export adds mall-quantity.png, mall-confirmation.png and
inventory-sale-tooltip.png. It exercises excessive-quantity rejection, two-stage
confirmation, current limits, normal item cursors, click-to-carry, and synthetic
Vanilla use while a shop is open. These saved/synthetic fixtures change no live
character, and are not live CP-purchase or HP-restoration evidence.

Verification receipt: 239 workspace tests, Clippy, MSVC checks and Windows/Linux
GNU builds passed. item-quantity-01 completed headlessly and its quantity,
confirmation and sale-tooltip PNGs were inspected against the supplied originals.
The synthetic Vanilla check emitted use/equip action 4 with parameter zero while
a shop was open; it did not emit a sale. All 7,780 frozen original files passed
reference verification (manifest de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1).
Live CP deductions and live HP restoration have not been verified by these checks.

Mall/shop tooltips now use the colored item detail layout, icon and description,
with yellow Price and CP/silver units. Original ItemType base amount/limit,
sockets and plus fields supply offer details; no owned item or network state is
created. The owner's 231657 recording and the new shopping-mall.png export were
inspected. Shortcut follow-up details, native geometry/ItemUse registration,
full-vital silence and server findings are recorded in actions-hotbar.md.

## F12 screenshots

The frozen Conquer.exe keyboard hook at `0x46dec5` handles VK_F12
(`0x7b`). It uses StrRes 10067, creates `ScreenShot` and calls
`CMyBitmap::ScreenShot` with a null filename. Docker REA 7.2.0 on
`graphic.dll` (SHA-256
`2d138a9c6aaae796135c0527657bda6afb20e002b5a65c1140446a9d32e21b86`)
resolves export 59 at `0x1000ac90`. The default is
`ScreenShot/%u.jpg` with the timeGetTime tick count. Capture is local.
There is no server request or response.

The rewrite accepts a fresh F12 press in the focused game world. It
renders the same prepared draw list at physical window resolution into
a separate texture, including the HUD. The worker reads aligned rows,
converts BGRA or RGBA to RGB and writes a JPEG. The launch directory
determines the destination. The Windows launcher uses the repository
root. Keep screenshots private because they can contain character names
and chat.

Compatibility choices include a numeric millisecond filename based on
the low 32 bits of Unix time, exclusive creation with bounded collision
retries, one capture at a time, a 64 MiB readback limit and a local
notice after the write completes. A failure reports an error instead.

The first online Windows check saved both files but hid the confirmation
because the HUD selected only session messages whenever a snapshot existed.
The HUD now combines local and session notices in the three native slots,
retains the newest copy of each text, expires entries after 15 seconds and
clears local notices on session reset. This also covers local pathfinding
errors. The regression test uses identical numeric IDs in both sources.

The retest used a private Windows build with separate loopback ports, muted
audio and two F12 messages posted to its own window during the online
warm-up check. The second JPEG showed the save confirmation alongside the
server's blessing notice. The check recorded 426 world frames. The original
server still reported map 1002 at (444,453) and 36 items after logout.
This checked rendering during an idle connection. It did not test a
physical F12 press or movement. Evidence is under
`private-validation/server-lab/revive21/photo/`.

The owner then pressed F12 twice in the standard Windows executable's
offline Twin City scene and confirmed seeing the save notice. Both
1366×768 JPEGs opened successfully and showed distinct views with the
HUD and minimap. The second image included the first save's notice.
These physical keypresses were tested separately from the automated
online run. The files are in the ignored directory
`private-validation/server-lab/revive21/f12-physical/ScreenShot/`.

## Status-window tab tooltips and previews (December 12)

- Controls whose tooltip text is empty draw no tooltip. The Weapons and Skills tab buttons
  use the original English strings "Proficiency" (StrRes.ini 10318) and "Skills" (10324),
  next to "Status" (10316) and "Equipment" (10317). REA could not confirm that the original
  tab buttons use those IDs: `rea search/trace` match strings and procedure names only, so a
  `push 0x284e` style immediate cannot be searched without decompiling the whole program.
  Treat the wording as the original string table, not as a verified call site.
- The weapon info box and the skill description box change only on a click
  (`selected_proficiency`, `selected_skill`); hovering a row no longer changes them.
- Status Skills tab (owner, December 12): a click on **any** skill shows its description
  (`viewed_skill`), including skills the character cannot currently use. Unusable skills stay
  dark and otherwise silent: they never become the active skill, close the tray or cast.
  Usable skills keep the previous behavior (active skill, self-target casts). The footer tray is
  unchanged.
- Skill and weapon rows keep the normal cursor (`hand_cursor` excludes `SelectSkill` and
  `Proficiency`); category buttons and page arrows keep the hand. `hovered()` is unchanged because
  it also gates pointer input.
- Status Skills and Weapons tabs each own their selected category and page (`Browse`); choosing
  one in a tab never affects the other. The Skills tab starts on the physical-skill category (2) for
  every class and only Taoists (professions 100..=145) start on magic (0); that class default is
  applied the first time the tab opens and afterwards the tab keeps its own choice for the session
  (`default_skill_category`). Weapons start on category 0. Native numbering: 0 magic, 1 XP,
  2 physical (`actors-combat.md`).
- Each map loads with the whole minimap fitted into the small box. Zoom switches
  between that view and a camera crop. From expanded, zoom returns to fitted
  and a second expand click returns to the crop.

## Display scaling (December 12)

The client follows the Windows display scale. Everything - world, HUD, dialogs, login - is laid out
and hit-tested in **logical units** (`physical / scale_factor`, `display_scale.rs`) and the GPU maps
them onto the physical surface, so the game has the same apparent size at 100%, 125% or 150%.
Before this the window was created at a fixed physical size and drawn 1:1, so on a denser display
the same pixel-sized HUD, text and world looked smaller.

- The window opens at 1366x768 **logical** (minimum 640x480 logical); the Options window sizes
  (800x600, 1024x768) are logical too. At 125% the client area is 1708x960 physical.
- `Renderer::logical()` replaces the old physical viewport; scissors convert to physical pixels once
  (`scaled_scissor`); the surface, depth buffer and warm-up target stay physical.
- `CursorMoved` is converted once (`self.cursor` is logical); `ScaleFactorChanged` (moving the window
  between monitors) re-derives the viewport. Mouse-wheel deltas are unchanged.
- Tradeoff: HUD and login images are composed at logical size and stretched, so non-integer scales are
  slightly soft. Composing the HUD at native resolution is a possible later refinement.
- New code must not use `window.inner_size()` or `config.width/height` as layout or input units.

## Level-up presentation (December 12)

Native hero method 0x4a8902 (vtable 0x535930 +0x98) prints StrRes 100035 "Congratulations! You've leveled up!", calls 0x4b71b2 (role effect `LevelUp` from 3DEffect.ini plus `sound/levelup.wav`, params 2000/0/100), posts UI message 0x402 and recalculates battle power (0x4aac39).

- Observation: the exact server trigger was not located. Working hypothesis (not verified): a server-confirmed rise of attribute 13 on the local character.
- Implementation: `State` flags a 1017 level rise only above a known level (first value, equal or lower values never count; `take_level_up` drains once). The session worker then adds the system message and a local `LevelUp` role effect for the local actor; the audio worker plays `sound/levelup.wav` for a fresh local event. No levels are granted locally.
- Tests: `only_a_confirmed_level_rise_flags_a_level_up_once`, `level_up_event_matches_only_the_local_actor_and_effect`. Interactive visual/audio confirmation is pending (GM level change in the lab).
- Status icons (StatusTips.ini, ctor 0x4cded8), skill/proficiency notices and item expiry/upgrade tooltips remain unimplemented; the status-id feed and draw code need further REA.

## Status icons (December 12)

Evidence (Conquer.exe SHA-256 `97ccc327...0a89`, REA 7.1.0; raw output in ignored
`private-validation/rea/*status-icons.json`). The `UserAttribMgr` singleton is
`0x4cfa3e` (data `0x5729c0`); its constructor `0x4cded8` reads `ini/StatusTips.ini`.

| Item | Native evidence |
| --- | --- |
| Feed | Attribute handler `0x4e7f2c`/`0x4e80c8`: kind 18 -> `0x4ced67(id 18, mode 1)`, kind 19 -> `(19, mode 2)`, kind 21 -> `(21, mode 2)`. Kind 29 (lucky) shows when the value or status flags `0x40000000`/`0x80000000` are set; its value is divided by 1000 (seconds). Kinds 32-35 (online training, anti-addiction) and 36-43 (knight icons) have their own sub-value rules and are **not implemented**. |
| Storage | `0x4ced67` creates an entry (`0x4cd3b4`) and `0x4cdb16` stores the value with `time()` at receipt; the text is formatted by `0x4cdb84` on demand. |
| Slots | Entries sort by `PriorityLevel` (higher first), then larger value first. Slot `n` sits at column `n % Col`, row `n / Col`, `IconWidth/Height` apart (`0x4cda7b`). |
| Mode 2 text | Hours are `(s/3600)%24`; a zero hour drops the hour field, then a zero minute drops the minute field (`0x4cdb84`). |
| Mode 1 text | Expiry = value seconds after receipt, shown as `%04u/%02u/%02u/%02u` (year/month/day/hour). We use the server 1033 calendar, never the host date; without it the line is omitted. |
| Art | `Effect=` is a 3DEffect.ini name (DblExpFlag, BlessFlag, CurseFlag, Lucky) and wins over `Icon=`. |

Implementation: `sandbox-data/status_tips.rs` (reader), `sandbox-net/state.rs`
(`StatusIcon`, fed from received 1017 attributes for the local character only; a
server value of 0 removes the icon - hypothesis, the native clear path was not
traced), `sandbox/status_panel.rs` (slots and text), hover tooltips through the
normal HUD tooltip path (with a once-per-second refresh while hovered) and a GPU
effect layer per cell in `renderer.rs`.

Not verified / gaps: how the original frames a 3D effect inside its 30x30 cell is unknown, so
each 3D effect is fitted to the cell from sampled bounds. Visual checks for Online
Training and Nobility status tooltips, as well as the controls below, still require
interactive live-server comparison.

## Two-window frame pacing and system notices (December 22)

On the Intel Arc 140V Vulkan adapter, two separate online test characters
on map 1038 rendered at approximately 144 FPS each with display pacing.
Requesting an in-game screenshot every 430 ms in one window repeatedly
refreshed its save notice. The 38 Hz red pulse invalidated the entire HUD
on every color change. The affected client spent most of its time outside
the scene draw. Ordinary flashing system notices shared this code path.

The GPU client now draws the three notices in a separate 80-pixel-high
strip above the HUD base and below the modal layers. It reuses the strip
while its width, ordered text, tag colors and body colors stay the same.
CPU exports still draw notices directly. The original notice timing and
slot rules below are unchanged. No server or packet changes were needed.

| Online debug probe, 1366 × 768 | Before | After |
| --- | ---: | ---: |
| Repeated capture window, median FPS | 20.25 | 143.4 |
| Other window, median FPS | 144.6 | 143.85 |

These are per-window half-second samples after excluding the first sample
of each run. The windows started 11 seconds apart and ran for 21 and 37
seconds respectively. The probes used muted audio and separate logins.
The slowest post-change capture sample was 127.8 FPS. A separate paired
test stepped through the [manual caps](movement-timing.md#corrections)
every five seconds. Both clients reached each target, including 144 FPS.
These are short measurements in one scene. Crowded combat remains unmeasured.

## World HUD controls, `[System]` notices, chat limiter, broadcasts and path finding (December 12)

REA 7.1.0 on frozen `Conquer.exe` (`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`) and `MsgServer.exe` (`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`), stored in ignored `private-validation/rea/`:

| Feature | Native evidence | Implementation & status |
| --- | --- | --- |
| Top-left `[System]` messages | `Conquer.exe` `0x47d43b`/`0x47c9cd`/`0x47c29f`/`0x47ac60` keeps three 15-second notices. A personal notice uses magenta for the tag. Flash bit 2 pulses the body between dark red and bright red for three seconds. | Newest at y=50, earlier lines 14 px higher. See [PK notice evidence](pk-chat.md#notice-colors). |
| Status icons (`32`, `36..=43`) & tooltips | `Conquer.exe` `0x4e7f2c case 0x20` (attr `32`: `0` insert/reset, `3` adds 10 training points, `5` remove), `0x4ab2dd`/`0x4ab4e4` (`36..=43` Knight/Nobility icons when `level >= 70` or active peerage; `effect.ani` `KnightIcon_*`), and `0x4cd4ab`/`0x4d7760` (`UserAttribMgr` draw/alignment). `StatusTips.ini [Place]` `Bare=5`. | Handled `attr 32` before duplicate-value skip and `sync_nobility_icon` in `sandbox-net::state`; updated `status_panel.rs` (`place.bare`, 2D `icon` cells, all-white wrapped tooltip text), `world_ui` (`Action::StatusIcon` keeps normal cursor in `keeps_normal_cursor`, `crop_opaque` + vertical centering for 2D `KnightIcon_*`, `[18,18,12,185]` tooltip box, 1px `[205,205,205]` border anchored below hovered icon), and `renderer` (`status_fit` prefers `Blend::Alpha` base bounds so 3D and 2D icons share the same midline). |
| Footer skill slot (`130-1022`) & above-footer hit bounds | `GUI.ini [130-1022]` (`47x46` at `x=753, y=96` relative to bottom panel) and `Conquer.exe` `0x465658`; above-footer orb/entry buttons (`Help`/`Mall`/`Mentor`/`ItemLock` at `y = 627..695`) leave open ground beside `ItemLock` clickable. | Kept native `47x46` size on the selected skill in `draw_skill_controls` (`y -= 2.0`), enabled `skill_text` tooltips on `Action::SkillTray` when `selected_skill` is `Some` (`tooltip_skill_id`), and tightened `View::contains` (`above_footer_hit`) to `[0..96, 627..768]` + `Entry::ALL` while keeping `footer_band` (`height - 73..height`) opaque. |
| Orb controls (`130-1012/1015/1016/1023`) | `Conquer.exe` `0x435590`/`0x437cdc`/`0x4393da`/`0x46ba10` (`Check40` walk/run, `Check43` minimap toggle, `Button411` inspect equipment -> `1010/117` + mode-4 `1008`, `Check46` screen movement). `MsgServer.exe 0x45d64a case 0x75` reads target ID at wire bytes `8..12`. | Replaced `Unavailable` actions with `WalkRunToggle`, `MinimapToggle`, `InspectEquipment`, `ScreenMoveToggle` in `world_ui.rs`, `Session::inspect_equipment` / `InspectedEquipment` in `sandbox-net`, and `renderer.camera_pan` / `minimap_visible` in `main.rs` & `renderer.rs`. |
| Left-edge chat limiter & broadcast viewer | `Conquer.exe` `0x455121`/`0x46e259`/`0x455c0c`: `[Slider0]` on left edge adjusts visible chat lines (`1..=20`) without a gray track bar; `[ad_query]` opens the broadcast query view (`channel 2500`). | Implemented `Action::CheckBroadcast` directly above `Action::ChatSlider` (`broadcast_button_rect` tracks `chat_slider_knob_rect`), Broadcast panel, and chat ceiling clipping (`draw_chat` stops strictly below `Slider0`). |
| Chat line formatting (`StrRes.ini` `100005..100018, 100166`) | `Conquer.exe` `0x47c9cd`/`0x47b74e`/`0x47ac60`: magenta `[Talk]`/`[Whisper]`/`[Friend]`/`[Team]`/`[Guild]`/`[System]` or green `[Tips]` tag with no space after `]`, `<sender> speaks to <recipient|All> : ` white/green segments, and yellow message body (`sender == "SYSTEM"` strips `SYSTEM:`). | Extracted `format_chat_segments` in `world_ui.rs` with unit tests (`chat_segments_match_native_5065_tags_and_speaks_to_format`, `broadcast_button_stays_above_slider_and_chat_stays_below_it`). |
| Status and inspection Battle Power badges | Conquer 0x44a106, 0x43f8fe and 0x4a2fdb use an initial digit position of 37 minus seven times the digit count, a 12 px advance (40 times 0.3) and y=30 relative to the frame. | Status uses CountB and inspection uses CountK (CountR artwork). The 17×24 px cropped glyph dimensions are fitted to the supplied screenshot. |
| Equipment preview painter order | `Conquer.exe` `0x4670d8` & native UI painter order: UI widgets compose sequentially rather than global scalar depth-reordering. | Removed global `Draw.sort_depth` sorting from `renderer::present()`, sorting only `world_objects` (`order_world_objects`) before appending `world_overlays` and `ui` (`ui_depth_passes_keep_portrait_after_hud_background`). This keeps `draw_portrait` (`depth_write: true`) strictly after `@hud` (`depth_write: false`) so the Equipment character preview is never clipped behind the HUD window. |
| Heaven Blessing `+50` Stamina overlay (`Progress47`) | `Conquer.exe` `0x436338`, `0x435590`, `0x4670d8` (`CMyProgress::Show`), `0x4b591f`: `Progress46` (`[8, 70]` at `[42, 685]`) draws `0..100` stamina bottom-up; `Progress47` (`ProgressForce2.dds`, `32x32` yellow `(240, 252, 80)`, `[8, 35]`) overlays `101..150` bonus stamina from the top of the tube (`[42, 685]`) downward as bonus stamina increases and shrinks from the bottom upward toward `685` as spent. | `vertical_slice(..., top_down: bool)` supports both bottom-up (`Progress46`) and top-down (`Progress47` via `vertical_top_down` anchored at `[42, 685 + shift]`), scaling `32x32` -> `[8, 35]` with `FilterType::Nearest`; `stamina_text` reports `Stamina: {stamina} / 150` when Heaven Blessing bit `1 << 33` or `stamina > 100` is active (`progress47_scales_32x32_bonus_stamina_into_8x35_slot`). |
| Status Skills tab (`Dialog9`) level marks | `Conquer.exe 0x44ee4f` (`GUI.ini [163-1166..1171]`): draws `proficiency_marks` next to each of the 6 visible skills (`x = 120`, `y = 188 + i * 38`) and omits `Elementary` / `EXP` on fixed `need_exp == 0, level == 0` skills. | Added `proficiency_marks(skill.level)` rendering in `Panel::Skills` and omitted `Elementary`/`EXP: --` in `skill_text` when `experience == 0 && skill.level == 0`. |
| Path Finding (`[0-304]` / `[0-305]` / `[path_auto]`) | `Conquer.exe 0x4b369d` (`MapDestination.dat`, seeded `0x2537` decryption), `0x413470` (`[0-304]` `path_auto` button with baked label), `0x411ee1`/`0x412377`/`0x412638` (`path_title`, `path_target` rows at `170x32` with white labels at `+0x1f`, `path_bottom`), `0x411f8c`/`0x4127a4` (`path_menutitle` `170x17` left-cascading hover submenu + left-side `mark` tooltip), `0x46dc43 case 0x87`, `0x476f01 case 0x478/0x479`, `0x4aae42`, `0x4d6fb3` (`3DEffect.ini [autorun]` / `[autorun_end]`, auto-contact `npcid`, `StrRes 11125/11127/11128`). | Upgraded `world_ui` to use native `path_auto`/`path_title`/`path_menutitle`/`path_bottom`/`path_target` art, hover-cascading left submenus, left-side `mark` hover tooltips, and direct-category clicks; `main.rs` chunks routes >256 cells, blocks dead/unreachable paths, plays `autorun`/`autorun_end` via `renderer::draw_overlay_effect`, and auto-contacts destination NPCs on arrival. |
| Region Name Banner & Minimap Label (`ini/region.ini`) | `Conquer.exe 0x482579` (`ini/region.ini` 13-field table), `0x482739`, `0x48e18a` (inclusive rect bounds), `0x48e20d` (`ProcessRegion`: type `4` sub-regions with `3000 ms` dwell and `600,000 ms` cooldown; type `5` map-wide default on map entry when outside type `4`), `3DEffect.ini` (`TwinCity`, `ReedIsland`, `WindPlain`, etc.). | Added `sandbox-data::region::Catalog`, `region_banner::Tracker`, centered `3DEffect.ini` overlay rendering (`renderer.region_banner`), and yellow-gold `@minimap-region` top-left minimap label (`renderer.minimap_region`). |
| Warehouse bottom `Help` & `Close` (`Dialog18` / `[0-161]`) | `Conquer.exe` `0x423221` (`CDlgDepot::OnInitDialog`, dialog `0xa1` / `Dialog18`) and `GUI.ini`: `[161-1667]` (`Help`, `x=44, y=348, w=46, h=24` -> HUD `[44, 413, 46, 24]`, `Button4`) and `[161-1624]` (`Close`, `x=156, y=348, w=62, h=20` -> HUD `[156, 413, 62, 20]`, `Button3`). | Added `Action::Help` (`Button4`) and `Action::Close` (`Button3`) to `Panel::Warehouse` in `world_ui.rs`, cleared `bank_focus` on close, and returned a warehouse help notice (`warehouse_includes_native_bottom_help_and_close_buttons`). |

Remaining verification boundary: automated unit tests and Windows GNU build cover parsing, packet handling, tooltip/slot/status/badge/Progress47 alignment logic, UI painter order, chat formatting and slider/broadcast layout invariants, notice deduplication/flash/expiry, and mode-4 isolation; interactive visual checks against the live server remain pending.

## Social & Multiplayer Windows (December 13)

Implemented native social/multiplayer panels in `crates/sandbox/src/world_ui/social_panels.rs` & `social_input.rs` (replacing `Action::Unavailable` for footer `Friends`, `Guild`, `Trade`, `Team`, `Messages`, and footer chat controls `SendChat`, `ChatChannel`, `ChatRecipients`, `ChatLog`):

- **Friend List (`GUI.ini` 160) & Friend Info Card (209)**: `Friend`, `Mentor`, `Enemy`, and `Partner` tabs, online/offline styling, `Add` (target-pick), `Info` (`1010/140` -> `2033` card), `Whisper`, and `Delete`.
- **Team (`GUI.ini` 141) & Teammate Strip**: `Create`, `Join` (target-pick), `Invite` (target-pick), `Leave`, `Dismiss`, `Kick`, `Options` dropdown (`Forbid Join`, `Close Money`, `Close Item`), and right-edge teammate portrait/HP strip.
- **Guild (`GUI.ini` 133) & Guild Member Popup (257)**: Guild overview (`1106`/`1107`), silver `Donate`, `Bulletin` edit (`1004/2105`), `Members` popup, `Join`/`Leave`, and live overhead `character.guild` / `character.guild_rank` synchronization in `app/network.rs`.
- **Trade (`GUI.ini` 139)**: Dual 20-slot grids (`mode == 2` `1008` partner items), silver/CP inputs, `Accept`/`Close`, and bag right-click to add items while open.
- **Whisper / Messages (`GUI.ini` 232/238), Minimized Head, Black List (239) & Footer Chat**: Footer composer, Whisper popup with `Minimize` (renders a clickable minimized head with unread badge), and local `Black List` filtering. See [PK and chat](pk-chat.md) for the December 14 controls.
- **Player Booth (`GUI.ini` 233/234) & Price Modal**: `Vend` action (`1010/111`), buyer view (`1009/21`, `1009/24`), owner view with bag right-click Silver/CP price modal (`1009/22`, `1009/29`), item removal (`1009/23`), `Hawk` (`1004/2104`), and `Close` (`1010/114`).
- **Target-Pick Mode & Incoming Request Prompt**: Clicking `Add Friend`, `Add Partner`, `Invite`, `Join`, or `Trade` enters target-pick mode (left-click human player sends packet; right-click/Esc cancels). Incoming requests show a nonmodal top-center `Accept`/`Decline` banner.

Unit tests (`footer_social_buttons_map_to_real_panels_and_channel_cycle`, `social_ui_state_and_channel_labels_work_headlessly`) verify button wiring and channel cycling; live multi-client visual/gameplay checks against the running server remain pending.

## Equipment Portrait, Double-Click Unequip, Red Tooltip Requirements & Shield Icons (December 13 Follow-Up)

- **Human Equipment Portrait While Ghost (`character.rs`, `online_world.rs`, `renderer/frame.rs`)**: `Character::load_online_human` strips ghost transform `98`/`99` and `0x400` flags into `portrait_character` so `Renderer::draw_portrait` continues rendering the hero's human body and equipped gear while dead/ghost.
- **Equipment Double-Click Unequip (`world_ui/input.rs`)**: `View::release_at` preserves `last_item_click` across click-latch on equipped items (`item.slot != 0`) so a second click within `400 ms` cancels the latched drag and runs `item_command(id, None)` (`1009` action `6`).
- **Red Unmet Item Tooltip Requirements (`item_catalog.rs`, `world_ui/render_compose.rs`)**: `Catalog::tooltip` and `Catalog::offer_tooltip` accept `Option<&sandbox_net::state::Snapshot>` and color unmet `Class` (`profession_meets`), `Weapon Skill`, `Level`, `Sex`, `Strength`, `Agility`, `Vitality`, and `Spirit` requirements red (`[255, 48, 48]`) in both inventory and shops.
- **Shield Icons (`item_catalog.rs`)**: `floor_path` and `icon_key` include `900` in dyed-prefix resolution and fall back to `3_000_000 + kind` so `SteelShield` (`900xxx`) and other dyed-only icons resolve their `ItemMinIcon.Ani` art instead of `Default.dds`.

## December 14 UI Layering, Revive Cursor & Hotbar `Ctrl+F1..F10`

- **Inventory Occludes Path Finding (`world_ui/render.rs`, `layout.rs`, `input.rs`)**: The top-right `Path Finding` button (`path_auto`) is hidden and excluded from `buttons()`/`contains()` while `self.inventory` is open, and opening Inventory closes any open pathfinding menu (`path_open = false`).
- **KO Counter & Autorun Overlay Under UI Windows (`renderer/frame.rs`)**: `draw_kill_counter` and the hero's `autorun_effect` render before `@hud` so Options, Inventory, Status, Shops, and Social panels draw over them. The autorun effect is drawn at the hero's feet at 100% ([screen effects](actors-combat.md#effects-placed-on-the-screen-december-25)).
- **Revive Hover Cursor (`world_ui/mod.rs`)**: `Action::Revive` and `Action::ReviveHere` are included in `keeps_normal_cursor` (`revive_buttons_keep_normal_cursor`).
- **Hotkeys** in `app/events.rs` use `hotbar_key_index` so `Ctrl+F1..F10` activates only occupied hotbar slots. Empty slots have no fallback action.
- **Sitting Stamina Recovery (`MsgServer.exe 0x41d7a2`, SHA-256 `38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`)**: Verified in `MsgServer.exe` `autoheallife_timer`: when alive and below max energy, sitting (`pose == 0xfa` / `250`) recovers `+10` stamina every `1 s`, whereas standing recovers `+3` stamina every `2 s` (`+1.5/sec`). Fast stamina recovery while sitting is authentic original 5065 server behavior.

## December 14 Crafting Windows, Repair Cursor, Minimap Label & Logout Button

- **Crafting Windows (`world_ui/crafting.rs`, `layout.rs`, `render_compose.rs`, `input.rs`)**: Added `Panel::Improve` (`Dialog26` / `GUI.ini [0-211]`, opened by `npc.kind == 6` `ArtisanWind`), `Panel::Enchant` (`Dialog55` / `[0-105]`, opened by `1010/116 data=1091`), `Panel::CraftItems` (`Dialog54` / `[0-278]`, opened by `1010/126 data=2` with `ini/fuse.ini` `Conquer.exe 0x4b2c03` `Preview` calculation), and `Panel::Compose` (`Dialog51` / `[0-275]`, opened by `1010/126 data=1`, drawing `Image510` minor/stone slots at `(136, 65+50)`/`(136, 65+96)` and `Image511` `+5..+8` slots at `(44, 65+134)`/`(92, 65+134)` per `Conquer.exe 0x41ae5c`/`0x41b1a2`). Supports inventory drag-and-drop, right-click slot assignment, slot removal on click, tooltips, automatic pruning on inventory changes, and native durability checks (`Conquer.exe 0x42dd4f`/`0x4b1e56`/`0x4b1f48`, `MsgServer.exe 0x451d66`: `(cur / 100) < (max / 100)` posts StrRes `10373` `"The item needs to be repaired before upgrading."` as a top-left `[System]` notice above status icons and blocks placement/submission).
- **Shop Repair Hammer Cursor (`world_ui/input.rs`, `app/events.rs`)**: `repair_cursor()` remains active everywhere in the game window while shop repair mode is toggled on (until clicking Repair again, right-clicking, or closing the shop).
- **Minimap Region Label (`renderer/frame.rs`)**: Removed the duplicate dark `labels::write_sized` pass that triggered `labels.rs`'s `< 32` bright-grey shadow offset; a single yellow `write_sized` pass renders the label with its crisp 1px black shadow.
- **Native-Matched Logout Button (`world_dialog.rs`, `labels.rs`)**: Positioned at `[108.0, 73.0, 58.0, 23.0]` aligned with `OK`/`Cancel` and built by cropping transparent DDS padding on `Button0` (`OkBtn.dds` / `OkBtnClick.dds`), 3-slicing its opaque bounds to `58x23`, and drawing direct serif `"Logout"` text (`logout_button_frames_match_native_ok_button_frame_at_58x23`).

### Inspect equipment cursor (December 15)

Rechecked the frozen hashes in docs/pk-chat.md and the cached REA 7.1.0
decompilations. Conquer.exe 0x4393da posts message 0x464 with selector
0x5e and the checked state of Button411. At 0x46ba10 case 0x5e the client
sets the cursor mode at +0x90140 to 0x14, or clears it if still in that mode.
MsgServer.exe 0x45d64a case 0x75 looks up the type 1010 target at wire
offset 8. The client continues to handle mode 4 equipment separately.

The owner specified the input priority. Right-click consumes the active
cursor before skill or item handling. Ground presses proceed through ordinary
movement and jump handling. An unmodified remote player click takes the
existing single inspection path before attack handling. Shift-click still
addresses chat. Cursor dismissal is local and sends no packet. Exact native
mouse dispatch and live two-player interaction remain unverified.

### Clearing the selected footer skill (December 15)

For the same Conquer.exe hash, REA 7.1.0 shows 0x46ba10 assigning the
selected ID at +0x9007c and loading MagicSkillType%d into +0x6eb40.
At 0x473444, with +0x90050 active and release outside the +0x6bf20
window, the client checks the original point (+0x90054/+0x90058) inside
the +0x6eb60 window and the release outside it. It calls 0x465653 on
+0x6eb40 and zeros +0x90088, +0x9007c and +0x90084. This clears local
selection. No server action is needed to clear it. Received skill ownership,
XP availability, inventory and shortcuts are unchanged.

The rewrite uses the existing six-pixel HUD drag threshold on GUI 130-1022.
An ordinary click toggles the tray. Per the owner's clarification, any
in-world release clears the slot, even over actors, NPCs or items. HUD
elements including dialogs and the minimap protect the selection. The test covers
click, drag capture, cancellation and floor release using the HUD fixture.

## December 18 window overlap and text input

Shared panel rectangles now control both world input blocking and status
icon occlusion. The trade, Guild, booth, team and mentor reward panels
use the same bounds as their background controls. Crafting panels use
their individual sizes. The GPU and bitmap passes and tooltip lookup
all receive the same filtered status cells.

Editable bank and GUI290 purchase amounts now use the text cursor.
The total-cost confirmation has no editable quantity. See the quantity
handlers above and [trade GUI 137](inspection-trade.md). Controls 1570
and 1573 use the text cursor only while editable. A server confirmation
for silver or CPs clears that draft and releases its focus. Accepting
the trade locks both fields. These are local presentation changes.
Conquer 0x466750 and 0x466822 and MsgServer 0x4844ce still govern
the two currency flows. No new currency request is generated.

The Windows snapshot export produced 167 images. Its checks included
covered status cells on Friends, Trade, Booth, Status, Compose and Guild,
an uncovered icon beside Settings, the Guild announcement field and
trade field focus before and after synthetic acknowledgements. This
does not establish live trade settlement or original-client pixel parity.

### NPC dialog stacking

The [2031/2032 interaction rules](online-client.md) continue to apply.
The NPC page receives pointer input before ordinary panels. Drawing now
places it above those panels and below confirmation dialogs. Covered
controls lose hover while captured drags keep the actual pointer
coordinates. Escape closes the NPC page before an ordinary panel.
Focused NPC text input takes precedence over an underlying editor.
Modal windows block NPC typing, IME commits and wheel input. Leaving
the window, losing focus or replacing the page cancels a pending click.
These changes are local. No additional contact or reply is generated.

An offline Windows GPU probe in private-validation/dialog-gpu-18 used
the real dialog artwork and solid test layers. At (670,75) the green
background showed through the translucent NPC page, an opaque confirmation
covered it, and the frontend overlay path drew over the confirmation.
At (670,174), outside the page, the background stayed unchanged.
The pointer fixture covers losing and restoring a status tooltip without
moving the cursor. This verifies the rewrite's layer order. An interactive
comparison of overlapping windows with the original remains open.

## December 18 communication windows over equipment

The original chat entry points (Chat.dll 0x10006981 and 0x10006b1a,
event 0xd4 through 0x1000932a) are documented in
dec17-casting-whispers-crafting.md. The rewrite's window ordering here
follows its pointer priority. Exact native overlap remains unverified.
This is local drawing and hit testing. No chat packet or server action
changes.

With item slots active, open communication windows including Help use a
cached transparent layer above the animated slots and portraits. NPC
pages, confirmations and pointer overlays retain priority. The avatar
strip alone needs no extra texture. The headless trade and inspection
fixture checks broadcast hover inside the battle power rectangle, visible
overlay content and removal of the layer when the window closes.

## December 18 floor items and cursor priority

Rechecked both SHA-256 values in [PK and chat](pk-chat.md) and reused
the frozen REA evidence for Conquer.exe 0x493a94 (MapItemIcon centering),
0x4dce50 (1101 construction) and 0x4dcfac (reception). The original
server requires the player on the item's tile. The 20-byte 1101 packet
has identity, type, X, Y, color and action at 4, 8, 12, 14, 16 and 18.
Action 1 adds a drop, action 2 removes it, and outgoing action 3 requests
pickup. Incoming action 3 identifies the picker for animation. See
[protocol evidence](protocol-packets.md) and [pickup timing](actors-combat.md).

The renderer publishes the centered bitmap rectangles only after a
successful world presentation, together with the camera and zoom.
An update can invalidate a rectangle immediately. A newly received drop
must first draw, even when its texture is cached. Selection uses half-open
rectangles and resolves overlapping drops by tile sum then identity.
Hover and ordinary left click share the rewrite's existing priority of
actor, floor item, then NPC. Ctrl bypasses drops. Shift keeps its separate
facing and addressing behavior. Peace and Capture retain the ordinary
cursor over attackable actors. This order and the rectangular hit area
are local consistency choices. Exact original overlap rules remain open.

The client compares identity, type, tile and color before walking, while
waiting for arrival and when preparing the request. The existing movement
epoch, map, displayed arrival and cancellation checks still apply to both
item pickup and booth visits. Server acceptance and floor removal remain
authoritative. No server code or wire layout changed.

An offline Windows GPU check in private-validation/floor-gpu-18 used
map 1002, tile (433,377), kind 1088000 and the resolved
data/MapItemIcon/1080020.dds. At 1×, 1.5× and 2.5× zoom it compared
paired readbacks at the same animation time with and without the item.
The centroid of changed pixels selected the expected ID in all three
cases. Pending zoom input preserved selection against the displayed
frame. Replacing the ID at the same tile with the same artwork
invalidated selection immediately. This check used synthetic drops
without a connection. Live pickup and interactive cursor checks remain open.

## December 18 minimap bounds and display scaling

The frozen hashes in [PK and chat](pk-chat.md) were rechecked. The
Check43 visibility and region evidence above and the [Guild War minimap
check](gameplay-followup.md) cover Conquer.exe 0x435590, 0x437cdc and
0x48e20d, MiniMap.Ani, Control.Ani Button00 through Button02 and region.ini.
Window resizing and display scaling are local to the rewrite. They do
not request map or team updates from MsgServer.

The 753×512 Twin City image previously extended past the left and bottom
edges of a 640×480 window when expanded. The renderer and pointer now
share a top-right rectangle. The map keeps its normal dimensions where
it fits and otherwise shrinks proportionally to stay above the full-width
footer. The marker projection and clipping use that same rectangle.
Region text uses measured font advances, moves below the two controls
if needed, and is rasterized again after a display scale change. These
are compatibility choices for resizable windows.

### December 21 minimap controls

After rechecking both frozen hashes above, REA 7.2.0 showed that Conquer.exe
0x486552 and 0x4c8a5c read and write one mode at +0x14. The handlers for
controls 0x4af and 0x4b0 appear at 0x5347ac and 0x5347c4 in the message table.
0x46e35e initializes Control.Ani Button01 and Button02. At 0x47950f zoom
changes mode 1 to 0 with Button00, and every other mode to 1 with Button01.
The instructions at 0x479550 change 2 to 0 and every other mode to 2,
leaving the zoom artwork alone. These are local display changes with no
MsgServer packet.

Conquer.exe 0x4852ed and 0x485311 use the numeric MiniMap.Ani section.
The four-frame path selects the camera crop (0, 0x485461), fitted view
(1, 0x485681) or expanded image (2, 0x48584c). With fewer than four frames
the renderer temporarily uses mode 4 (0x4853dd), drawing Frame0 at its
own size at the upper right with alpha 0xaa, then restores the mode.
This explains why map 1038 keeps its dimensions through either control.
0x485b9d uses 0x4863b3 for positioning the hero sprite from [hero] Frame0.

On December 21 a private hidden Windows build scheduled redraws explicitly
and called the left mouse handler on the live visual20 fixture. The rendered
sequence was fitted, expanded, fitted, expanded, cropped, fitted. At 1366×768
the crop started at (1196,0) and the hero's 16×16 rectangle started at
(1273,56), centering it in the 170×128 crop. No movement packets were sent
by these clicks. This checks draw geometry and input handling without
testing desktop focus or physical mouse delivery.

A follow-up sent Windows mouse messages to that hidden window. Pressing
and releasing at (1354,10) expanded the minimap. At (1334,10) the zoom
control restored the fitted view. Both controls consumed the clicks even
though the camera could pick ground tiles underneath. The movement count
stayed at zero before the [jump checks](movement.md#december-21-server-movement-check).

The live UI export exposed an assumption in the artisan check. It uses a
club (480239) and two gems (700003 and 700013) independently of the bag.
The shared developer export now prepares these icons and shop 3's icons
for both snapshot and live checks. The live run and the regular Windows
snapshot export produced byte-identical synthetic-artisan.png files. The
panel showed the club and gem artwork. All 36 item identities, kinds,
slots and colors matched on the next login.

The hidden Windows GPU run in private-validation/minimap-gpu-18b
used map 1002 with the offline HUD and a 640×480 logical viewport at
100% and 150% scaling. The first run showed the region name crossing
the server banner. The renderer now uses the measured banner size to
place the name below it when they overlap. Both corrected readbacks
show separate lines. With the map expanded, x=3 at y=240 and y=434 at
x=300 hit the map. At the same respective coordinates x=0 and y=435
missed. Collapsing the map released the center. No live game connection
or physical monitor switch was used.

### Input over an expanded map

On December 21 the owner confirmed that the original minimap image
passes clicks through to the scene. The frozen client has distinct
button handlers at 0x47950f and 0x479550. World input at 0x46b88a uses
0x48208c to pick a cell and 0x4a64f3 to request a jump. The rewrite now
uses one button hit test for click capture and held movement. The image,
region text and markers do not claim presses. Wheel zoom and inventory
drops still require uncovered ground. No movement packet layout changed.

After a physical test reproduced the issue, a private Windows client posted
mouse messages to its own 800×480 window on the isolated original server.
Over the expanded image a normal click at (432,256) stepped to (448,444)
and Ctrl-click at (368,224) jumped back to (447,444). Over the small
image Ctrl-click at (656,112) produced a server echo at (447,436).
Both buttons changed views without sending movement. A fresh admission
after the return confirmed the fixture's original (444,453) and all 36
item identities, kinds, slots and colors.

The HUD draws teammate portraits above the minimap. The rewrite now
rechecks the current control at right click and lets a valid
[sort 6 portrait target](sash-training-combat.md#team-targeting-and-rapidfire)
take precedence over the minimap underneath it. An active press, drag,
modal or covering NPC page excludes that target. The minimap buttons
block spells directed at the terrain. See the [team strip](item-lock-team.md)
for Conquer 0x4d920a and the owner-requested y=192 placement, and
[target selection](actors-combat.md) for 0x478bb2, MagicType.dat +36
and MsgServer 0x476bd8. The existing 1022/21 cast path retains its actor,
skill and range checks.

For left clicks, NPC pages and minimap controls now handle the pointer
before furniture and vending. A held minimap button also blocks world
input when dragged away. The release destination for inventory drops
and footer bindings must be inside the logical viewport on uncovered
ground. No furniture or item packet changes are involved. The existing
[furniture checks](inventory-settings-guild.md) apply at Conquer 0x4457be
and MsgServer 0x482f8e, 0x44fdba and 0x44f1ef. Priority during overlap
is a local consistency choice based on the rewrite's drawing order.

The hidden Windows GPU check in private-validation/capture-gpu-18
exercised the window event handler at 1366×768 with no session.
Furniture removal stayed armed through a synthetic NPC page, minimap
body clicks, expansion and a button release over the scene. A wheel
event during that press left scene zoom unchanged. Outside coordinates
failed the floor test. An exposed ground click consumed the mode.
This covers pointer routing only. The test sent no furniture command.

## Phase 2 interface checks, December 21

The Windows offline window received physical Ctrl+1 through Ctrl+7 presses
through the normal key handler. All seven selected the expected channels
and preserved the draft. See [the shortcut evidence](dec16-interactions.md)
for the distinction between the rewrite and configurable original bindings.

The [world UI replay](tools.md) writes `interface-sizes.json` and six logical
canvas images per viewport. With the private native equipment snapshot,
30 control centers passed at each of 800×600, 1024×768, 1366×768 and
1920×1080. Each check verifies HUD containment and hover, suppresses hover
with the NPC coverage flag, then restores it without moving the pointer.
Coverage includes all ten shortcut cells, chat, the experience bar, both
volume sliders, the music switch, warehouse input, inventory, shop offers,
trade fields and buttons, and broadcast confirmation. These probes never
submit a transaction. The 800×600 case uses physical input coordinates
and exports the 1024×768 logical canvas before GPU scaling.

The Windows run in `private-validation/ui-review/phase2-02` preserved all
176 existing top-level PNGs from `channel21-focus` byte for byte. Selected
settings, broadcast, shop, trade and inventory regions matched after
accounting for anchoring. In the footer region (125,700) sized 760×68,
1366×768 differed from 1024×768 at 31 partially transparent pixels over
the extended backing. No fully opaque reference pixel changed there.

For previous server sessions see [trade settlement](inspection-trade.md)
and [banking, storage and shops](dec16-online-transactions.md). The
[original Cuckoo hover](actors-combat.md#cuckoo-threshold-check) is a
specific reference. Exact original overlap, tooltip placement and live
notification timing across all resolutions remain unverified.

### Online interface matrix, December 26

A hidden Windows client ran against a disposable copy of the supplied
server. The private probe used the normal pointer, mouse press/release,
panel and channel handlers. It invoked the screenshot request directly.
No physical key press is inferred from these calls. The logs and JPEGs are
under `private-validation/server-lab/ui26x/b/`.

At shop 3 on map 1002, the character bought a Stancher. The following
captures show Status and Inventory together, a focused draft after a
channel shortcut, then Settings alongside Inventory. Pointer coordinates
are physical pixels. The 164×72 tooltip origin uses logical HUD pixels.

| View | Pointer | Origin | Hover | Chat | Settings |
| --- | --- | --- | --- | --- | --- |
| 800×600 | 627,36 | 710,68 | 3022858865 | 3022860936 | 3022861590 |
| 1024×768 | 802,46 | 710,68 | 3022826493 | 3022828576 | 3022829197 |
| 1366×768 | 1144,46 | 1052,68 | 3022869141 | 3022871469 | 3022872173 |
| 1920×1080 | 1698,46 | 1606,68 | 3022881743 | 3022883827 | 3022884465 |

- The [original arrow hover samples](#inventory-hover-placement-on-december-26)
  show the tooltip anchored to the slot. On the rewrite at 1366×768,
  moving from (1144,46) to (1154,51) kept the origin at (1052,68).
  Hovering the first item in row two moved it to (1052,111), the same
  43-pixel pitch. Capture 3022931431 shows the second row.
- Closing Inventory with I removed the tooltip and allowed world input
  at the stationary pointer. Opening it again restored both tooltip and
  blocking. Widening 1024 to 1366 while over the slot freed the original
  position (802,46) and the new slot blocked input at (1144,46).
- The chat field took focus on click. Each edit appended ICEO to the
  unsent draft. Selecting channel 2003 preserved focus and text. The
  probe cleared focus before using the panel shortcuts. At the center
  of each viewport O blocked world input, and closing Settings restored
  it with Inventory still open. The screenshot notice appeared while
  online. Help and Close remained readable under welcome chat.

#### Cuckoo and screenshot timing

The [original Cuckoo observation](actors-combat.md#cuckoo-threshold-check)
records a white +149% line at 149 Battle Power. The old original JPEG/PNG
was unavailable for a pixel comparison. The current probe had 129 Battle
Power. The test weapon staged in the lab did not appear in the received
equipment. Twin City guards and Pheasants interfered with the control, so
the final run used a passive Cuckoo at (58,106) on map 1010 and a player
at (60,108). A hidden window reporting zero viewport size was excluded.

After restarting the probe, captures in `ui26x/cb/ScreenShot/` show a
white +129% line above Cuckoo without a star or low-power warning at all
four sizes. This agrees with the original client rule at 0x4b7d4f and
the original observation after accounting for the power difference.
The 800×600, 1024×768, 1366×768 and 1920×1080 captures are 3023496394,
3023463343, 3023499289 and 3023502112 respectively.

At 1024×768 the stationary pointer at (384,267) hovered Cuckoo. Settings
blocked the hover in 3023492696 and closing it restored the line in
3023493634. A separate click on Close at (600,560) had ground tile
(69,110) underneath. The click closed the panel. The player remained
at (60,108) in the session and in SQL after logout. In `cb/log.txt`
the last screenshot request at 108870 ms had a notice at 108974 and
121996 ms and none at 124287 ms, consistent with the 15-second timer.
These checks use the recorded reference and current online client.
Fresh original-client captures at all four resolutions remain unavailable.

## December 25 parity follow-up

Static REA 7.2.0 on the frozen `Conquer.exe` (`97ccc3276d46...`), `Chat.dll`
(`c7dcbbba0b67...`), and `MsgServer.exe` (`38c676e1db7e...`), paired with
side-by-side video review of the original client and the rewrite,
established the following HUD and panel parity fixes:

- **F1–F10 hotbar consumable tooltip** (`0x46eab4` case `3` -> `0x46fa94`,
  `0x4b2a3b`): counts matching bag items (`param_3`), shows `Amount: <cur>`
  for usable `10xxxxx` items, and appends `Remaining: <count>` (`StrRes`
  10105) in red (`#FF0000`) when `< 4` or white (`#FFFFFF`) when `>= 4`.
- **Whisper strip arrow `CSConceal`** (`Conquer.exe` `0x408933` / `0x408b77` -> `0x4a32bc` / `0x4a3292`,
  `Chat.dll` `0x100083a1` / `0x100083aa`, `Control.Ani` `[CSConceal]`):
  renders `CSConcealClick.dds` when pressed with no rectangular highlight
  box, and `Chat.dll` vtable `+0x28` (`0x100083a1`) returns `*(byte*)(this + 0x10) == 0`
  (no unread check), so `CSConceal` cycles frames every `100 ms` continuously
  while concealed until clicked again.
- **NPC dialog hover cursor** (`0x4593b6`, `Dialog23` / `DialogTask.dds`):
  options are drawn directly with `CMyBitmap::ShowStringEx` (turning red
  `0xff0000` on hover) rather than `CMyButton`, so hovering choices keeps the
  normal sword cursor; only the `Close` button (`+0x2ea0`) uses the button
  hand cursor.
- **Equipment panel nobility & 3D portrait** (`0x44c398`, `0x44cbcc`, `0x4ad244`,
  `GUI.ini` `[135-1566]` / `[135-1619]`): draws `nob_<Rank>64` at `(45, 145)`
  and `nob_<Rank>Font64` at `(92, 124)` including rank `0` (`White`), places
  `Image160` at `(96, 368)`, and renders the 3D character via `0x4ad244` with
  feet anchored at `(120, 345)`, fixed `nScale = 150` (`1.05` C3 projection
  scale, `1.5×` world scale, not auto-fitted to bounds), and `-15°` tilt.
- **Drop item confirmation (`Dialog15`, `GUI.ini` `[0-158]`) & predicate**
  (`Conquer.exe` `0x478203`, `0x41cbaf`, `0x41ce12` mode `0x10`, `0x47a964`,
  `0x4b3512`, `0x4b344e`, `0x4d0678`; `MsgServer.exe` `0x451d42`, `0x4636aa`):
  blocks suspicious (`StrRes` 11172), locked, and `itemprice.ini >= 1380`
  (`StrRes` 11162) items outright; shows `Dialog15` without a dark viewport
  dim, centered yellow `"Are you sure you want to drop it?"` (`StrRes` 10372),
  and `Button150`/`Button151` only for Refined/Super gems (`700000..=700100`
  `% 10 >= 2`), Unique/Elite/Super gear (`kind / 100000 <= 9 && % 10 >= 7`),
  `710000..=719999`, `1088000`–`1088002`, `721509`–`721511`, `1100003`/`6`/`9`,
  upgraded/socketed/blessed/enchanted items, and `flags & 1` monopoly items.
  Ordinary potions, skillbooks, `SmallCPCard`, `MoonBox`, Normal gems, and
  Normal/Refined un-upgraded gear drop immediately.
- **Footer chat input history cycling** (`0x457198`, `0x456725` `WM_VSCROLL`
  `0x115`): `CDlgTalk` retains up to `20` (`0x14`) deduplicated MRU sent
  messages per session and cycles older/newer entries with Down/Up Arrow while
  `[145-1542]` is focused.
- **Full-HP/MP hotbar consumable use** (`0x474f7f`, `0x4b108b` `case 0`,
  `0x437c46`; `MsgServer.exe` `0x4626bc`): `0x474f7f` still triggers the
  9-frame `ItemUse` hotbar animation whenever a bound bag item exists, while
  `0x4b108b` refuses with `"Your HP is full."` (`StrRes` 10462) or `"Your MP
  is full."` (`StrRes` 10463), plays `sound/error.wav` instead of the item
  drink sound, and sends no `1009/4` packet.
- **Click-toggled EXP readout** (`0x46eab4` case `0` -> `0x482c1c`,
  `0x482c3d`, `ini/info.ini` `[ExpShowPos]` / `[FontSize2]`): hovering the
  EXP bar does not show a dark tooltip box; clicking toggles a persistent
  bright-green (`#01F546`) `EXP: %.3f%%` label at `(275, 675)` (plus a
  2-second `+<delta>` gain indicator at `(365, 675)`).
- **Item tooltips** (`0x46fa94`, `0x4b2a3b`): 1px `#CCCCCC` border;
  quality-colored titles without a trailing space plus `(<Subtype>)`
  (`itemtype.dat` column 37) for `kind / 100000 < 10` outside `700000..=800000`
  (so `2100097` `SmallCPCard` is neither `Unique` nor `Dura.: 0/0`); weapon
  family prefix in `Weapon Skill: <Weapon>Level <N>`; sky-blue `#8CCEFD`
  for `Magic Atk`/`Magic Def`; mint-green `#7DF983` sockets; all seven
  purple `#C501E7` `ItemAdd` lines (`Ph-Defense`, `Accuracy`, `Dodge`,
  `M-Damage`, `M-Defense`, `Ph-Damage`, `HP`); orange `#F87409`
  `Damage -<N>%`; and `#F3E250` `Enchanted HP: <N>`.
- **Warehouse (`Dialog18`, GUI `161`)** (`0x423221`, `0x423434`, `0x42398e`;
  `MsgServer.exe` `0x484f0b`, `0x48aa35`, `0x48ad5a`): `Withdraw`
  (`Button181`) sits on the left (`x=46`) and `Deposit` (`Button180`) on
  the right (`x=150`). `MsgServer.exe` sends all stored items in one `1102`
  packet (`24` bytes/row, no durability), and the client paginates in
  slices of `20`, displaying `page + 1` at `[161-1626]` (top-left) and
  `ceil(count / 20)` at `[161-1627]` (bottom-left), enabling `Button203`
  / `Button204` only when capacity exceeds `20`, and rendering full
  multi-line item tooltips (without `Dura.`) plus slot quality effects.
- **Equip qualification pre-checks & `1009/3` bag-only removal**
  (`Conquer.exe` `0x4b108b`, `0x4b1713`, `0x4b138b`, `0x4bc08c` ->
  `0x4b0a1c`; `MsgServer.exe` `0x461995` -> `0x462063`): `Catalog::check_equip`
  validates level, sex, Taoist shield exclusion, `STATUS_FLY` (`0x0800_0000`)
  bow/arrow-only weapon/off-hand restriction, off-hand slot eligibility
  (`equip_slot`), `profession_meets` (including `190..195` generic Taoist
  `required_family == 19`), weapon proficiency, and Strength/Agility/Vitality/
  Spirit before sending `1009/4`, applying the verified 5065 reborn bypass
  (`reborn >= 1 && player_level >= 70 && item_req_level <= 70`, with no
  `<= 15` bypass) for both `check_equip` and tooltip requirement coloring.
  `State::item_action` restricts `1009/3` (`RemoveInventory`) to bag items
  (`slot == 0`), matching `0x4b0a1c`, so equipped items (`slot 1..=9`) are
  removed only by `1009/18` and never dropped by a non-native `1009/3`.
- **Death preserves selected footer skill (`Conquer.exe` `0x46ba10`, `0x4751c5` case `0x431`, `0x45fe50`)**:
  `+0x9007c` holds the selected regular footer skill across death/ghost states while
  darkening/disabling casting until revived.
- **NPC dialog portrait placement (`Conquer.exe` `0x4593b6`, `Dialog23`)**:
  `0x4593b6` ignores packet `2032/4`'s `data` position word and renders a `64×64`
  avatar at fixed inner coordinates inside `DialogTask.dds` (works identically for
  both TQServer and Redux `data = 0`).
- **NPC idle and hover/click animations (`RoleView.dll` `0x1000328f`, `0x1000347b`, `0x100034af`, `0x10003648`; `GameData.dll` `0x100036a6`)**:
  `npc.ini` provides `StandByMotion` (`+0x58`), `BlazeMotion` (`+0x5c`), and `RestMotion` (`+0x60`).
  On pointer hit-test or click, `C3DNpc::Draw` plays `BlazeMotion` once (subject to a `20 s`
  cooldown) and returns to `StandByMotion`; after each `StandByMotion` cycle, `rand() % 30 == 15`
  plays `RestMotion` once.
- **Footer chat & recipient editing + `F1`–`F10` dispatch (`Conquer.exe` `0x46dec5`)**:
  `VK_F1..VK_F10` dispatch hotbar shortcuts directly without requiring chat to be unfocused;
  clicking outside an edit control clears text focus, and both `Chat` and `Recipient` fields
  support caret movement (`Left`/`Right`/`Home`/`End`), `Delete`, `Shift+Arrow` selection,
  mouse click/drag selection, and `Ctrl+C`/`Ctrl+V`/`Ctrl+X`/`Ctrl+A`.
  Clipboard access is local to the client. A cut removes text only after
  successful copying. Windows uses the game window as owner for writes and
  checks the allocation size and UTF-16 terminator on reads. Linux runs
  wl-clipboard, xclip or xsel on a worker with a one-second deadline and
  a 32 KiB read limit. If no helper is installed, the worker keeps an
  in-game clipboard. Delayed edits require the same field, text and selection.
- **Center GM notices (`Conquer.exe` `0x4d3bc3` → `0x47c9cd`/`0x47d43b`/`0x47c29f`/`0x47ac60`/`0x47dc9a`/`0x47b563`; `MsgServer.exe` `0x45877c`)**:
  Channel `2011` (`0x7db`, `_TXTATR_GM`) uses a dedicated single-slot center queue outside
  bottom-left chat history, expires after `15 s`, wraps at `x = 100` (width `912` on `1024px`)
  centered vertically at `(height - 142) / 2 - 14 * lines`, preserves server `talk.color`,
  and pulses green (`[0, 119..=255, 0]`) when `style & 2` is set.
