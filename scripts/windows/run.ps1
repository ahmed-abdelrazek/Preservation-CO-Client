[CmdletBinding()]
param(
    [string]$AssetsPath,
    [ValidateSet('Debug','Release')][string]$Configuration = 'Debug',
    [uint32]$Map,
    [ValidateRange(1,4)][int]$Body,
    [switch]$CheckAssets,
    [string]$CheckLoginIntro,
    [switch]$Modern,
    [switch]$WebSocket,
    [string]$TlsCa,
    [string]$CheckUnicode,
    [string]$CheckOnlineWorld,
    [string]$CheckActorAssets,
    [string]$CheckWorldUi,
    [string]$UiOutput,
    [string]$CheckOnlineWarmup,
    [string]$ExportNpcDialog,
    [switch]$Scene,
    [switch]$Offline,
    [string]$OfflineSnapshot,
    [switch]$Online,
    [string]$ServerCatalog,
    [switch]$HelpOnly
)
. (Join-Path $PSScriptRoot 'common.ps1')
$executable = Resolve-ProjectPath "dist/windows-x64/$($Configuration.ToLowerInvariant())/conquer-sandbox.exe" -MustExist
$clientArgs = @('--help')
if (-not $HelpOnly) {
    $clientArgs = @()
    if ($PSBoundParameters.ContainsKey('AssetsPath') -and $AssetsPath) {
        $assets = Resolve-ProjectPath $AssetsPath -MustExist
        $clientArgs += @('--assets',$assets)
    } else {
        $exeDir = Split-Path -Parent $executable
        $hasLocalAssets = (Test-Path -LiteralPath (Join-Path $exeDir 'data.wdf')) -or (Test-Path -LiteralPath (Join-Path $exeDir 'ini'))
        if (-not $hasLocalAssets) {
            $repoAssets = Resolve-ProjectPath 'assets/5065'
            if (Test-Path -LiteralPath $repoAssets) { $clientArgs += @('--assets',$repoAssets) }
        }
    }
    if ($PSBoundParameters.ContainsKey('Map')) { $clientArgs += @('--map',"$Map") }
    if ($PSBoundParameters.ContainsKey('Body')) { $clientArgs += @('--body',"$Body") }
    if ($CheckAssets) { $clientArgs += '--check-assets' }
    if ($CheckLoginIntro) { $clientArgs += @('--check-login-intro',(Resolve-ProjectPath $CheckLoginIntro)) }
    if ($Modern) { $clientArgs += '--modern' }
    if ($WebSocket) {
        if (-not $Modern) { throw '-WebSocket requires -Modern.' }
        $clientArgs += '--websocket'
    }
    if ($TlsCa) {
        if (-not $Modern) { throw '-TlsCa requires -Modern.' }
        $caPath = if (Test-Path -LiteralPath $TlsCa) { (Resolve-Path -LiteralPath $TlsCa).Path } else { Resolve-ProjectPath $TlsCa -MustExist }
        $clientArgs += @('--tls-ca',$caPath)
    }
    if ($CheckUnicode) {
        if (-not $Modern) {throw '-CheckUnicode requires -Modern.'}
        $clientArgs += @('--check-unicode',(Resolve-ProjectPath $CheckUnicode))
    }
    if ($CheckOnlineWorld) { $clientArgs += @('--check-online-world',(Resolve-ProjectPath $CheckOnlineWorld -MustExist)) }
    if($CheckActorAssets){
        if($CheckWorldUi -or -not $UiOutput){throw '-CheckActorAssets needs -UiOutput and excludes -CheckWorldUi.'}
        $clientArgs += @('--check-actor-assets',(Resolve-ProjectPath $CheckActorAssets -MustExist),(Resolve-ProjectPath $UiOutput))
    }
    if ($CheckWorldUi) {
        if (-not $UiOutput) {throw '-CheckWorldUi requires -UiOutput with a new output directory.'}
        $clientArgs += @('--check-world-ui',(Resolve-ProjectPath $CheckWorldUi -MustExist),(Resolve-ProjectPath $UiOutput))
    } elseif ($UiOutput -and -not $CheckActorAssets) {throw '-UiOutput requires -CheckWorldUi or -CheckActorAssets.'}
    if ($CheckOnlineWarmup) { $clientArgs += @('--check-online-warmup',(Resolve-ProjectPath $CheckOnlineWarmup)) }
    if ($ExportNpcDialog) { $clientArgs += @('--export-npc-dialog',(Resolve-ProjectPath $ExportNpcDialog)) }
    if ($Scene) { $clientArgs += '--scene' }
    if ($Offline) { $clientArgs += '--offline' }
    if ($OfflineSnapshot) {
        if (!$Offline -or $Online) { throw '-OfflineSnapshot requires -Offline and excludes -Online.' }
        $clientArgs += @('--offline-snapshot',(Resolve-ProjectPath $OfflineSnapshot -MustExist))
    }
    if ($Online) { $clientArgs += '--online' }
    if ($ServerCatalog) { $clientArgs += @('--server-catalog',(Resolve-ProjectPath $ServerCatalog -MustExist)) }
}
# GUI executables are asynchronous with PowerShell's call operator. Wait
# explicitly; quote each literal argument for paths containing spaces.
$startParams = @{
    FilePath = $executable
    WorkingDirectory = $script:Repository
    WindowStyle = 'Normal'
    Wait = $true
    PassThru = $true
}
if ($clientArgs.Count -gt 0) {
    $quotedArgs = @($clientArgs | ForEach-Object { '"' + ([regex]::Replace(([regex]::Replace($_,'(\\*)"','$1$1\"')),'(\\+)$','$1$1')) + '"' })
    $startParams['ArgumentList'] = $quotedArgs
}
$process = Start-Process @startParams
if ($process.ExitCode -ne 0) { throw "Client exited with code $($process.ExitCode)." }
