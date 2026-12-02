@echo off
rem Fetches the AMD files FSR 3 frame generation needs (about 30 MB, from AMD's GitHub) into amd-sdk\FidelityFX\bin.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\get-amd-fsr.ps1" %*
pause
