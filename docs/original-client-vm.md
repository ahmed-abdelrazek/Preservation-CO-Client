# Original-client desktop research

The rewrite has a native Rust UI and does not embed Flash. These commands run
the supplied Windows executable as a private reference for
[login research](login-ui-reference.md), not as the rewritten game.

For routine Windows comparisons, [launch the prepared copy directly on the host](#direct-windows-host-launch-and-linux).
The Hyper-V instructions below apply only to guest-specific research.

## Payload and Hyper-V

Use a verified disposable client from [the server lab](server-lab.md). Never
launch or change the frozen assets/5065 installation. Build tools in Docker;
run the exported Rust utility natively for local file IO:

```powershell
./scripts/windows/verify.ps1 -Action BuildTools
./dist/tools/windows-x64/client-tools.exe package-lab-client . private-validation/server-lab/run02
```

The private guest-client.zip and guest-client.json include only frozen-listed
files, allow explicit lab Server.dat/GameSetUp.ini mutations, and exclude extra
files such as the experimental Flash manifest. Existing payloads are preserved.
The guest independently checks ZIP SHA-256 and executable identity before launch.

Sign into the VM desktop first. Guest Service Interface must be healthy. Run
these helpers in **Windows PowerShell 5.1 as administrator**; their WMI APIs
require Get-WmiObject. No persistent privileged helper or host group change is
needed:

```powershell
./scripts/windows/inspect-original-vm.ps1 -VmName 'Win8.1Pro32bit' -OutputDirectory private-validation/hyper-v/win81 -RunDxDiag -CaptureWidth 1152 -CaptureHeight 720
./scripts/windows/stage-original-vm.ps1 -VmName 'Win8.1Pro32bit' -OutputDirectory private-validation/hyper-v/win81 -Launch
```

Staging checkpoints only the named running VM, records its original network,
disconnects its adapters and transfers the payload/bootstrap through Copy-VMFile.
No guest password is needed. It uses a new directory below
C:\Users\Public\Documents\ConquerLab and refuses an existing transfer report.
Extraction also refuses an existing client directory. Preserve both instead of
extracting over an active client.

Networking stays disconnected. Close legacy programs before deliberately
restoring the saved adapter connections or pre-test checkpoint. The guest cannot
reach the Docker network-none server lab; a server-backed session remains a
separate test.

```powershell
./scripts/windows/inspect-original-vm.ps1 -VmName 'Win8.1Pro32bit' -OutputDirectory private-validation/hyper-v/win81 -CaptureScreen -CaptureWidth 1152 -CaptureHeight 720
./scripts/windows/inspect-original-vm.ps1 -VmName 'Win8.1Pro32bit' -OutputDirectory private-validation/hyper-v/win81 -InspectClient -CaptureWidth 1152 -CaptureHeight 720
./dist/tools/windows-x64/client-tools.exe decode-vm-thumbnail <capture.raw> <new.png> 1152 720
```

InspectClient transfers a uniquely named read-only process/bootstrap status
script and displays its output. GuestKeys accepts up to eight Tab/Enter/Escape/
arrow keys in the prepared disconnected guest; inspect the current screen before
sending input. CaptureScreen sends no guest input. Captures/reports remain private.
Decode using dimensions from the report. The Rust decoder validates RGB565 length
and handles the four-byte prefix observed on this host; it refuses overwrite.
Early timed captures can still show extraction: capture again before diagnosing.

### Enhanced-session capture

Enhanced VM Connection uses Remote Desktop and redirected devices. WMI thumbnails
and keyboard input target the basic console, which can be black or locked while
the enhanced session shows a working game. Do not send console keys to control
an enhanced-session game.

```powershell
./scripts/windows/capture-vm-window.ps1 -VmName 'Win8.1Pro32bit'
```

Run in the host interactive desktop with access to VM Connection. This captures
only the uniquely named, restored vmconnect window through PrintWindow, writes
a private PNG/report, and sends no input. It neither captures the whole host
desktop nor switches guest sessions. Inspect the PNG: unsupported surfaces can
still produce a blank capture.

RepairGuestControls is an explicit dependency experiment for this 32-bit guest.
It requests guest UAC elevation, verifies the fixed corpus hashes, stops only
Conquer/TQAT processes from this prepared directory, registers its bundled
TABCTL32.OCX, MSINET.OCX and Flash.ocx, then retries Conquer. It changes the guest
registry; use only the checkpointed, disconnected reference VM. It never
registers a control on the host. Capture the result before claiming success.

## Observations and limits

- Win7Ult32bitSP1 reported DirectDraw/Direct3D/AGP unavailable.
- Win8.1Pro32bit reported all three enabled. This does not prove C3 rendering.
- The verified client extracted and started in Win8.1. Continuing Windows's
  compatibility prompt exposed bundled TQAT error 339: TABCTL32.OCX is present
  in zftqat/ but unregistered.
- Bootstrap found no Flash ActiveX registration. The standalone Flash Player
  executable is a separate component from the game's COM control.
- Guest-only registration of all three bundled controls subsequently passed.
  TQAT started and displayed its account-protection notification. The game then
  switched graphics modes, while Hyper-V thumbnails remained black. The owner
  observed an audio-driver warning over the startup splash;
  dismissing it allowed the game to reach its login interface. This is an
  owner-confirmed startup result. Capturing the enhanced VM Connection window
  subsequently verified the live version-5065 login layout independently.
  Its first server card reads Lab5065, matching the private Server.dat mutation.
  The warning text remains owner-reported; audio can differ by session.
- The initial startup experiment did not reach authenticated play; the owner
  tried test/test and captured a Server.dat error. Loopback in Server.dat triggers
  an original-client rejection; see [the diagnosis](server-lab.md#loopback-is-a-startup-only-profile).
  The later same-VM native server and [account-only Rust routing hook](reference-hook.md)
  did reach creation/world entry/TwinCity, as shown in the
  [owner recordings](login-ui-reference.md#owner-recordings). GM permission is
  still unverified; keep these later results separate from the startup experiment.

## Direct Windows host launch and Linux

The Windows reference launcher routes account login to localhost. The game
uses the address in the 1055 response. With the Docker bridge on localhost
ports 9958 and 5816 and the lab redirect at 10.50.65.1, use the following
when the host already owns 10.50.65.1 and nothing listens there on port 5816.

```powershell
./scripts/windows/run-original.ps1 -PrepareOnly
./scripts/windows/verify.ps1 -Action BuildTools
./scripts/windows/run-original.ps1 -HostGameRelay
```

The Windows wrapper verifies prepared Conquer.exe/Flash.ocx, adds an authored
application-local COM manifest and launches Conquer.exe blacknull. It performs
no host registry registration. The optional relay accepts only the host's own
10.50.65.1 address and forwards game traffic to 127.0.0.1:5816. Keep the
wrapper open. It stops the relay when the launcher exits, with a four-hour
relay limit. Omit the switch if the game redirect is already served.
No guest, network adapter setup or firewall change is part of the launcher.
On December 21 the prepared original client reached map 1038 twice on this
host through a temporary relay with these endpoints. The frozen installation
is untouched.

In the later long-flight test the compiled relay accepted the game connection
but the original client stayed at loading. The Docker bridge logged 331 bytes
from the server and zero from the client before disconnect. A fresh launch
with the temporary host relay reached the world and recorded both
[full flights](actors-combat.md#full-diagonal-flights-observed-on-the-windows-host).
The compiled Windows helper reproduced the stall in three local tests.
After a server greeting, a delayed client reply timed out each time and
the helper logged Winsock 10035. The accepted socket inherited nonblocking
mode from the listener. A read before the reply arrived ended the upload
worker. The listener still polls, but the relay now explicitly sets both
connected streams to blocking mode with read and write timeouts before
cloning them for the workers.

🟢 **PASSED** — All three delayed round trips succeeded after rebuilding
`client-tools.exe`. The original Windows 5065 client then entered map 1038
through `run-original.ps1 -HostGameRelay` with the disposable observer.
The private window capture is `private-validation/server-lab/host49/relay55.png`.
The regression `relay_waits_for_delayed_client_reply_on_inherited_nonblocking_socket`
forces the accepted socket into nonblocking mode even on platforms where it
would ordinarily start in blocking mode.

scripts/linux/run-original.sh uses the isolated Wine observation harness. The
original PE executable is not native Linux; graphics/COM failures are recorded
in the server-lab guide. Hyper-V host control requires Windows; the private
payload packer and thumbnail decoder are portable Rust utilities.
