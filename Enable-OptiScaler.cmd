@echo off
rem Turns OptiScaler on: copies the optiscaler folder's files beside d3d12\target\diag\leonida.exe, OptiScaler.dll as
rem dxgi.dll (the name the game loads at its start). OptiScaler is not Victoria's work: see optiscaler\README.txt.
rem What it does here: the game's DLSS frame generation request becomes Intel XeSS frame generation, so RTX 20 and
rem 30 cards get generated frames. In F1 keep DLSS FRAME GEN on 2x, FSR 3 FRAME GEN off, and the game's own upscaler.
set "SRC=%~dp0optiscaler"
set "DST=%~dp0d3d12\target\diag"
if not exist "%SRC%\OptiScaler.dll" (echo No optiscaler\OptiScaler.dll here.& pause & exit /b 1)
if not exist "%DST%\leonida.exe" (echo No d3d12\target\diag\leonida.exe: start Play-Victoria.cmd once first.& pause & exit /b 1)
copy /y "%SRC%\OptiScaler.dll" "%DST%\dxgi.dll" >nul || goto :fail
for %%f in (OptiScaler.ini libxess.dll libxess_fg.dll libxell.dll fakenvapi.dll fakenvapi.ini) do (
  if not exist "%DST%\%%f" copy /y "%SRC%\%%f" "%DST%\%%f" >nul
)
echo OptiScaler is on (Insert in the game opens its menu). Disable-OptiScaler.cmd turns it off.
pause
exit /b 0
:fail
echo Could not copy into %DST% (is the game still running?).
pause
exit /b 1
