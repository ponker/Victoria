param([switch]$Disable)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$source = Join-Path $repo 'larp\Cargo.toml'
$bin = if (Test-Path -LiteralPath $source -PathType Leaf) {
    Join-Path $repo 'larp\target\x86_64-pc-windows-msvc\release'
} else {
    Join-Path $repo 'bin'
}
if (Get-Process -Name victoria -ErrorAction SilentlyContinue) {
    throw 'Close Victoria before changing its OptiScaler installation.'
}
# Preview 5 and later load the named DLL explicitly. Moving it out of the
# load path makes the packaged copy available to re-enable offline.
$bundled = Join-Path $bin 'OptiScaler.dll'
$disabled = "$bundled.disabled"
$expected = 'E2300905B2B7E6E14C8C4B02C0C555C4582FAFC92A2E36E117CE027B7E259D59'
$managed = @($bundled, $disabled) | Where-Object {
    (Test-Path -LiteralPath $_ -PathType Leaf) -and
    ((Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash -eq $expected)
}
$proxy = Join-Path $bin 'dxgi.dll'
$ownsProxy = (Test-Path -LiteralPath $proxy -PathType Leaf) -and
    ((Get-FileHash -LiteralPath $proxy -Algorithm SHA256).Hash -eq $expected)

if ($Disable) {
    if ($bundled -in $managed) {
        if (Test-Path -LiteralPath $disabled) { throw "Move the existing file first: $disabled" }
        Move-Item -LiteralPath $bundled -Destination $disabled
    }
    if ($ownsProxy) { Remove-Item -LiteralPath $proxy }
    Write-Host 'Victoria''s OptiScaler is disabled.'
    exit 0
}

if ($bundled -in $managed -or $ownsProxy) {
    Write-Host 'OptiScaler is already enabled.'
    exit 0
}
if (Test-Path -LiteralPath $bundled) { throw "An unmanaged OptiScaler.dll is already installed: $bundled" }
if ($disabled -in $managed) {
    Move-Item -LiteralPath $disabled -Destination $bundled
    Write-Host 'OptiScaler is enabled.'
    exit 0
}

$files = Join-Path $repo 'optiscaler'
& (Join-Path $repo 'd3d12\scripts\get-optiscaler.ps1') -To $files
[void][IO.Directory]::CreateDirectory($bin)
foreach ($name in @('libxess.dll', 'libxess_fg.dll', 'libxell.dll', 'fakenvapi.dll', 'fakenvapi.ini')) {
    $dest = Join-Path $bin $name
    if (-not (Test-Path -LiteralPath $dest)) {
        Copy-Item -LiteralPath (Join-Path $files $name) -Destination $dest
    }
}
$ini = Join-Path $bin 'OptiScaler.ini'
if (-not (Test-Path -LiteralPath $ini)) {
    Copy-Item -LiteralPath (Join-Path $files 'OptiScaler-LARP.ini') -Destination $ini
}
Copy-Item -LiteralPath (Join-Path $files 'OptiScaler.dll') -Destination $bundled
Write-Host 'OptiScaler is enabled. See larp/docs/frame-generation.md for Streamline, DLSS and GPU-specific setup.'
