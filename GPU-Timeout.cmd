@echo off
rem Raises the GPU timeout Windows resets the card after (2 s to 10 s), for "device removed" stops that the
rem gpu-events file beside the game's logs shows as timeouts (nvlddmkm event 153, Display event 4101).
rem "GPU-Timeout.cmd restore" puts Windows' defaults back. Asks for administrator rights; restart the PC after.
if /i "%~1"=="restore" (powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\victoria-gpu-timeout.ps1" -Restore) else (powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\victoria-gpu-timeout.ps1")
