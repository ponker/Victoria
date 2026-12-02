# Saves what Windows recorded about the graphics driver since a time (the start of the game by default): the driver's
# own errors (nvlddmkm, with their Xid codes on NVIDIA), timeouts the system recovered from (Display, event 4101) and the
# kernel's graphics events (DxgKrnl). When the game stops with "device removed", these name the cause the game cannot
# see: a timeout, a driver fault, or the card itself (an unstable clock, power, heat). Written beside the game's logs.
param(
    [datetime]$Since = (Get-Date).AddHours(-2),
    [string]$To = (Join-Path $env:LOCALAPPDATA 'Leonida\logs')
)
$ErrorActionPreference = 'SilentlyContinue'
$providers = 'nvlddmkm', 'Display', 'Microsoft-Windows-DxgKrnl', 'amdkmdag', 'igfx', 'Microsoft-Windows-WHEA-Logger'
$events = foreach ($p in $providers) {
    Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = $p; StartTime = $Since } -ErrorAction SilentlyContinue
}
$events = @($events | Where-Object { $_ } | Sort-Object TimeCreated)
if (-not $events.Count) { Write-Host 'Windows recorded no graphics driver events in that time.'; return }
New-Item -ItemType Directory -Force $To | Out-Null
$file = Join-Path $To ("gpu-events-{0:MMdd-HHmmss}.txt" -f (Get-Date))
$events | ForEach-Object {
    "[{0:yyyy-MM-dd HH:mm:ss}] {1} event {2} ({3}): {4}" -f $_.TimeCreated, $_.ProviderName, $_.Id, $_.LevelDisplayName, (($_.Message -replace '\s+', ' ').Trim())
} | Set-Content -Path $file -Encoding UTF8
Write-Host "Windows recorded $($events.Count) graphics driver event(s) while the game ran: $file"
Write-Host 'Send that file with the game log if the game stopped with a GPU error.'
