@echo off
rem Turns OptiScaler on: copies the optiscaler folder's files beside d3d12\target\diag\leonida.exe, OptiScaler.dll as
rem dxgi.dll (the name the game loads at its start). OptiScaler is not Victoria's work: see optiscaler\README.txt.
rem What it does here: the game's DLSS frame generation request becomes Intel XeSS frame generation, so RTX 20 and
rem 30 cards get generated frames. In F1 keep DLSS FRAME GEN on 2x, FSR 3 FRAME GEN off, and the game's own upscaler.
rem Play-Victoria.cmd runs this by itself on RTX 20 and 30 cards ("quiet": no pause); Disable-OptiScaler.cmd stops that.
set "SRC=%~dp0optiscaler"
set "DST=%~dp0d3d12\target\diag"
set "STREAMLINE=%~dp0d3d12\nvidia-sdk\Streamline\bin\x64"
if not exist "%SRC%\OptiScaler.dll" powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0d3d12\scripts\get-optiscaler.ps1"
if not exist "%SRC%\OptiScaler.dll" (echo No optiscaler\OptiScaler.dll: it could not be fetched.& if /i not "%~1"=="quiet" pause& exit /b 1)
if not exist "%DST%" mkdir "%DST%"
copy /y "%SRC%\OptiScaler.dll" "%DST%\dxgi.dll" >nul || goto :fail
for %%f in (OptiScaler.ini libxess.dll libxess_fg.dll libxell.dll fakenvapi.dll fakenvapi.ini) do (
  if not exist "%DST%\%%f" copy /y "%SRC%\%%f" "%DST%\%%f" >nul
)
rem Streamline DLLs for OptiScaler to detect Streamline (DLSSG via Streamline)
for %%f in (sl.interposer.dll sl.common.dll sl.pcl.dll sl.dlss_g.dll nvngx_dlssg.dll) do (
  if exist "%STREAMLINE%\%%f" if not exist "%DST%\%%f" copy /y "%STREAMLINE%\%%f" "%DST%\%%f" >nul
)
if exist "%SRC%\off.txt" del /q "%SRC%\off.txt"
echo OptiScaler is on: XeSS frame generation (Insert in the game opens its menu). Disable-OptiScaler.cmd turns it off.
if /i not "%~1"=="quiet" pause
exit /b 0
:fail
echo Could not copy into %DST% (is the game still running?).
if /i not "%~1"=="quiet" pause
exit /b 1
