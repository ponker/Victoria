# Replaces an executable's icon from a file `.ico`: every image becomes an `RT_ICON` resource, and
# `RT_GROUP_ICON` 1 names them in that order. That group is what Windows reads for the executable's icon: its
# windows, the task bar button, Alt+Tab and Explorer.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\set-icon.ps1 -Exe <file.exe> -Ico <file.ico>
#
# It runs after linking. Link cannot put an icon in itself: it only adds `MANIFESTINPUT` files through mt.exe,
# which parses every one of them as XML, and mt.exe cannot read an icon. Used for Victoria Glass.exe by
# `build-release.ps1`, and for victoria.exe by larpcity-victoria\tools\build-victoria.ps1 (same function).

param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Ico
)

$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath $Exe)) { throw "no ${Exe}" }
if (-not (Test-Path -LiteralPath $Ico)) { throw "no ${Ico}" }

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

$icon = [System.IO.Path]::GetFullPath($Ico)
$bytes = [System.IO.File]::ReadAllBytes($icon)
if ([BitConverter]::ToUInt16($bytes, 0) -ne 0 -or [BitConverter]::ToUInt16($bytes, 2) -ne 1) { throw "${Ico} is not an icon file" }
$count = [BitConverter]::ToUInt16($bytes, 4)

$h = [Win32Icon]::BeginUpdateResourceW((Resolve-Path -LiteralPath $Exe).ProviderPath, $false)
if ($h -eq [IntPtr]::Zero) {
    throw "cannot open ${Exe} for its resources (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))"
}
try {
    $group = New-Object System.IO.MemoryStream
    $w = New-Object System.IO.BinaryWriter($group)
    $w.Write([UInt16]0); $w.Write([UInt16]1); $w.Write([UInt16]$count)
    for ($i = 0; $i -lt $count; $i++) {
        $entry = 6 + 16 * $i
        $length = [BitConverter]::ToUInt32($bytes, $entry + 8)
        $offset = [BitConverter]::ToUInt32($bytes, $entry + 12)
        $image = New-Object byte[] $length
        [Array]::Copy($bytes, $offset, $image, 0, $length)
        # The group entry keeps each image's size and depth; its id is the image's place, from 1.
        $w.Write($bytes[$entry + 0]); $w.Write($bytes[$entry + 1])
        $w.Write($bytes[$entry + 2]); $w.Write($bytes[$entry + 3])
        $w.Write([UInt16][BitConverter]::ToUInt16($bytes, $entry + 4))
        $w.Write([UInt16][BitConverter]::ToUInt16($bytes, $entry + 6))
        $w.Write([UInt32]$length)
        $w.Write([UInt16]($i + 1))
        if (-not [Win32Icon]::UpdateResourceW($h, [IntPtr]3, [IntPtr]($i + 1), 0, $image, $length)) {
            throw "image ${i} into ${Exe} failed (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))"
        }
    }
    $w.Flush()
    $groupBytes = $group.ToArray()
    $w.Dispose(); $group.Dispose()
    if (-not [Win32Icon]::UpdateResourceW($h, [IntPtr]14, [IntPtr]1, 0, $groupBytes, $groupBytes.Length)) {
        throw "icon group into ${Exe} failed (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))"
    }
    if (-not [Win32Icon]::EndUpdateResourceW($h, $false)) {
        throw "writing ${Exe} failed (error $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))"
    }
} catch {
    try { [void][Win32Icon]::EndUpdateResourceW($h, $true) } catch {}
    throw
}

# A signature covers the resources: changing them ends it, and it is not re-signed here.
$signature = Get-AuthenticodeSignature -LiteralPath $Exe
if ($signature.Status -ne 'NotSigned') { Write-Warning "${Exe} was signed ($($signature.Status)); the icon change removed the signature" }
Write-Host "  icon: $count images into $(Split-Path -Leaf $Exe)"
