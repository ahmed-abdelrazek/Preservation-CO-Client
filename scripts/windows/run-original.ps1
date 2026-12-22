[CmdletBinding()]
param(
    [string]$LabPath='private-validation/server-lab/run02',
    [switch]$PrepareOnly,
    [switch]$HostGameRelay,
    [switch]$Wait
)
. (Join-Path $PSScriptRoot 'common.ps1')
$lab=Resolve-ProjectPath $LabPath -MustExist
if (-not (Test-Path -LiteralPath (Join-Path $lab 'CLIENT-PREPARED.json'))) { throw 'Prepare and verify a disposable client copy first.' }
$client=Join-Path $lab 'client'
$baseline=Get-Content -Raw (Resolve-ProjectPath 'private-validation/baselines/5065-original.json' -MustExist) | ConvertFrom-Json
foreach ($name in @('Conquer.exe','Flash.ocx')) {
    $stream=[IO.File]::OpenRead((Join-Path $client $name)); $sha=[Security.Cryptography.SHA256]::Create()
    try { $digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
    finally { $stream.Dispose(); $sha.Dispose() }
    if ($digest -ne $baseline.files.PSObject.Properties[$name].Value.sha256) { throw "Prepared $name differs from the frozen reference." }
}
$template=Resolve-ProjectPath 'tools/original-client/Conquer.exe.manifest' -MustExist
$destination=Join-Path $client 'Conquer.exe.manifest'
if (Test-Path -LiteralPath $destination) {
    if ([IO.File]::ReadAllText($destination) -ne [IO.File]::ReadAllText($template)) { throw 'Preserve or relocate the existing custom application manifest first.' }
} else { Copy-Item -LiteralPath $template -Destination $destination }
$serverDat=Join-Path $client 'Server.dat'
$serverDatBackup=Join-Path $client 'Server.dat.before-hook'
if (Test-Path -LiteralPath $serverDat) {
    $rawDat=[IO.File]::ReadAllText($serverDat)
    if ($rawDat -match '(?m)^Ip\d+=127\.') {
        if (-not (Test-Path -LiteralPath $serverDatBackup)) {
            Copy-Item -LiteralPath $serverDat -Destination $serverDatBackup
        }
        $patched=[regex]::Replace($rawDat,'(?m)^(Ip\d+)=127\.[^\r\n]*','$1=192.0.2.1')
        [IO.File]::WriteAllText($serverDat,$patched,[Text.Encoding]::ASCII)
    }
}
Write-Output 'Prepared application-local Flash activation and non-loopback Server.dat placeholder (192.0.2.1) for the original reference client; no registry registration was performed.'
if ($PrepareOnly) { return }
$launcher=Resolve-ProjectPath 'dist/tools/windows-x86/reference-hook/reference-launcher.exe'
if (-not (Test-Path -LiteralPath $launcher)) {
    throw 'Build the reference hook first with ./scripts/windows/reference-hook.ps1.'
}
$launcherArgs=@('--client',$client)
if ($Wait -or $HostGameRelay) { $launcherArgs+='--wait' }
$relay=$null
try {
    if ($HostGameRelay) {
        $tools=Resolve-ProjectPath 'dist/tools/windows-x64/client-tools.exe' -MustExist
        $relay=Start-Process -FilePath $tools -ArgumentList 'lab-host-game' -WindowStyle Hidden -PassThru
        if ($relay.WaitForExit(750)) {
            throw 'Host relay failed. Check that 10.50.65.1 is local, port 5816 is free there and BuildTools is current.'
        }
    }
    $game=Start-Process -FilePath $launcher -ArgumentList $launcherArgs -WorkingDirectory $client -WindowStyle Normal -PassThru
    Write-Output "Original Windows client routed via reference-launcher PID $($game.Id) (account 9958 -> 127.0.0.1:9958; game 5816 preserved)."
    if ($HostGameRelay) {
        while (!$game.WaitForExit(1000)) {
            if ($relay.HasExited) { throw 'The host game relay stopped or reached its four-hour limit.' }
        }
        if ($game.ExitCode -ne 0) { throw "Reference launcher exited with code $($game.ExitCode)." }
    }
} finally {
    if ($relay -and !$relay.HasExited) { Stop-Process -InputObject $relay }
}
