<p align="center">
  <img src="https://github.com/ponker/Victoria/raw/assets/victoria-logo.png" alt="Victoria" width="360">
</p>

<p align="center">
  <b>victoria-base</b>: Victoria's next base. Runs the Xbox Series version of the game
on a Windows PC from your own copy, with cleaner rendering, fewer dropped draws and
less CPU time per frame than Victoria's earlier branch.
</p>

<p align="center">
No game files are in this repository and never will be. Bring your own copy of the
title you own.
</p>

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

## What Victoria adds here

- **A bad GPU command no longer closes the game.** If the driver refuses a command
  list (`0x80070057`), that frame's work is dropped and the game keeps running; it
  still stops if the GPU itself is lost or the same fault repeats 1,000 times.
- **`Play-Victoria.cmd`**: one click. Before the game starts, every shader is
  translated and every pipeline the game has ever created is built (`-WarmAll`), not
  only those earlier runs drew with; pipelines already built are skipped, so after the
  first time the start is quick. Xbox button prompts, frame generation off, log on.
- **`PRECOMPILE.cmd`**: the same precompile without starting the game
  (`-PrecompileOnly`). Run it after an update or a long session, while you do
  something else.

Both files point at `D:\XBXD\GTA6`; change that path to your own game folder.

## Getting started

Requirements, setup and every switch are in [README-mandy.md](README-mandy.md). In
short: Windows 10/11 x64, an SM 6.6 + mesh-shader card, Rust and Visual Studio 2022
Build Tools (it builds itself on your PC), then `d3d12\Get-NVIDIA-DLSS.cmd` once for
DLSS, then `Play-Victoria.cmd`.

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
