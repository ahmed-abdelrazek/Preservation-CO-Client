# Original content integrity and remaining gaps

## Transform 367 motion family

In the frozen 5065 installation, `ini/TransForm.ini` section 367 specifies
Look 367 and Scale 120. `ini/armor.ini` entry 367000000 uses mesh 207000000
and texture 367000000. The texture decodes through the asset reader, but
`ini/3DMotion.ini` contains no 0367 family, including standby 0367000100.
The former loader stopped at “Body action missing”.

The rewrite uses 207 motions for this specific mesh when 367 standby is
absent. The authored 267 variant uses the same mesh and 207 clips.
This is a compatibility fallback. The original client's response to the
missing family and a live server selection of 367 remain unverified.
The server look, size and texture stay distinct. No spell is granted.
Reproduce with `transformed_players_and_creatures_keep_distinct_appearances_through_turns`
in the Docker test suite with assets mounted. The test feeds lookface
3670011003 to the remote model loader alongside 242, 273 and three monsters.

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
the client npc.ini. The content audit reports client omissions before fallbacks.
The all-definition audit cannot detect server IDs absent from the catalog; these
runtime observations supplement its zero broken links among existing definitions.

The December 21 offline Twin City export also identifies the four missing
profiles below. The final digit of each look is direction. None of these
types has a matching section in the supplied client npc.ini, npcex.ini, NpcX.ini
or terrainnpc.ini. The baseline names below serve as fallback labels.

| NPC ID | Baseline name | Tile | Look | Missing NpcType |
| --- | --- | --- | --- | --- |
| 3955 | AngelQuinlan | 433,373 | 3246 | 324 |
| 4450 | ZhangChenjun | 413,381 | 8736 | 873 |
| 336841 | IMHdngBkLftPnts | 423,323 | 9386 | 938 |
| 336842 | HideRightBook | 424,339 | 9396 | 939 |

The original server's GameServer/ini/npc.ini supplies three exact profiles.
The client and server 3DSimpleObj.ini agree on the part and texture IDs.
Profile 324 uses object 6, mesh and texture 9990113 and standby 999113100.
Profiles 938 and 939 use object 265, mesh and texture 9992650 and standby
999265100. All three use ASB 5, ADB 6, no attached effect and FixDir 0.
The Rust fallback resolves those IDs through the installed client catalogs
only when the client section is absent. Packet 2030 names retain priority.
This is a compatibility fallback for the catalog mismatch. The frozen
client and server files are unchanged. Neither catalog defines type 873.
Without the optional files below the preview retains ZhangChenjun's label.

The December 21 audit resolved 1,143 referenced paths with seven bitmap
failures and zero malformed NPC definitions. GameMap.dat lists 1712–1720
with the same paths and tile size 256 in both the English 5065 client and
the supplied TQServer. Targeted reads failed on both sides. MiniMap.Ani
lists JPEGs for 1712–1719 and has no 1720 section. All nine candidate
JPEG paths were absent from loose files and the WDF archives. None of
the 202 rows in the isolated server's map inventory referenced these
IDs as a map or map document. The baseline NPC 4450 at (413,381) requests
look 8736, but both npc.ini catalogs skip from type 872 to 876 in this
range. An edition difference is possible and unconfirmed. The owner
accepts these gaps for the supplied installation.

### Market NPC 430

On December 22 the run53 observer entered 1036 at 261,222 via NPC 48353
and logged missing appearance 34. The server's `cq_npc` row for 430 at
279,220 has look 340. The client lacked the section, so the online renderer
skipped the model, label and pick area. The offline name table is empty
online. No change to [placement](market-npcs.md#evidence-and-limits) was made.

Docker REA 7.2.0 on the [frozen binaries](actors-combat.md) confirmed
MsgServer.exe 0x482d7c writes packet 2030 with identity at +4, coordinates
at +8/+10, look at +12 and optional name. GameData.dll 0x100036a6 reads
the numeric NPC profile, object, motions and effect. The server's
`GameServer/ini/npc.ini` has `NpcType034`. Both 3DSimpleObj catalogs
resolve object 212 to mesh 9990060 and texture 9990212. Standby 999006100
uses free direction and 5/6 blending. The two foot03 entries in
`3DEffect.ini` reference textures 151 and 152 and expand to 13 mesh layers.

This compatibility profile applies only when the client lacks type 34.
The packet name takes precedence over the baseline name CtPrcssngBsnssm.
The asset regression checks both foot03 textures, the base mesh vertices
and rejection of a malformed client override.

The rebuilt Windows observer in run53 received ID 430 and look 340 at
279,220. Frame `check53/frames/2644574531.jpg` shows the orange outfit,
green label clipped by the right edge and blue-white foot effect.
`check53/market.err` records 13 layers and removal on return to 1038.
Both files are under the private server lab. No NPC interaction was tested.

### 5721 comparison

With the owner's permission a separate 5721 installation was inspected
read-only. Its 270-entry GameMap.dat points IDs 1712–1720 at kunlun1.7z
through kunlun9.7z. None of those packages or DMaps was present. The 200
map archives contained no matching member. MiniMap.Ani again lists JPEG
paths for 1712–1719. Neither WDF directory contains the requested paths.
The entire c3.wdf and data.wdf files have matching SHA-256 digests across
the two installations.

GameMapEx.ini names 1768 KunLun and 1012 Dreamland. Both IDs use sky.7z,
whose member is sky.DMap. The loose sky.DMap matches the 5065 client and
original server file for 1012 byte for byte. This establishes no mapping
from 1712–1720 to 1012. The 5065 catalog remains unchanged.

The later npc.ini identifies 873 as Confiscator. Baseline NPC 4450 invokes
action 5005200 for equipment redemption. The later 873 and 16 profiles
both use object 16 and the same animation references. Both versions
resolve object 16 to mesh and texture 9990110. Their shared files are
c3/npc/9990110100.c3 and c3/texture/9990110.dds. The installed 5065
standby key is 999110100. The original type 873 assignment remains unknown.

The owner approved a private compatibility fallback for this installation.
Under `assets/compatibility/5721/npc873/`, `npc.ini` contains only the
later 873 section alongside `9990110100.c3` and `9990110.dds` copied from
5721. Both binary files match the 5065 archive byte for byte. When 5065
lacks this profile the client resolves the later standby key 9991100100
through the equivalent 5065 object 16 animation. The default name stays
ZhangChenjun and packet names take precedence. Keep these files private.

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
