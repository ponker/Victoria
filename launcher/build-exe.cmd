@echo off
rem Builds "Victoria Launcher.exe" at the repository root: one file with Python inside and the Victoria logo as its icon,
rem so the launcher starts without a Python install. Needs Python 3.12+ with PyInstaller to build (pip install pyinstaller).
rem The exe runs launcher\serve.py from the folder it sits in; the standard-library modules the launcher and its tools
rem load at run time are named here, as PyInstaller cannot follow those loads.
cd /d "%~dp0.."
set "MODS=argparse array ast base64 binascii bisect builtins codecs collections collections.abc concurrent.futures contextlib contextvars copy csv ctypes ctypes.wintypes dataclasses datetime decimal errno fnmatch fractions functools gc glob hashlib hmac http.server importlib importlib.util io itertools json locale math mimetypes mmap msvcrt multiprocessing ntpath operator os pathlib platform posixpath queue random re secrets select shlex shutil signal socketserver stat statistics struct subprocess sys tempfile textwrap threading time tkinter tkinter.filedialog tkinter.font tkinter.messagebox tkinter.simpledialog tkinter.ttk tokenize traceback tty types typing unicodedata urllib.error urllib.parse urllib.request uuid warnings webbrowser winreg xml.etree xml.etree.ElementTree xml.parsers.expat zipfile zlib"
set "HIDDEN="
for %%M in (%MODS%) do call set "HIDDEN=%%HIDDEN%% --hidden-import %%M"
python -m PyInstaller --noconfirm --onefile --windowed --name "Victoria Launcher" --icon "%CD%\launcher\victoria.ico" ^
  --distpath . --workpath "%TEMP%\victoria-launcher-build" --specpath "%TEMP%\victoria-launcher-build" %HIDDEN% "%CD%\launcher\victoria_launcher_exe.py"
if errorlevel 1 (echo The build failed.& pause & exit /b 1)
rmdir /s /q "%TEMP%\victoria-launcher-build" 2>nul
echo Built: "%CD%\Victoria Launcher.exe"
