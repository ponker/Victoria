@echo off
rem Starts Victoria on your game (the folder is asked for once, then kept in game-folder.txt). Extra switches (-SeriesS, -RayTracing, ...) go at the end of the powershell line, before %*.
rem Before the game starts: every shader translated, and the pipelines earlier runs drew with built (a few minutes after
rem a translator change, seconds otherwise). PRECOMPILE.cmd builds every pipeline the game ever created (long, once).
rem Upscaler and frame generation as the F1 menu has them, nothing forced: DLSS frame generation runs on RTX 40 and 50,
rem and on RTX 20 and 30 only through a frame generation unlocker placed beside d3d12\target\diag\leonida.exe.
rem Xbox button glyphs in menus and prompts (also set as a user environment variable).
set "LEONIDA_PROMPTS=xbox"
call "%~dp0scripts\victoria-game.cmd" || (echo No game folder given.& pause & exit /b 1)
call "%~dp0scripts\victoria-sdks.cmd"
rem XeSS frame generation through OptiScaler on RTX 20 and 30 cards, whose drivers have no DLSS frame generation: turned
rem on here once (Enable-OptiScaler.cmd fetches it from OptiScaler's GitHub), unless Disable-OptiScaler.cmd turned it off.
if not exist "%~dp0d3d12\target\diag\dxgi.dll" if not exist "%~dp0optiscaler\off.txt" (
  powershell -NoProfile -Command "if ((Get-CimInstance Win32_VideoController).Name -match 'RTX\s*(20|30)\d\d') { exit 0 } else { exit 1 }" && call "%~dp0Enable-OptiScaler.cmd" quiet
)
rem The Victoria debug menu: a trainer DLL in the trainer folder beside this file (not part of Victoria: your own copy)
rem is loaded into the game 12 s after the start, told where the game is (its recomp.ini), and the built-in F4 menu is
rem switched off. Without it the built-in F4 menu stays.
if exist "%~dp0trainer\GTA6.dll" (
  set "LEONIDA_LOAD_DLLS=%~dp0trainer\GTA6.dll"
  set "LEONIDA_MENU=0"
  rem The trainer reads its recomp.ini beside the DLL (the game folder and which runtime this is).
  (echo [recomp]& echo id=VIctory& echo gamedir=%GAME%)>"%~dp0trainer\recomp.ini"
  set "LEONIDA_LOAD_DLLS_DELAY_S=12"
  echo Victoria debug menu: trainer\GTA6.dll is loaded 12 s after the start; the built-in F4 menu is off.
)
for /f %%t in ('powershell -NoProfile -Command Get-Date -Format s') do set "VICTORIA_START=%%t"
rem CPU, RAM, card memory and card load every 5 s while the game runs (resources-*.csv beside the logs).
start "" /b powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\victoria-resources.ps1"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-d3d12.ps1" -Game "%GAME%" -Log %*
rem What Windows recorded about the graphics driver while the game ran (driver errors, GPU timeouts): saved beside the
rem game's logs when there is any, to send with a log after a "device removed" stop.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\victoria-gpu-events.ps1" -Since "%VICTORIA_START%"
pause
