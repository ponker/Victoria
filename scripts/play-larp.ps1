param(
    [Parameter(Mandatory = $true)][string]$Game,
    [string]$Data = '',
    [switch]$SeriesS,
    [switch]$Diagnostic,
    [switch]$SkipPreload,
    [switch]$PreloadOnly,
    [switch]$SkipIntro,
    [ValidateRange(0, 24)][int]$PipelineWorkers = 0,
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

$runtime = Join-Path $repo 'bin\victoria.exe'
if (Test-Path -LiteralPath (Join-Path $source 'Cargo.toml') -PathType Leaf) {
    $targetDir = Join-Path $source 'target'
    $runtime = Join-Path $targetDir 'x86_64-pc-windows-msvc\release\victoria.exe'
    Push-Location -LiteralPath $source
    try {
        & cargo build --locked --release -p victoria --target x86_64-pc-windows-msvc --target-dir $targetDir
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

# Respect an explicit environment override, including one set by -More.
if ($PipelineWorkers -gt 0 -and -not $env:LARP_PRELOAD_THREADS -and -not $env:LARP_PRELOAD_CPU) {
    $env:LARP_PRELOAD_THREADS = [string]$PipelineWorkers
}
$console = if ($SeriesS) { 'series-s' } else { 'series-x' }
if ($Diagnostic) { $env:LARP_D3D12_DRED = '1' }
$log = $null
if ($env:LOCALAPPDATA) {
    $logDir = Join-Path $env:LOCALAPPDATA 'Victoria\Larp\logs'
    [void][IO.Directory]::CreateDirectory($logDir)
    $log = Join-Path $logDir ('play-' + [DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss-fff') + '.log')
}
$ErrorActionPreference = 'Continue'

function Convert-NativeLine {
    process {
        $line = if ($_ -is [System.Management.Automation.ErrorRecord]) { $_.ToString() } else { "$_" }
        if ($line -eq 'VICTORIA_PRELOAD_COMPLETE') { $script:preloadComplete = $true }
        $line
    }
}
function Invoke-LarpRun([switch]$Playable) {
    $launchArgs = @('run', $gameExe, '--execute', '--console', $console)
    if ($Playable -and $SkipIntro) { $launchArgs += @('--', '-skipToIIS') }
    if ($log) {
        & $runtime @launchArgs 2>&1 | Convert-NativeLine | Tee-Object -FilePath $log -Append
    } else {
        & $runtime @launchArgs 2>&1 | Convert-NativeLine
    }
    $script:runtimeExit = $LASTEXITCODE
}

# A preload consumes a crash marker on exit. Leave it for the playable run.
$alreadyPreload = $null -ne [Environment]::GetEnvironmentVariable('LARP_PRELOAD', 'Process')
$safeRequested = @($env:LARP_SAFE_MODE, $env:LARP_SAFE_STRICT) | Where-Object { $_ -and $_.Trim() -match '^(?i:1|on|yes|true)$' }
$doPreload = -not $SkipPreload -and -not $alreadyPreload -and -not $safeRequested
if ($doPreload) {
    $cachePaths = @(& $runtime config --get cache_dir 2>$null | Where-Object {
        $_ -is [string] -and [IO.Path]::IsPathRooted($_)
    })
    if ($LASTEXITCODE -ne 0 -or $cachePaths.Count -ne 1 -or -not $cachePaths[0]) {
        Write-Warning 'Could not determine the cache location; skipping preload to preserve crash recovery.'
        $doPreload = $false
    } elseif (Test-Path -LiteralPath (Join-Path $cachePaths[0] 'safe-mode.marker')) {
        Write-Host 'A previous run ended unexpectedly; starting the game directly so Safe Mode can recover it.'
        $doPreload = $false
    }
}
if ($doPreload) {
    Write-Output 'Preparing previously recorded pipelines before play...'
    $script:preloadComplete = $false
    $env:LARP_PRELOAD = '1'
    try { Invoke-LarpRun } finally { Remove-Item Env:LARP_PRELOAD -ErrorAction SilentlyContinue }
    if ($script:runtimeExit -ne 0) { exit $script:runtimeExit }
    if (-not $script:preloadComplete) {
        Write-Error 'Pipeline preload did not finish; the game was not started. Check the launch log.'
        exit 1
    }
}
if ($PreloadOnly) { exit 0 }
Write-Output 'Starting game...'
$preloadOnly = ([string]$env:LARP_PRELOAD).Trim() -match '^(?i:1|on|true|yes)$'
Invoke-LarpRun -Playable:(-not $preloadOnly)
exit $script:runtimeExit
