$ErrorActionPreference = 'Stop'
$script:Repository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
# `--mount key=value,key=value` cannot carry a comma inside a value.
if ($script:Repository.Contains(',')) { throw 'The repository path must not contain a comma (container mount syntax).' }
$script:RustImage = 'preservation-co-rust:1.100.1'
$script:Engine = $env:CONTAINER_ENGINE
if (-not $script:Engine) { $script:Engine = 'docker' }
if ($script:Engine -notin @('docker','podman')) { throw 'CONTAINER_ENGINE must be docker or podman.' }
# Like Linux `realpath -m`: a junction or symlink inside the repository must not
# lead outside it. Skipped where the runtime cannot resolve link targets.
function Assert-NoLinkEscape([string]$Path) {
    $root = $script:Repository + [IO.Path]::DirectorySeparatorChar
    $cursor = $Path
    while ($cursor -and $cursor.Length -gt $script:Repository.Length) {
        if (Test-Path -LiteralPath $cursor) {
            $item = Get-Item -LiteralPath $cursor -Force
            if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -and $item.PSObject.Methods['ResolveLinkTarget']) {
                $target = $item.ResolveLinkTarget($true)
                $full = if ($target) { [IO.Path]::GetFullPath($target.FullName) } else { $null }
                if (-not $full -or -not ($full + [IO.Path]::DirectorySeparatorChar).StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) {
                    throw 'A repository path must not follow a link that leaves the repository.'
                }
            }
        }
        $cursor = Split-Path -Parent $cursor
    }
}
function Resolve-ProjectPath([string]$Path, [switch]$MustExist) {
    if (-not [IO.Path]::IsPathRooted($Path)) { $Path = Join-Path $script:Repository $Path }
    $resolved = [IO.Path]::GetFullPath($Path)
    if ($MustExist) { $resolved = (Resolve-Path -LiteralPath $resolved).Path }
    if (-not $resolved.StartsWith($script:Repository + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Use repository-local paths. Import external inputs with import-references.ps1 first.'
    }
    Assert-NoLinkEscape $resolved
    return $resolved
}
function Invoke-Container([string[]]$Arguments) {
    & $script:Engine @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Container command failed with exit code $LASTEXITCODE." }
}
function Get-RustArguments([switch]$WritableSource) {
    $source = "type=bind,source=$script:Repository,target=/workspace,readonly"
    if ($WritableSource) { $source = "type=bind,source=$script:Repository,target=/workspace" }
    return @('run','--rm','--mount',$source,
        '--mount','type=volume,source=preservation-co-5065-cargo,target=/usr/local/cargo/registry',
        '--mount','type=volume,source=preservation-co-5065-target,target=/build/target')
}
