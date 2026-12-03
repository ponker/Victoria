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
# The native window (tools/leonida_launcher.py, Tkinter): no browser, so Windows shows this exe's own icon.
gui = os.path.join(root, "tools", "leonida_launcher.py")
if not os.path.isfile(gui):
    sys.exit(f"Victoria Launcher.exe must sit in the Victoria folder (no {gui}).")
sys.argv[0] = gui
runpy.run_path(gui, run_name="__main__")
