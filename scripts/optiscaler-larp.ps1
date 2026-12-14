param([switch]$Disable)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$source = Join-Path $repo 'larp\Cargo.toml'
$bin = if (Test-Path -LiteralPath $source -PathType Leaf) {
    Join-Path $repo 'larp\target\x86_64-pc-windows-msvc\release'
} else {
    Join-Path $repo 'bin'
}
if (Get-Process -Name larp -ErrorAction SilentlyContinue) {
    throw 'Close LARP before changing its OptiScaler installation.'
}
$proxy = Join-Path $bin 'dxgi.dll'
$expected = 'E2300905B2B7E6E14C8C4B02C0C555C4582FAFC92A2E36E117CE027B7E259D59'
if (Test-Path -LiteralPath $proxy) {
    if ((Get-FileHash -LiteralPath $proxy -Algorithm SHA256).Hash -ne $expected) {
        throw "An unrelated dxgi.dll is already installed: $proxy"
    }
    if ($Disable) {
        Remove-Item -LiteralPath $proxy
        Write-Host 'OptiScaler is disabled.'
        exit 0
    }
}
if ($Disable) { exit 0 }

$files = Join-Path $repo 'optiscaler'
& (Join-Path $repo 'd3d12\scripts\get-optiscaler.ps1') -To $files
[void][IO.Directory]::CreateDirectory($bin)
foreach ($name in @('libxess.dll', 'libxess_fg.dll', 'libxell.dll')) {
    $dest = Join-Path $bin $name
    if (-not (Test-Path -LiteralPath $dest)) {
        Copy-Item -LiteralPath (Join-Path $files $name) -Destination $dest
    }
}
$ini = Join-Path $bin 'OptiScaler.ini'
if (-not (Test-Path -LiteralPath $ini)) {
    Copy-Item -LiteralPath (Join-Path $files 'OptiScaler-LARP.ini') -Destination $ini
}
if (-not (Test-Path -LiteralPath $proxy)) {
    Copy-Item -LiteralPath (Join-Path $files 'OptiScaler.dll') -Destination $proxy
}
Write-Host 'OptiScaler files installed. See larp/docs/frame-generation.md for Streamline, DLSS and GPU-specific setup.'
