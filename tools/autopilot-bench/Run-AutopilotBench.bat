@echo off
rem The autopilot benchmark: settings in bench.ini, VICKI_* variables set before this go to the run.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Run-AutopilotBench.ps1" %*
pause
