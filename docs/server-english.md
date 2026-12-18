# English text in the native reference lab

## NPCs with different action IDs, December 18

The second pass uses the 17 reviewed NPC pairs in
`tools/localization/dialog-pairs.json`. Each pair lists corresponding
operations and individual lines, in local then English order. Both SQL
inputs must match the reviewed SHA-256 digests. To reproduce this pass
from the preceding baseline, use a fresh private output directory.

```powershell
./scripts/windows/match-server-english.ps1 -Dialogs -Reference $enServer -Baseline private-validation/server-baseline/history-61768efef015d5af -Output private-validation/localization/dialog-replay
```

The matcher follows task0 through cq_task and traverses success, failure
and menu links. It checks reachability and compares selected NPC operations
such as skill grants, promotions and guild commands. Travel comparisons
require matching maps, trailing flags and nearby tiles, with a separate
allowance for different Market landing points. Reachability alone cannot
prove two branches equivalent. The reviewed pairs and pinned inputs limit
which rows can change. This is a display-data update using the existing
2031/2032 handling documented in [protocol packets](protocol-packets.md).

The 255 matched prompts, choices and input labels cover five Conductresses,
the Guild Director, four trainers, weapon sockets, WuxingOven, the Market
exit, lottery exit and marriage services. LadyLuck gets a name only because
the English lottery charges 215 CPs and this server charges 27. FireBall
retains the local level 50 requirement. Travel labels follow destinations.
Each reply keeps its local link, each input keeps its limit and task,
and adjacent prompt fragments concatenate with the spaces preserved.
The baseline changes 98 prompt rows, 164 choices, eight input labels
and 14 names. One prompt can span several rows.

In particular, the local return paths from maps 1000, 1015 and 1020
in cq_passway lead to map 1002 portal indices 1, 10 and 11. The associated
cq_portal coordinates (69,473), (232,190) and (555,957) identify the
Desert City, Bird Island and Ape City roads respectively. The English
options at 299 and 298 label two of these roads differently. Preserve
the local destinations and use the names supported by the local maps.

Both baseline imports agreed on all 90 table fingerprints. The working
database has an extra greeting fragment, a different crafting menu and
some existing English names and choices. Its separate patch preserves
the player-name substitutions and existing menu order. The database
backup, per-field checks, inverse SQL and disposable copy are under
`private-validation/localization/dialogs-deploy`.

Comparison of 56,023 action rows and 660 NPC rows found changes only
to 255 action text fields and 13 names. Both native table checks returned
OK. All 268 values matched after restart. The NPC service reconnected
to MsgServer and the original bridge was restarted. No player login or
interactive dialog check was performed.

## EnServer comparison and deployment, December 18

The English reference is a different server configuration. The offline
matcher reads selected tables in `zf.sql` and two INIs as data. It never
executes the reference SQL or starts the reference binaries. Do not import
its accounts, scripts, rates, monsters or map populations. Run a comparison
with a new private destination and the local path to EnServer.

```powershell
./scripts/windows/match-server-english.ps1 -Reference $enServer -Output private-validation/localization/english-review
```

The default input is the current repository baseline. To reproduce the
December 18 patch, add
`-Baseline private-validation/server-baseline/history-8a0e9ca21d551ed5`.
The original English dump had SHA-256
`d2ec9666f894f4cc171947f59a31ac302459f0303fc75dd6de036a1aaf142273`.
The tool writes candidates and counts. Only the pinned baseline SQL and
reviewed comparison yield a patch, inverse SQL, before/after checks,
the two replacement INIs and the list of accepted changes. Other inputs
require a fresh review. Keep generated data in private-validation.

| Display value | Changes | Match criteria |
| --- | ---: | --- |
| Static NPC names | 118 | Same role, appearance, map and tile. A changed ID requires a unique match on both sides. |
| Dynamic NPC name | 1 | Same ID, role, appearance, map and tile |
| Monster names | 59 | Same ID, type, lookface, level and life. Reviewed for naming collisions and quest references. |
| Dialog text | 15 | Same action ID, type 101, data, next and failure links |
| Options | 45 | Same checks for type 102 and the existing choice destination |
| Action messages | 9 | Type 1010 with matching routing and parameters |
| Resource messages | 57 | 50 En_Res.ini keys in Cn_Res.ini and seven StrRes.ini IDs |

Monster spawn evidence was incomplete for these changes. The established
canonical records and ambiguous Wraith quest names were retained. The
reference has 10,620 actions versus 55,589 in the baseline. Action 1
alone has a different type. Reject incompatible placeholders and numeric
arguments. The review also excluded fragments, altered commands, links
to websites and unrelated services. Existing English remains the fallback.
The client retains the gate fee and pole input units for the English prompts.

The old baseline is archived under the history path above. Both disposable
SQL imports produced identical fingerprints for all 90 tables after
normalization. Only four tables changed against the previous baseline.
The stopped online server had five prior wording edits from gang to guild.
Those exact old values were used for the working copy's preconditions and
rollback. All 58,044 rows in its four tables were compared field by field.
Native CHECK TABLE returned OK for all four, with previous unclean-close
warnings on three. The offline copy was shut down cleanly before installing
its four MyISAM data/index pairs and both INIs. The import receipt and
player tables were left in place. The working backup and evidence are under
`private-validation/localization/en18-deploy`. After startup all 247 SQL
values and both resource hashes matched. NPC and game connectivity was
checked without logging in. In-game delivery of each line remains unverified.

The supplied native server has Chinese GBK/CP936 database strings. The English
client in the en-US guest interprets many of those bytes through Windows-1252,
producing the owner's unreadable names, dialogs and system messages. Installed
Chinese fonts alone do not correct this mismatch. The owner's chosen fix is
English text in a prepared private copy, with the guest locale unchanged.

## Inputs and implementation

`client-tools` owns strict GBK decoding, export validation, parameter protection,
name limits, continuation actions, SQL preconditions and patch manifests in Rust.
Monster identities now use the reviewed 5721 name dictionary and spawn-region
evidence in [the monster audit](monster-names.md). A shared Monster.dat model or
TypeID label is not used as proof of monster identity. Matching English client
system-resource IDs are reused only when their format codes agree.
`tools/localization/system-english.ini` supplies reviewed common server messages;
`english-overrides.json` supplies reviewed phrases and proper names.

For remaining prose, the optional Docker worker uses an offline
[Argos Chinese-to-English 1.9 model](https://data.argosopentech.com/argospm/v1/),
[CTranslate2](https://opennmt.net/CTranslate2/) 4.6.0 and SentencePiece 0.2.0.
Python is limited to the model binding; it is not a game dependency or patch
parser. Inference has no network access and uploads no server data.

Cache `translate-zh_en-1_9.argosmodel` in `references/tool-downloads/`. SHA-256:
`62e7af5a3a48b530e47b7b3e5c78c2de79073ecd815750d2bf3ab35b4a67da2d`.
The Dockerfile rejects a different archive and validates archive paths before
extracting it. Keep model metadata/license alongside private translation evidence;
the model and private translated database are excluded from public packaging.

## Reproduce

Start from a verified prepared server lab. The explicit
`scripts/linux/server-text-export.sh` entry point runs a disposable copy of its
bundled MySQL under Wine, with only container loopback and read-only source.
It exports `npcs.tsv`, `monsters.tsv`, `dynamic-npcs.tsv`, `actions.tsv`, plus
`Cn_Res.ini` and `StrRes.ini`. Text is exported as HEX, avoiding terminal encoding.
Action columns are `id,id_next,id_nextfail,type,data,HEX(param)`. Four-column
exports from earlier inspection experiments are deliberately rejected.

Use the Windows or Linux localization wrapper for these three steps:

```powershell
./scripts/windows/server-english.ps1 -Action Export -Directory private-validation/server-lab/native01 -Output private-validation/localization/source-new
./scripts/windows/server-english.ps1 -Action Plan -Directory private-validation/localization/source-new -Output private-validation/localization/english-new
./scripts/windows/server-english.ps1 -Action Translate -Directory private-validation/localization/english-new -BuildImage
./scripts/windows/server-english.ps1 -Action Patch -Directory private-validation/localization/english-new -Output private-validation/localization/patch-new
```

```sh
bash scripts/linux/server-english.sh export private-validation/server-lab/native01 private-validation/localization/source-new
bash scripts/linux/server-english.sh plan private-validation/localization/source-new private-validation/localization/english-new
bash scripts/linux/server-english.sh translate private-validation/localization/english-new --build-image
bash scripts/linux/server-english.sh patch private-validation/localization/english-new private-validation/localization/patch-new
```

The plan and patch outputs must be new directories. Translation resumes from a
checkpointed `translations.json`. Review `changes.json`, `names.json`, the
resource files and `untranslated-logic.json` before staging. Machine translation
is a first pass: Chinese wordplay, quizzes, historical names and some long
abbreviated NPC names need editorial review. It does not prove semantic parity.

The current private patch covers 24,569 existing rows, with 1,694 continuation
actions for longer messages. An additional guarded 69-row event-name supplement
is available through the `Events`/`events` action. It preserves matching
spawn/name-comparison operands and excludes rows changed by the installed
patch. Generate it with the original plan and `-AppliedPatch` on Windows, or
`events plan-directory applied-patch-directory new-output` on Linux. A newly
built complete patch already includes the reviewed entity-name dictionary.
Names fit 15 bytes; action parameters fit 127 bytes. English choices use `~`
for native whitespace escaping and keep their original link IDs. Input limits,
quest IDs, format conversions, runtime variables and name-based entity references
are preserved. Longer text gains linked continuation actions instead of losing
the end of the sentence; original successor/failure links are retained.

The four `*_NONE`-style sentinel values used by native data comparisons remain
GBK. Source comments also retain their encoding. These internal values are not
sent through the translator. Unsupported logic operands, logs, player names,
account records and item identifiers are not bulk-translated.

## Apply to the private Windows guest

From an administrator Windows PowerShell session:

```powershell
./scripts/windows/stage-server-english.ps1 -Patch private-validation/localization/patch-new
./scripts/windows/control-private-vm.ps1 -Action NativeEnglish
```

The staging helper validates the named host-only VM profile, creates a checkpoint
and copies only patch artifacts. The guest helper verifies hashes, disconnects
the prepared client, waits for logout and stops its MsgServer/NpcServer writers.
It preserves four complete tables with native mysqldump's `--result-file`, and
backs up both resources before changing anything. MySQL remains on loopback.

Every original ID, text HEX, action type/data/link and name lookface must match
before application. Every output row and inserted action is checked afterwards.
MyISAM has no transaction rollback: application failure restores the exact table
and resource backups while writers remain stopped. A failed precondition leaves
the server stopped for inspection and does not apply a partial translation.

After success the helper restarts only the prepared native game/NPC processes.
NPC IPC stays on guest loopback; player game traffic retains the server's private
IP redirect. Relaunch with `-Action ReferenceHook`, keeping the original Flash
pages. Never use this patch workflow to modify the frozen `assets/5065` corpus
or imported `references/conquer/TQServer` originals.

The SQL harness also accepts a read-only `/patch` mount and checks every
pre/post result against its expected count on a disposable database. Native
Windows application and an actual login/dialog/quest-choice test are separate
verification steps. SQL equality is not proof that every quest works.

The owner subsequently tested the English dialogs and reported that they mostly
work. Further automated English-dialog testing was explicitly stopped. Remaining
wording/quest-specific review should use the owner's observations.

The subsequent monster patch has 323 guarded name/reference checks: 290 monster
names and 33 exact name-bound action operands. No combat stats, spawn rectangles
or quest links change. Two geographically matched Wraith variants remain
unchanged because their shared quest-name operand is ambiguous. Their IDs and
all unsupported records are listed in the audit. Game/NPC restarts reapply the
explicit private punishment setting. The corrected full SQL content and English
resources are captured in [the repository server baseline](../server/README.md).
