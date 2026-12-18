# Builds the launcher for the PC it runs on: code compiled for the x86-64-v3 baseline.
#
# `cargo build --release` makes an EXE any 64-bit Windows CPU can run. This one also uses AVX2, BMI2, FMA,
# F16C, LZCNT, MOVBE, POPCNT and the SSE4.x family (every Intel Core since Haswell, 2013, and every AMD core
# since Excavator, 2015): the baseline LARP's own tools\build-windows-x86-64-v3.ps1 uses and the one VODKA
# ships. On an older CPU the EXE stops with 0xC000001D (illegal instruction).
#
# It writes target\shipping\victoria-glass.exe. Nothing is installed: copy it over the Launcher's EXE when
# you want the faster build, and keep `cargo build --release` (target\release) for development.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-shipping.ps1
#
# RUSTFLAGS is set only for the build and restored afterwards. Cargo gives RUSTFLAGS precedence over a config
# file's `rustflags`, so linker flags kept in a `.cargo\config.toml` do not reach this build; flags already in
# RUSTFLAGS are kept and the baseline is appended to them.

$ErrorActionPreference = 'Stop'
# $PSScriptRoot is scripts\ and the launcher crate is its sibling; `-File` fills it in, and a `-Command` start
# can fall back to this file's own path.
$scriptsDirectory = $PSScriptRoot
if (-not $scriptsDirectory -and $MyInvocation.MyCommand.Path) {
    $scriptsDirectory = Split-Path -Parent $MyInvocation.MyCommand.Path
}
$launcher = Join-Path (Split-Path -Parent $scriptsDirectory) 'victoria-glass'

Write-Verbose "Building in $launcher"

$before = $env:RUSTFLAGS
$env:RUSTFLAGS = (@($before, '-C target-cpu=x86-64-v3') | Where-Object { $_ }) -join ' '
try {
    Push-Location -LiteralPath $launcher
    try {
        & cargo build --locked --profile shipping
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
} finally {
    $env:RUSTFLAGS = $before
}

$exe = @($launcher, 'target', 'shipping', 'victoria-glass.exe') -join [IO.Path]::DirectorySeparatorChar
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw "The build did not make $exe"
}
Get-Item -LiteralPath $exe | ForEach-Object { '{0}  {1:N0} bytes' -f $exe, $_.Length }
