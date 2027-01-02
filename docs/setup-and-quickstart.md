# Setup, Quick Start & Save Migration Guide

> **Important:** This repository (**Victoria**, based on Mandy v2.2.5, `github.com/MandyFR/mandy`) contains **only** the open-source `victoria.exe` compatibility layer (`GPL-3.0-or-later`). It contains **no** game files, assets, or proprietary SDK DLLs.

---

## 1. Prerequisites & Folder Layout

To run the game, you need **two things**:
1. **Your unpacked game folder** containing `game_scarlett_master.exe`, the `.rpf` archives (`appdata0.rpf`, `common.rpf`, `levels.rpf`, etc.), and `data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes).
2. **The Victoria package folder** from `Victoria-v2.2.5-win64.zip`: the launcher (`Victoria Launcher.exe`), the runtime (`victoria.exe`), the runtime packages (`dlss\`, `streamline\`, `fsr\`, `mfg\`, `dlss-nr-compat\`, `d3d12\`, `SDL3.dll`), `shader-replace\`, `pipeline-recipes.bin`, VISE, Menyoo DX12, ViceHook, the experimental native engine (`native\`) and the G29 Vice wheel mod (`G29-Vice\`, `mods\G29Menu.asi`).

> [!WARNING]
> **Download the `Victoria-v2.2.5-win64.zip` release package (not "Source code (zip)")!**
> Get it from the releases page for a first install and extract the whole archive into a folder of its own. A newer package is extracted over the same folder; saves and caches in `%LOCALAPPDATA%\Victoria` are kept.

Expected package layout:
```text
Victoria-v2.2.5-win64\
├── Victoria Launcher.exe   (start this: game folder, settings, PC Setup, Mods, VISE, Benchmark, Log, About)
├── victoria.exe            (the runtime; the launcher starts it, or run it from a terminal)
├── pipeline-recipes.bin    (shipped pipeline list; first-start needs it beside victoria.exe)
├── shader-replace\         (shader replacements read beside victoria.exe)
├── controls.ini            (optional — copy docs\controls.example.ini here)
├── mods\                   (Menyoo DX12, ViceHook.dll, G29Menu.asi, Lua mods: autopilot, speedometer, gate_driver, victoria_benchmark, example_lua)
├── G29-Vice\               (G29 wheel mod runtime SDL adapter and SDL 3.4.22 runtime, notes and modified plugin source)
├── menyooStuff\            (Menyoo DX12 settings, themes, languages)
├── plugins\                (VISE plugins: .asi)
├── scripts\                (VISE Lua scripts: .luau)
├── xinput1_4.dll, vise_core.dll, vise.ini   (VISE)
├── native\                 (experimental native engine: victoria-native.exe, victoria_native.dll, make-pack.exe)
├── d3d12\                  (D3D12Core.dll, d3d12SDKLayers.dll: Agility SDK)
├── dlss\, streamline\, fsr\, mfg\, dlss-nr-compat\   (upscaling, frame generation)
├── SDL3.dll                (optional controller reader)
├── assets\, docs\, licenses\, launcher\
```

ANR 0.2.1 is not in the package: to use the ANR upscaler, copy `_nvngx.dll` and the `anr\` folder from Apex Compute's ANR v0.2.1 release beside `victoria.exe`, then pick `anr` in F1 (or set `VICKI_UPSCALER=anr`) and restart. XeSS (`libxess.dll`) and DittoSR are also optional and not included.

The launcher and the runtime keep their state outside that folder:
- **Data, cache, logs:** `%LOCALAPPDATA%\Victoria\` (`data\`, `cache\`, `logs\`, `d3d12\`); `mods\` there is the per-user mod folder.
- **Launcher settings:** `%APPDATA%\Victoria\launcher.json`.

---

## 2. Step-by-Step First Launch

### Step 1 — Start the launcher and point it to your game folder
Run **`Victoria Launcher.exe`** from the package folder. On the Play (or Settings) page, choose your unpacked game folder (the folder containing `game_scarlett_master.exe`), then press **PLAY**. On the first start the launcher prepares the shaders and pipelines (Step 5 below) and then starts the game.

From a terminal (no launcher), the same run is:
```powershell
.\victoria.exe first-start "D:\path\to\your\game\game_scarlett_master.exe"
.\victoria.exe run "D:\path\to\your\game\game_scarlett_master.exe" --execute --console series-x
```
Run `.\victoria.exe config` to see the folders in use (`VICKI_GAME_DIR`, `VICKI_DATA_DIR`, `VICKI_CACHE_DIR`).

### Step 2 — Apply the NVIDIA Shader Heap Fix (NVIDIA GPUs only)
By default, NVIDIA's D3D12 driver limits the shader heap to **512 MiB**, which causes **`exit -2005270523` (`0x887A0005` Device Removed)** right after the loading screen.

The launcher's PC Setup page offers this fix (an administrator prompt, or run it yourself). With Victoria's `victoria.exe` you **do not** need NVIDIA Profile Inspector. Open **Windows PowerShell as Administrator** and run **one** line (replace the path with your actual `victoria.exe` path):

- **For 12 GB+ VRAM cards** (RTX 3060 12GB, 3080 12GB, 3090, 4070+, 5070+, 5080, 5090):
  ```powershell
  & "C:\path\to\Victoria\victoria.exe" nv-profile --mb 2048
  ```
- **For 8–10 GB VRAM cards** (RTX 3060 Ti, 3070, 3070 Ti, 3080 10GB, 4060, 4060 Ti 8GB):
  ```powershell
  & "C:\path\to\Victoria\victoria.exe" nv-profile --mb 1024
  ```

*(You can check the current setting anytime without admin rights using `& "C:\path\to\Victoria\victoria.exe" nv-profile`.)* The command uses the NVIDIA profile `"Victoria (shader heap)"`; `nv-profile --remove` also removes the old `"Mandy (shader heap)"` and `"Leonida (shader heap)"` profiles.

### Step 3 — Laptop / Dual-GPU Users: Dedicated GPU Selection
Since **v1.1.8 (#852)**, `victoria.exe` automatically prefers high-performance hardware D3D12 adapters that support Enhanced Barriers and skips integrated GPUs that lack it. If your laptop still routes `victoria.exe` to an iGPU (e.g., `exit -1073740791` / `WaterTarget`), also set it manually:
1. Open **Windows Settings > System > Display > Graphics**.
2. Click **Add desktop app** and select `Victoria\victoria.exe` (in the package folder).
3. Set GPU preference to **High Performance** (your dedicated RTX / Radeon GPU).

### Step 4 — Choose the console profile by VRAM

| GPU VRAM | Console profile | Streaming budget (launcher or `F1`) | Recommended `F1` Menu Settings |
|---|---|---|---|
| **16–32 GB** (RTX 4080/4090/5070 Ti/5080/5090, RX 7900/9070 XT) | `series-x` | default | DLSS/FSR Quality, Frame Gen 2x–4x, Reflex On |
| **12 GB** (RTX 3060 12GB, 4070, 5070, RX 6700 XT / 9060 XT) | `series-s` *(or `series-x`)* | default (no automatic lowering at 12 GB; a low budget can trigger the `+0x2279daa` crash) | DLSS/FSR Quality or Balanced, Frame Gen 2x |
| **8–10 GB** (RTX 3070, 3070 Ti, 3080 10GB, 4060 Ti 8GB) | **`series-s`** | default (automatic on 8 GB: a third of the card's memory; a 10 GB card keeps the title's budget) | DLSS Quality or Balanced, Frame Gen 2x, Texture Detail Default/-1 |
| **6 GB** (RTX 2060, 3060 Laptop, 4050 Laptop — *tight!*) | **`series-s`** | default (automatic: a third of the card's memory; a budget far below it can trigger the `+0x2279daa` crash) | DLSS Performance, Texture Detail -2, close browsers/overlays |

> [!NOTE]
> **Start the game from `Victoria Launcher.exe` (PLAY), or from a terminal.**
> The launcher sets the folders (`VICKI_GAME_DIR`, `VICKI_DATA_DIR`, `VICKI_CACHE_DIR`), clears inherited `VICKI_*` variables and passes the console profile (`--console series-x` or `series-s`) itself. Without the launcher, run `victoria.exe run "<game_exe>" --execute --console series-x` (or `series-s`); a bare `victoria.exe` without arguments only shows its help. `--` ends `victoria.exe`'s options; `-- -skipToIIS` skips the intro, as the launcher's option does.

### Step 5 — The First Start Prepares the Pipelines
Before the game window opens the first time, `victoria.exe` translates the game's shaders, puts the pipeline recipes shipped with it (`pipeline-recipes.bin`) into your pipeline book and makes every pipeline of it, in processes of its own (`victoria.exe first-start`, which the launcher runs with a progress bar before PLAY). It can take about 30 minutes on a mid-range card. It is done once per shipped list, and again for a new translation or driver, a Victoria build that names compiled pipelines otherwise, or other replacement shaders (`shader-replace\` beside `victoria.exe`, or a folder `VICKI_SHADER_REPLACE` names; `VICKI_SHADER_REPLACE=0` reads none): after a translation or replacement change that pass goes over the whole list again and compiles only what has no compiled file; after a driver update it compiles the whole list again (compiled pipelines are kept per driver). After a session in which the game met pipelines the list did not hold, the next start makes those before the game (`pipelines: the game met pipelines while playing that are not made yet`). When nothing is due, the start says `pipelines: the list was made before, nothing to make` and goes on. In the game, only a pipeline the list never saw is compiled, when the game first needs it; it is written in your book for the next start. The first start needs `pipeline-recipes.bin` beside `victoria.exe`: without it, it does nothing.

Right after the title starts, it lands on its idle screen, which can look like a plain grey screen that waits for a **Start** press — that is expected, not a hang. Press **Enter** (keyboard) or **Start**/**A** (controller) to continue to the title menu.

---

## 3. Updating GPU Drivers, Moving the Cache, or Updating `victoria.exe`

- **Driver updates:** Compiled pipelines are kept per GPU and driver version (`%LOCALAPPDATA%\Victoria\cache\pipelines\blobs-<vendor>-<device>-<driver>-<hash>`), so a driver update starts a fresh folder (the first start makes the list again) and the earlier driver's folder of the same GPU is removed by itself. Folders of earlier builds (`blobs-windows-v1-...`, the legacy `cache\pipelines\blobs\`) are not read any more: you can delete them to reclaim disk space.
- **Move pipeline cache to another drive (#512):** Set `VICKI_PIPELINE_CACHE_DIR=D:\victoria-pipelines` or add `pipeline_cache_dir = D:\victoria-pipelines` in `%LOCALAPPDATA%\Victoria\data\7952987A\settings.ini`, or set it in the launcher's Settings → Folders & Advanced.
- **Faster first compilation on Windows:** Optionally add `%LOCALAPPDATA%\Victoria\cache\pipelines` to the exclusions of Windows Security (virus & threat protection) so real-time scanning does not read every compiled pipeline file.
- **Deleting `%LOCALAPPDATA%\Victoria\cache` never touches your saves** — saves always live in `%LOCALAPPDATA%\Victoria\data\`.
- **A newer Victoria package** is extracted over the same folder; your saves, settings and caches stay in `%APPDATA%\Victoria` and `%LOCALAPPDATA%\Victoria`. The launcher's PC Setup page copies saves from another install on this PC when you ask it to.

---

## 4. Migrating Game Saves (from or to another port)

Saves are **100% compatible** between Victoria and the other ports of the game that use the same Xbox save container format — **as long as you copy BOTH `saves` and `storage` into the exact folder level**:

1. **Close the game completely.**
2. Open your source save directory:
   - the `7952987A` folder in the other port's data folder, often `%LOCALAPPDATA%\<its name>\data\7952987A\`
3. Copy **both** the **`saves`** folder and the **`storage`** folder.
4. Paste both folders into the active data directory's `7952987A` folder:
   - **Default (launcher and package):** `%LOCALAPPDATA%\Victoria\data\7952987A\saves\` and `%LOCALAPPDATA%\Victoria\data\7952987A\storage\`.
   - **Custom data directory:** `<data_dir>\7952987A\saves\` and `<data_dir>\7952987A\storage\`, where `<data_dir>` is the effective `VICKI_DATA_DIR` value. Run `victoria.exe config` in the same environment to see it. The earlier Mandy/Leonida folders (`%LOCALAPPDATA%\Leonida\data\7952987A\`) are kept beside as a backup; copy from them the same way if needed.



> [!IMPORTANT]
> If you only copy `saves` without `storage`, or accidentally create an extra nested folder (`...\data\7952987A\7952987A\saves`), the game will treat the profile as empty, start from scratch, and overwrite it! Always keep a backup copy first.

**A `saves-set-aside` folder beside `saves`.** The game replaces only the save it goes on from. Any other that is in the place
of a new one is moved to that folder as it was: one that could not be read as the game asked for it, because another program
held it, one that is damaged, or one that a synchronised folder brought while the game was running. The new save is made all
the same, and the game says on the screen that it kept the other. What another program still holds stays where it is, and is
moved at a later save. Nothing in the folder is ever deleted. To try one again, close the game, put its folder back under
`saves\0009000000000001\<the long folder>` without the number at the end of its name (`SARC0015~f3ad35e1a05a7da0.0` becomes
`SARC0015~f3ad35e1a05a7da0`), and take out the folder of that name that is there first.

**A `v<number>.old-<mark>` folder in each save.** The save before the last one stays there until the next is made. The game goes
back to it by itself where the last one is damaged, or where an antivirus took a file of it away. The mark says which save took
its place, so that it is not mistaken for one that a synchronised folder brings from another PC.

---

## 5. Using `victoria` Inside AmericasLauncher (Optional)

Victoria does not require an external launcher, but if you want to build and launch Victoria from **AmericasLauncher** (credit to `u/xI_AM_AFRICAx`):

1. Close **AmericasLauncher**.
2. Open `<AmericasLauncher>\Data\runners.json` in Notepad.
3. Add a comma `,` after the last `}` entry before the closing `]`, and add:
   ```json
   {
     "id": "victoria",
     "name": "Victoria",
     "gitUrl": "https://github.com/ponker/Victoria.git",
     "dependencies": [
       { "name": "Git", "wingetId": "Git.Git", "check": "command:git" },
       { "name": "Visual Studio Build Tools (C++)", "wingetId": "Microsoft.VisualStudio.2022.BuildTools", "check": "vsbuildtools" },
       { "name": "Rust (rustup)", "wingetId": "Rustlang.Rustup", "check": "command:rustup" }
     ],
     "buildCommands": [
       "cargo build --release -p victoria"
     ],
     "exe": "target\\release\\victoria.exe",
     "launchArgs": "run \"{gameExe}\" --execute",
     "notes": "Victoria (github.com/ponker/Victoria), based on Mandy v2.2.5.",
     "recommended": {}
   }
   ```
4. To skip the intro video as the launcher's option does, end `launchArgs` with ` -- -skipToIIS`: `"launchArgs": "run \"{gameExe}\" --execute -- -skipToIIS"` (everything after `--` goes to the game). Leave it out to keep the intro.
5. When launching the build from `target\release\` instead of the package folder, point `VICKI_DLSS_PATH` and `VICKI_FSR_PATH` at the package's `dlss\` and `fsr\` folders, and `VICKI_SHADER_REPLACE` at its `shader-replace\` folder.

---

## 6. MFG Unlocker and Streamline DLSS Frame Generation

Use this when you want DLSS Frame Generation / Multi-Frame Generation through [MFG Unlocker](https://github.com/dashdogy/MFG-Unlocker) (typically on RTX 30-series cards), or the built-in unlocker on RTX 40/50. An external unlocker hooks NVIDIA Streamline, not victoria's own NGX path. (On RTX 40/50, Streamline is the default path of DLSS frame generation, unlocker or not: [frame-generation.md](frame-generation.md).) The Streamline backend was merged in #133; from v1.1.7 it is picked automatically for the unlocker when the files are there (#492, #438, #473).

Set this in the launcher's Settings → Folders & Advanced variables (or in the shell before `victoria.exe run`), or turn on **Advanced → More generated frames (MFG Unlocker)** in the `F1` menu:

```powershell
$env:VICKI_MFG_UNLOCKER = '1'
```

You do not also have to set `VICKI_FG_BACKEND=streamline`. If that variable is unset, and the Streamline DLLs plus an external unlocker DLL are found, victoria picks the Streamline backend itself and logs `frame generation: Streamline backend picked for MFG Unlocker`. If a file is missing, the log names it and the folders searched, and the backend stays as it is (the NGX path, which the unlocker does not hook). When Streamline is missing, the external unlocker DLL is also not loaded, so NGX does not fail with `0xBAD00001`. Setting `VICKI_FG_BACKEND` yourself, including to `ngx`, always wins over that pick.

On RTX 40 Ada and RTX 50 Blackwell, `VICKI_MFG_UNLOCKER=1` enables victoria's built-in unlocker (`2x`–`6x`) when no external DLL is present; no `winmm.dll` is required then. Turn it on before starting the game: through Streamline, the most frames an RTX 40 generates is fixed when the device is made.

1. **Unlocker DLL (external).** With `VICKI_MFG_UNLOCKER=1`, victoria loads the first of these that exists, before the D3D12 device or Streamline starts. In each folder it looks for `winmm.dll`, then `MFGUnlocker.dll`:
   - `<exe dir>\mfg\` (the package's `mfg\` folder, for example `Victoria\mfg\`)
   - `<exe dir>\..\mfg\` (for example `Victoria\mfg\` when the exe runs from a `bin\` subfolder)
   - `%LOCALAPPDATA%\Victoria\mfg\`
   - `%LOCALAPPDATA%\Victoria\mfg-unlocker\`
   - the same two folders another port keeps under `%LOCALAPPDATA%`
   - then `<exe dir>\winmm.dll` (beside `victoria.exe`)

   Or set `VICKI_MFG_UNLOCKER_DLL` to the full path of that DLL (this alone is enough; `VICKI_MFG_UNLOCKER=1` is then not required). A `winmm.dll` beside `victoria.exe` is also the delay-loaded proxy; if that file is already loaded, it is reused as the unlocker. The package ships MFG Unlocker 1.7.3 in `mfg\MFGUnlocker.dll`.

2. **Streamline DLLs (NVIDIA-signed).** Put all of these in one folder:
   `sl.interposer.dll`, `sl.common.dll`, `sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll`, and `nvngx_dlssg.dll`.

   The folder is `VICKI_STREAMLINE_DIR` if that is set; otherwise the first of `<exe dir>\streamline`, `<exe dir>\dlss`, and `VICKI_DLSS_PATH` that holds `sl.interposer.dll`. The package ships them in `streamline\`. victoria checks the Authenticode signature of `sl.interposer.dll` before loading it (`VICKI_STREAMLINE_VERIFY=0` skips the check). Anything missing: a warning, and victoria's own NGX path generates instead (the unlocker then typically stays on "Waiting for an active DLSS-G wrapper").

   The DLSS Super Resolution model (`nvngx_dlss.dll`) can stay in the `dlss\` folder even if Streamline is in `streamline\`: Streamline is also given that model folder as a plugin search path (#1080, #1250).

   With the `ngx` backend (no Streamline), `nvngx_dlssg.dll` must be in `dlss\` (`VICKI_DLSS_PATH`) as well, beside `nvngx_dlss.dll`. Otherwise NGX loads the driver's own copy (310.2.1) and DLSS frame generation fails with `0xbad00005` (InvalidParameter); the package's `dlss\` holds the newer one (310.9.16).

3. **In game.** In the `F1` menu, set the frame generator to DLSS and turn frame generation on. Then choose the multiplier in the **MFG Unlocker menu** (Backspace by default), not only in `F1`.

On some setups an external unlocker stays at 2x even when a higher multiplier is asked for — for example an RTX 30-series card when the title is not on NVIDIA's list. That cap comes from the unlocker / DLSS-G, not from a victoria switch. On RTX 20/30, an external unlocker's NGX detours can also make victoria's DLSS Super Resolution fail with `0xBAD00004` while Streamline frame generation still works (#818, #1080); a warning is logged.

`VICKI_FG_BACKEND` also accepts `sl` as a synonym of `streamline`.
