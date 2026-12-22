# Original 5065 Client `Server.dat` Loopback Rejection & Bypass

## Symptom

When logging into the original 32-bit 5065 client (`Conquer.exe`, SHA-256 `97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`) with `127.0.0.1` (or the local machine's own IPv4 address, such as `10.50.65.1`) in `Server.dat`, clicking **Login** fails immediately with `StrRes.ini` resource `10012`:

> `Failed to open the Server.dat file. Please reinstall the game.`

This error does **not** mean `Server.dat` is missing or unreadable — the same message string is reused when endpoint validation rejects the selected server IP.

---

## Root Cause (Static & Runtime Evidence)

Disassembly of the frozen `Conquer.exe` binary in Ghidra (`REA 7.1.0`) shows the login path at `0x43201b` calling the endpoint validator `FUN_00432d10` (`0x432d10`):

1. **Loopback octet check (`0x432d6c`)**:
   - Calls Winsock `Ordinal_11` (`inet_addr`) on the server IP string from `Server.dat`.
   - Extracts the first octet (`(char)iVar1`). If the first octet is `0x7f` (`127`, i.e. any `127.x.x.x` loopback address), `0x432d6c` returns `1` (rejected).
2. **Self-IP check (`0x432d35`)**:
   - Checks the parsed IP against the vector of local IPv4 addresses bound to the host (`this + 0xc4 .. 0xc8`, populated from local interface/host resolution).
   - If the `Server.dat` IP matches any local IP on the machine running `Conquer.exe` (for example `10.50.65.1` on the host's `vEthernet (Preservation-Client-Lab)` adapter), `0x432d35` returns `true` (rejected).
3. **Shared error (`0x432028`)**:
   - Whenever `FUN_00432d10` returns `1`, `0x432028` displays `StrRes.ini` entry `10012` (`"Failed to open the Server.dat file. Please reinstall the game."`).

Importantly, **only the account-server IP (`Ip1` in `Server.dat`, port `9958`) is checked by `0x432d10`**. Once the account server authenticates the login and returns the game-server redirect packet (`1055`, pointing to `10.50.65.1:5816` or `127.0.0.1:5816`), `Conquer.exe` connects to the game server without running `0x432d10` again.

---

## How to Bypass It (Without Patching `Conquer.exe`)

Because modifying the frozen `Conquer.exe` binary is forbidden, the bypass uses a two-part **non-patching** workaround in `tools/reference-hook` and `scripts/windows/run-original.ps1`:

1. **Non-loopback, non-local placeholder in disposable `Server.dat`**:
   - `scripts/windows/run-original.ps1` backs up the disposable lab `Server.dat` to `Server.dat.before-hook` and replaces `127.x.x.x` account IPs with the RFC 5737 documentation placeholder **`192.0.2.1`**.
   - `192.0.2.1` is neither `127.x.x.x` nor bound to any local adapter, so `FUN_00432d10` passes cleanly.
   - `assets/5065/Server.dat` stays frozen and untouched.

2. **Account-only Winsock `connect()` IAT hook (`reference-launcher.exe` + `reference_hook.dll`)**:
   - `reference-launcher.exe` spawns `Conquer.exe blacknull` from the prepared disposable client copy, verifies the frozen SHA-256 hashes of `Conquer.exe` and `Net.dll`, and injects `reference_hook.dll` into the child process's Winsock `connect()` IAT slot (`LabConnect` in `tools/reference-hook/src/lib.rs`).
   - When `Conquer.exe` calls `connect()` on **IPv4 port `9958`** (account server), `LabConnect` routes a private copy of the `sockaddr_in` to **`127.0.0.1:9958`** (the local `preservation-co-online-bridge` listener).
   - Game-server connections on **port `5816`** and all other ports pass through untouched to the address supplied by the account redirect.

---

## Commands

Build the 32-bit Windows reference hook (once, or after updating `tools/reference-hook`):

```powershell
./scripts/windows/reference-hook.ps1
```

Prepare and launch the original 5065 client against the running local lab bridge:

```powershell
./scripts/windows/verify.ps1 -Action BuildTools
./scripts/windows/run-original.ps1 -HostGameRelay
```

The [host game relay](original-client-vm.md#direct-windows-host-launch-and-linux)
requires the existing local address 10.50.65.1 and a free port 5816 there.
Omit the switch if the redirected game address is already served.
The Rust client connects directly to localhost via `server/Server.dat`.
