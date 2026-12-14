"""Package a Windows source build without game files or vendor SDKs."""

import argparse
import hashlib
import subprocess
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).resolve().parent.parent
TRAINER_REVISION = "c42a81c35bdab2a0d11302cd8ae45ab41aa5925a"
TRAINER_SHA256 = "d4447b8e18d9179e32818c906875e3eb15d017047b88eab017c9c2dc3301a76c"


def original_trainer():
    """Read the unchanged, permissioned trainer from Victoria's Git history."""
    data = subprocess.check_output(
        ["git", "-C", str(ROOT), "show", f"{TRAINER_REVISION}:trainer/GTA6.dll"]
    )
    if hashlib.sha256(data).hexdigest() != TRAINER_SHA256:
        raise ValueError("Travers trainer does not match the original Victoria binary")
    return data


def package(runtime, launcher, shaders, revision, runtime_revision, output):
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
        "Enable-OptiScaler.cmd", "Disable-OptiScaler.cmd", "scripts/optiscaler-larp.ps1",
        "d3d12/scripts/get-optiscaler.ps1", "optiscaler/OptiScaler-LARP.ini",
        "optiscaler/README.txt", "optiscaler/Licenses/OptiScaler_LICENSE.txt",
        "optiscaler/Licenses/fakenvapi_LICENSE.txt", "larp/docs/frame-generation.md",
        "trainer/README.txt", "larp/README.md", "larp/VICTORIA.md", "larp/docs/setup-and-quickstart.md",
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
    for commit in (revision, runtime_revision):
        if not re.fullmatch(r"[a-f0-9]{40}", commit):
            raise ValueError("Specify full source commit SHAs")
    if runtime_revision != revision:
        subprocess.run(
            ["git", "-C", str(ROOT), "diff", "--exit-code", runtime_revision, revision, "--",
             "larp/apps", "larp/crates", "larp/shaders", "larp/locales", "larp/Cargo.toml", "larp/Cargo.lock",
             "larp/.cargo", "larp/rust-toolchain.toml"],
            check=True,
        )
    trainer = original_trainer()
    with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as archive:
        for name, path in sorted(files.items()):
            archive.write(path, f"Victoria/{name}")
        archive.writestr("Victoria/trainer/GTA6.dll", trainer)
        archive.writestr("Victoria/BUILD.txt", f"Victoria source: {revision}\nLARP build source: {runtime_revision}\nhttps://github.com/ponker/Victoria/tree/{revision}\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("runtime", "launcher", "shaders", "output"):
        parser.add_argument(f"--{name}", required=True, type=Path)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--runtime-revision", help="Earlier build commit with identical runtime inputs")
    args = parser.parse_args()
    package(args.runtime, args.launcher, args.shaders, args.revision, args.runtime_revision or args.revision, args.output)
