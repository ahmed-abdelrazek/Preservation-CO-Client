[CmdletBinding()]param(
    [Parameter(Mandatory=$true)][string]$Reference,
    [Parameter(Mandatory=$true)][string]$Output,
    [string]$Baseline='server/baseline',
    [switch]$Dialogs
)
. (Join-Path $PSScriptRoot 'common.ps1')
$out = Resolve-ProjectPath $Output
$base = Resolve-ProjectPath $Baseline -MustExist
$source = '/workspace' + $base.Substring($script:Repository.Length).Replace('\','/')
if (-not $out.StartsWith((Join-Path $script:Repository 'private-validation\'), [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Choose a new output directory inside private-validation.'
}
if (Test-Path -LiteralPath $out) {throw 'Choose a new output directory.'}
$mounts = @()
foreach ($name in 'zf.sql','GameServer/ini/En_Res.ini','GameServer/ini/StrRes.ini') {
    $path = (Resolve-Path -LiteralPath (Join-Path $Reference $name)).Path
    if ($path.Contains(',')) { throw 'Unsupported comma in reference path.' }
    $mounts += @('--mount',"type=bind,source=$path,target=/reference/$name,readonly")
}
$parent = Split-Path -Parent $out
if (!(Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Path $parent | Out-Null }
$mounts += @('--mount',"type=bind,source=$parent,target=/review")
$command = if ($Dialogs) { 'match-server-dialogs' } else { 'match-server-english' }
Invoke-Container ((Get-RustArguments) + $mounts + @('--network','none',$script:RustImage,
    'cargo','run','--offline','--locked','-p','client-tools','--',$command,
    $source,'/reference',('/review/' + (Split-Path -Leaf $out))))
