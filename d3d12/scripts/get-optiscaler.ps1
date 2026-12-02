# Fetches OptiScaler (GPL-3.0, github.com/optiscaler/OptiScaler) and the files it ships with (fakenvapi, MIT; Intel's
# XeSS libraries) into optiscaler\ (git-ignored apart from Victoria's OptiScaler.ini, README.txt and the licence texts),
# where Enable-OptiScaler.cmd takes them from. Not Victoria's work: each person gets them from OptiScaler's own release.
# The archive is checked against the SHA-256 of the copy tested, and each file taken from it as well.
param(
    [string]$Tag = 'v0.9.5',
    [string]$Archive = 'Optiscaler_0.9.5-final.20261116.7z',
    [string]$ArchiveSha = '77E3ED76BED04E1FB32BACB5A72799FF172F3DA22ED5231C0CF3E84FE6761662',
    [string]$To = ''
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$dest = if ($To) { $To } else { Join-Path (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path 'optiscaler' }
# What Enable-OptiScaler.cmd copies beside the game, and the SHA-256 of the copies tested (OptiScaler v0.9.5).
$files = [ordered]@{
    'OptiScaler.dll' = 'E2300905B2B7E6E14C8C4B02C0C555C4582FAFC92A2E36E117CE027B7E259D59'
    'libxess.dll'    = '251659DD84A3E84DE67C886A4186E01F3ECA49B00641906FE38BB6B807E5D5B7'
    'libxess_fg.dll' = 'EC5E0C65E075570C6EDE72618BB666D0BE0C2E10B2EA9762C0FE8CB8E375AB27'
    'libxell.dll'    = 'D2030DCD694FDA8F2EC7E044B13E6DB8F0B56D4BA9113A5EFAD334E3F3DED8C7'
    'fakenvapi.dll'  = '373E73DC06E2D66E90083FDE3BC99EF5C1ED0BEF98D1F7EDA56C8B073269C3F1'
    'fakenvapi.ini'  = 'A4BFA3EC7B4BADD93AE5E1AD74A582238082D871F54F38F68E7D9FB6384CE772'
}
$have = { param($n) (Test-Path (Join-Path $dest $n)) -and (Get-FileHash (Join-Path $dest $n) -Algorithm SHA256).Hash -eq $files[$n] }
if (-not ($files.Keys | Where-Object { -not (& $have $_) })) { Write-Host '  OptiScaler is there already'; return }

Write-Host "OptiScaler $Tag from github.com/optiscaler/OptiScaler (about 70 MB):"
$work = Join-Path ([IO.Path]::GetTempPath()) ("victoria-optiscaler-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $work | Out-Null
try {
    $file = Join-Path $work $Archive
    $url = "https://github.com/optiscaler/OptiScaler/releases/download/$Tag/$Archive"
    if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
        & curl.exe --location --fail --silent --show-error --progress-bar --output $file $url
        if ($LASTEXITCODE -ne 0) { throw "could not get $url" }
    } else {
        Invoke-WebRequest -Uri $url -OutFile $file -UseBasicParsing
    }
    $hash = (Get-FileHash $file -Algorithm SHA256).Hash
    if ($hash -ne $ArchiveSha) { throw "$Archive is not the archive this build was tested with (SHA-256 $hash); not used" }
    # Windows' own tar reads 7z archives; 7-Zip where it does not.
    $out = Join-Path $work 'x'
    New-Item -ItemType Directory -Force $out | Out-Null
    & "$env:SystemRoot\System32\tar.exe" -xf $file -C $out 2>$null
    if (-not (Test-Path (Join-Path $out 'OptiScaler.dll'))) {
        $seven = @("$env:ProgramFiles\7-Zip\7z.exe", "${env:ProgramFiles(x86)}\7-Zip\7z.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
        if (-not $seven) { throw 'could not open the 7z archive: install 7-Zip (7-zip.org) and start again' }
        & $seven x -y "-o$out" $file | Out-Null
    }
    New-Item -ItemType Directory -Force $dest | Out-Null
    foreach ($n in $files.Keys) {
        $from = Join-Path $out $n
        if (-not (Test-Path $from)) { throw "$n is missing from the archive" }
        if ((Get-FileHash $from -Algorithm SHA256).Hash -ne $files[$n]) { throw "$n is not the file this build was tested with; not kept" }
        Copy-Item $from (Join-Path $dest $n) -Force
        Write-Host "  $n"
    }
    # The licences that come with it (DirectX, FidelityFX, XeSS); OptiScaler's and fakenvapi's are in the repository.
    if (Test-Path (Join-Path $out 'Licenses')) {
        New-Item -ItemType Directory -Force (Join-Path $dest 'Licenses') | Out-Null
        Copy-Item (Join-Path $out 'Licenses\*') (Join-Path $dest 'Licenses') -Force
    }
    Write-Host "  licences: $(Join-Path $dest 'Licenses')"
} finally {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}
