# Victoria: samples the game's CPU, RAM, card memory and card load every 5 s while leonida.exe runs, into
# %LOCALAPPDATA%\Leonida\logs\resources-<time>.csv, and prints averages and peaks when it ends.
param([int]$Every = 5, [int]$WaitStart = 600)
$cores = [Environment]::ProcessorCount
$p = $null
# The game's process is the one with a window: the precompile's leonida.exe processes before it have none.
for ($i = 0; $i -lt $WaitStart -and -not $p; $i++) { $p = Get-Process leonida -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1; if (-not $p) { Start-Sleep 1 } }
if (-not $p) { return }
$out = Join-Path $env:LOCALAPPDATA ("Leonida\logs\resources-{0}.csv" -f (Get-Date -Format 'MMdd-HHmmss'))
'time,cpu_pct,ram_mb,vram_mb,shared_mb,gpu3d_pct' | Set-Content $out -Encoding utf8
$rows = @()
$last = $p.TotalProcessorTime; $lastT = Get-Date
while (-not $p.HasExited) {
    Start-Sleep $Every
    try { $p.Refresh() } catch { break }
    if ($p.HasExited) { break }
    $now = Get-Date
    # CPU as a share of the whole machine (100 = every core busy), like Task Manager.
    $cpu = ($p.TotalProcessorTime - $last).TotalMilliseconds / ($now - $lastT).TotalMilliseconds / $cores * 100
    $last = $p.TotalProcessorTime; $lastT = $now
    $tag = "pid_$($p.Id)_"
    $vram = 0; $shared = 0; $gpu = 0
    try {
        $c = (Get-Counter '\GPU Process Memory(*)\Dedicated Usage', '\GPU Process Memory(*)\Shared Usage', '\GPU Engine(*engtype_3D)\Utilization Percentage' -ErrorAction SilentlyContinue).CounterSamples |
            Where-Object { $_.InstanceName -like "$tag*" }
        $vram = ($c | Where-Object Path -like '*dedicated usage' | Measure-Object CookedValue -Sum).Sum / 1MB
        $shared = ($c | Where-Object Path -like '*shared usage' | Measure-Object CookedValue -Sum).Sum / 1MB
        $gpu = ($c | Where-Object Path -like '*utilization percentage' | Measure-Object CookedValue -Sum).Sum
    } catch {}
    $r = [pscustomobject]@{ cpu = [math]::Round($cpu, 1); ram = [math]::Round($p.PrivateMemorySize64 / 1MB); vram = [math]::Round($vram); shared = [math]::Round($shared); gpu = [math]::Round([math]::Min($gpu, 100), 1) }
    $rows += $r
    "$($now.ToString('HH:mm:ss')),$($r.cpu),$($r.ram),$($r.vram),$($r.shared),$($r.gpu)" | Add-Content $out
}
if ($rows.Count) {
    foreach ($k in 'cpu', 'ram', 'vram', 'shared', 'gpu') {
        $m = $rows | Measure-Object $k -Average -Maximum
        Write-Host ("{0,-7} average {1,8:N1}  peak {2,8:N1}" -f $k, $m.Average, $m.Maximum)
    }
    Write-Host "Resource samples: $out"
}
