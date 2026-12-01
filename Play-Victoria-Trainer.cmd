@echo off
rem Victoria with the trainer DLL loaded into the game 45 s after it starts (no injector needed).
rem Change the path below to load another DLL; several are separated by ;
set "LEONIDA_PROMPTS=xbox"
set "LEONIDA_LOAD_DLLS=D:\Trainer\GTA6.dll"
set "LEONIDA_LOAD_DLLS_DELAY_S=45"
call "%~dp0scripts\victoria-game.cmd" || (echo No game folder given.& pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-d3d12.ps1" -Game "%GAME%" -WarmAll -Log %*
pause
