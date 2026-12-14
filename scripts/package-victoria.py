"""Package a Windows source build with the pinned redistributable Agility SDK."""

import argparse
import hashlib
import io
import subprocess
import tempfile
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).resolve().parent.parent
AGILITY_SHA256 = "70489669c2bbeaf318b62d72b0ac3e753d521387bfc848c9763791c4e920bfcc"
OPTISCALER_SHA256 = "77e3ed76bed04e1fb32bacb5a72799ff172f3da22ed5231c0cf3e84fe6761662"
STREAMLINE_SHA256 = "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b"
DITTOSR_SHA256 = "bcae6a9dfb095b5c3a081d7eed49c80cc336a80bcab0cc16aa1fa32f28b3cee2"
FSR_PAYLOAD = {
    # OptiScaler 0.9.5 ships AMD's signed v2.4.0 loader under its old filename.
    "amd_fidelityfx_dx12.dll": "amd_fidelityfx_loader_dx12.dll",
    "amd_fidelityfx_upscaler_dx12.dll": "amd_fidelityfx_upscaler_dx12.dll",
    "amd_fidelityfx_framegeneration_dx12.dll": "amd_fidelityfx_framegeneration_dx12.dll",
    "Licenses/FidelityFX_v2_LICENSE.md": "LICENSE.md",
}
DITTOSR_PAYLOAD = {
    "build/amd_fidelityfx_dx12.dll": "amd_fidelityfx_dx12.dll",
    "dittosr.ini": "dittosr.ini",
    "LICENSE": "LICENSE",
    "THIRD-PARTY-NOTICES.md": "THIRD-PARTY-NOTICES.md",
}
STREAMLINE_FILES = (
    "sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "sl.reflex.dll", "sl.pcl.dll",
    "nvngx_dlssg.dll", "reflex.license.txt", "nvngx_dlss.license.txt",
)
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


def require_digest(path, expected, name):
    with path.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
            raise ValueError(f"{name} does not match Victoria's pinned release")


def extract_optiscaler(source, into):
    require_digest(source, OPTISCALER_SHA256, "OptiScaler v0.9.5")
    subprocess.run(["7z", "x", "-y", f"-o{into}", str(source.resolve())], check=True,
                   stdout=subprocess.DEVNULL)


def write_frame_tools(archive, optiscaler, streamline, dittosr):
    """Keep the production DLLs separate from our executables and preserve the vendor notices."""
    for path in sorted(optiscaler.rglob("*")):
        if not path.is_file():
            continue
        relative = path.relative_to(optiscaler).as_posix()
        if relative == "OptiScaler.ini" or relative.startswith("setup_") or relative.startswith("!!"):
            archive.write(path, f"Victoria/optiscaler/upstream/{relative}")
        else:
            archive.write(path, f"Victoria/bin/{relative}")
    archive.write(ROOT / "optiscaler/OptiScaler-LARP.ini", "Victoria/bin/OptiScaler.ini")
    for notice in ("OptiScaler_LICENSE.txt", "fakenvapi_LICENSE.txt"):
        archive.write(ROOT / "optiscaler/Licenses" / notice, f"Victoria/bin/Licenses/{notice}")
    for name in STREAMLINE_FILES:
        archive.writestr(f"Victoria/bin/streamline/{name}", streamline.read(f"bin/x64/{name}"))
    # LARP also supports its direct NGX route with OptiScaler disabled.
    for name in ("nvngx_dlss.dll", "nvngx_dlssg.dll"):
        archive.writestr(f"Victoria/bin/dlss/{name}", streamline.read(f"bin/x64/{name}"))
    for notice in ("license.txt", "3rd-party-licenses.md"):
        archive.writestr(f"Victoria/bin/streamline/{notice}", streamline.read(notice))

    for source, name in FSR_PAYLOAD.items():
        archive.write(optiscaler / source, f"Victoria/bin/fsr/{name}")
    for source, name in DITTOSR_PAYLOAD.items():
        data = dittosr.read(f"DittoSR/{source}")
        if name == "dittosr.ini":
            # Without an AMD original DLL, DittoSR creates its own FG context
            # only when frame_gen is set in its INI.
            heading = b"[dittosr]"
            if data.count(heading) != 1:
                raise ValueError("DittoSR's INI has no unique [dittosr] section")
            newline = b"\r\n" if b"\r\n" in data else b"\n"
            data = data.replace(heading, heading + newline + b"frame_gen=1", 1)
        archive.writestr(f"Victoria/bin/dittosr/{name}", data)
    for name in dittosr.namelist():
        if name.startswith("DittoSR/licenses/") and not name.endswith("/"):
            archive.writestr(f"Victoria/bin/dittosr/{name.removeprefix('DittoSR/')}", dittosr.read(name))


def package(runtime, launcher, shaders, revision, runtime_revision, sdk, optiscaler, streamline, dittosr, output):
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
    for image in ("game-logo.png", "hero.png", "logo.png", "miami-sunset.png", "victoria-hero.png", "victoria-logo.png", "victoria-wordmark.png"):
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
             "larp/.cargo", "larp/rust-toolchain.toml", "launcher/victoria-app.ico", "launcher/victoria-taskbar.rs"],
            check=True,
        )
    trainer = original_trainer()
    agility = agility_files(sdk)
    require_digest(streamline, STREAMLINE_SHA256, "Streamline v2.14.16")
    require_digest(dittosr, DITTOSR_SHA256, "DittoSR v0.7.1")
    with (tempfile.TemporaryDirectory(prefix="victoria-optiscaler-") as temporary,
          zipfile.ZipFile(streamline) as sl, zipfile.ZipFile(dittosr) as ditto):
        opti = Path(temporary)
        extract_optiscaler(optiscaler, opti)
        for name in ("OptiScaler.dll", "libxess_fg.dll", "libxell.dll", "D3D12_Optiscaler/D3D12Core.dll", *FSR_PAYLOAD):
            if not (opti / name).is_file():
                raise ValueError(f"OptiScaler archive is missing {name}")
        for name in (*(f"bin/x64/{name}" for name in STREAMLINE_FILES), "bin/x64/nvngx_dlss.dll",
                     "license.txt", "3rd-party-licenses.md"):
            sl.getinfo(name)
        for name in DITTOSR_PAYLOAD:
            ditto.getinfo(f"DittoSR/{name}")
        with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as archive:
            for name, path in sorted(files.items()):
                archive.write(path, f"Victoria/{name}")
            archive.writestr("Victoria/trainer/GTA6.dll", trainer)
            for name, data in agility.items():
                archive.writestr(f"Victoria/bin/D3D12/{name}", data)
            write_frame_tools(archive, opti, sl, ditto)
            archive.writestr("Victoria/BUILD.txt", f"Victoria source: {revision}\nLARP build source: {runtime_revision}\nhttps://github.com/ponker/Victoria/tree/{revision}\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("runtime", "launcher", "shaders", "agility-sdk", "optiscaler", "streamline", "dittosr", "output"):
        parser.add_argument(f"--{name}", required=True, type=Path)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--runtime-revision", help="Earlier build commit with identical runtime inputs")
    args = parser.parse_args()
    package(args.runtime, args.launcher, args.shaders, args.revision, args.runtime_revision or args.revision, args.agility_sdk, args.optiscaler, args.streamline, args.dittosr, args.output)
