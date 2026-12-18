# Builds a Windows .ico from one square PNG, with every layer stored as an uncompressed BMP (DIB) image.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-ico.ps1 -Source <master.png> -Out <file.ico>
#                                                      [-Sizes 16,24,32,48,64,128,256] [-Fit]
#
# Why BMP and not PNG: Windows accepts a PNG stream only for the 256-pixel layer. Below that, the shell paths that
# draw a task bar button, a context menu entry and a file's icon want a DIB, and given a PNG stream they fall back
# to whatever they already had cached -- which reads as "it never updated" and looks soft. The owner's own reference
# icon is a single 256 BMP for the same reason.
#
# Each layer is 32-bit BGRA with an AND mask whose bits are set where the pixel is transparent, rows bottom-up,
# which is the layout `LoadImage` and the shell expect.
#
# -Fit cuts the image to a square around its visible content, plus 4% air, before scaling. Without it the frame is
# used as given.

param(
    [Parameter(Mandatory = $true)][string]$Source,
    [Parameter(Mandatory = $true)][string]$Out,
    # The sizes Windows asks for at 100%, 125%, 150%, 175% and 200% scaling, so every one is drawn from the master
    # rather than scaled by Windows. 40 and 20 are what this machine asks for at 125%.
    [int[]]$Sizes = @(16, 20, 24, 32, 40, 48, 60, 64, 80, 96, 120, 128, 256),
    [switch]$Fit
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$src = New-Object System.Drawing.Bitmap($Source)
try {
    if ($Fit) {
        # The visible content's bounding box, from the alpha channel: anything above 8 counts.
        $minX = $src.Width; $minY = $src.Height; $maxX = -1; $maxY = -1
        for ($y = 0; $y -lt $src.Height; $y++) {
            for ($x = 0; $x -lt $src.Width; $x++) {
                if ($src.GetPixel($x, $y).A -gt 8) {
                    if ($x -lt $minX) { $minX = $x }
                    if ($x -gt $maxX) { $maxX = $x }
                    if ($y -lt $minY) { $minY = $y }
                    if ($y -gt $maxY) { $maxY = $y }
                }
            }
        }
        if ($maxX -lt 0) { throw "$Source is fully transparent" }
        $side = [Math]::Max($maxX - $minX + 1, $maxY - $minY + 1)
        $pad = [int]($side * 0.04)
        $side = $side + 2 * $pad
        $cx = ($minX + $maxX) / 2
        $cy = ($minY + $maxY) / 2
        $sx = [int][Math]::Max(0, [Math]::Min($src.Width - $side, $cx - $side / 2))
        $sy = [int][Math]::Max(0, [Math]::Min($src.Height - $side, $cy - $side / 2))
        $framed = New-Object System.Drawing.Bitmap(1024, 1024, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $g = [System.Drawing.Graphics]::FromImage($framed)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
        $g.DrawImage($src, (New-Object System.Drawing.Rectangle(0, 0, 1024, 1024)), (New-Object System.Drawing.Rectangle($sx, $sy, $side, $side)), [System.Drawing.GraphicsUnit]::Pixel)
        $g.Dispose()
        $src.Dispose()
        $src = $framed
        Write-Host "  fit: tile ${side}px at ($sx,$sy) of $($Source)"
    }

    $layers = @()
    foreach ($s in $Sizes) {
        $bmp = New-Object System.Drawing.Bitmap($s, $s, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
        $g.DrawImage($src, 0, 0, $s, $s)
        $g.Dispose()

        $maskStride = [int]([Math]::Floor(($s + 31) / 32) * 4)
        $xor = New-Object byte[] ($s * $s * 4)
        $and = New-Object byte[] ($maskStride * $s)
        for ($y = 0; $y -lt $s; $y++) {
            $row = $s - 1 - $y                      # DIB rows run bottom-up
            $maskRow = $row * $maskStride
            for ($x = 0; $x -lt $s; $x++) {
                $c = $bmp.GetPixel($x, $y)
                $i = ($row * $s + $x) * 4
                $xor[$i] = $c.B; $xor[$i + 1] = $c.G; $xor[$i + 2] = $c.R; $xor[$i + 3] = $c.A
                if ($c.A -eq 0) { $and[$maskRow + [int][Math]::Floor($x / 8)] = $and[$maskRow + [int][Math]::Floor($x / 8)] -bor (0x80 -shr ($x % 8)) }
            }
        }
        $bmp.Dispose()

        $ms = New-Object System.IO.MemoryStream
        $w = New-Object System.IO.BinaryWriter($ms)
        # BITMAPINFOHEADER: height is doubled because the AND mask follows the colour rows.
        $w.Write([Int32]40); $w.Write([Int32]$s); $w.Write([Int32]($s * 2))
        $w.Write([Int16]1); $w.Write([Int16]32); $w.Write([Int32]0)
        $w.Write([Int32]($xor.Length + $and.Length)); $w.Write([Int32]0); $w.Write([Int32]0); $w.Write([Int32]0); $w.Write([Int32]0)
        $w.Write($xor); $w.Write($and)
        $w.Flush()
        $layers += , @($s, $ms.ToArray())
        $w.Dispose(); $ms.Dispose()
    }
} finally {
    if ($src) { $src.Dispose() }
}

$ms = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter($ms)
$w.Write([UInt16]0); $w.Write([UInt16]1); $w.Write([UInt16]$layers.Count)
$offset = 6 + 16 * $layers.Count
foreach ($layer in $layers) {
    $s = $layer[0]; $bytes = $layer[1]
    $dim = [byte]$(if ($s -ge 256) { 0 } else { $s })
    $w.Write($dim); $w.Write($dim); $w.Write([byte]0); $w.Write([byte]0)
    $w.Write([UInt16]1); $w.Write([UInt16]32)
    $w.Write([UInt32]$bytes.Length); $w.Write([UInt32]$offset)
    $offset += $bytes.Length
}
foreach ($layer in $layers) { $w.Write([byte[]]$layer[1]) }
$w.Flush()
[System.IO.File]::WriteAllBytes($Out, $ms.ToArray())
$total = $ms.Length
$w.Dispose(); $ms.Dispose()

Write-Host "  $Out  $($total) B  $($layers.Count) BMP layers: $(($layers | ForEach-Object { $_[0] }) -join ', ')"
