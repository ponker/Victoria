"""Victoria Launcher.exe: runs launcher/serve.py from the folder the exe sits in (the repository root), so the page,
fonts, scripts and settings are the repository's own. Built by launcher/build-exe.cmd (PyInstaller, one file, with
Python inside: no Python install needed to run it)."""
import os
import runpy
import sys

if getattr(sys, "frozen", False):
    root = os.path.dirname(sys.executable)
    # A windowed exe has no console: the server's status lines go nowhere instead of failing.
    if sys.stdout is None:
        sys.stdout = open(os.devnull, "w", encoding="utf-8")
    if sys.stderr is None:
        sys.stderr = sys.stdout
else:
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
serve = os.path.join(root, "launcher", "serve.py")
if not os.path.isfile(serve):
    sys.exit(f"Victoria Launcher.exe must sit in the Victoria folder (no {serve}).")
sys.argv[0] = serve
runpy.run_path(serve, run_name="__main__")
