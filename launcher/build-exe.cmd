@echo off
rem Builds "Victoria Launcher.exe" at the repository root: one file with Python inside and the Victoria logo as its icon,
rem so the launcher starts without a Python install. Needs Python 3.12+ with PyInstaller to build (pip install pyinstaller).
rem The exe runs launcher\serve.py from the folder it sits in; the standard-library modules the launcher and its tools
rem load at run time are named here, as PyInstaller cannot follow those loads.
cd /d "%~dp0.."
set "MODS=argparse collections ctypes dataclasses datetime fractions glob hashlib hmac http.server importlib.util json locale math pathlib platform queue re secrets shlex shutil signal stat struct subprocess tempfile threading traceback types urllib.request webbrowser winreg zipfile zlib"
set "HIDDEN="
for %%M in (%MODS%) do call set "HIDDEN=%%HIDDEN%% --hidden-import %%M"
python -m PyInstaller --noconfirm --onefile --windowed --name "Victoria Launcher" --icon "%CD%\launcher\victoria.ico" ^
  --distpath . --workpath "%TEMP%\victoria-launcher-build" --specpath "%TEMP%\victoria-launcher-build" %HIDDEN% "%CD%\launcher\victoria_launcher_exe.py"
if errorlevel 1 (echo The build failed.& pause & exit /b 1)
rmdir /s /q "%TEMP%\victoria-launcher-build" 2>nul
echo Built: "%CD%\Victoria Launcher.exe"
