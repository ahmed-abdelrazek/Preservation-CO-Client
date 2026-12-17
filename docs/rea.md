# REA 7.2.0 in this project

The maintained static-analysis image is `preservation-co-rea:7.2.0`.
`rea` and `rea-agents` are two executable names from the **same**
`rea-agents@7.2.0` package. The Docker build checks both commands' versions.
Ghidra remains the verified local 12.2 installation; Java 25 and Node 24.22.1
base images are pinned by digest. This toolchain is separate from game builds.
For decompilation, function dossiers and traces the maintained wrappers request `--detail complete`, so large results are
saved as full canonical evidence rather than REA's default summary projection.
The Rust evidence validator still rejects errors and unexpected delivery shapes.
The wrappers also support Function/function (complete dossier with instructions)
and Xrefs/xrefs (address references). Trace performs literal searching; an address
string with no matches is not proof that a function has no callers. Windows reuses
an existing built validator; run verify.ps1 -Action BuildTools after changing it.

The upstream release is
[rea-agents-7.2.0](https://github.com/morluto/rea/releases/tag/rea-agents-7.2.0),
dated December 16, 2026, commit `b945c9c`. The package is MIT licensed and
includes third-party notices. The official package's runtime requirement accepts
Node 24.22.1. Do not use a moving `latest` tag for reproducible project analysis.

## Build, inspect and update local docs

Run from this repository:

```powershell
./scripts/windows/rea.ps1 -Action Image
./scripts/windows/rea.ps1 -Action Version
./scripts/windows/rea.ps1 -Action Docs
./scripts/windows/rea.ps1 -Action Imports
./scripts/windows/rea.ps1 -Action Analyze -BinaryPath assets/5065/Net.dll
```

```sh
bash scripts/linux/rea.sh image
bash scripts/linux/rea.sh version
bash scripts/linux/rea.sh docs
bash scripts/linux/rea.sh imports
bash scripts/linux/rea.sh analyze --binary assets/5065/Net.dll
```

Image preparation downloads missing official archives into
`references/tool-downloads/`, then builds from repository-local files. It never
uses the sibling 5721 checkout. A Dockerfile-specific context includes only the
REA package and Ghidra archive. Existing downloads are checked, not silently
replaced. A failed download uses a `.download` file rather than publishing a
partial completed archive.

| Cache | Identity |
| --- | --- |
| `rea-agents-7.2.0.tgz` | Official npm artifact; SHA-512 below |
| `rea-agents-7.2.0-source.tar.gz` | Official tagged GitHub source; SHA-256 below |
| `ghidra_12.2.zip` | Existing verified Ghidra 12.2 archive; SHA-256 in Dockerfile |

Package integrity, from the official npm distribution metadata:

```text
sha512-cI5q3PhNHIhvpKtY3tqkIDcdfo79S2gcM3xtzzkkz1YYqEyfk7uvu20niLCqvMqyS4Eel03cEfxzg3xj8Ku4pg==
```

Source archive SHA-256:

```text
acadd57b0d14797462afb84ab07d971ff9f168040333e2036b888aa464a62ebe
```

`Docs` copies or verifies **289** upstream documentation/workflow files under
`references/tool-docs/rea/7.2.0/`:

| Path within the mirror | Contents |
| --- | --- |
| `README.md`, `CHANGELOG.md`, `docs/` | Tagged source documentation and provider/CLI guides |
| `agents/skills/` | Published REA investigation workflow |
| `agents/.codex-plugin/`, `agents/.claude-plugin/`, `agents/.cursor-plugin/` | Published plugin metadata and shipped Cursor workflow files |
| `agents/package.json`, `agents/README.md` | Exact published package identity and README |
| `LICENSE`, `THIRD_PARTY_NOTICES.md`, `agents/LICENSE` | Upstream notices |
| `SOURCE.json` | Both archive identities and every mirrored file's SHA-256 |

The copier reads archive data without extracting symlinks or running package
code. It checks versions, digests, paths, duplicate names and copy limits. A
second `Docs` call verifies the existing snapshot and refuses modified files;
it does not overwrite local changes. The archives and snapshot stay ignored and
are excluded from the public source ZIP. The maintained recipe/copier are included.

## Agent workflow

ChatGPT/Codex, Claude, Gemini and Cursor continue to follow this repository's
[shared workflow](agent-workflow.md) and `AGENTS.md`. Use the maintained wrappers
for private binary analysis and consult the local versioned REA guides. Mirrored
upstream skills/plugin files are reference data; copying them does not register
MCP servers or modify an agent's global configuration.

REA's upstream interactive integration instructions are in the mirrored
`docs/getting-started/installation.md` and `client-configuration.md`, or the
[tagged installation guide](https://github.com/morluto/rea/blob/rea-agents-7.2.0/docs/getting-started/installation.md).
Host MCP/plugin integration is a distinct setup step with runtime/path requirements.
The project currently exercises the container CLI; it does not claim a refreshed
host-global REA installation or successful integration in every agent application.

## Evidence and version changes

Analysis disables container networking, mounts the selected binary directory
read-only and saves snapshots/results under the chosen `private-validation/`
output. Keys now contain `rea7.2.0` and the exact image ID prefix; Ghidra checkpoints use
`checkpoints/rea7.2.0`. Earlier JSON, checkpoints and conclusions are
preserved. Earlier audit findings retain their historical tool version.
The image ID also separates snapshots when a provider setting changes within
the same REA release. A mismatched snapshot must remain an integrity error;
do not overwrite it or turn off the binding check to reuse it.

Version 7 adds compact retained Evidence views, paged inspection and structured
error/retry information. Consult the local
`docs/getting-started/cli.md` for `inspect-analysis-view`, `--format jsonl` and
bounded input/output options. Keep complete canonical JSON when using this
project's `validate-evidence` tool. A projected page or emitted JSONL rows are
not proof of complete analysis; failure and coverage fields still matter.

For example, a saved Evidence view request can name its file and request a
summary. Paths must be the paths visible **inside the container**:

```json
{
  "source": { "kind": "evidence-file", "path": "/evidence/result.json" },
  "view": { "kind": "summary" }
}
```

Save that request beside the result and invoke
`rea inspect-analysis-view /evidence/view-request.json --json` inside the image
with the usual evidence-directory mount. Never pass the host `C:\...` path to
a Linux-container provider.

CLI/provider errors remain failures even if the process exits zero. The Rust
validator rejects malformed, error-shaped and noncanonical JSON. Inspect actual
confidence, coverage and limitations after validation; it does not certify the
analysis conclusions or original-client/server interoperability.

The container is for static PE/Ghidra research. Its npm installation reported
Frida's native install script as not enabled by the package-manager policy.
Live Frida/Windows-process instrumentation was not verified by this upgrade;
the existing Rust reference hook remains a separate, explicitly scoped tool.

## December 17, 2026 upgrade verification

The Docker build checked both CLI names against 7.2.0. The Windows Docs
action copied and then verified 289 files. The offline Ghidra Doctor check
passed for the selected provider. The broader environment check remained
false. The Windows Imports action read the frozen `Net.dll` and its output
passed `client-tools validate-evidence`. Receipts are in the ignored
`private-validation/rea-upgrade-7.2.0/` directory. Bash syntax passed.
This upgrade did not rerun historical decompilations.

## December 10, 2026 upgrade verification

The 7.1.0 image built successfully and both `rea --version` and
`rea-agents --version` returned `7.1.0`. The offline scoped Ghidra Doctor
returned `healthy: true` with Ghidra 12.2, Node 24.22.1 and a 64-bit Java 25 JDK.
Optional providers and host workflow registration remain informational gaps.
The documentation copier created and then verified all 272 mirrored files.
A read-only offline PE-import check of the frozen `Net.dll` passed the existing
`client-tools validate-evidence` validator; receipts are under ignored
`private-validation/rea-upgrade-7.1.0/`.

PowerShell parsing, Bash syntax, scoped UTF-8/whitespace checks, guide link checks and `git diff --check` passed. Direct Docker checks were
used because the session denied Docker access from the Docs/Imports host
wrapper invocations. This does not claim an end-to-end wrapper analysis run
or a new Ghidra decompilation of the 5065 client/server. Historical findings
retain their original tool versions.

Release 7.1 adds bounded summaries for oversized imports/resources and package
inventories, clearer retry classifications, instruction searching and additional
firmware, managed-code and archive readers. Continue checking delivery shape
and canonical completeness before accepting evidence; a summary is not a full
result. Keep existing complete-detail selectors in the maintained wrappers.
