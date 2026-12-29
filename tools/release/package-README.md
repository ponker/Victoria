# Victoria v{{VERSION}} — Windows x64

Victoria is a stability and performance based fork of a fork of a fork, made to get native GDK titles running on
Windows on older, CPU-bound hardware. It runs the Xbox Series build of a title natively on Windows, on Direct3D 12,
from a copy you supply.
The console's processor is x86-64 like a PC's, so the game's own code is loaded and run as it is; the console's
system software is reimplemented, and its graphics programs are translated for your graphics card.
`victoria.exe` is that compatibility layer; the **Victoria launcher** (`Victoria Launcher.exe`) configures and
starts it.

This package is **Victoria v{{VERSION}}**, based on **Mandy v{{BASE_VERSION}}**: the Victoria fork changes on top of
Mandy — Victoria's tuning defaults, the Victoria glass launcher, the Menyoo DX12 reskin as the default F4 menu,
the release palette on the in-game menus, VISE 0.9.5 and the experimental native engine.

> **This package contains no game files, code or assets**, no keys and no executable of the game, and it does not
> explain how to get them. You need your own copy (version 1.0.2.1), with its files already readable on disk.
> Nothing here decrypts or works around any protection. Everything Victoria creates from the game (translated
> shaders, compiled pipelines, caches and your saves) comes from your copy and stays on your PC: never share
> those files. Victoria is not affiliated with or endorsed by the game's publisher or by Microsoft.

## Before you start

- **Your own copy** of the Xbox Series package, **version 1.0.2.1**: the folder that holds the title's executable.
- **Windows 10 or Windows 11, 64-bit**, a CPU with AVX2, and **16 GB of RAM or more** with a Windows page file.
- **A Direct3D 12 graphics card with DXR 1.1, shader model 6.6 and mesh shaders.** Victoria is tuned and tested on
  NVIDIA GeForce RTX cards; other cards may work less well.
- **About 5 GB of free disk space** for the shader cache and compiled pipelines that the first start writes.

## Install

1. **Extract the whole archive** into a folder of its own (not into the game's folder): `Victoria Launcher.exe`,
   `victoria.exe` and the other files must stay together. `SHA256SUMS.txt` lists the SHA-256 of every file.
2. Run **`Victoria Launcher.exe`**. It is not signed: if Windows SmartScreen stops it, choose **More info**, then
   **Run anyway**.
3. On its first start the launcher finds the game folder (or asks for the folder that holds the title's
   executable).
4. The first start prepares the shaders and compiles the shipped pipeline list (`pipeline-recipes.bin`) before the
   game opens, with a progress bar under PLAY. This can take about 30 minutes on a mid-range card; let it finish.
   It is done once, and again after a graphics driver update or a Victoria update that changes the shaders.

Saves, settings and caches live in `%LOCALAPPDATA%\Victoria`, not in the install folder. There is no self-updater:
a newer Victoria package is installed by extracting it into the same folder.

## The launcher

The Victoria launcher is a glass window with an icon rail down the left: **Home**, **Launcher settings**, **Game
settings**, **Mods**, **Tools**, **Saves**, **Controls**, and the round **About** button at the bottom left.

- **Home**: PLAY (or STOP while the game runs) and SAFE MODE; the **CONSOLE PROFILE** (Series S or Series X),
  **UPSCALER & FG**, **PIPELINE PRELOAD** (the shader preparation and its progress), **TRAINER & MODS**, **DLC
  ENTITLEMENTS** and **ENGINE** (CLASSIC or NATIVE, experimental) boxes.
- **Launcher settings**: the launcher's folders, extra `VICKI_*` variables, the glass look and *About Victoria*.
- **Game settings**: console profile and engine, startup and pipelines, upscaling (DLSS, FSR, DittoSR), frame
  generation (2x to 6x, DLSS, FSR, MVFG, DittoSR, XeFG, MFG Unlocker for RTX 20/30, Reflex), DLSS 5 Neural
  Rendering (RTX 50 only, off by default), graphics, display and ray tracing options, language (English, French,
  Spanish, Portuguese, German, Russian).
- **Mods**: native DLL/ASI mods (including Menyoo DX12 and ViceHook), VISE plugins and scripts, Lua mods.
- **Tools**: Menyoo DX12 folders, the DRED diagnostics run, the logs folder.
- **Saves** and **Controls**: the save files, and keyboard, mouse and pad bindings.

The runtime packages are already beside `victoria.exe`: `dlss\`, `streamline\`, `mfg\`, `fsr\`,
`dlss-nr-compat\`, `d3d12\` and `SDL3.dll`.

## In the game

- **F1** (or View + Menu on an Xbox pad): the settings menu over the game.
- **F3**: frame rate and the performance panel.
- **F4** (or LB + RB, then Menu held): the debug menu, a re-skinned Menyoo by joeplenty (single player only; Menyoo
  DX12). Off by default: turn on *Trainer menu (F4)* in F1 (*Display*) or on the launcher's Mods page.
- **Alt+Enter**: borderless window on or off.

Full lists: `docs\controls-and-input.md` and `docs\mod-menu.md`.

## Native engine (experimental, off by default)

`native\` holds a second engine that takes the place of the game's own drawing functions
(`victoria-native.exe`, `victoria_native.dll`, `make-pack.exe`, `D3D12\D3D12Core.dll`). Turn it on with the
**ENGINE** row on PLAY, or set `VICKI_NATIVE=1`. It is off until you turn it on; when something is missing,
`victoria.exe` says why and the usual engine starts. Its first start compiles the game's shaders for your card.
Details and limits: `docs\native-engine.md`.

## Without the launcher

`victoria.exe` runs without the launcher: choose the folders yourself and set the environment variables you need
(`docs\environment-variables.md`). First start once, then play:

```powershell
.\victoria.exe first-start "D:\path\to\your\game\game.exe"
.\victoria.exe run "D:\path\to\your\game\game.exe" --execute --console series-x
```

## Documentation

- `docs\setup-and-quickstart.md` — folders and the first start
- `docs\recommended-settings.md` — what to set for your PC
- `docs\frame-generation.md` — frame generation, MFG Unlocker and OptiScaler
- `docs\controls-and-input.md` — keyboard, mouse, pads, `controls.ini`
- `docs\mod-menu.md` — the trainer menu
- `docs\lua-modding.md` — Lua mods
- `docs\native-engine.md` — the experimental native engine
- `docs\troubleshooting-and-crashes.md` — exit codes and what to do
- `docs\faq.md` — common questions
- `docs\environment-variables.md` — every switch and variable
- `docs\credits.md` — who made what
- `docs\releases.md` — what each release holds

## Credits and licence

Based on **Mandy v{{BASE_VERSION}}** by the Mandy team (https://github.com/MandyFR/mandy, https://git.getmandy.ch/Mandy/Mandy),
with Victoria fork changes on top of Mandy v2.2.0. Victoria is based on the projects listed in `docs\credits.md`:
larpcity/larp, XCL, vodka, ViceHook, Menyoo DX12, VISE, jaxe, VIctory and others.

Victoria is distributed under **GPL-3.0-or-later**; see `LICENSE`. The full source of this release is at
[{{GITHUB_URL}}]({{GITHUB_URL}}) (tag `{{TAG}}`, commit `{{COMMIT}}`) and its mirror
[{{GTAHUB_URL}}]({{GTAHUB_URL}}); the launcher source is also in `launcher\victoria-glass\` and
`launcher\rust-glass\`. Bundled third-party components keep their own licences; see `THIRD-PARTY-NOTICES.txt`
and `licenses\`.

