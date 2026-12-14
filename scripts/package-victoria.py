"""Package a Windows source build with the pinned redistributable Agility SDK."""

import argparse
import hashlib
import io
import subprocess
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).resolve().parent.parent
AGILITY_SHA256 = "70489669c2bbeaf318b62d72b0ac3e753d521387bfc848c9763791c4e920bfcc"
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


def agility_files(sdk):
    data = sdk.read_bytes()
    if hashlib.sha256(data).hexdigest() != AGILITY_SHA256:
        raise ValueError("Agility SDK does not match Microsoft.Direct3D.D3D12 1.620.2")
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        return {
            "D3D12Core.dll": archive.read("build/native/bin/x64/D3D12Core.dll"),
            "d3d12SDKLayers.dll": archive.read("build/native/bin/x64/d3d12SDKLayers.dll"),
            "LICENSE.txt": archive.read("LICENSE.txt"),
            "LICENSE-CODE.txt": archive.read("LICENSE-CODE.txt"),
        }


def package(runtime, launcher, shaders, revision, runtime_revision, sdk, output):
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
    agility = agility_files(sdk)
    with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as archive:
        for name, path in sorted(files.items()):
            archive.write(path, f"Victoria/{name}")
        archive.writestr("Victoria/trainer/GTA6.dll", trainer)
        for name, data in agility.items():
            archive.writestr(f"Victoria/bin/D3D12/{name}", data)
        archive.writestr("Victoria/BUILD.txt", f"Victoria source: {revision}\nLARP build source: {runtime_revision}\nhttps://github.com/ponker/Victoria/tree/{revision}\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("runtime", "launcher", "shaders", "agility-sdk", "output"):
        parser.add_argument(f"--{name}", required=True, type=Path)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--runtime-revision", help="Earlier build commit with identical runtime inputs")
    args = parser.parse_args()
    package(args.runtime, args.launcher, args.shaders, args.revision, args.runtime_revision or args.revision, args.agility_sdk, args.output)
