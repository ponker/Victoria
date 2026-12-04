<p align="center">
  <img src="https://github.com/ponker/Victoria/raw/assets/victoria-logo.png" alt="Victoria" width="360">
</p>

## victoria-base 

Victoria's next base. Runs the Xbox Series version of the game
on a Windows PC from your own copy, with cleaner rendering, fewer dropped draws and
less CPU time per frame than Victoria's earlier branch.

No game files are in this repository and never will be. Bring your own copy of the
title you own.

## Why a new base

Measured on the same PCs, same settings (Series X profile, 2560×1440, frame generation off):

| | Victoria `perf/2080ti` | **victoria-base** |
|---|---|---|
| **RTX 2080 Ti / Ryzen 7 5800XT / 32 GB DDR4** — median fps | 8.5–10.3 | **14.6** |
| CPU time preparing each frame | 46–82 ms | **31.6 ms** |
| Draws dropped per frame (missing surfaces, light, shadows) | 140–280 | **about 1** |
| **RTX 4080 SUPER / i9-14900K / 64 GB DDR5-6000** — median fps | 29.9 | 28.3 |
| Draws dropped per frame | about 280 | **0.1** |

On the faster PC both run near 30 fps, and victoria-base looks and feels better: it
draws everything and paces its frames evenly. On the 2080 Ti it is faster as well.
New places can pause once the first time their pipelines are built; they are recorded
and built ahead of later starts (see below).

## Getting started

Ready-made release downloads are paused; this repository holds the source only.

1. Clone it with its submodule, `git clone --recursive https://github.com/ponker/Victoria`, and
   install Rust and Visual Studio 2022 Build Tools.
2. Run **`Play-Victoria.cmd`**. The first time it asks for your game folder (kept in
   `game-folder.txt`), fetches NVIDIA's and AMD's runtime files it needs, and builds the
   layer (a few minutes).
3. The first start translates every shader and builds the pipelines (a few minutes);
   later starts take seconds. Press **F1** in the game for settings.

Requirements: Windows 10/11 x64 and a card with shader model 6.6 and mesh shaders
(NVIDIA RTX 20 or newer). Building from source needs Rust and Visual Studio 2022 Build
Tools; every switch is documented in [README-mandy.md](README-mandy.md).

## What's in the box

| File | What it does |
|---|---|
| `Victoria Launcher.exe` | The **Victoria Launcher** (Rust, `launcher\victoria-native`): a window with PLAY, every setting, controls, mods, saves, tools and updates. Built by `launcher\build-exe.cmd` (Rust, once; `Launcher.bat` builds it the first time); keep it in the Victoria folder. The old Tkinter window starts only with `LEONIDA_TK_LAUNCHER=1`. |
| `Play-Victoria.cmd` | Starts the game: prepares shaders and the pipelines earlier runs used, Xbox button prompts, log on. Afterwards it saves any graphics-driver errors Windows recorded (`gpu-events-*.txt`) and CPU, RAM and video-memory use (`resources-*.csv`) beside the logs in `%LOCALAPPDATA%\Leonida\logs`. |
| `PRECOMPILE.cmd` | Builds **every** pipeline the game has ever created, without starting it. Long the first time (an hour or more); fewer pauses in new places afterwards. |
| `Enable-OptiScaler.cmd` / `Disable-OptiScaler.cmd` | Turns optional XeSS frame generation on or off (see below). |
| `GPU-Timeout.cmd` | Run as administrator: raises Windows' GPU timeout from 2 to 10 s (restart needed), or restores it. For "device removed" crashes. |
| `trainer\` | The **Victoria Debug Menu**, the in-game trainer by Travers on UnknownCheats, included with his permission. Loaded 12 s after the start; the built-in F4 menu turns off. Remove `GTA6.dll` to use F4 instead. |

## Recommended settings

New installs start on these (change them with **F1**):

- **Series S profile** with the **game's own upscaler**, render scale 0.6. On an RTX 2080 Ti
  with XeSS frame generation: about 31 fps on screen, under 1 % of frames over 100 ms
  (Series X: 20–25 fps on screen).
- **Frame generation 2x**: native DLSS frame generation on RTX 40/50 cards. On
  **RTX 20/30**, `Play-Victoria.cmd` turns on OptiScaler by itself (fetched from its own
  GitHub release): it turns the request into Intel XeSS frame generation. Keep FSR 3 frame
  generation off while OptiScaler is on; `Disable-OptiScaler.cmd` turns it off.
- Tuned for RTX 20-series cards: two cheaper shader forms (`LEONIDA_SHADER_OPT`,
  `LEONIDA_LEGACY_PLAIN`). Don't set `LEONIDA_WINDOW_KB=64`: here it caused 1–6 s freezes.

## Known issues

- **DLSS or stretch as the upscaler shows a black world** (only the HUD). Keep the
  game's own upscaler for now; frame generation works with it.
- **"Device removed" / GPU timeout crashes** after a few minutes on some PCs. Running
  `GPU-Timeout.cmd` helps when a heavy moment just runs long. If it keeps happening,
  please share the newest `play-*.log` and `gpu-events-*.txt`.
- **FSR 3 frame generation** can show black patches on skin. XeSS frame generation
  through OptiScaler does not.
- High RAM use: about 24–28 GB on a 32 GB PC during play. Close other heavy programs.

## What Victoria adds on top of mandy

- A bad GPU command no longer closes the game: if the driver refuses a command list
  (`0x80070057`), that frame's work is dropped and the game keeps running.
- One-click start, game-folder prompt, Xbox prompts, settings defaults, the trainer
  hook, OptiScaler setup, driver-event and resource logging, the 4K UI layout patch on
  Series X, and RTX 20-series tuning.

## Test PCs

- **Main:** RTX 2080 Ti 11 GB · Ryzen 7 5800XT · 32 GB DDR4 · Windows 11 23H2
- **Second:** RTX 4080 SUPER 16 GB · Core i9-14900K · 64 GB DDR5-6000

## Credits

Built on [ProjectLeonida/mandy](https://github.com/ProjectLeonida/mandy) and its
contributors, which grew out of [VIctory](https://github.com/Marvisak/VIctory) and its
forks, including [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA),
[Broadside-RT](https://github.com/Kemerd/Broadside-RT) and
[Foxhound](https://github.com/readmet3xt-lab/foxhound). Their full guide is kept as
[README-mandy.md](README-mandy.md). Licensed GPL-3.0-or-later, as they are
([LICENSE](LICENSE)).

Settings tuned for RTX 20-series cards after
[VIctory-Turing](https://github.com/AirKyzzZ/VIctory-Turing) by AirKyzzZ (GPL-3.0).
Optional frame generation through [OptiScaler](https://github.com/optiscaler/OptiScaler)
(GPL-3.0), not Victoria's work: see `optiscaler\README.txt`.
The Victoria Debug Menu (`trainer\GTA6.dll`) is the in-game trainer made by **Travers on
UnknownCheats**; all credit for it is his, and it is included with his permission
(`trainer\README.txt`).
