# Builds the zip that goes to GTAHub and GitHub from the staged release.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-dist.ps1 [-Version v0.1.0] [-Source <stage>] [-Out <zip>]
#
# It copies the stage, then removes what must not be distributed:
#   - game-folder.txt          the path on this machine, not the reader's
#   - backups\                 this machine's mod install backups
#   - BUILD.txt.before-install a note about the install this was built on
#   - *.bak                    superseded copies of anything
#   - bin\larp-preview8.exe    the upstream Preview 8 runtime, kept here only for comparing builds
#
# and writes RELEASE.txt (what this is, what it needs, how to install) and SHA256SUMS.txt beside the zip's contents.
# The source tree the binaries come from is `victoria\` inside the zip (docs and notices); the full source is the
# repository named in RELEASE.txt, which is also what GPL-3.0 asks for.

param(
    [string]$Version = 'v0.1.0',
    [string]$Install = 'D:\Victoria-LARP-Windows-x64\Victoria',
    [string]$Source = '',
    [string]$Out = ''
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $PSScriptRoot
$stamp = Get-Date -Format 'yyyyMMdd'
# The stage `build-release.ps1` writes sits beside the install, named for the day it was made.
if (-not $Source) { $Source = Join-Path (Split-Path -Parent $Install) ('Victoria Glass ' + $stamp) }
if (-not (Test-Path -LiteralPath $Source)) { throw "no staged release: $Source" }
$name = "Victoria-$Version-glass-win64"
$work = Join-Path (Split-Path -Parent $Source) $name
if (-not $Out) { $Out = Join-Path (Split-Path -Parent $Source) "$name.zip" }

if (Test-Path -LiteralPath $work) {
    $resolved = (Resolve-Path -LiteralPath $work).ProviderPath
    if ($resolved.TrimEnd('\') -in @('D:\', 'C:\')) { throw "refusing to clear $resolved" }
    Remove-Item -LiteralPath $work -Recurse -Force
}
Write-Host "Copying $Source to $work ..."
$copy = @($Source, $work, '/E', '/XF', 'game-folder.txt', 'BUILD.txt.before-install', '*.bak', 'larp-preview8.exe', '/XD', 'backups', '/NFL', '/NDL', '/NJH', '/NJS', '/NP')
& robocopy @copy | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy failed ($LASTEXITCODE)" }
if (Test-Path -LiteralPath (Join-Path $work 'backups')) { Remove-Item -LiteralPath (Join-Path $work 'backups') -Recurse -Force }

# Things this machine produced while playing: logs, a saved state, the mod menu's captured names and vehicles, and
# the previous copy of a script. None of it belongs in somebody else's install. trainer\ goes too: it is disabled,
# and its ini carries this machine's game path.
foreach ($junk in @(
        'bin\RTXMFG-larp-*.log', 'bin\RTXMFG-larp-*.previous.log', 'bin\RTXMFG-larp-*.previous2.log',
        'bin\RTXMFG-Universal.status.json', 'bin\RTXMFG-Universal.json',
        'bin\menyooStuff\plugins.log', 'bin\menyooStuff\menyoo_proxy.log',
        'bin\menyooStuff\names.json', 'bin\menyooStuff\rvas.json',
        'bin\menyooStuff\install_mode.txt', 'bin\menyooStuff\install_proxy.txt',
        'scripts\_backup', 'trainer')) {
    $hits = @(Get-ChildItem -LiteralPath $work -Filter (Split-Path -Leaf $junk) -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -like "*$(Split-Path -Parent $junk)*" })
    foreach ($hit in $hits) { Remove-Item -LiteralPath $hit.FullName -Recurse -Force }
}

$hash = { param($p) (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash }
$exe = Join-Path $work 'bin\victoria.exe'
$diag = Join-Path $work 'bin\victoria-diag.exe'
$launcher = Join-Path $work 'Victoria Launcher.exe'
foreach ($p in @($exe, $launcher)) { if (-not (Test-Path -LiteralPath $p)) { throw "the distribution is missing $p" } }

$release = @(
    "Victoria $Version - Windows x64",
    "Built $(Get-Date -Format 'yyyy-MM-dd') from larpcity/larp (main, fetched 2026-12-17).",
    '',
    'WHAT THIS IS',
    '  Victoria runs an Xbox Series title on Windows x64. This package is the compatibility layer, its',
    '  launcher and the GPU layers it needs. It does not contain the game: you supply a copy of the title,',
    '  and point Victoria at the folder that holds it.',
    '',
    'REQUIREMENTS',
    '  Windows 10 1909 or newer, or Windows 11, 64-bit',
    '  A CPU with AVX2 (the binaries are built for x86-64-v3)',
    '  A Direct3D 12 GPU with enhanced barriers (D3D12_OPTIONS12.EnhancedBarriersSupported)',
    '  16 GB of RAM or more; 8 GB of VRAM or more for 1080p',
    '',
    'INSTALL',
    '  1. Extract the whole folder somewhere with space; do not run it from inside the zip.',
    '  2. Run Launcher.bat, or Victoria Launcher.exe directly.',
    '  3. The first start asks for the folder holding game_scarlett_master.exe. It is remembered in',
    '     game-folder.txt, which this package does not ship - it is written on your machine.',
    '  4. Play-Victoria.cmd starts the same runtime without the launcher.',
    '',
    'WHAT IS IN HERE',
    '  Victoria Launcher.exe    the launcher',
    '  Launcher.bat             opens the launcher',
    '  Play-Victoria.cmd        starts the title directly',
    '  bin\victoria.exe         the runtime',
    '  bin\victoria-diag.exe    the same runtime with the diagnostics panels',
    '  bin\*-dlss/nvngx/ffx *.dll  the upscalers and frame generation the runtime loads',
    '  scripts\                 the PowerShell the launchers start',
    '  victoria\                the source tree documentation and third-party notices',
    '  launcher\victoria-glass   the launcher source, for rebuilding it',
    '  LICENSE                  GPL-3.0-or-later',
    '',
    'SETTINGS',
    '  %LOCALAPPDATA%\Victoria\Larp\data - settings, saves and caches, per title',
    '  Delete that folder to start from defaults. Deleting the game folder copy does not remove it.',
    '',
    'CHECKS',
    "  bin\victoria.exe      $((Get-Item $exe).Length) bytes  SHA-256 $(& $hash $exe)",
    "  Victoria Launcher.exe  $((Get-Item $launcher).Length) bytes  SHA-256 $(& $hash $launcher)",
    $(if (Test-Path -LiteralPath $diag) { "  bin\victoria-diag.exe  $((Get-Item $diag).Length) bytes  SHA-256 $(& $hash $diag)" } else { '' }),
    '',
    'LICENSE AND SOURCE',
    '  Victoria is built on LARP (larpcity) and is distributed under GPL-3.0-or-later; see LICENSE.',
    '  Source: https://git.gtahub.st/github/git.larpcity.xyz--larpcity--larp (branch main) plus the changes',
    '  listed in victoria\VICTORIA.md. The executables here are that source built for x86-64-v3.',
    '  Bundled third-party components keep their own licences: see victoria\crates\larp-gpu\d3d12ma\NOTICES.txt',
    '  and victoria\crates\larp-gpu\src\nis\LICENSE.txt.'
)
Set-Content -LiteralPath (Join-Path $work 'RELEASE.txt') -Value ($release -join "`r`n") -Encoding utf8

$targets = @('bin\victoria.exe', 'bin\victoria-diag.exe', 'Victoria Launcher.exe', 'victoria-icon.ico', 'Launcher.bat', 'Play-Victoria.cmd')
$lines = foreach ($t in $targets) {
    $p = Join-Path $work $t
    if (Test-Path -LiteralPath $p) { "$(& $hash $p)  $t" }
}
Set-Content -LiteralPath (Join-Path $work 'SHA256SUMS.txt') -Value ($lines -join "`r`n") -Encoding ascii

if (Test-Path -LiteralPath $Out) { Remove-Item -LiteralPath $Out -Force }
Write-Host "Writing $Out ..."
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($work, $Out, [System.IO.Compression.CompressionLevel]::Optimal, $true)

$zip = Get-Item -LiteralPath $Out
$files = (Get-ChildItem -LiteralPath $work -Recurse -File | Measure-Object -Property Length -Sum)
Write-Host ''
Write-Host "Done: $Out"
Write-Host ("  {0:N1} MB zipped, {1:N1} MB unpacked, {2} files" -f ($zip.Length / 1MB), ($files.Sum / 1MB), $files.Count)

