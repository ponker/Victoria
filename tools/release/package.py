#!/usr/bin/env python3
"""Builds and verifies the Victoria Windows x64 release package (tools/release/README.md).

Run from the repository root:
  python -I tools/release/package.py --write-pins
  python -I tools/release/package.py --check
  python -I tools/release/package.py --build --out D:\\Victoria-Release\\v2.2.5 --commit <commit>
  python -I tools/release/package.py --verify D:\\Victoria-Release\\v2.2.5\\Victoria-v2.2.5-win64
  python -I tools/release/package.py --verify D:\\Victoria-Release\\v2.2.5\\Victoria-v2.2.5-win64.zip
"""

import argparse
import datetime
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

VERSION = "2.2.5"
TAG = "v" + VERSION
PKG = "Victoria-v" + VERSION + "-win64"
ZIP_NAME = PKG + ".zip"
BASE_VERSION = "2.2.5"
BASE_COMMIT = "7e1d36f8cb8a99c4b528e0c7bfcc86fa54dabf60"
GITHUB_URL = "https://github.com/ponker/Victoria"
GTAHUB_URL = "https://git.gtahub.st/rewarded/Victoria"
HERE = Path(__file__).resolve().parent
PINS_FILE = HERE / "pins.json"

DOCS = [
    "setup-and-quickstart.md",
    "controls-and-input.md",
    "controls.example.ini",
    "frame-generation.md",
    "recommended-settings.md",
    "mod-menu.md",
    "lua-modding.md",
    "troubleshooting-and-crashes.md",
    "environment-variables.md",
    "faq.md",
    "releases.md",
    "credits.md",
    "native-engine.md",
]

ROOT_FILES = [
    "victoria.exe",
    "Victoria Launcher.exe",
    "pipeline-recipes.bin",
    "SDL3.dll",
    "controls.ini",
    "xinput1_4.dll",
    "vise_core.dll",
    "vise.ini",
    "vise-bundle.json",
    "VISE-README.md",
]

RUNTIME_DIRS = ["dlss", "streamline", "mfg", "fsr", "dlss-nr-compat", "d3d12"]

PLUGIN_FILES = [
    "mandy-love.asi",
    "mandy-voice.asi",
    "mandy-voice.ini",
    "protagonist-swap.ini",
    "vise-luau.asi",
    "vise-mnk.asi",
    "vise-textures.asi",
    "vise-vfs.asi",
]

MOD_FILES = ["mods/MenyooDX12.dll", "mods/MENYOO-LICENSE.txt", "mods/ViceHook.dll", "mods/G29Menu.asi"]
MOD_FOLDERS = ["autopilot", "example_lua", "gate_driver", "victoria_benchmark", "speedometer"]

NATIVE_FILES = [
    "native/victoria-native.exe",
    "native/victoria_native.dll",
    "native/make-pack.exe",
    "native/D3D12/D3D12Core.dll",
]

FORBIDDEN = re.compile(r"(\.log$|^game-folder\.txt$|^settings\.ini$|launcher\.json$|^menyooStuff/MenuFavourites\.tsv$|\.zip$|\.tmp$)", re.IGNORECASE)


def die(msg):
    print("ERROR: " + msg, file=sys.stderr)
    raise SystemExit(1)


def say(msg):
    print(msg, flush=True)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def sha256_stream(f):
    h = hashlib.sha256()
    for chunk in iter(lambda: f.read(1 << 20), b""):
        h.update(chunk)
    return h.hexdigest()


def walk_files(root, sub):
    base = root / sub
    if not base.is_dir():
        die("missing folder: " + sub)
    out = []
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in ("target", ".git", "__pycache__"))
        for fn in sorted(filenames):
            if fn.lower().endswith(".log"):
                continue
            p = Path(dirpath) / fn
            out.append(p.relative_to(root).as_posix())
    return out


def collect(root):
    """Allowlisted files: package-relative posix path -> source path under the repository root."""
    m = {}

    def add(dest, src=None):
        p = root / (src if src is not None else dest)
        if not p.is_file():
            die("missing input file: " + (src if src is not None else dest))
        m[dest] = p

    for name in ROOT_FILES:
        add(name)
    add("victoria-icon.ico", "assets/victoria-icon.ico")

    for d in RUNTIME_DIRS:
        for rel in walk_files(root, d):
            if rel.lower().endswith(".dll"):
                add(rel)

    for rel in NATIVE_FILES:
        add(rel)

    for rel in walk_files(root, "shader-replace"):
        add(rel)

    for rel in walk_files(root, "profiles"):
        if rel.lower().endswith(".json"):
            add(rel)

    for name in PLUGIN_FILES:
        add("plugins/" + name, "plugins/" + name)

    for rel in walk_files(root, "scripts/lib"):
        add(rel)

    for rel in walk_files(root, "mods"):
        top = rel.split("/")[1] if rel.count("/") >= 2 else ""
        if rel in MOD_FILES or top in MOD_FOLDERS:
            add(rel)

    for rel in walk_files(root, "G29-Vice"):
        if "/build/" in rel:
            continue
        add(rel)

    for rel in walk_files(root, "menyooStuff"):
        if rel.rsplit("/", 1)[-1] == "MenuFavourites.tsv":
            continue
        add(rel)

    for rel in walk_files(root, "assets"):
        add(rel)

    for rel in walk_files(root, "tools/launcher_i18n"):
        add(rel)

    for rel in walk_files(root, "licenses"):
        add(rel)

    for rel in walk_files(root, "docs/licenses"):
        add("licenses/" + Path(rel).name, rel)

    for name in DOCS:
        add("docs/" + name, "docs/" + name)

    for sub in ("launcher/victoria-glass", "launcher/rust-glass"):
        for rel in walk_files(root, sub):
            add(rel)

    return m


def pinned_scope(rel):
    return not rel.startswith(("shader-replace/", "launcher/", "docs/", "licenses/"))


def tree_hashes(root, sub):
    prefix = sub.rstrip("/") + "/"
    return {rel[len(prefix):]: sha256_file(root / rel) for rel in walk_files(root, sub)}


def load_pins():
    if not PINS_FILE.is_file():
        die("tools/release/pins.json is missing: run --write-pins first")
    data = json.loads(PINS_FILE.read_text(encoding="utf-8"))
    if data.get("version") != VERSION:
        die("pins.json version is %r, expected %r: run --write-pins" % (data.get("version"), VERSION))
    return data["files"]


def check_preconditions(root, files, check_pins=True):
    say("Checking the tree ...")

    built = root / "target/release/victoria.exe"
    if not built.is_file():
        die("missing target/release/victoria.exe")
    if sha256_file(built) != sha256_file(root / "victoria.exe"):
        die("root victoria.exe differs from target/release/victoria.exe")

    built_launcher = root / "launcher/victoria-glass/target/release/victoria-glass.exe"
    if not built_launcher.is_file():
        die("missing launcher/victoria-glass/target/release/victoria-glass.exe")
    if sha256_file(built_launcher) != sha256_file(root / "Victoria Launcher.exe"):
        die("root Victoria Launcher.exe differs from the built victoria-glass.exe")

    ours = tree_hashes(root, "shader-replace")
    theirs = tree_hashes(root, "target/shader-replace")
    if ours != theirs:
        diff = sorted(set(ours) ^ set(theirs)) + sorted(k for k in set(ours) & set(theirs) if ours[k] != theirs[k])
        die("shader-replace differs from target/shader-replace: " + ", ".join(diff[:5]))

    newest = 0.0
    for sub in ("launcher/victoria-glass", "launcher/rust-glass"):
        for rel in walk_files(root, sub):
            newest = max(newest, (root / rel).stat().st_mtime)
    if (root / "Victoria Launcher.exe").stat().st_mtime < newest:
        die("Victoria Launcher.exe is older than its sources: rebuild the launcher")

    if check_pins:
        pins = load_pins()
        expected = {rel: sha256_file(src) for rel, src in files.items() if pinned_scope(rel)}
        missing = sorted(set(expected) - set(pins))
        extra = sorted(set(pins) - set(expected))
        if missing or extra:
            die("pins.json out of date (missing: %s; extra: %s)" % (missing[:5], extra[:5]))
        bad = sorted(rel for rel, h in expected.items() if pins[rel] != h)
        if bad:
            die("pinned payload changed: " + ", ".join(bad[:5]))
        say("  pins: %d files match" % len(pins))

    check = root / "tools/no-game-data/check_no_game_data.py"
    r = subprocess.run([sys.executable, "-I", str(check)], cwd=str(root))
    if r.returncode != 0:
        die("check_no_game_data.py failed (exit %d)" % r.returncode)

    say("  victoria.exe, Victoria Launcher.exe, shader-replace (%d files) and pins are in sync" % len(ours))


def render(text, commit, date):
    for key, value in (
        ("{{VERSION}}", VERSION),
        ("{{TAG}}", TAG),
        ("{{COMMIT}}", commit),
        ("{{DATE}}", date),
        ("{{BASE_VERSION}}", BASE_VERSION),
        ("{{BASE_COMMIT}}", BASE_COMMIT),
        ("{{GITHUB_URL}}", GITHUB_URL),
        ("{{GTAHUB_URL}}", GTAHUB_URL),
    ):
        text = text.replace(key, value)
    return text


def release_txt(stage, commit, date):
    checks = [
        "victoria.exe",
        "Victoria Launcher.exe",
        "pipeline-recipes.bin",
        r"native\victoria-native.exe",
        r"native\victoria_native.dll",
        r"native\make-pack.exe",
        r"mods\MenyooDX12.dll",
        r"mods\ViceHook.dll",
        r"mods\G29Menu.asi",
        r"G29-Vice\runtime\SDL3.dll",
        r"G29-Vice\runtime\G29SdlRuntime_3_4_22.dll",
    ]
    lines = [
        "Victoria v%s - Windows x64" % VERSION,
        "Built %s from ponker/Victoria (branch victoria-base, commit %s; release %s)." % (date, commit, TAG),
        "Mirror: %s" % GTAHUB_URL,
        "Based on Mandy v%s (https://github.com/MandyFR/mandy, https://git.getmandy.ch/Mandy/Mandy);" % BASE_VERSION,
        "The Victoria fork began on Mandy v2.2.0 tag %s." % BASE_COMMIT[:9],
        "",
        "WHAT THIS IS",
        "  Victoria runs an Xbox Series title on Windows x64. This package is the compatibility layer, its",
        "  launcher, the GPU layers it needs and the experimental native engine. It does not contain the game:",
        "  you supply a copy of the title (version 1.0.2.1) and point Victoria at the folder that holds it.",
        "",
        "REQUIREMENTS",
        "  Windows 10 or Windows 11, 64-bit",
        "  A CPU with AVX2 (the binaries are built for x86-64-v3)",
        "  A Direct3D 12 GPU with DXR 1.1, shader model 6.6 and mesh shaders (NVIDIA RTX cards are recommended)",
        "  16 GB of RAM or more and a Windows page file",
        "  Your own copy of the game, version 1.0.2.1, with its files readable on disk",
        "",
        "INSTALL",
        "  1. Extract the whole archive into a folder of its own; do not run it from inside the zip.",
        "  2. Run Victoria Launcher.exe. It finds the game folder, or asks for it: the folder that holds",
        "     game_scarlett_master.exe.",
        "  3. The first start prepares the shaders and pipelines (can take about 30 minutes); later starts",
        "     take seconds.",
        "  Saves, settings and caches live in %LOCALAPPDATA%\\Victoria, not in this folder. A newer package is",
        "  installed by extracting it over the same folder.",
        "",
        "WHAT IS IN HERE",
        "  Victoria Launcher.exe     the launcher (Play, Benchmark, PC Setup, Settings, Mods, Log, VISE, About)",
        "  victoria.exe              the runtime",
        "  pipeline-recipes.bin      the shipped pipeline list",
        "  shader-replace\\           compiled replacement shaders",
        "  dlss\\, streamline\\, mfg\\, fsr\\, dlss-nr-compat\\, d3d12\\, SDL3.dll",
        "                            runtime packages beside victoria.exe",
        "  native\\                   the experimental native engine (off by default): victoria-native.exe,",
        "                            victoria_native.dll, make-pack.exe, D3D12\\D3D12Core.dll",
        "  VISE 0.9.5 files          xinput1_4.dll, vise_core.dll, vise.ini, vise-bundle.json, VISE-README.md,",
        "                            plugins\\, profiles\\, scripts\\lib\\",
        "  mods\\                     Menyoo DX12 (the F4 trainer), ViceHook 0.28.1, G29Menu.asi, VISE Lua mods",
        "  G29-Vice\\runtime\\        G29 Vice SDL adapter and SDL 3.4.22 runtime for the Logitech G29 wheel mod",
        "  G29-Vice\\                 G29 Vice notes, Victoria build notes and modified plugin source",
        "  menyooStuff\\              Menyoo configuration, theme, header, font and language",
        "  assets\\, tools\\launcher_i18n\\   launcher art and translations",
        "  docs\\                     user documentation",
        "  launcher\\victoria-glass\\, launcher\\rust-glass\\   the launcher source",
        "  licenses\\, LICENSE        GPL-3.0-or-later and third-party licences",
        "  RELEASE.txt, BUILD.txt, SHA256SUMS.txt   release record and manifest",
        "",
        "CHECKS (SHA-256)",
    ]
    for name in checks:
        p = stage / name.replace("\\", "/")
        if p.is_file():
            lines.append("  %-26s %10d bytes  SHA-256 %s" % (name, p.stat().st_size, sha256_file(p).upper()))
    lines += [
        "",
        "LICENSE AND SOURCE",
        "  Victoria is distributed under GPL-3.0-or-later; see LICENSE. The full source of this build is at",
        "  %s/tree/%s (branch victoria-base, commit %s)." % (GITHUB_URL, commit, commit),
        "  Tag %s marks the earlier v%s build; G29 Vice plugin source is in G29-Vice\\src-victoria\\." % (TAG, VERSION),
        "  Bundled third-party components keep their own licences; see THIRD-PARTY-NOTICES.txt and licenses\\.",
        "",
    ]
    return "\r\n".join(lines)


def build_txt(stage, commit, date):
    lines = [
        "Victoria source: %s" % commit,
        "Runtime source: %s (apps\\, crates\\, shaders\\, locales\\, mods\\; GPL-3.0-or-later)" % commit,
        "Launcher source: %s (launcher\\victoria-glass, launcher\\rust-glass)" % commit,
        "Native engine source: %s (native\\)" % commit,
        "Upstream base: Mandy v%s (https://github.com/MandyFR/mandy); the Victoria fork began on Mandy v2.2.0 tag %s" % (BASE_VERSION, BASE_COMMIT[:9]),
        "Built: %s, release %s (Windows x64)" % (date, TAG),
        "%s/tree/%s" % (GITHUB_URL, commit),
        "%s/src/commit/%s" % (GTAHUB_URL, commit),
        "Tag %s marks the earlier v%s build; this build is commit %s." % (TAG, VERSION, commit),
        "",
    ]
    for name in (
        "victoria.exe",
        "Victoria Launcher.exe",
        "pipeline-recipes.bin",
        r"native\victoria-native.exe",
        r"native\victoria_native.dll",
        r"native\make-pack.exe",
        r"native\D3D12\D3D12Core.dll",
        r"d3d12\D3D12Core.dll",
        r"mods\MenyooDX12.dll",
        r"mods\ViceHook.dll",
        r"mods\G29Menu.asi",
        r"G29-Vice\runtime\SDL3.dll",
        r"G29-Vice\runtime\G29SdlRuntime_3_4_22.dll",
        "SDL3.dll",
        "controls.ini",
    ):
        p = stage / name.replace("\\", "/")
        lines.append("%-28s %10d bytes  SHA-256 %s" % (name, p.stat().st_size, sha256_file(p).upper()))
    lines.append("")
    return "\r\n".join(lines)


def scan_stage(stage):
    all_files = []
    for dirpath, dirnames, filenames in os.walk(stage):
        dirnames.sort()
        for fn in sorted(filenames):
            p = Path(dirpath) / fn
            all_files.append(p)
    for p in all_files:
        rel = p.relative_to(stage).as_posix()
        if FORBIDDEN.search(rel):
            die("forbidden file in the stage: " + rel)
        if p.suffix.lower() in (".exe", ".dll"):
            with open(p, "rb") as f:
                if f.read(2) != b"MZ":
                    die("not a PE file: " + rel)
    return all_files


def write_manifest(stage):
    rows = []
    for dirpath, dirnames, filenames in os.walk(stage):
        dirnames.sort()
        for fn in sorted(filenames):
            p = Path(dirpath) / fn
            rel = p.relative_to(stage).as_posix()
            if rel == "SHA256SUMS.txt":
                continue
            rows.append((rel, sha256_file(p)))
    rows.sort(key=lambda r: r[0])
    text = "".join("%s  %s\r\n" % (h.upper(), rel.replace("/", "\\")) for rel, h in rows)
    (stage / "SHA256SUMS.txt").write_text(text, encoding="ascii", newline="")
    return len(rows)


def parse_manifest_text(text, where):
    entries = {}
    for i, raw in enumerate(text.splitlines(), 1):
        line = raw.rstrip("\r\n")
        if not line.strip():
            continue
        m = re.match(r"^([0-9A-Fa-f]{64})  (.+)$", line)
        if not m:
            die("%s:%d: bad manifest line" % (where, i))
        rel = m.group(2).replace("\\", "/")
        if rel in entries:
            die("%s:%d: duplicate entry %s" % (where, i, rel))
        entries[rel] = m.group(1).lower()
    return entries


def verify_folder(folder):
    folder = Path(folder)
    manifest_path = folder / "SHA256SUMS.txt"
    if not manifest_path.is_file():
        die("missing SHA256SUMS.txt in " + str(folder))
    manifest = parse_manifest_text(manifest_path.read_text(encoding="utf-8-sig"), str(manifest_path))
    actual = set()
    for dirpath, dirnames, filenames in os.walk(folder):
        for fn in filenames:
            p = Path(dirpath) / fn
            rel = p.relative_to(folder).as_posix()
            if rel != "SHA256SUMS.txt":
                actual.add(rel)
    missing = sorted(set(manifest) - actual)
    extra = sorted(actual - set(manifest))
    if missing:
        die("missing files: " + ", ".join(missing[:10]))
    if extra:
        die("files not in SHA256SUMS.txt: " + ", ".join(extra[:10]))
    bad = [rel for rel, h in manifest.items() if sha256_file(folder / rel) != h]
    if bad:
        die("hash mismatch: " + ", ".join(bad[:10]))
    say("OK folder: %d files, %d bytes total (SHA256SUMS.txt verified)" % (len(manifest), sum((folder / r).stat().st_size for r in manifest) + manifest_path.stat().st_size))
    return len(manifest)


def verify_zip(zpath):
    zpath = Path(zpath)
    prefix = PKG + "/"
    with zipfile.ZipFile(zpath) as zf:
        infos = [i for i in zf.infolist() if not i.is_dir()]
        names = [i.filename for i in infos]
        bad = [n for n in names if (not n.startswith(prefix)) or (".." in n.split("/")) or ("\\" in n)]
        if bad:
            die("zip entries outside %s: %s" % (prefix, ", ".join(bad[:5])))
        rels = {n[len(prefix):] for n in names}
        if "SHA256SUMS.txt" not in rels:
            die("zip has no %sSHA256SUMS.txt" % prefix)
        manifest = parse_manifest_text(zf.read(prefix + "SHA256SUMS.txt").decode("utf-8-sig"), str(zpath) + "!SHA256SUMS.txt")
        files = rels - {"SHA256SUMS.txt"}
        missing = sorted(set(manifest) - files)
        extra = sorted(files - set(manifest))
        if missing:
            die("zip is missing files: " + ", ".join(missing[:10]))
        if extra:
            die("zip has files not in SHA256SUMS.txt: " + ", ".join(extra[:10]))
        total = 0
        for rel in sorted(manifest):
            with zf.open(prefix + rel) as f:
                h = sha256_stream(f)
            if h != manifest[rel]:
                die("zip hash mismatch: " + rel)
            total += zf.getinfo(prefix + rel).file_size
    say("OK zip: %s, %d files, %d bytes of files (manifest and every hash verified)" % (zpath, len(manifest), total))
    return len(manifest)


def do_write_pins(root):
    files = collect(root)
    pins = {rel: sha256_file(src) for rel, src in sorted(files.items()) if pinned_scope(rel)}
    PINS_FILE.write_text(json.dumps({"version": VERSION, "files": pins}, indent=1, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
    say("wrote %s (%d files)" % (PINS_FILE, len(pins)))


def do_build(root, out, commit, date):
    files = collect(root)
    check_preconditions(root, files, check_pins=True)
    if not re.match(r"^[0-9a-f]{40}$", commit or ""):
        die("--commit must be the 40-character release commit")
    out = Path(out)
    if out.exists():
        die("output folder already exists: " + str(out))
    stage = out / PKG
    stage.mkdir(parents=True)

    say("Staging %s ..." % stage)
    for rel, src in sorted(files.items()):
        dst = stage / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, dst)

    gen = {
        "README.md": HERE / "package-README.md",
        "AGENTS.md": HERE / "package-AGENTS.md",
        "LICENSE": root / "LICENSE",
    }
    for name, src in gen.items():
        if not src.is_file():
            die("missing release text: " + str(src))
        text = src.read_bytes().decode("utf-8").replace("\r\n", "\n")
        (stage / name).write_text(render(text, commit, date), encoding="utf-8", newline="\n")
    crates = (root / "THIRD-PARTY-NOTICES.txt").read_bytes().decode("utf-8").replace("\r\n", "\n").rstrip()
    extra = render((HERE / "THIRD-PARTY-NOTICES.txt").read_bytes().decode("utf-8").replace("\r\n", "\n"), commit, date).strip()
    (stage / "THIRD-PARTY-NOTICES.txt").write_text(crates + "\n\n\n" + extra + "\n", encoding="utf-8", newline="\n")
    (stage / "RELEASE.txt").write_text(release_txt(stage, commit, date), encoding="ascii", newline="")
    (stage / "BUILD.txt").write_text(build_txt(stage, commit, date), encoding="ascii", newline="")

    scan_stage(stage)
    count = write_manifest(stage)
    say("  staged %d files + SHA256SUMS.txt" % count)

    zpath = out / ZIP_NAME
    say("Zipping %s ..." % zpath)
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED, compresslevel=6, allowZip64=True) as zf:
        for dirpath, dirnames, filenames in os.walk(stage):
            dirnames.sort()
            for fn in sorted(filenames):
                p = Path(dirpath) / fn
                rel = p.relative_to(stage).as_posix()
                zf.write(p, PKG + "/" + rel)
    zsha = sha256_file(zpath)
    (out / "SHA256SUMS.txt").write_text("%s  %s\n" % (zsha, ZIP_NAME), encoding="ascii", newline="\n")
    say("")
    say("Folder : %s" % stage)
    say("Zip    : %s (%d bytes)" % (zpath, zpath.stat().st_size))
    say("SHA-256: %s" % zsha)
    say("")
    say("Now verify both: --verify <folder> and --verify <zip>")


def main():
    ap = argparse.ArgumentParser(description="Builds and verifies the Victoria release package.")
    ap.add_argument("--bench", default=".", help="repository root (default: current folder)")
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--write-pins", action="store_true", help="rewrite tools/release/pins.json from the current tree")
    g.add_argument("--check", action="store_true", help="run the preconditions only")
    g.add_argument("--build", action="store_true", help="build the package folder, zip and SHA256SUMS.txt")
    g.add_argument("--verify", metavar="FOLDER_OR_ZIP", help="verify a package folder or zip against its SHA256SUMS.txt")
    ap.add_argument("--out", help="output folder for --build (must not exist yet)")
    ap.add_argument("--commit", help="release commit (40 hex characters) for --build")
    ap.add_argument("--date", help="build date for --build (default: today, YYYY-MM-DD)")
    args = ap.parse_args()
    root = Path(args.bench).resolve()

    if args.write_pins:
        do_write_pins(root)
    elif args.check:
        files = collect(root)
        check_preconditions(root, files, check_pins=True)
        say("OK: the tree is ready to package")
    elif args.build:
        if not args.out or not args.commit:
            die("--build needs --out and --commit")
        do_build(root, args.out, args.commit, args.date or datetime.date.today().isoformat())
    else:
        target = Path(args.verify)
        if target.is_file():
            verify_zip(target)
        elif target.is_dir():
            verify_folder(target)
        else:
            die("not found: " + str(target))


if __name__ == "__main__":
    main()
