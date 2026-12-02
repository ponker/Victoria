# Raises how long Windows lets the GPU work on one task before it resets it (TdrDelay, 2 s by default; TdrDdiDelay, 5 s)
# to 10 and 20 s, or puts Windows' defaults back with -Restore. For "device removed" stops that the GPU event file
# (gpu-events-*.txt beside the game's logs) shows as timeouts: nvlddmkm event 153, or Display event 4101. A GPU that
# truly hangs then takes longer to be reset; a slow frame is no longer one. Needs administrator rights and a restart.
param([switch]$Restore)
$key = 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers'
$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $admin) {
    $argList = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"") + $(if ($Restore) { '-Restore' } else { @() })
    Start-Process powershell -Verb RunAs -ArgumentList $argList -Wait
    return
}
if ($Restore) {
    Remove-ItemProperty -Path $key -Name TdrDelay, TdrDdiDelay -ErrorAction SilentlyContinue
    Write-Host "Windows' own GPU timeouts are back (2 s, 5 s). Restart the PC for them to apply."
} else {
    New-ItemProperty -Path $key -Name TdrDelay -PropertyType DWord -Value 10 -Force | Out-Null
    New-ItemProperty -Path $key -Name TdrDdiDelay -PropertyType DWord -Value 20 -Force | Out-Null
    Write-Host 'GPU timeout raised: TdrDelay 10 s, TdrDdiDelay 20 s. Restart the PC for it to apply.'
    Write-Host 'To undo: GPU-Timeout.cmd restore'
}
Read-Host 'Press Enter to close'
