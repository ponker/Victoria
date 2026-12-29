@echo off
setlocal
cd /d "%~dp0"
if not exist "%~dp0Victoria Launcher.exe" (
  call "%~dp0launcher\build-exe.cmd" || exit /b 1
)
start "" "%~dp0Victoria Launcher.exe"
