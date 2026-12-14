@echo off
setlocal DisableDelayedExpansion
cd /d "%~dp0"
call "%~dp0scripts\victoria-game.cmd" || exit /b 1
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-larp.ps1" -Game "%GAME%" %*
set "RESULT=%ERRORLEVEL%"
if not defined LEONIDA_NO_PAUSE pause
exit /b %RESULT%
