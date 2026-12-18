# Makes the Victoria release: the installed build, with the glass launcher beside the old one and our own
# victoria.exe (larpcity/larp) as the runtime it starts.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-release.ps1 [-NoZip] [-Stage <folder>]
#
# What goes in:
#   - the install, copied whole          D:\Victoria-LARP-Windows-x64\Victoria            (-Install)
#   - the glass launcher                 victoria-glass\target\release\victoria-glass.exe   (-GlassExe, -LauncherDir)
#   - our runtime, plain and diagnostics D:\Victoria-LARP-Windows-x64\larpcity-victoria\target\*.exe  (built by
#                                        `cargo build --release -p victoria [--features diagnostics]` there)
#   - the shader replacements the runtime was built with, from larpcity-victoria\target\shader-replace
# What changes in the copy (the install and both source trees are only read):
#   - bin\victoria.exe (plain) and bin\victoria-diag.exe, from our source; the old bin\larp.exe stays, as
#     larp-preview8.exe, so a release can be compared against it by renaming one of the two back
#   - bin\shader-replace from our source build
#   - scripts\play-larp.ps1: Victoria.exe when it is there, bin\larp.exe when not, else larp-preview8.exe
#   - Victoria Launcher.exe as the one launcher (any launcher the install shipped under another name is removed)
#   - BUILD.txt, RELEASE.txt and the zip's name: Victoria-Glass-<date>.zip beside the install
# The launcher's README says which file to open; nothing is installed over.

param(
    [string]$Stage = '',
    [string]$Install = 'D:\Victoria-LARP-Windows-x64\Victoria',
    [string]$RuntimeSource = 'D:\Victoria-LARP-Windows-x64\larpcity-victoria',
    [string]$LauncherDir = 'D:\vicki launcher test\victoria-glass',
    [string]$GlassExe = '',
    [switch]$NoZip
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $PSScriptRoot
if (-not $GlassExe) { $GlassExe = Join-Path $LauncherDir 'target\release\victoria-glass.exe' }
$stamp = Get-Date -Format 'yyyyMMdd'
$release = 'glass-' + $stamp
if (-not $Stage) {
    $Stage = Join-Path (Split-Path -Parent $Install) ('Victoria Glass ' + $stamp)
}

foreach ($p in @($Install, $RuntimeSource, $GlassExe)) {
    if (-not (Test-Path -LiteralPath $p)) { throw "missing: $p" }
}
$runtime = Join-Path $RuntimeSource 'target\victoria\victoria.exe'
$runtimeDiag = Join-Path $RuntimeSource 'target\victoria\victoria-diag.exe'
$shaders = Join-Path $RuntimeSource 'target\shader-replace'
foreach ($p in @($runtime, $runtimeDiag)) {
    if (-not (Test-Path -LiteralPath $p)) { throw "missing runtime build: $p (run tools\build-victoria.ps1 in $RuntimeSource)" }
}

# The folder is made from scratch each time: a half-updated release is worse than an old one.
if (Test-Path -LiteralPath $Stage) {
    $resolved = (Resolve-Path -LiteralPath $Stage).ProviderPath
    if ($resolved.TrimEnd('\') -in @(($Install.TrimEnd('\')), 'D:\', 'C:\')) { throw "refusing to clear $resolved" }
    Remove-Item -LiteralPath $Stage -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $Stage | Out-Null

Write-Host "Copying the install to $Stage ..."
$copy = @($Install, $Stage, '/E', '/XF', 'victoria.exe', '/XF', 'victoria-diag.exe', '/XF', 'larp-preview8.exe', '/NFL', '/NDL', '/NJH', '/NJS', '/NP')
& robocopy @copy | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy failed ($LASTEXITCODE)" }

$bin = Join-Path $Stage 'bin'

# One launcher in the release, under one name. Whatever name the install's copy came under goes, so the folder never
foreach ($gone in @('Victoria Glass.exe', 'Victoria Glass.exe.bak')) {
    $path = Join-Path $Stage $gone
    if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
}

# The old runtime stays under its own name, and the name the start script looks for is the one the release plays.
$old = Join-Path $bin 'larp.exe'
if (Test-Path -LiteralPath $old) { Move-Item -LiteralPath $old -Destination (Join-Path $bin 'larp-preview8.exe') -Force }
Copy-Item -LiteralPath $runtime -Destination (Join-Path $bin 'victoria.exe') -Force
Copy-Item -LiteralPath $runtimeDiag -Destination (Join-Path $bin 'victoria-diag.exe') -Force
if (Test-Path -LiteralPath $shaders) {
    $target = Join-Path $bin 'shader-replace'
    if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
    Copy-Item -LiteralPath $shaders -Destination $target -Recurse -Force
}

# PLAY: the file named on the command line wins, then ours, then the Preview 8 binary.
$play = Join-Path $Stage 'scripts\play-larp.ps1'
$text = Get-Content -LiteralPath $play -Raw
$from = "`$runtime = Join-Path `$repo 'bin\larp.exe'"
$to = @'
$runtime = Join-Path $repo 'bin\victoria.exe'
if (-not (Test-Path -LiteralPath $runtime -PathType Leaf)) {
    # A release without ours: the Preview 8 runtime it was installed with.
    $runtime = Join-Path $repo 'bin\larp-preview8.exe'
}
'@
if (-not $text.Contains($from)) { throw "play-larp.ps1 was changed under this script: expected '$from'" }
$text = $text.Replace($from, $to.TrimEnd())
# A named binary on the command line still wins.
$text = $text.Replace("param(`r`n    [Parameter(Mandatory = `$true)][string]`$Game,", "param(`r`n    [Parameter(Mandatory = `$true)][string]`$Game,`r`n    [string]`$Exe = '',")
Set-Content -LiteralPath $play -Value $text -Encoding utf8

# The source and documentation folder ships as `victoria`, and the scripts that point into it follow. The data
# folder (`%LOCALAPPDATA%\Victoria\Larp\data`) is not renamed: it is where the title already keeps its settings.
$larpFolder = Join-Path $Stage 'larp'
if (Test-Path -LiteralPath $larpFolder) {
    $asVictoria = Join-Path $Stage 'victoria'
    if (Test-Path -LiteralPath $asVictoria) { Remove-Item -LiteralPath $asVictoria -Recurse -Force }
    Move-Item -LiteralPath $larpFolder -Destination $asVictoria
    Write-Host '  renamed larp\ to victoria\'
}
foreach ($entry in @(
    @{ File = 'scripts\play-larp.ps1'; From = "Join-Path `$repo 'larp'"; To = "Join-Path `$repo 'victoria'" },
    @{ File = 'scripts\optiscaler-larp.ps1'; From = "'larp\Cargo.toml'"; To = "'victoria\Cargo.toml'" },
    @{ File = 'scripts\optiscaler-larp.ps1'; From = "'larp\target\"; To = "'victoria\target\" },
    @{ File = 'README.md'; From = '](larp/'; To = '](victoria/' }
)) {
    $path = Join-Path $Stage $entry.File
    if (-not (Test-Path -LiteralPath $path)) { continue }
    $text = Get-Content -LiteralPath $path -Raw
    if ($text.Contains($entry.From)) { Set-Content -LiteralPath $path -Value $text.Replace($entry.From, $entry.To) -Encoding utf8 }
    else { Write-Warning "$($entry.File) no longer contains '$($entry.From)'" }
}

# The task bar icon the launcher's EXE carries: the launcher sets the large one itself, so the button is the
# same mark at both sizes (scripts\set-icon.ps1, the same resource writer the runtime's build uses).
$iconIco = Join-Path $LauncherDir (Join-Path 'assets' 'victoria-icon.ico')
$launcherExe = $GlassExe
if ((Test-Path -LiteralPath $iconIco) -and (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'set-icon.ps1'))) {
    $stamped = Join-Path $Stage 'Victoria Launcher.exe'
    Copy-Item -LiteralPath $launcherExe -Destination $stamped -Force
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'set-icon.ps1') -Exe $stamped -Ico $iconIco
    if ($LASTEXITCODE -ne 0) { throw "set-icon.ps1 failed on Victoria Launcher.exe ($LASTEXITCODE)" }
} else {
    Write-Warning 'no icon for Victoria Launcher.exe: the launcher keeps its default icon'
}
# The launcher's icons, beside the launcher and in its assets, so the release's window and task bar button wear
# Victoria's mark as the source tree's do. The launcher looks in the folder beside itself first and uses that one
# folder for both files, so both land there: the `.ico` is what the task bar button takes, the PNG the window.
$stageAssets = Join-Path $Stage 'assets'
New-Item -ItemType Directory -Force -Path $stageAssets | Out-Null
$iconName = 'victoria-icon-256.png'
$iconSource = Join-Path $LauncherDir (Join-Path 'assets' $iconName)
if (Test-Path -LiteralPath $iconSource) {
    $launcherIco = Join-Path $LauncherDir (Join-Path 'assets' 'victoria-icon.ico')
    if (Test-Path -LiteralPath $launcherIco) {
        Copy-Item -LiteralPath $launcherIco -Destination (Join-Path $Stage 'victoria-icon.ico') -Force
    } else {
        Write-Warning "no ${launcherIco}: the release launcher task bar button keeps its default icon"
    }
    # The mark itself: `..\victoria-icon.png`, whatever size it is, centred in a square 256-pixel render whose
    # background stays transparent. Nothing clears the canvas: `Clear(Black)` on the transparent bitmap below
    # painted an opaque square behind the mark, which is what Windows then drew as a black tile. The `.ico`
    # beside the scene is the runtime's icon and holds the same mark, so the launcher's window and the game's
    # are marked by one image.
    $markSource = Join-Path $PSScriptRoot (Join-Path '..' 'victoria-icon.png')
    if (Test-Path -LiteralPath $markSource) {
        Add-Type -AssemblyName System.Drawing
        $mark = [System.Drawing.Image]::FromFile($markSource)
        $side = [Math]::Min($mark.Width, $mark.Height)
        $square = New-Object System.Drawing.Bitmap(256, 256, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $canvas = [System.Drawing.Graphics]::FromImage($square)
        $canvas.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceCopy
        $canvas.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $canvas.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $canvas.DrawImage($mark, (New-Object System.Drawing.Rectangle(0, 0, 256, 256)), (New-Object System.Drawing.Rectangle([int](($mark.Width - $side) / 2), [int](($mark.Height - $side) / 2), $side, $side)), [System.Drawing.GraphicsUnit]::Pixel)
        $canvas.Dispose(); $mark.Dispose()
        $square.Save((Join-Path $Stage $iconName), [System.Drawing.Imaging.ImageFormat]::Png)
        $square.Save((Join-Path $stageAssets $iconName), [System.Drawing.Imaging.ImageFormat]::Png)
        $square.Dispose()
        $written = [System.Drawing.Image]::FromFile((Join-Path $Stage $iconName))
        Write-Host "  mark: $markSource drawn as a square 256x256 PNG, corner alpha $($written.GetPixel(0,0).A)"
        $written.Dispose()
    }
    # No master image means no PNG to draw: the launcher keeps the one already copied, rather than the release
    # failing on a missing file.
    $markWritten = Join-Path $Stage $iconName
    if (Test-Path -LiteralPath $markWritten) {
        Copy-Item -LiteralPath $markWritten -Destination (Join-Path $stageAssets $iconName) -Force
    } else {
        Copy-Item -LiteralPath $iconSource -Destination (Join-Path $Stage $iconName) -Force
        Copy-Item -LiteralPath $iconSource -Destination (Join-Path $stageAssets $iconName) -Force
        Write-Warning "no master image: $iconName copied from the launcher's assets as it is"
    }
} else {
    Write-Warning "no $iconName in $LauncherDir\assets: the release launcher shows its default icon"
}
# The release holds the current launcher source, so a rebuild of it in this folder (`cargo build --release` in
# launcher\victoria-glass) is our launcher and not whatever the install shipped with.
$sourceFiles = @('Cargo.toml', 'build.rs', 'src') | ForEach-Object { Join-Path $LauncherDir $_ } | Where-Object { Test-Path -LiteralPath $_ }
if ($sourceFiles) {
    $into = Join-Path $Stage 'launcher\victoria-glass'
    New-Item -ItemType Directory -Force -Path $into | Out-Null
    foreach ($file in $sourceFiles) { Copy-Item -LiteralPath $file -Destination $into -Recurse -Force }
}

# Launcher.bat opens the only launcher the release has, and checks that it is there.
$batch = @'
@echo off
rem Opens Victoria: the glass launcher.
setlocal
cd /d "%~dp0"
if not exist "%~dp0Victoria Launcher.exe" (
  echo Victoria Launcher.exe is missing from this folder.
  echo Extract the whole folder again; do not run this from inside the zip.
  pause
  exit /b 1
)
if not exist "%~dp0bin\victoria.exe" (
  echo bin\victoria.exe is missing: the runtime is not here.
  echo It is the large file the archive carries at bin\victoria.exe. If it is gone after extracting,
  echo a scanner removed it; restore it from the zip or allow it in your antivirus.
  pause
  exit /b 1
)
start "" "%~dp0Victoria Launcher.exe"
'@
Set-Content -LiteralPath (Join-Path $Stage 'Launcher.bat') -Value $batch -Encoding ascii

$glass = Join-Path $Stage 'Victoria Launcher.exe'
$hash = { param($p) (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash }
$runtimeHash = & $hash (Join-Path $bin 'victoria.exe')
$glassHash = & $hash $glass
$releaseText = @(
    "Release: $release, made $(Get-Date -Format 'yyyy-MM-dd HH:mm')",
    '',
    "Launcher: Victoria Launcher.exe $(& { (Get-Item $glass).Length }) bytes",
    "  SHA-256 $glassHash",
    "  from $LauncherDir (rust-glass 0.4.0, patched copy in the launcher folder)",
    '',
    "Runtime: bin\victoria.exe $(& { (Get-Item (Join-Path $bin 'victoria.exe')).Length }) bytes",
    "  SHA-256 $runtimeHash",
    "  built from git.gtahub.st/github/git.larpcity.xyz--larpcity--larp (main, fetched 2026-12-17) with the",
    "  binary crate renamed larp -> victoria; cargo build --release -p victoria, RUSTFLAGS=-C target-cpu=x86-64-v3",
    "  bin\victoria-diag.exe: the same build with --features diagnostics",
    "  bin\larp-preview8.exe: the Preview 8 runtime this release was installed from, kept for comparison",
    '',
    "Start: Play-Victoria.cmd runs bin\victoria.exe (bin\larp-preview8.exe if it is missing).",
    "Launcher.bat opens Victoria Launcher.exe. The game folder is asked for once and kept in game-folder.txt.",
    "On an NVIDIA card, set the shader heap once for the new name: bin\victoria.exe nv-profile --mb 1024"
) 
Set-Content -LiteralPath (Join-Path $Stage 'RELEASE.txt') -Value $releaseText -Encoding utf8

$build = Get-Content -LiteralPath (Join-Path $Install 'BUILD.txt') -Raw
Set-Content -LiteralPath (Join-Path $Stage 'BUILD.txt') -Value ($build.TrimEnd() + "`r`n" + "Release: $release, made $(Get-Date -Format 'yyyy-MM-dd HH:mm'); launcher and runtime as RELEASE.txt says ($runtimeHash)") -Encoding utf8

Write-Host "Staged: $Stage"
if (-not $NoZip) {
    $zip = Join-Path (Split-Path -Parent $Install) ("Victoria-$release.zip")
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
    Write-Host "Writing $zip ..."
    Compress-Archive -Path (Join-Path $Stage '*') -DestinationPath $zip -CompressionLevel Optimal
    Get-Item -LiteralPath $zip | ForEach-Object { '{0}  {1:N1} MB' -f $_.FullName, ($_.Length / 1MB) }
}



