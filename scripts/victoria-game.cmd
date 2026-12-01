@echo off
rem Sets GAME to the folder that holds game_scarlett_master.exe: the one in game-folder.txt beside the start files,
rem or asked for once and kept there. Called by Play-Victoria.cmd and the other start files.
set "GAMEFILE=%~dp0..\game-folder.txt"
set "GAME="
if exist "%GAMEFILE%" set /p GAME=<"%GAMEFILE%"
:check
if defined GAME if exist "%GAME%\game_scarlett_master.exe" goto :done
echo.
echo Where is your game? Paste the folder that holds game_scarlett_master.exe (your own copy), then press Enter.
set "GAME="
set /p "GAME=Game folder: "
if not defined GAME exit /b 1
set GAME=%GAME:"=%
if not exist "%GAME%\game_scarlett_master.exe" (echo game_scarlett_master.exe is not in that folder.& goto :check)
>"%GAMEFILE%" echo %GAME%
echo Kept in game-folder.txt. Delete that file to choose another folder.
:done
exit /b 0
