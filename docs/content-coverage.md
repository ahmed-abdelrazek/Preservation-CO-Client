# Original content integrity and remaining gaps

The content audit reads the repository-local 5065 installation without changing
it. It checks every npc.ini standby/blaze/rest motion, simple-object mesh and
texture reference, and every bitmap in Control.Ani. C3 files are structurally
parsed and bitmaps are decoded; a failed reference makes the audit exit nonzero
after writing its private report. This is an integrity check, not visual parity.

```powershell
./scripts/windows/content.ps1 -Action Audit -OutputPath private-validation/content/new-catalog.json
./scripts/windows/content.ps1 -Action ExportInterface -OutputPath private-validation/ui-review/new-interface
```

```sh
bash scripts/linux/content.sh audit private-validation/content/new-catalog.json
bash scripts/linux/content.sh export-interface private-validation/ui-review/new-interface
```

Create the output parent first. Outputs must be new and under private-validation.
Interface export preserves native bitmap dimensions and writes a source manifest.
The Rust `export-interface <repo> <new-directory> [bitmap-path ...]` command can
also inspect up to 64 explicit installation-relative bitmap paths. Missing
optional inspection candidates are recorded; they are not substituted.

The December 3 inventory found **591 NPC definitions**, **1,143 unique referenced
files**, **zero broken NPC catalog links**, and these seven unavailable bitmaps:

- data/main/dssy-a1.dds
- data/interface/Style01/Exercise/ExeDeleLine.dds
- data/interface/Style01/Exercise/ExeMoneyBG.dds
- data/interface/Style01/Exercise/ExeTimeBG.dds
- data/interface/Style01/Exercise/PayDown.dds
- data/interface/Style01/Exercise/PayDownClick.dds
- data/interface/Style01/Exercise/PayDownH.dds

Six belong to offline-training controls. Another dssy-a1.dds exists under
data/pic/tutor, but a shared basename alone does not establish an intended alias.
Keep this discrepancy visible rather than modifying the frozen installation.
The normal HUD/status/settings bitmaps used by the rewrite decode successfully.

508 definitions use ordinary alpha blending with no effect or fixed direction.
The other 83 use special profiles. The [NPC renderer](online-client.md)
now reads FixDir, Effect and ASB/ADB. Special profiles still need individual
visual comparisons. Missing runtime appearance IDs remain explicit failures.
The earlier nine absent Kunlun maps remain unresolved; see the map inventory in
[the audit](5065-audit.md#measured-map-coverage). These are outstanding content
coverage tasks, not claimed as fixed by a passing parser or interface export.

A native live startup requested appearances 324 and 939 that are absent from
npc.ini. They are reported and omitted, not replaced with unrelated models.
The all-definition audit cannot detect server IDs absent from the catalog; these
runtime observations supplement its zero broken links among existing definitions.

## December 18 world rendering and input

The frozen [client profile and server hashes](online-client.md) apply.
GameData.dll 0x100036a6 and npc.ini supply the NPC profile. The renderer
used ordinary alpha for all 32 nonstandard ASB/ADB pairs in this catalog.
Six NPC pipelines now use the D3DBLEND color factors named in the local
Windows SDK d3d9types.h, preserving destination alpha. These mappings
apply to the base mesh. Attached 3DEffect.ini layers still use their
own blend and timing.

| ASB / ADB | Source factor | Destination factor | Definitions |
| --- | --- | --- | --- |
| 7 / 9 | Destination alpha | Destination color | 4 |
| 9 / 4 | Destination color | Inverse source color | 8 |
| 4 / 10 | Inverse source color | Inverse destination color | 1 |
| 5 / 10 | Source alpha | Inverse destination color | 8 |
| 2 / 5 | One | Source alpha | 10 |
| 8 / 7 | Inverse destination alpha | Destination alpha | 1 |

The test reads both NpcType and Npctype sections, including 11 special
profiles previously missed by case-sensitive enumeration. All 83 loaded
with finite mesh coordinates at three sample times. Fixed-direction
profiles kept the same vertices across facing changes. The worker shares
NPC, object, texture, motion, Action.dat and optional effect catalogs
within a load batch. The first matching timing row still wins.

REA 7.2.0 on Conquer.exe 0x4b498b checked the object at +0x3ec,
the projection path via 0x482486 and 0x481c24, and the ordinary virtual
hit test at slot +0x20. Class 9 takes the separate 0x486de6 terrain
path described in [gate picking](dec17-gates-trials.md). The client now
keeps indexed, textured NPC body bounds only after presentation, alongside
the camera and zoom. A changed identity, tile, lookface or kind invalidates
that target. Axis-aligned bounds and tile-sum ordering are approximations.
Shadows and attached effects do not expand the target. Selection stays local.
The server supplies 2030/1109 identities and handles 2031 contact as before.

Parallax and map sprites request upcoming animation frames after visible
textures. At most four lookahead requests share the existing budget of eight
prefetch requests per draw. At 16 pending requests prefetch stops, keeping
space in the 64-entry queue for visible content. This scheduling policy
does not alter the authored animation clock or server-owned map state.

An offline Windows GPU probe on map 1002 placed appearances 217, 227,
876, 877, 863, 248, 925 and 337 at synthetic positions, covering the
six special color blends, fixed facing and an attached effect. It saved
three readbacks under private-validation/npc-gpu-18. A fixed point
15 pixels above each tile missed some floating models. After inspecting
the images, the probe used a separate body height per appearance.
At 1×, 1.3× and 1.5× zoom, all 24 body samples selected the expected
ID even with a later input animation time. This checks the rewrite's
rendering and selection together. Original-client color comparisons,
the precise native hit shape and live crowded-map performance remain open.

### Presented terrain and hover

The [original scene and mask evidence](dec17-gates-trials.md) also
applies to the terrain picker. Conquer 0x488108 resolves an object by
identity, 0x493496 tests scene parts and 0x4905ce maps a point into a
part's frame. The rewrite now retains the rendered sprite and frame
indices, origin and texture size for each selectable part. Only a
successful presentation publishes them with its camera. A preview or
missing texture contributes no target. Picking checks the current
identity, tile, lookface and kind again before consulting the frame mask.
The server continues to supply 1109 gate health and the sort bit on
2030/1109 furniture. No server-side placement or damage rules changed.

The cursor and click now use the same presented geometry even with
Show Names enabled and a stationary mouse. The test alternates opaque
pixels in two synthetic masks and checks removal, replacement and the
furniture sort bit. A live siege with animated masks remains unverified.

## December 18 crowded scene measurements

The renderer reuses the NPC profiles documented in online-client.md
(GameData.dll 0x100036a6, npc.ini, 3DSimpleObj.ini and Action.dat) and
the Exit portal mapping at Conquer.exe 0x48cc76. It preserves the painter
order described above. No change to MsgServer spawn or removal handling
is needed because this work only shares local geometry within one draw.

NPCs with the same appearance, resolved facing and part reuse a pose.
Attachments share a sample per appearance. Repeated scene effects share
a sample when model and rotation agree. Translation, scale, opacity,
depth and picking remain per instance. Each cache admits up to 65,536
vertices per draw. Excess geometry still renders via temporary storage.
The renderer writes the ordered vertex ranges directly into GPU staging
memory, eliminating an intermediate full-frame copy.

The offline Windows GPU probe in private-validation/crowd18base and
crowd18v2 used a 12 by 6 grid on map 1002, facing 2, repeating profiles
217, 227, 876, 877, 863, 248, 925 and 337. It rendered 29 frames starting
at 0.5 seconds in 33 ms increments. After five warmup frames, median CPU
time across 24 frames fell from 3.01 to 1.05 ms for NPC preparation and
from 2.51 to 0.40 ms for vertex range preparation and staging.
Frame index 7 produced byte-identical PNGs with SHA-256
`8ABFAFA9D000639DBAD14AD1A004DD21262A189BCFC4DA7E8F4F6A90E4150C8C`.
These measurements cover repeated NPCs in a controlled scene. Live
frame rates and mixed player crowds remain unmeasured.
