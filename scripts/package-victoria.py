"""Package a Windows source build without game files or vendor SDKs."""

import argparse
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).resolve().parent.parent


def package(runtime, launcher, shaders, revision, output):
    files = {
        "bin/larp.exe": runtime,
        "Victoria Launcher.exe": launcher,
        "Launcher.bat": ROOT / "Launcher.bat",
        "Play-Victoria.cmd": ROOT / "Play-Victoria.cmd",
        "scripts/play-larp.ps1": ROOT / "scripts/play-larp.ps1",
        "scripts/victoria-game.cmd": ROOT / "scripts/victoria-game.cmd",
        "LICENSE": ROOT / "LICENSE",
        "README.md": ROOT / "README.md",
    }
    for image in ("hero.png", "victoria-hero.png", "victoria-logo.png", "victoria-wordmark.png"):
        files[f"assets/{image}"] = ROOT / "assets" / image
    for relative in (
        "larp/README.md", "larp/VICTORIA.md", "larp/docs/setup-and-quickstart.md",
        "larp/crates/larp-gpu/d3d12ma/LICENSE.txt", "larp/crates/larp-gpu/d3d12ma/NOTICES.txt",
        "larp/crates/larp-gpu/src/nis/LICENSE.txt",
    ):
        files[relative] = ROOT / relative
    for binary in (runtime, launcher):
        with binary.open("rb") as stream:
            if stream.read(2) != b"MZ":
                raise ValueError(f"Not a Windows executable: {binary}")
    for path in shaders.rglob("*"):
        if path.is_file() and path.suffix in {".dxil", ".interface", ".views"}:
            files[f"bin/shader-replace/{path.relative_to(shaders).as_posix()}"] = path
    if not any(name.startswith("bin/shader-replace/") and name.endswith(".dxil") for name in files):
        raise ValueError(f"No compiled replacement shaders in {shaders}")
    if not re.fullmatch(r"[a-f0-9]{40}", revision):
        raise ValueError("Specify the full source commit SHA")
    with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as archive:
        for name, path in sorted(files.items()):
            archive.write(path, f"Victoria/{name}")
        archive.writestr("Victoria/BUILD.txt", f"Victoria source: {revision}\nhttps://github.com/ponker/Victoria/tree/{revision}\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("runtime", "launcher", "shaders", "output"):
        parser.add_argument(f"--{name}", required=True, type=Path)
    parser.add_argument("--revision", required=True)
    args = parser.parse_args()
    package(args.runtime, args.launcher, args.shaders, args.revision, args.output)
