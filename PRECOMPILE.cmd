@echo off
rem Victoria: prepare shaders and pipelines before playing, so the game does not have to
rem while you play (the stutters and pop-in the first time you see something).
rem Put this file next to victory.exe, in the game's folder, and double-click it.
setlocal
cd /d "%~dp0"
title Victoria - precompiling shaders

if not exist "%~dp0victory.exe" (
  echo victory.exe is not next to this file.
  echo Put PRECOMPILE.cmd in the same folder as victory.exe and run it again.
  echo.
  pause
  exit /b 1
)

echo Victoria - precompiling shaders and pipelines
echo =============================================
echo.
echo  1. Every shader in the game is translated for your graphics card.
echo  2. The pipelines earlier play sessions used are built and stored, so
echo     they load in milliseconds next time.
echo.
echo  This can take from a few minutes to much longer on a slower PC.
echo  You can stop it (close this window or press Ctrl+C) and run it again:
echo  it goes on where it stopped.
echo.
echo  On a brand-new install, step 2 has little to build yet: the game writes
echo  down which pipelines it uses as you play. Run this file again after your
echo  first play session to build those too.
echo.
echo  Run it again after updating Victoria or your graphics driver.
echo.
pause
echo.

"%~dp0victory.exe" preload "%~dp0"
set "RESULT=%ERRORLEVEL%"
echo.
if "%RESULT%"=="0" (
  echo Done. Start the game with victory.exe as usual.
) else (
  echo Precompiling stopped with code %RESULT%. Run this file again to go on from where it stopped.
)
echo.
pause
endlocal
