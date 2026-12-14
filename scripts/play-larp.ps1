param(
    [Parameter(Mandatory = $true)][string]$Game,
    [string]$Data = '',
    [switch]$SeriesS,
    [switch]$Diagnostic,
    [switch]$NoDlss,
    [ValidateSet('', 'quality', 'balanced', 'performance', 'ultra')][string]$Dlss = '',
    [switch]$NoFrameGen,
    [switch]$FsrFrameGen,
    [ValidateSet(0, 2, 3, 4, 5, 6)][int]$FrameGen = 0,
    [ValidateSet('', '2160', '1440', '1080', '720')][string]$Resolution = '',
    [hashtable]$More = @{}
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$source = Join-Path $repo 'larp'
$gameDir = (Resolve-Path -LiteralPath $Game).ProviderPath
$gameExe = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $gameExe -PathType Leaf)) {
    throw "The game folder does not contain game_scarlett_master.exe: $gameDir"
}
foreach ($name in $More.Keys) {
    if ($name -cnotmatch '^LARP_[A-Z0-9_]{1,64}$' -or $name -in @('LARP_GAME_DIR', 'LARP_DATA_DIR')) {
        throw "Invalid runtime variable: $name"
    }
}

$runtime = Join-Path $repo 'bin\larp.exe'
if (Test-Path -LiteralPath (Join-Path $source 'Cargo.toml') -PathType Leaf) {
    $targetDir = Join-Path $source 'target'
    $runtime = Join-Path $targetDir 'x86_64-pc-windows-msvc\release\larp.exe'
    Push-Location -LiteralPath $source
    try {
        & cargo build --locked --release -p larp --target x86_64-pc-windows-msvc --target-dir $targetDir
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
}
if (-not (Test-Path -LiteralPath $runtime -PathType Leaf)) {
    throw "Victoria's LARP runtime is missing: $runtime"
}

$env:LARP_GAME_DIR = $gameDir
if (-not $Data -and $env:LOCALAPPDATA) { $Data = Join-Path $env:LOCALAPPDATA 'Victoria\Larp\data' }
if ($Data) { $env:LARP_DATA_DIR = [IO.Path]::GetFullPath($Data) }
if ($NoDlss) { $env:LARP_UPSCALER = 'off' }
elseif ($Dlss) {
    $env:LARP_UPSCALER = 'dlss'
    $env:LARP_UPSCALER_SCALE = if ($Dlss -eq 'ultra') { 'ultra performance' } else { $Dlss }
}
if ($NoFrameGen) { $env:LARP_FRAME_GENERATION = 'off' }
elseif ($FrameGen -gt 0) { $env:LARP_FRAME_GENERATION = "${FrameGen}x" }
elseif ($FsrFrameGen) { $env:LARP_FRAME_GENERATION = '2x' }
if ($FsrFrameGen) { $env:LARP_FRAME_GENERATOR = 'fsr' }
if ($Resolution) { $env:LARP_RESOLUTION = "${Resolution}p" }

foreach ($name in $More.Keys) {
    [Environment]::SetEnvironmentVariable($name, [string]$More[$name], 'Process')
}

$console = if ($SeriesS) { 'series-s' } else { 'series-x' }
if ($Diagnostic) { $env:LARP_D3D12_DRED = '1' }
if ($env:LOCALAPPDATA) {
    $logDir = Join-Path $env:LOCALAPPDATA 'Victoria\Larp\logs'
    [void][IO.Directory]::CreateDirectory($logDir)
    $log = Join-Path $logDir ('play-' + [DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss-fff') + '.log')
    $ErrorActionPreference = 'Continue'
    & $runtime run $gameExe --execute --console $console 2>&1 | ForEach-Object {
        if ($_ -is [System.Management.Automation.ErrorRecord]) { $_.ToString() } else { $_ }
    } | Tee-Object -FilePath $log
} else {
    & $runtime run $gameExe --execute --console $console
}
exit $LASTEXITCODE
