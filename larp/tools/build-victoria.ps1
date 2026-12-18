# Builds Victoria's own runtime from this source: victoria.exe and victoria-diag.exe, each with Victoria's mark
# in the executable itself (the window, its title bar and its task bar button then wear it without loading
# anything).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\build-victoria.ps1 [-Profile release|debug]
#
# Same baseline as larpcity's tools\build-windows-x86-64-v3.ps1 (`-C target-cpu=x86-64-v3`), so the binaries
# start on any AVX2 CPU, not only on this machine. The edits this source has against larpcity/larp are: the
# binary crate is `victoria` (apps\larp\Cargo.toml), Victoria's colours and names (crates\larp-gpu\src\
# overlay.rs, apps\larp\src\header.rs), and `Set-ExeIcon` below, which gives each binary
# `assets\victoria-icon.ico` (made from `assets\victoria-icon-256.png`) after linking.
#
# Output: target\victoria\victoria.exe (plain) and target\victoria\victoria-diag.exe (--features diagnostics: the
# extra panels and statistics), plus a SHA-256 list. The build name (`LARP_BUILD`, what the title bar shows after
# "Victoria") is the version in [workspace.package], so it reads `v0.1.0` here; set LARP_BUILD before running
# this to change it.
param([ValidateSet('release', 'debug')][string]$Profile = 'release')

# Replaces the icon of a linked executable from a file `.ico`: every image becomes an `RT_ICON` resource, and
# `RT_GROUP_ICON` 1 names them in that order, which is the resource Windows reads for an explorer window, its
# title bar, the task bar button and Alt+Tab. Link's own route (`/MANIFESTINPUT:` with an icon) only works for
# exes it links from a `.res`: it hands every `MANIFESTINPUT` file to mt.exe as XML, and mt.exe cannot read an
# icon, so the icon goes in after linking. Re-signed last, since changing a resource ends a signature.
function Set-ExeIcon {
    param([Parameter(Mandatory = $true)][string]$Exe, [Parameter(Mandatory = $true)][string]$Ico)
    if (-not (Test-Path -LiteralPath $Ico)) { Write-Warning "no ${Ico}: $Exe keeps its default icon"; return }
    if (-not ('Win32Icon' -as [type])) {
        Add-Type -Namespace '' -Name Win32Icon -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
public static extern IntPtr BeginUpdateResourceW(string pFileName, bool bDeleteExistingResources);
[DllImport("kernel32.dll", SetLastError=true)]
public static extern bool UpdateResourceW(IntPtr hUpdate, IntPtr lpType, IntPtr lpName, ushort wLanguage, byte[] lpData, uint cbData);
[DllImport("kernel32.dll", SetLastError=true)]
public static extern bool EndUpdateResourceW(IntPtr hUpdate, bool fDiscard);
'@
    }
    $dir = [System.IO.Path]::GetFullPath($Ico)
    $bytes = [System.IO.File]::ReadAllBytes($dir)
    if ([BitConverter]::ToUInt16($bytes, 0) -ne 0 -or [BitConverter]::ToUInt16($bytes, 2) -ne 1) { throw "$Ico is not an icon file" }
    $count = [BitConverter]::ToUInt16($bytes, 4)
    $language = 0
    $h = [Win32Icon]::BeginUpdateResourceW($Exe, $false)
    if ($h -eq [IntPtr]::Zero) { throw "cannot open $Exe for its resources (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))" }
    $discard = $false
    try {
        $group = New-Object System.IO.MemoryStream
        $w = New-Object System.IO.BinaryWriter($group)
        $w.Write([UInt16]0); $w.Write([UInt16]1); $w.Write([UInt16]$count)
        for ($i = 0; $i -lt $count; $i++) {
            $e = 6 + 16 * $i
            $length = [BitConverter]::ToUInt32($bytes, $e + 8)
            $offset = [BitConverter]::ToUInt32($bytes, $e + 12)
            $image = New-Object byte[] $length
            [Array]::Copy($bytes, $offset, $image, 0, $length)
            # The group entry keeps the images' order and characteristics (bit count, colour count, width, height).
            $w.Write($bytes[$e + 0]); $w.Write($bytes[$e + 1]); $w.Write($bytes[$e + 2]); $w.Write($bytes[$e + 3])
            $w.Write([UInt16][BitConverter]::ToUInt16($bytes, $e + 4))
            $w.Write([UInt16][BitConverter]::ToUInt16($bytes, $e + 6))
            $w.Write([UInt32]$length)
            $w.Write([UInt16]($i + 1))
            if (-not [Win32Icon]::UpdateResourceW($h, [IntPtr]3, [IntPtr]($i + 1), $language, $image, $length)) {
                throw "resource ${i} into $Exe failed (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))"
            }
        }
        $w.Flush()
        $groupBytes = $group.ToArray()
        $w.Dispose(); $group.Dispose()
        if (-not [Win32Icon]::UpdateResourceW($h, [IntPtr]14, [IntPtr]1, $language, $groupBytes, $groupBytes.Length)) {
            throw "icon group into $Exe failed (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))"
        }
        if (-not [Win32Icon]::EndUpdateResourceW($h, $false)) { throw "writing $Exe failed (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))" }
    } catch {
        try { [void][Win32Icon]::EndUpdateResourceW($h, $true) } catch {}
        throw
    } finally {
        if ($h -ne [IntPtr]::Zero) { $h = [IntPtr]::Zero }
    }
    $sig = Get-AuthenticodeSignature -LiteralPath $Exe
    if ($sig.Status -ne 'NotSigned') { Write-Warning "$Exe was signed ($($sig.Status)); the icon change removed it" }
    Write-Host "  icon: $count images into $(Split-Path -Leaf $Exe)"
}

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'target\victoria'
$manifest = Join-Path $root 'Cargo.toml'
$version = ([regex]'(?m)^\[workspace\.package\][\s\S]*?^version\s*=\s*"([^"]+)"').Match((Get-Content -LiteralPath $manifest -Raw)).Groups[1].Value
if (-not $version) { throw "no [workspace.package] version in $manifest" }
if (-not $env:LARP_BUILD) { $env:LARP_BUILD = "v$version" }

$previousRustflags = $env:RUSTFLAGS
$previousEncoded = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location $root
try {
    # Cargo reads CARGO_ENCODED_RUSTFLAGS before RUSTFLAGS; setting only the second keeps them merging.
    Remove-Item Env:CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue
    $baseline = '-C target-cpu=x86-64-v3'
    $env:RUSTFLAGS = if ([string]::IsNullOrEmpty($previousRustflags)) { $baseline } else { "$previousRustflags $baseline" }

    New-Item -ItemType Directory -Force -Path $out | Out-Null
    $releaseDir = Join-Path $root (Join-Path 'target' $Profile)

    Write-Host "Building victoria.exe ($Profile, build name $env:LARP_BUILD)..."
    $plain = @('build', '-p', 'victoria')
    if ($Profile -eq 'release') { $plain += '--release' }
    & cargo @plain
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
    $exe = Get-ChildItem -LiteralPath $releaseDir -Filter 'victoria.exe' | Select-Object -First 1
    Copy-Item -LiteralPath $exe.FullName -Destination (Join-Path $out 'victoria.exe') -Force

    Write-Host "Building victoria-diag.exe ($Profile, diagnostics)..."
    $diag = $plain + @('--features', 'diagnostics')
    & cargo @diag
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
    Copy-Item -LiteralPath (Join-Path $releaseDir 'victoria.exe') -Destination (Join-Path $out 'victoria-diag.exe') -Force

    # Victoria's mark in the executable itself: the window the title runs in and its task bar button take the icon
    # from the program, so the runtime carries it and needs nothing beside it for that.
    Set-ExeIcon -Exe (Join-Path $out 'victoria.exe') -Ico (Join-Path $root 'assets\victoria-icon.ico')
    Set-ExeIcon -Exe (Join-Path $out 'victoria-diag.exe') -Ico (Join-Path $root 'assets\victoria-icon.ico')

    Write-Host ''
    Write-Host "Done: $out"
    Get-ChildItem -LiteralPath $out -Filter '*.exe' |
        ForEach-Object { '{0,-18} {1,12:N0} bytes  {2}' -f $_.Name, $_.Length, (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash } |
        Tee-Object -FilePath (Join-Path $out 'SHA256.txt')
}
finally {
    if ([string]::IsNullOrEmpty($previousEncoded)) { Remove-Item Env:CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue } else { $env:CARGO_ENCODED_RUSTFLAGS = $previousEncoded }
    if ([string]::IsNullOrEmpty($previousRustflags)) { Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue } else { $env:RUSTFLAGS = $previousRustflags }
    Pop-Location
}

