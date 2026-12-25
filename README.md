<p align="center">
  <a href="https://playconqueronline.com/"><img src="docs/images/logo.png" alt="Preservation Conquer" width="720"></a>
</p>

<h1 align="center">Preservation CO Client (5065)</h1>

<p align="center">An open source Conquer Online 5065 client rewrite. Written in Rust. Forks and contributions welcome.</p>

<p align="center">
  <a href="https://github.com/deklol/Preservation-CO-Client/releases/latest"><img src="https://img.shields.io/github/v/release/deklol/Preservation-CO-Client?label=Latest%20release" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20x64-0078D4" alt="Platform: Windows and Linux x64">
  <img src="https://img.shields.io/badge/Language-Rust-CE422B?logo=rust" alt="Language: Rust">
  <img src="https://img.shields.io/badge/Renderer-wgpu-6E56CF" alt="Renderer: wgpu">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache%202.0-blue" alt="License: Apache 2.0"></a>
</p>

<p align="center">
  <a href="https://discord.gg/CvKPXEHYRY">Discord</a> ·
  <a href="https://playconqueronline.com/">Preservation Conquer</a> ·
  <a href="https://dek.cx">dek.cx</a> ·
  <a href="https://x.com/digitalm1nd">@digitalm1nd</a> ·
  <a href="https://github.com/deklol">GitHub</a>
</p>

[Watch the gameplay video](https://i.dek.cx/8xcp.mp4)

## What's here

This fork starts in **online mode**. Its Rust transport can authenticate against
the compatibility lab, complete the native game exchange/admission and receive
character data and the server's initial map/position through its ordered entry
handshake. Implemented online systems include:

- Native login, dynamic `Server.dat` groups/servers, character creation and loading screen
- Server-backed character equipment/maps, static NPCs, dialogs, auto-pathfinding and portal/map transfers
- Walking, running, jumping, pathing and server corrections
- Bounded remote actors, monsters, combat/spell/status presentation, floor items and pickups
- Inventory, equipment, silver/CP shops, Mall, warehouse storage/banking, offline training/TG, crafting/composition and item lock
- Skills, weapon proficiencies, F1–F10 hotbar, social actions, live weather, parallax layers, region banners, region music and SFX
- Original minimap with a player marker, zoom and expand controls
- Chat, whispers, team, friends, guild, trade, booths, mentor and nobility UI & packets

If your game session disconnects, sign in again from the login screen.

Remaining work and verification boundaries include full multiplayer/remote-player
visual parity, complete spell/corpse/effect parity, live
Linux graphical validation and Stage 14 production deployment/server endpoint
and security review (client-side `--modern` TLS 1.3 / WebSocket / `--tls-ca`
is implemented and loopback-tested). See
[world UI](docs/world-ui.md) and [online setup and current limits](docs/online-client.md).
Use **`--offline`** for the independent login/creation/Twin City preview (which
can also populate Twin City NPCs/guards and preview attacks offline).

### Connection modes

- **Default (Legacy 5065):** Connects to unchanged 5065 servers over the native
  compatibility protocol and strict GBK encoding.
- **`--modern`** (`run.ps1 -Modern` / `run.sh --modern`): Enables **TLS 1.3**
  transport (raw TLS 1.3, verified server identity, 0-RTT disabled, DNS
  hostnames supported in `Server.dat`), **UTF-8** across all wire text packets,
  and full **Arabic/RTL/color emoji** UI presentation.
- **`--modern --websocket`** (`run.ps1 -Modern -WebSocket` / `run.sh --modern --websocket`):
  Requires `--modern`. Upgrades both account and game TLS 1.3 connections to
  **WebSocket over TLS 1.3 (`wss://`)** with optional endpoint paths (such as
  `felixco.com/auth` and `felixco.com/game` on port `443`) for Cloudflare Tunnel
  or reverse-proxy setups. Omit `--websocket` for direct raw TLS 1.3.
- **`--tls-ca <ca.pem>`** (`run.ps1 -Modern -TlsCa <ca.pem>` / `run.sh --modern --tls-ca <ca.pem>`): Optional with
  `--modern` to pin a private/custom Root CA certificate; when omitted, standard
  public roots are used.

See [Unicode text](docs/unicode-text.md) for emoji font preparation and
[online setup](docs/online-client.md) for endpoint details.

**This is a rewrite in progress, not the full client.** Online creation uses
the native registration protocol, and a centered native-art HUD, status,
inventory, social and combat windows are implemented against the compatibility
protocol. Full live multiplayer parity, complete spell/effect visuals and
Stage 14 production deployment/security review remain pending. Offline movement,
snapshot replays, class equipment and Super effects are available for visual testing.
Game assets are not included. See [online setup and current limits](docs/online-client.md).

Want to play the full client? **[Try it on the Preservation CO server](https://playconqueronline.com/).**

## Build and run

You need a **Conquer Online 5065 installation**. The preferred local workflow uses
Windows 11, PowerShell and Docker Desktop with Linux containers; Rust and the
Windows cross linker run inside the dedicated 5065 image. Windows x64 is the
primary target. Linux builds and headless checks are supported; graphical Linux
validation remains open.

[Download the 5065 client files](https://mega.nz/#!lVwQyJBZ!mIe5uRJu0SZGJQloky0l0kfbxRkT8UmrzYU7Z4Rb7Hg) and extract them into `assets/5065`. That folder must directly contain `ini`, `map`, `data.wdf` and `c3.wdf`, not another folder containing them. The installation stays inside this checkout under ignored assets/5065; it is excluded from source packages.

Build in Docker and launch the exported Rust executable natively on Windows:

```powershell
./scripts/windows/verify.ps1 -BuildImage -Action BuildWindows
./scripts/windows/run.ps1
```

Prepare the original static UI artwork using the Windows or Linux instructions
in [frontend preview](docs/frontend-preview.md). No Flash runtime is required.
For the offline preview, run `./scripts/windows/run.ps1 -Offline` (Linux:
`bash scripts/linux/run.sh --offline`). Use any nonempty preview credentials:
login, 3.5 seconds loading, character
creation, then another loading screen and Twin City. This does not use the server.
Use `-Offline -Scene` (Linux `--offline --scene`) to open the scene directly.

The default build exports `dist/windows-x64/debug/conquer-sandbox.exe`. Add
`-Configuration Release` to both commands for release output. The original server
is not needed for `--offline` previews. See the
[tool guide](docs/tools.md) for checks, Linux builds and reference tools.

The upstream native development route requires Rust 1.100.1 or newer plus Visual
Studio C++ Build Tools and the Windows SDK. Coding agents in this workspace use
the Docker workflow above.

```sh
git clone https://github.com/deklol/Preservation-CO-Client.git
cd Preservation-CO-Client
cargo run --release --locked -- --assets "assets/5065"
```

For developer references, use the import workflow in [agent workflow](docs/agent-workflow.md).
Normal commands use repository-local copies and preserve the original folders.

On Debian, Ubuntu, Fedora, Arch or Bazzite:

```sh
bash scripts/linux/verify.sh tests --build-image
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh
```

See [Linux setup](docs/linux.md) for runtime libraries, Docker/Podman and Bazzite guidance.

## Controls

In world mode, the window title shows character name, profession, zoom percentage,
average FPS, frame time and FPS cap (prefixed with `Offline preview` under
`--offline`), refreshed every half-second. Frame metrics measure frames
submitted for presentation over wall time, including frame pacing/waits; they
are not GPU-only timings. Skipped surface frames are not counted.

| Input | Action |
| --- | --- |
| Left click or hold | Move, or interact with an actor, floor item or NPC |
| Right click | Cast selected spell, use/equip item, or activate hotbar shortcut |
| Ctrl + click or hold | Jump (or attack when targeting an actor) |
| `/` | Toggle run/walk |
| Shift + click | Turn (or target actor) |
| Space | Stop after the current step or jump |
| Mouse wheel | Zoom scene, or scroll NPC dialog / help panel |
| Enter / Ctrl+1–Ctrl+7 / Up, Down | Focus/send chat, switch chat channels, cycle chat history |
| I, C, E, O, R (rebindable) | Toggle Inventory, Status, Equipment, Settings, or Walk/Run |
| Action panel / inventory drag to F1–F10 | Bind an action or usable item |
| F1–F10 (or Ctrl+F1–F10 if occupied) | Perform the bound action or use the item |
| [Options](docs/world-ui.md#display-options) | Set the FPS limit, Unlimited and V-Sync |
| F12 in world | Save the game window and HUD as a JPEG in `ScreenShot/` under the launch directory |
| Escape | Login: confirm exit; creation: Back; world: close NPC dialog, modal, UI panel or equipment inspection, then open exit dialog |
| Minimap buttons | Toggle crop/full-map view and expand/collapse |

In `--offline` mode, movement uses a fixed simulation clock with interpolated
rendering; online movement is driven by the network worker's presentation
timeline. Walk/run step durations come from the selected original animation
clips. See the
[timing audit and remaining fidelity limits](docs/movement-timing.md).

Edit `character.ini` and rebuild to change the local `--offline` character. Use `--help` for launch options.

## Contribute

This is an open source project for the Conquer community. Fork it, experiment, fix bugs and send pull requests. You don't need to join Discord to contribute.

Improvements to rendering, movement, collision, file readers, the minimap, tests and documentation are welcome. Keep changes focused. For larger features, open an issue first so we can agree on what belongs in the client.

Read the short [contribution guide](CONTRIBUTING.md), or [open an issue](https://github.com/deklol/Preservation-CO-Client/issues) if you find a bug.

## Developers and preservationists

Working on a Conquer client, researching the old game, or interested in helping preserve it? **[Join the Discord](https://discord.gg/CvKPXEHYRY).**

I share more detailed explanations, source snippets and progress there. You can also get involved in beta testing the full Preservation Conquer client. Find me as **_dek**.

## License and credit

By [@digitalm1nd](https://x.com/digitalm1nd) / **_dek** on Discord, for Preservation Conquer.

The source code is licensed under [Apache 2.0](LICENSE). You can use, modify and distribute it, including commercially. When redistributing, include the license, retain applicable source attribution notices, mark changed files and reproduce the relevant credits from [NOTICE](NOTICE), as required by the license.

Credit in your README or credits screen is appreciated, but Apache 2.0 also allows the NOTICE file or accompanying documentation. Game assets and the project logo are not covered by this source code license. Dependencies keep their own licenses.

## Tests

```sh
cargo test --workspace --locked
cargo run --release --locked -- --assets "assets/5065" --check-assets
```

Run `./scripts/windows/package-source.ps1` to create a source ZIP in `dist/`. No game assets or build files are packaged.

For Docker verification on Windows, run `./scripts/windows/verify.ps1 -BuildImage -Action Tests`.

## Coding agents

- [Coding agent workflow](docs/agent-workflow.md): setup for ChatGPT/Codex, Claude Code, Gemini CLI and Cursor.

`CLAUDE.md`, `GEMINI.md` and `.cursor/rules/project.mdc` point to [AGENTS.md](AGENTS.md).
