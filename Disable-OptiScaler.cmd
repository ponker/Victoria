@echo off
rem Turns OptiScaler off: removes the files Enable-OptiScaler.cmd put beside d3d12\target\diag\leonida.exe.
rem OptiScaler.ini (with any changes made in its menu) is kept for the next time it is turned on.
set "DST=%~dp0d3d12\target\diag"
for %%f in (dxgi.dll libxess.dll libxess_fg.dll libxell.dll fakenvapi.dll fakenvapi.ini) do (
  if exist "%DST%\%%f" del /q "%DST%\%%f" || (echo Could not remove %%f: is the game still running?& pause & exit /b 1)
)
echo OptiScaler is off.
pause
