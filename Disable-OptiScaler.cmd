@echo off
setlocal
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\optiscaler-larp.ps1" -Disable
set "RESULT=%ERRORLEVEL%"
if /i not "%~1"=="quiet" pause
exit /b %RESULT%
