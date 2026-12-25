# Subsystem Invariants and Owner Clarifications

This document preserves the detailed subsystem invariants, owner clarifications,
native binary addresses, wire layouts, and reference-lab constraints moved out of
[AGENTS.md](../AGENTS.md) so that `AGENTS.md` stays concise and readable. Read
the relevant section below alongside its primary topic doc before changing any
subsystem.

## Combat, actors, and skills {#combat-actors-and-skills}

Primary docs: [actors-combat.md](actors-combat.md), [gem-effects.md](gem-effects.md)

- Drop, impact, hit and death sounds follow the native type, weapon and action
  tables ([audio evidence](actors-combat.md#drop-impact-hit-death-and-ko-audio-december-24)).
  Never invent a clip or substitute another action.
- **December 6 combat follow-up**: native pickup `280`, hit `320`, TME terrain
  sequences and status-driven Cyclone timing. Local pickup presentation starts
  after writing the request; never await a self-echo or use the floor item ID as
  the picker. Incoming pickup animations drive remote actors.
- Keep XP-ready and active-buff display clocks separate and reset both on fresh
  character initialization.
- Super gem and target role effects follow actor translation without inheriting
  actor size or facing. Persistent effects loop until received status removal,
  preserving their clocks through movement.
- Camera clamping and zoom picking share the displaced player anchor.
- Active-XP kill extensions are implemented (native `0x4a8e8c`); playback-2
  projectile flight is implemented (assumed 33 ms cadence); playback-0 and
  flag-`0x10` spells show nothing and RapidFire creates runtime playback 98
  despite its absence from the data. The hero plays its skill's intone effect
  (`record+468`) when the cast request is written (native `0x4c48e8`/`0x4c4c9e`);
  the XP extra-time blocks (attribute 22) and the active-XP fire indicator
  (`KOfire01`, with its kill extension) are drawn; full skill visual parity
  remains an explicit gap; never clear server buffs from a presentation timeout.
- **XP-ready window**: status `26/0x10` starts a worker-owned 20-second window.
  The XP bar is raised 10px by owner request. Its shrinking green/yellow/red bar
  is an independent GPU layer, not a full-HUD redraw clock. Expiry sends native
  action `93` once; preserve received flags separately from the expired
  presentation window. Clearing/reinitializing discards its clock.
- **Death, fade, and knockback**: actor status `26/0x800` starts the native
  3.75-second mesh fade; dead spawns must retain death state. Server `132` still
  owns entity removal. Ordinary death uses authored `330 -> 331` (or `336/337`,
  `332/333`, `334/335` by native fall direction), not hit reaction `320`;
  removing status `0x20` plays revive action `180`. Creature knockback flights
  (severity types 2–4, 4/6/8 cells, clips `340-347`/`370`/`371`) follow the
  native thresholds and path rules, and a creature's fall waits the native
  `DieDelay` (300 ms on a matching swing from `ActionDelay.ini`, else 200 ms;
  player victims fall at once); full corpse lifecycle visual parity remains
  pending.
- **Creature bars & targeting**: creature bars start from spawn HP and are red;
  dead actors have no empty bar. Unknown maxima remain unknown even when an
  alive status bar is shown. `Ctrl`-left-click latches worker-paced repeats;
  other actions cancel queued melee/bow requests. Keep
  latency/corrections/server death authoritative and never pace hits on redraws.
  Cancellation stops approach/future attacks, not the finite attack animation
  already playing; retain its presentation clock and finish the committed step.
  Sent attack cues are presentation only, separate from damage; preserve the
  committed clip and defer new locomotion on the worker.
- **Skills UI & selection**: footer Skill and right-edge skill-tray icons/page
  controls keep the normal cursor, per the owner's latest clarification;
  preserve skill tooltips. The footer Skill control toggles right-edge
  physical/magic trays, with XP between them when the received status permits
  it; the status skill page is separate. Use `Magic.Ani` and its native
  50-pixel icon region, excluding padded DDS space. Enabled selection updates
  the footer icon and closes every tray. Self-targeting XP selections activate
  without replacing the regular footer skill. Disabled/passive skills are dark
  and silent in both UI locations, except that a click in the Status Skills tab
  shows any skill's description (owner, December 12); they never become the
  active skill or cast. Preserve the selected regular footer skill across
  death/ghost (darkened until revived), and clear only an unlearned/removed or
  weapon-mismatched selection. Skill and weapon
  rows keep the normal cursor, and the weapon/skill info boxes change only on
  click. Native `1025` proficiency and owned `109`/`110` removal are
  server-driven, not local awards.
- **Wire & actor bounds**: keep native `1014` name count at wire `90` and its
  one-byte tail, 32-byte `1022`, 12-byte `1103`, `1105` count at `16` with
  twelve-byte rows/tail, and `1015`'s two-byte tail. Actor state and appearances
  are bounded and reset across maps/sessions; never derive a remote actor from
  the local preview. Reserve bounded combat history for both local and remote
  fights.
- **Verification boundary**: native creature reception, melee/kill, Phoenix and
  Aegis4 were observed in a separate disposable lab; Hercules remains
  unconfirmed; a sent cast is not success. Remote-player sessions, spell
  effects, complete death/revive and interactive parity remain pending. Do not
  treat synthetic XP-ready images as live proof. The guarded `actors-combat-01`
  probe temporarily equips an existing spare club and restores the sword; inspect
  interrupted copies before retrying, and never promote its combat/XP/equipment
  experiment state to the SQL baseline or working server.

## World HUD, inventory, shops, and hotbar {#world-hud-inventory-shops-and-hotbar}

Primary docs: [world-ui.md](world-ui.md), [actions-hotbar.md](actions-hotbar.md), [protocol-packets.md](protocol-packets.md)

- **HUD layout & gauges**: use `Control.Ani` and `GUI.ini`. Keep the 1024-pixel
  reference column bottom centered, scaling down only when needed; Status stays
  against the viewport's left edge, Inventory right, and independent `Dialog60`
  battle power next to Status. Share drawing and picking transforms and keep
  scene zoom separate. Compose tooltips last and full-viewport modals above
  every panel.
- Original HUD `0x436338` draws `Progress45`, colored gauges, then four `Dialog4`
  rectangles to preserve the authored glass sheen. Use native 74-row gauges
  (36/86 HP widths, 34 MP), and `Frame2` whole-health mode when maximum mana is
  zero. Include all nine equipment slots, including the gourd, in vitals;
  battle power deliberately excludes the gourd. Keep current/max hover labels.
- XP `Progress42` is drawn after the HUD frame; do not merge it with HP/MP. Its
  native size is 92x92 at `0,677`. Stamina uses `Progress46` (8x70 at `42,685`)
  and bonus `Progress47` (8x35 at `42,679`). Attributes `28`/`9`/`5` and level
  changes must invalidate the closed-panel HUD cache. `LevExp.dat` uses seed
  `1234`, a generated 128-byte key and indexed rotation; use `sandbox-data`'s
  reader, never item DAT decryption or the separate `LevelExp.dat`.
- **Footer extension**: the full-width footer uses straight square outer edges;
  do not clip or round its corners. Keep HUD controls in their centered
  reference column, with the right-hand native pattern continued across both
  footer gutters, preserving each row and the gold trim. Do not paste the
  owner's example image or introduce rectangular texture-patch seams. Complete
  the exposed left gauge rim with native gold-rim pixels only; do not reflect
  icons/glass/fills. Footer fill and input use the same bottom-band bounds; do
  not stretch controls or allow world movement/wheel picking through the extended
  opaque footer. Footer buttons such as Status, Items, Friends and Guild
  intentionally have no tooltips (per owner clarification); keep gauge/counter
  and item tooltips.
- **Status pages & attributes**: all four Status pages retain their selected
  tab and dynamic battle-power badge. Proficiency categories use `Control.Ani`
  `Button90`/`91`/`92` and native level marks (`0x46636e` / `0x4663bd`), not
  plain replacement labels or a single rank symbol. Battle power follows
  `0x4aac39` with bounded native `2064` nobility updates, not a constant from a
  screenshot. Do not guess max HP/MP, unsupported combat modifiers or allocation
  layouts. Attribute submissions project native immediate Status feedback from a
  bounded unspent budget; received server stats remain separate and reconcile
  predictions. Do not show a wait/relogin notice or block further point clicks.
  Attribute requests use the bounded queue without the item throttle; never
  retry automatically.
- **Equipment portrait & slot quality**: keep equipment's native frame controls
  and animated C3 idle portrait. Render the portrait on the GPU using its own
  actor depth and scissor, with native attached mesh/PTCL effects and elapsed
  simulation time. Cache the fit across frames and reset it on appearance
  changes; never rasterize/recompose the full HUD each animation frame.
  Portraits draw above slot frames/icons; tooltips and modals stay above the
  portrait. Software portrait rendering is limited to explicit headless exports.
  Equipment portraits use the frontal camera, not world facing/pitch.
- Native quality-slot effects are separate: `effect.ani`
  `FireLight`/`RedLight`/`BlueLight`/`RoyalBlueLight` map to
  Super/Elite/Unique/Refined and animate behind icons at 100 ms per frame.
  Preserve native family filters and slot-7/9 exceptions; cache slot patches and
  advance them on the GPU without full-HUD redraws/uploads. Respect registered
  dyed armor/headgear icon keys, including `1008` color at wire `40` and
  warehouse row color byte `23`. Do not show default flowers for known gear.
  `2100096`/`2100097` CP-card artwork is absent from the frozen English corpus;
  do not claim corrected icons from metadata names or substitute unrelated item
  art as native parity.
- **Bag, drag/drop, floor items, and shops**: keep bag presentation cells
  separate from the ID-sorted ownership map. Added items fill holes;
  removing/equipping an item shifts later cells forward by one while preserving
  order (owner clarification). Never sort/group by type/identity. A drag between
  bag cells moves or swaps them. Inventory/shop/storage item hover keeps the
  normal cursor. Left-click lifts an item; the next left-click drops it, with
  held dragging also supported. Right-click or `Escape` cancels a carried item.
  Validate identity/raw data before dropping.
- Inventory retains original Help/Close/currency art; no invented
  Use/Drop/Off-hand buttons. Native right-click uses action `4` and the normal
  slot (consumables parameter `0`); dragging chooses an explicit slot. Off-hand
  eligibility follows native professions `11..15`, `21..25` and `40..45`. Native
  action `6` requires inventory space and off-hand removal before the main
  weapon. Preserve stale-gesture checks and server-owned item state.
- Floor items wait for native `1101`/action `2`; never delete them on an
  invented client TTL or poll the server per render. Floor art uses native
  `0x493a94`'s centering on both axes. Pickup intents send once after both
  worker arrival and displayed arrival, and cancel on stale item/map/epoch, new
  movement, focus loss or modals. Use original `pickup.ani`. Owner-requested
  drops choose a free tile within the surrounding 3x3 cells, including the
  player's own tile, independently of the cursor (native `0x4b0c40` confirms
  the neighborhood with a directional preference; do not call the requested
  random policy exact native placement parity). `Shift`-click uses worker
  action `79`. Use exact promotion names from `ProfessionalName.ini`.
- `GUI152` shops use native `Button203`/`204` arrows and Repair/Help/footer Close
  art. Only silver shops expose repair mode. Right-click cancels repair without
  an item transaction; server ownership, proximity, cost and durability remain
  authoritative. Shop inventory right-click uses/equips; selling requires
  dropping into a silver shop. Warehouse right-click stores/withdraws;
  shop/warehouse transfers use right-click and cross-panel drag, not invented
  item-action buttons. Silver-shop bag tooltips add yellow `Sell at` with comma
  grouping, using native durability-adjusted `price / 3`.
- Four native above-chat entry icons are visible per owner request (this does
  not establish native notification conditions). Mall opens global CP catalog
  `2888` with `Dialog58` and native buy requests; only that ID bypasses NPC
  proximity. Prices use ItemType field `36`; balances/prices share comma
  grouping. Mall/shop offer tooltips share the colored item detail layout and
  icon, with original ItemType amount/sockets/plus metadata and a yellow
  currency price; offer display records must never enter inventory or network
  state. CP offers open native `GUI290` quantity and cost-confirmation stages
  (`VipInfoBG`/`VipInfo1`/`VipInfo2`, `VipNO02`/`05`/`10`/`Max`,
  `ExeConfirm`/`Cancel`). Quantity is limited by current CPs and 40-slot bag
  capacity, rechecked on confirm. Native `1009` buy count is `u32` at wire
  `20` (`0x4bbf7d`); send one bounded request, never a burst. Item transactions
  use the bounded command queue; do not restore the arbitrary shared 500 ms
  item-request rejection timer. Mentor Reward and Item Lock services remain
  unavailable.
- **Action panel & F1–F10 hotbar**: keep the normal cursor over shortcut cells,
  with the pointing hand over action-panel buttons. Binding sends no gameplay
  packet. Resolve item types to currently owned inventory identities at
  activation; never retain stale identities or turn hotkey use into shop/storage
  transactions. Ctrl+F1 through Ctrl+F10 activate occupied slots only. Keep FPS
  controls in Options. Social actions use worker-owned native `1010/81`.
  Stop mouse-driven GUI checks if the owner is using the pointer; use headless
  exports until the desktop is free.
- Shortcut geometry comes from `GUI130-1021`: native reference origin
  `(90,725)`, 41-pixel column spacing. Share bounds with held/click dragging,
  and retain mouse capture for the entire drag. Action icons keep native
  `+3`/`+5` offsets; item counts use 12px text at top left with a black shadow.
  Full known HP/MP targets silently suppress recovery use (inventory, keyboard
  and right-click shortcuts) without a notice or effect; unknown capacities stay
  unknown. Valid consumable shortcut attempts use `ItemUse`'s nine 50 ms frames
  once, using native `0x437c46` registration `(column+1)*41-101` and HUD
  `top+30`. Keep padded frames; upload once and animate separately on GPU
  without recomposing/uploading the HUD every animation frame. No local HP gains
  or consumption prediction.
- **World banner & time**: world banner bracketed name uses the selected
  `Server.dat` display name, not a fixed Preservation label or the character
  name; cache by formatted content. The window title omits the server name and
  omits an `Online` tag (online is the default; offline shows `Offline preview`). Show native English status fields:
  selected server, worker-owned tile coordinates, matched `1009/27` RTT,
  measured presented FPS and `1033` server calendar with weekday/time (yellow
  italic 12px text). Missing ping/clock stays unknown; never substitute host
  date. The configured private Rust port bridge supplies missing time from its
  server UTC clock as a bounded `1033` account prelude (preserve receive cipher
  and calendar across admission; reference runs opt out with
  `NoServerClock`/`--no-server-clock`). Native time fields are `tm_year`
  (`+1900`), zero-based month, ignored year-day, day/hour/minute/second; advance
  from receipt using a monotonic clock across maps. The session worker alone
  paces bounded ping requests; rendering never writes sockets.

## Online transport, NPCs, portals, and creation {#online-transport-npcs-portals-and-creation}

Primary docs: [online-client.md](online-client.md), [movement.md](movement.md), [movement-timing.md](movement-timing.md)

- **Admission & loading**: `sandbox-net` implements RC5 account login, native
  DH/CFB exchange, admission, user-info and ordered world-entry handshake
  (`74/75/76/77/78/97/130`). Initial online scene loads server equipment/map in
  a background job; cancellation discards pending results without applying stale
  assets to a later session. Live loading reserves progress for CPU assets and
  incremental GPU uploads; use the bounded 4-image preparation channel, drain it
  before world entry, and close it on cancellation/new sessions. Never put bulk
  DDS decoding/upload back into the first world draw or use the offline timer as
  server completion. Live entry waits for NPC readiness, offscreen world/action
  rendering, a completed GPU fence, and an actually presented 100%-bar frame.
  Prepare movement audio and minimaps on the asset worker; share cached fonts
  instead of rescanning system fonts per name.
- `--check-online-warmup` is an explicit private loopback admin/`Test[PM]` GUI
  check (records readiness and 5s idle frames; never run on an occupied account
  or describe as movement verification). `--check-online-world <json>` is the
  headless asset replay check.
- **Map transfers**: in-world server map transfers show the owner's December 5
  native black screen with centered white italic `"Connecting to the server...
  Please wait..."` until destination assets/GPU work are ready. Present at
  least one actual transfer frame; do not add a minimum-duration timer or the
  login loading bar (initial admission still requires its full-bar
  presentation). Pause movement/input during transfer. A movement snapshot can
  precede its queued `World` event: never validate destination coordinates
  against the old map; same-map bounds checks remain strict. Reuse
  character/audio only when the applied server appearance revision is unchanged;
  reuse only actual resident GPU texture paths. A retained character needs one
  destination render/fence, while a new character still warms every action. Parse
  shared ANI/scene catalogs once per map preparation with bounded local caches.
- **Static NPCs & portals**: nearby ordinary static NPCs use a bounded/coalesced
  512-ID store, native `2030` spawn/update and `1010/132` despawn. Model worker
  caches up to 256 appearances per session and ignores stale results after
  disconnect. `npc.ini` / `3DSimpleObj.ini` and `C3`/`Action.dat` supply standby
  visuals; native NPC packed-string count is at wire offset `19` (empty packet
  20 bytes), not Redux's `18`. Preserve unknown fields, ID-based lifecycle,
  elapsed clip timing, and actor-local depth-buffer resets within map painter
  order. Native `0x48cc76` creates the `Exit` C3 effect for DMap portal
  records; wave/flying are decorative effects and must not be substituted for
  portals.
- Portal action `85` sends packed entrance coordinates, never map ID or portal
  index. Check current plus eight neighboring DMap cells in the network worker
  between completed steps. Suppress arrival bounce, rearm after same-map
  corrections, and pause input during destination loading. Do not invent action
  `114`/`146` map-ready packets; native `114` clears interaction state.
- **Movement & interpolation**: online walking/running/jumping use a monotonic
  worker scheduler and native 12-byte walks / 24-byte jumps. UI submits one
  coalesced intent; never put socket writes or movement pacing on redraws. Use
  authored foot durations, bounded 256-cell plans and existing jump landing
  checks. Corrections `108` cancel queued plans, invalidate their epoch, snap
  position and send packed acknowledgement `138`. Own jump echoes confirm rather
  than replay motion. Space/focus loss/modals stop future steps while the last
  sent step finishes. Between network steps, hold the final finite pose until
  the worker advances/clears the step; clamp motion/attachment frames to the
  final authored frame, avoiding epsilon wrap. Retain one previous committed
  movement step and the 20 ms presentation buffer; carry small polling lateness
  within 50 ms or half a clip, reset after larger stalls, and never burst
  packets to catch up. Corrections/transfers clear interpolation history and
  remain authoritative.
- **Inventory/appearance snapshot**: initial inventory uses the native 44-byte
  type-`1008` profile, not Redux's 52 bytes. Keep mode-4 other-player equipment
  out of the local snapshot, bound distinct items to 512, and retain raw unknown
  fields. Online appearance never inherits local weapons, dye, guild/rank or HP.
  Prefer explicit server maxima; the vitals catalog supplies classic display
  capacities from received stats and original item tables for recognized
  profiles. Unknown capacities stay unknown. Retaining server hair for
  coronets/earrings (missing `117`/`118` headgear family) is provisional. Live
  local `1017` attributes and `1008` item additions/updates are coalesced in
  `sandbox-net` with appearance changes prepared on a worker; preserve native
  allocation tails (Talk: 3 bytes; attributes: 12 bytes).
- **NPC dialogs**: use native `2031` contact and `2032` pages/replies (count at
  wire `12`, strings at `13`, three trailing bytes, action `100` finish / `101`
  reply). Bound pages, validate offered links/revisions and GBK input (127 bytes
  max). `DialogTask`/`NpcFace` panel is nonmodal, horizontally centered at the
  top of the viewport, sized to content with two choice columns and at most six
  rows; preserve excess choices using local pages without a scroll/footer hint;
  if no choices arrive, add `See you later` as cancel only. World clicks,
  minimap and wheel zoom work outside it; only focused NPC text input captures
  typing; `Escape` closes the panel first. Choices go below both description
  and portrait. Render 14px text at 2x resolution with word wrapping.
  Descriptions are yellow, choices white, hovered choices red (owner `205800`
  recording); recompute hover after page/scroll changes.
- **Online character registration**: handles `NEW_ROLE` on channel `2101` and
  registration replies on `2100`, then performs a fresh authenticated admission.
  Keep credentials transient, preserve rejection/retry, and never submit
  creation for an existing character. Use only a fresh dedicated creation lab
  for `lab-create-probe`; never the main fixture or its SQL baseline.

## Frontend, login, audio, and display scaling {#frontend-login-audio-and-display-scaling}

Primary docs: [frontend-preview.md](frontend-preview.md), [login-ui-reference.md](login-ui-reference.md), [world-ui.md](world-ui.md), [movement.md](movement.md)

- **Loading screen & streaming**: loading screen shows only its original artwork
  and `Loading` lettering; never add asset names, preparation phases/counts or
  diagnostic text. Animate the lower-center lettering crop independently of
  progress: four dot states loop over 40 authored frames at 30 Hz, including
  during stalled progress. Smooth the visible bar toward actual progress (80 ms
  response), never beyond readiness. Prefetch loading PNGs outside rendering.
  Online scene texture misses use the prepared asset reader on a bounded worker
  (64 requests / 4 results), with small GPU upload batches and nearby prefetch.
- **Offline preview**: keep the offline preview's 3.5-second loading stages and
  asset-readiness gate separate from server responses (`Ctrl+F2` repeats it;
  `--offline --scene` bypasses it). Prepare static artwork with the platform
  `ui-assets` script; never run Flash in the rewritten client. Catalog contents
  come from `Server.dat`, not fixed arrays.
- **Login intro & frontend**: normal launch first plays `loginFlash.swf` sprite
  `11`'s one-shot 27-frame/30-Hz opening before server/account interaction, using
  predecoded local frames; start at first successful presentation and require
  the final frame before unlocking. Do not replay on group changes or return to
  login. Start login background music during the intro and retain the same
  voice into login without restarting; defer interactive page/hover cues until
  unlock. Fill the movie viewport uniformly on the GPU, cropping edges rather
  than letterboxing/stretching. Reflow handoff chrome with the same
  header/account art and anchors as login UI.
- Match frontend layout to original movie display lists and cropped owner
  recordings; preserve natural bitmap sizes and exported sprite registration
  bounds; full-size body silhouettes are clipped by the foreground footer. Use
  the English `start.dat` login panel and original Courier description
  typography. Frontend resizing reflows via `frontend_layout.rs`; share
  transforms with hit testing and retain foreground aspect ratios. Account
  history stores only explicitly remembered names in the ignored UI cache; never
  persist passwords or copy real history into visual fixtures. Cursor timing
  uses original CUR/ANI frames and jiffy sequence (preserving the supplied ANI's
  total-length RIFF compatibility case).
- Server selection uses `start.dat` sprite `179` (frames 1–47, then loop label
  `aa` 23–47; hover uses sprite `84`, 34 frames); startup/group changes restart
  the thumbnail's sprite `179`; do not overlay `rsDragon.swf` sprite `51` across
  the screen. `Group1.swf` sprite `60` supplies the selected-group fire loop (25
  frames). Align group fire/hover effects to painted alpha bounds (its 158x58
  canvas includes transparent bottom space). Keep class border effects above
  the name strip and fit the complete cropped portrait-border loop above the
  class name. Login bird wings come from `start.dat` sprite `21` (18 frames).
- **Modals & Escape**: frontend errors/notices and Remember/Clear/Exit
  confirmations are viewport modals (never OS message boxes) matching
  `start.dat` panel/button art and red Courier text; gate input/hit testing as
  well as drawing (`Enter` accepts, `Escape` cancels/dismisses). `Escape` never
  immediately terminates the app: login opens confirmation, creation follows
  Back (`Confirm -> Details -> Class -> Login`), world opens exit panel
  (`Control.Ani` `Dialog15`, `Exercise`, `Button0`, `Button7`; 290x110
  translucent panel, yellow italic message, `OfflineTG`/`OK`/`Cancel`). Dismiss
  an existing modal/history dropdown first and ignore key repeat for
  `Escape`/`Enter`. Focus loss cancels pointer/drag and movement intent, but
  does not suspend redraws or animation time.
- **Display scaling & scene zoom**: window opens at 1366x768 logical; all
  layout, input and quads use logical units (`physical / scale`); never use
  `inner_size()` or `config.width/height` as layout/input units; convert
  scissors once with `scaled_scissor`. Scene wheel zoom is presentation-only,
  centered on the player's ground position and clamped to 100–200% (12.5 pp/notch).
  Invert zoom for movement picking, leave HUD/minimap/dialogs unscaled, and
  block wheel changes in modals, frontend pages, and unfocused windows.
- **Audio & EXE icon**: world music uses `MusicRegion.ini` and a bounded decode
  worker sharing the output mixer and Music setting; frontend audio uses
  original INI mappings/volumes and stops on world entry; headless checks never
  open audio devices. Icon extraction is build-time (`conquer.ico` / Windows
  EXE resource), preserving 16/32 variants; normal startup (both offline and
  online) does not depend on `Conquer.exe` (standard Blowfish constants are
  built into `sandbox-net`).

## Effects, gems, and weapons {#effects-gems-and-weapons}

Primary docs: [weapon-effects.md](weapon-effects.md), [gem-effects.md](gem-effects.md)

- **Shared C3 SHAP/SMOT ribbons**: use the shared loader for gem/skill trails;
  do not patch only `goldendragon`. Audit via `content.ps1 -Action CombatAssets`
  / `content.sh combat-assets`; missing source assets and rejected particle
  profiles stay explicit.
- **Cool / Lie / Sit & armor bursts**: `Cool`, `Lie`, and `Sit` play once and
  retain their final pose. Original Super armor burst layers use root
  attachment, a delayed one-cycle clock, and authored blend/alpha/texture keys
  (unused zero vertex-color fields are not alpha). Keep them separate from
  weapon loops and preload both variants (`warrior-s`/`fighter-s`, Trojan
  `warrior`/`firephoenix` and `warrior-s`). Online subtype-`81` action data packs
  motion in low 16 bits, profession in byte 2, and full-set variant in byte 3;
  preserve raw echoes and never restart the pose on packed acknowledgements.
  Only native effect grants trigger online Cool bursts; never require
  bottle/garment to predict a server full-set grant.
- **Super weapons & preview loadouts**: use original mesh and recorded PTCL
  layers, authored timing and attachment tracks (never attack flashes or
  screen-space glows). Separate equipment slots from visual hands: main-slot
  bows attach to the anatomical left-hand C3 track for all bodies (action
  family `500`), off-slot arrows attach right; other main weapons attach right,
  other off-slot items attach left. `--check-creation` audits all class/body
  hand bindings. Owner's current Trojan display loadout is level-120 Super sword
  `420239` (right/main) and club `480239` (left/off) with `Swordeffect120` /
  `Stick120`; Warrior's `410339` is a blade. Preview armor uses black native
  dye (`ArmorColor=2`: change texture's hundreds digit, never whole-character
  tint).
- **Super gem effects**: native `Fury` is `fastflash`, not Redux's `lounder1`.
  Selection uses occupied sockets and caller-specific chance gates; `Tortoise`
  recovery is defensive with a separate blessed-gear `Aegis` override. Server
  sends `1015/10` role effects; never fake proc timing locally or copy emulator
  probabilities.

## Unicode and text {#unicode-and-text}

Primary doc: [unicode-text.md](unicode-text.md)

- Modern TLS 1.3 transport (`rustls` + `rustls-graviola`, 0-RTT off, verified
  identity via `--tls-ca <ca.pem>` or `webpki-roots`, plus optional `--websocket`
  RFC 6455 `wss://` upgrade), UTF-8 across all wire text packets, and full
  Unicode/emoji UI are enabled together via `--modern`.
  Keep UTF-8 UI strings, shaping, bidi, grapheme editing and fallback fonts
  separate from the default legacy 5065 GBK wire profile. Never silently send
  UTF-8 or replacement bytes to a legacy 5065 server, and never fall back from
  TLS 1.3 to plaintext. Noto emoji downloads are explicit, pinned and
  repository-local under `assets/fonts`.

## Protocol, crypto, and client architecture {#protocol-crypto-and-client-architecture}

Primary docs: [protocol.md](protocol.md), [protocol-packets.md](protocol-packets.md), [5065-audit.md](5065-audit.md)

- Follow `docs/5065-audit.md`: production security follows audio/environmental
  work at Stage 14; keep bounded IO, validation, server authority and
  replaceable transports from the start.
- Verify exact hashes/layouts before using native addresses (`5721` offsets are
  not `5065` offsets; decompiler pseudocode is evidence, not original source).
  Native DH mode parity, supplied `dh.pem` and 64-byte key path matter; do not
  impose a generic 56-byte key limit. Client sends version `123` in 28-byte game
  admission, separate from 28-byte account ack and type-`1052` IPC traffic.
  Type-`1006` user-info has a 71-byte fixed wire prefix and two packed names;
  walk direction is modulo 8; action data can hold packed coordinates.
- `tools/protocol/vectors.json` are synthetic OpenSSL comparisons (checked by
  Python's integer oracle only for test vectors, never runtime protocol); never
  label published test exponents as captured secrets.
- `crates/sandbox-data` owns bounded content readers; `crates/sandbox-net` owns
  legacy crypto, wire fields and cancellable account/game transport;
  `crates/sandbox` owns the client; `tools/client-tools` owns import/check,
  asset/DAT audit, packaging and evidence checks. Keep simulation, protocol,
  content and rendering separable for headless replay.
- `Server.dat` is plaintext INI; classic DAT transform applies only to verified
  formats. Preserve the tested first-positive C3 influence rule, movement
  direction/action order, timing fallbacks and archive hashing unless
  original-client evidence justifies changing behavior.

## Server lab, VM, baselines, and localization {#server-lab-vm-baselines-and-localization}

Primary docs: [server-lab.md](server-lab.md), [server-prison.md](server-prison.md), [server-english.md](server-english.md), [monster-names.md](monster-names.md), [market-npcs.md](market-npcs.md), [reference-session.md](reference-session.md), [reference-hook.md](reference-hook.md), [original-client-vm.md](original-client-vm.md), [server-catalog.md](server-catalog.md), [attribute-points.md](attribute-points.md), [server-admin.md](server-admin.md)

- **Account & test fixtures**: normal Docker interactive login reads the live CQ
  account table via `--database`; do not add a separate account file or
  hardcoded test-account map. Preserve `test1..test5` on restart. Provisioned
  interactive player account is `admin` / `admin` with character `Test[PM]`
  (PM access verified in disposable lab; server IPC credentials are separate).
- **VM & reference hook**: `Win8.1Pro32bit` host-only profile runs server and
  client for capture goals in `reference-session.md`; Hyper-V helpers target
  only the named, checkpointed, disconnected test guest; legacy ActiveX
  registration is guest-only. Maintain the desktop `Lab Server` shortcut via
  `stage-server-shortcut.ps1` and `guest-server-desktop.ps1`, keeping the
  same-VM routing hook and punishment-off on startup; never launch the original
  client unhooked or put the guest's own IP into `Server.dat`. Keep Flash pages
  active in the reference hook (never port 5721 bypasses into it).
- **VIP & creature readiness**: `guest-native-vip.ps1` is a one-time account-3
  VIP 6 database edit (never part of normal startup; DB VIP alone does not
  prove 5065 UI/perks). Creature readiness requires `NpcServer`'s connection to
  `MsgServer`, verified at both endpoints by `guest-native-creatures.ps1`.
- **SQL baseline & resets**: `server/README.md` uses the verified SQL baseline
  for fresh preparations (import only into an empty CQ database; retain existing
  player data on restart). Never overwrite frozen inputs or promote
  pending/experimental state over the baseline. Current December 1 captured
  `Test[PM]` baseline: level 130, profession 15, CPs 4,994,918, Strength 189,
  Agility 75, Vitality 110, Spirit 0, free points 23, 36 item records, 5
  MoonBoxes, 2 Emeralds, VIP 6 DB-only, all 90 tables preserved without SQL
  patches. Do not reapply maintenance resets or run `server-catalog` item
  grants against the working VM.
- **English text, monsters, and Market NPCs**: follow `server-english.md`
  (preserve sentinel values, quest links, format codes, private backups and
  original GBK inputs; never change guest locale as a substitute; do not
  resume finished English-dialog UI tests). Follow `monster-names.md` and
  `tools/localization` canonical IDs (never copy 5721 stats/spawns/populations
  into 5065; keep ambiguous quest-name bindings unchanged). Market NPC
  coordinates/collision follow `market-npcs.md` (prefer Redux evidence over
  5017 `ConquerServer`; preserve unresolved NPCs).
