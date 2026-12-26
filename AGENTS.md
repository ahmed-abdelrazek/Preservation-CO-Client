# Instructions for coding agents

These rules apply throughout this repository. Claude, Gemini and Cursor entry
files import or point here; maintain shared instructions in this file.

## Original behavior first

- Before implementing or changing a game feature, use the repository's Docker
  REA/rea-agents 7.2.0 tools to investigate how the original 5065 client and
  supplied original server implement it. Read [the REA guide](docs/rea.md) and
  existing feature evidence first; reuse verified findings for the exact frozen
  binaries where they already answer the question.
- Check both sides: client presentation, input and timing, and server validation,
  packet handling, state changes and responses. Follow relevant callers/callees,
  cross-references and original asset/configuration mappings (record why if one
  side is inapplicable). Use repository-local files under `assets/5065` and
  `references/conquer/TQServer`; emulator and 5721 sources are secondary
  comparison evidence, not authority for 5065 behavior.
- Verify binary hashes before using native addresses (`5721` offsets are not
  `5065` offsets; decompiler pseudocode is evidence, not recovered source).
  Record binary, function addresses, packet fields, conditions and asset mappings
  in feature docs; keep raw REA output and captures in ignored
  `private-validation/`.
- Distinguish verified original behavior, observations, hypotheses and
  deliberate compatibility workarounds. Base Rust implementation and regression
  cases on findings before guessing; prefer static analysis before live
  sessions and retain restrictions on occupied accounts, VM interaction and
  player-state mutations.

## Product and authority principles

- **Native MMORPG target**: this project builds a native Rust rewrite of
  Conquer Online 5065 (wgpu/winit) for a persistent, shared online world. Online
  gameplay is the primary acceptance target; offline previews (`--offline`),
  synthetic fixtures and headless replays are dev/test tools and never substitute
  for online functionality or server-backed verification.
- **Online default**: online login is the default; never silently fall back to
  offline mode after a connection error. Preserve server authority over
  outcomes, reconcile presentation with server state, and handle latency,
  corrections, disconnects and map/session changes. Never invent client item
  TTLs, local grants, simulated opponents or fake proc timings.
- **No Flash runtime**: implement login, server groups/servers, creation and
  loading natively in Rust; original SWF/ActionScript files are reference only.
- **Safety & workspace hygiene**: follow [docs/5065-audit.md](docs/5065-audit.md)
  (production TLS 1.3 / security is Stage 14; keep bounded IO, validation and
  replaceable transports). Preserve unrelated edits and private/generated
  material (`.vs/`, `assets/`, `references/`, `private-validation/`). Never
  commit, amend or push without an explicit instruction.

## Subsystem invariants index

Read the relevant section in [docs/agent-invariants.md](docs/agent-invariants.md)
and its primary topic docs **before** changing any subsystem:

| Subsystem | Invariants anchor | Primary docs |
| --- | --- | --- |
| Combat, actors, skills & XP | [combat-actors-and-skills](docs/agent-invariants.md#combat-actors-and-skills) | [actors-combat.md](docs/actors-combat.md), [gem-effects.md](docs/gem-effects.md) |
| World HUD, inventory, shops & hotbar | [world-hud-inventory-shops-and-hotbar](docs/agent-invariants.md#world-hud-inventory-shops-and-hotbar) | [world-ui.md](docs/world-ui.md), [actions-hotbar.md](docs/actions-hotbar.md), [protocol-packets.md](docs/protocol-packets.md) |
| Online transport, NPCs, portals & creation | [online-transport-npcs-portals-and-creation](docs/agent-invariants.md#online-transport-npcs-portals-and-creation) | [online-client.md](docs/online-client.md), [movement.md](docs/movement.md), [movement-timing.md](docs/movement-timing.md) |
| Frontend, login, audio & display scaling | [frontend-login-audio-and-display-scaling](docs/agent-invariants.md#frontend-login-audio-and-display-scaling) | [frontend-preview.md](docs/frontend-preview.md), [login-ui-reference.md](docs/login-ui-reference.md), [world-ui.md](docs/world-ui.md) |
| Effects, gems & weapon attachments | [effects-gems-and-weapons](docs/agent-invariants.md#effects-gems-and-weapons) | [weapon-effects.md](docs/weapon-effects.md), [gem-effects.md](docs/gem-effects.md) |
| Arabic/RTL/emoji & GBK wire profile | [unicode-and-text](docs/agent-invariants.md#unicode-and-text) | [unicode-text.md](docs/unicode-text.md) |
| Protocol, crypto & crate boundaries | [protocol-crypto-and-client-architecture](docs/agent-invariants.md#protocol-crypto-and-client-architecture) | [protocol.md](docs/protocol.md), [protocol-packets.md](docs/protocol-packets.md), [5065-audit.md](docs/5065-audit.md) |
| Server lab, VM, baselines & localization | [server-lab-vm-baselines-and-localization](docs/agent-invariants.md#server-lab-vm-baselines-and-localization) | [server-lab.md](docs/server-lab.md), [server-english.md](docs/server-english.md), [monster-names.md](docs/monster-names.md), [market-npcs.md](docs/market-npcs.md) |

## Start and reference locations

1. Read [docs/agent-workflow.md](docs/agent-workflow.md), [docs/tools.md](docs/tools.md),
   and the relevant source/invariants.
2. Inspect `git status --short` before editing.
3. Use repository-local `assets/5065` and `references/` (never fall back to a
   sibling checkout; use the explicit import script on a fresh machine).
4. Keep research assets, server binaries/configs, captures and raw
   decompilation in ignored `assets/`, `references/` and `private-validation/`.

## Platforms and commands

- Toolchain: Rust `1.100.1` via `tools/Dockerfile.rust` (`preservation-co-rust:1.100.1`).
  Windows 11 x64 is primary; Linux targets are Debian, Ubuntu, Fedora, Arch and
  Bazzite. Windows 7/8.1 support is retired for new helper binaries (do not
  deploy newly built helpers into the Windows 8.1 guest).
- Entry scripts live in `scripts/windows/` and `scripts/linux/`; keep script
  orchestration thin and put portable logic in `tools/client-tools` (Rust).
  Windows uses Docker; Linux prefers Podman, then Docker (`CONTAINER_ENGINE`).
  `WindowsCheck` is an MSVC type check; `BuildWindows` produces a GNU x64 EXE.
  `character.ini` is compiled in and requires rebuilding.
- Request permitted Docker escalation when blocked; never bypass with a host
  build or prune unrelated containers, images or caches.
- **Automated test cleanup**: Track the IDs of Docker containers and images
  you create for automated testing, including those created by test scripts.
  Use `--rm` for disposable containers where possible. When testing ends,
  including after failure or cancellation, stop and remove all containers
  you created for the run, then remove all images you created for it.
  Use a cleanup handler or `finally` block and verify removal. Preserve
  pre-existing resources, including images and containers reused by the test.
  Never use broad prune commands or force removal of shared resources.
  Report any leftovers by ID and explain what prevented cleanup.

```powershell
./scripts/windows/verify.ps1 -BuildImage -Action Tests
./scripts/windows/verify.ps1 -Action BuildWindows
./scripts/windows/run.ps1
./scripts/windows/verify.ps1 -Action CheckReferences
```

```sh
bash scripts/linux/verify.sh tests --build-image
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh
bash scripts/linux/verify.sh check-references
```

## Verification and delivery

- Run `Tests` / `tests` for Rust changes (`fmt --check`, `test`, `clippy -D warnings`);
  add `WindowsCheck` / `windows-check` for platform-sensitive work and an actual
  build for linker/export changes. Use targeted asset checks (`audit-assets --map`)
  rather than full scans for small edits.
- Add meaningful regression cases for changed behavior and malformed inputs.
- Distinguish a type check, executable build, headless check, visual check and
  real server session — none proves the next or all distro/hardware combinations.
- Keep `tools/source-package.txt` current and never package private inputs or
  binaries. Report actual checks, results and remaining limits without committing
  or pushing unless explicitly instructed.
