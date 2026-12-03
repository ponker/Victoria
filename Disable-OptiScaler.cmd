@echo off
rem Turns OptiScaler off: removes the files Enable-OptiScaler.cmd put beside d3d12\target\diag\leonida.exe, and notes it
rem (optiscaler\off.txt) so Play-Victoria.cmd does not turn it on again by itself. Enable-OptiScaler.cmd turns it back on.
rem OptiScaler.ini (with any changes made in its menu) is kept for the next time it is turned on.
set "DST=%~dp0d3d12\target\diag"
for %%f in (dxgi.dll libxess.dll libxess_fg.dll libxell.dll fakenvapi.dll fakenvapi.ini sl.interposer.dll sl.common.dll sl.pcl.dll sl.dlss_g.dll nvngx_dlssg.dll) do (
  if exist "%DST%\%%f" del /q "%DST%\%%f" || (echo Could not remove %%f: is the game still running?& pause & exit /b 1)
)
if exist "%~dp0optiscaler" (echo Turned off with Disable-OptiScaler.cmd)>"%~dp0optiscaler\off.txt"
echo OptiScaler is off.
pause
