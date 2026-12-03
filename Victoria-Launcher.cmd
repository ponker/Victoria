@echo off
rem The Victoria Launcher: play, settings, precompile, XeSS frame generation, saves, captures and logs, in a window of
rem its own (launcher\serve.py serves launcher\index.html on this PC only and opens it in Edge or Chrome's app mode).
rem It needs Python 3.12 or newer (python.org); it fetches nothing from the internet.
cd /d "%~dp0"
set "PY="
for %%V in (3.14 3.13 3.12) do if not defined PY (py -%%V -c "import sys" >nul 2>nul && set "PY=py -%%V")
if not defined PY (python -c "import sys; sys.exit(sys.version_info < (3, 12))" >nul 2>nul && set "PY=python")
if not defined PY (
  echo Python 3.12 or newer is needed: https://www.python.org/downloads/ ^(tick "Add python.exe to PATH"^).
  pause
  exit /b 1
)
%PY% -I "%~dp0launcher\serve.py" %*
if errorlevel 1 pause
