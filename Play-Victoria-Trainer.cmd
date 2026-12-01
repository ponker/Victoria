@echo off
rem Victoria with the trainer DLL loaded into the game 45 s after it starts (no injector needed).
rem Change the path below to load another DLL; several are separated by ;
set "LEONIDA_PROMPTS=xbox"
set "LEONIDA_LOAD_DLLS=D:\Trainer\GTA6.dll"
set "LEONIDA_LOAD_DLLS_DELAY_S=45"
call "%~dp0scripts\victoria-game.cmd" || (echo No game folder given.& pause & exit /b 1)
rem The trainer finds its runtime by the program's name (victory.exe) or by a recomp.ini beside it: written here.
(echo [recomp]& echo id=VIctory& echo gamedir=%GAME%)>"%~dp0d3d12\target\diag\recomp.ini"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-d3d12.ps1" -Game "%GAME%" -WarmAll -Log %*
pause
