<h1 align="center">
  <br>
  <a>
  <img src="assets/victoria-logo.png" alt="Victoria" width="200">
</a>

  <br>
  <b>Victoria</b>
  <br>
</h1>

<h4 align="center">Native GDK titles on Windows x64, from your own copy.</h4>

<p align="center">
  <a href="#status">Status</a> |
  <a href="#playing-it">Playing it</a> |
  <a href="#installing-with-the-victoria-launcher">Installing</a> |
  <a href="#in-the-game">In the game</a> |
  <a href="#without-the-launcher">Without the launcher</a> |
  <a href="#known-problems">Known problems</a> |
  <a href="#how-it-fits-together">How it fits together</a> |
  <a href="#want-to-help">Want to help?</a> |
  <a href="#credits">Credits</a> |
  <a href="#license">License</a> |
  <a href="https://github.com/ponker/Victoria/releases">Releases</a>
</p>

**Victoria** is a Windows x64 compatibility layer and launcher for Xbox Series GDK titles. It loads the
title's own x86-64 code, reimplements the console system software that code calls, and translates the
title's graphics programs for your PC's graphics card on Direct3D 12. You point it at a copy of the title
that you supply. `victoria.exe` is the runtime; the **Victoria launcher** (`Victoria Launcher.exe` in the
release archive) is its glass desktop front end.

Victoria is its own project. It started from the Mandy base and follows **Mandy v2.2.5** today; the Mandy
lineage itself stands on larpcity/larp, XCL and the other projects in [Credits](#credits). Mandy's team
is credited below, and the full list of what comes from where is in [docs/credits.md](docs/credits.md).
Upstream Mandy releases are at [github.com/MandyFR/mandy](https://github.com/MandyFR/mandy/releases).

What Victoria adds on top of that base:

- **Victoria glass launcher** (`Victoria Launcher.exe`): the frosted glass window, the icon rail and all
  of the pages it puts on the runtime.
- **Victoria tuning defaults** for a steady frame rate on older, CPU-bound hardware.
- **In-game menus in Victoria style**: the release palette and wordmark on F1, F4 and the F11 performance
  overlay (Victoria v0.2.0's release performance HUD).
- **F4 debug menu**: a re-skinned **Menyoo DX12** by joeplenty (press **F4**), in place of the built-in
  trainer.
- **VISE 0.9.5** beside `victoria.exe`, with its own tab in the launcher's Mods page, and **ViceHook
  0.28.1** in `mods\`.
- **Experimental native engine** (`native\`, off by default): a second rendering path with its own shader
  and pipeline preparation, including performance ports from **Tequila v1.1.0** and **Vodka Continued
  1.1.5**.
- **VR (experimental, off by default)**: the Classic and Native engines render an OpenXR head-tracked 6DoF
  stereo view with frame-bound depth warp and hand-tracked controller arms and held props. Turn it on
  with the launcher's **DISPLAY MODE** box (Desktop or VR) or `VICKI_VR=1`
  ([details](docs/controls-and-input.md)).
- **Logitech G29 wheel (G29 Vice)**: the bundled wheel mod adds an F3 wheel panel, a real manual gearbox
  with the H-shifter and force feedback, and the launcher routes SDL to its runtime ([details](docs/controls-and-input.md)).
- **Upscaling and frame generation**: DLSS, FSR and DittoSR for upscaling, plus ANR 0.2.1 when Apex
  Compute's standalone ANR package is placed beside `victoria.exe` (not included); DLSS, FSR, MVFG, DittoSR
  or XeFG for frame generation, MFG Unlocker for DLSS frame generation on RTX 20 and 30 cards, and NVIDIA
  Reflex.

This page describes **Victoria v2.2.5**, with **Mandy v2.2.5** as its base: the Victoria launcher and the
runtime it ships with.

> [!IMPORTANT]
> **Victoria ships no game files.** This repository holds no game code or assets, no keys, no title
> executable, and does not explain how to get them. Use your own copy, already readable on disk. Nothing
> here decrypts or bypasses any protection, and nothing connects to Xbox or the title's online services.
> Shaders, pipelines, caches and saves made from your copy stay on your PC: do not share them. Victoria is
> not affiliated with or endorsed by the title's publisher or by Microsoft.

## Status

Victoria follows the Mandy v2.2.5 base. In that base the title is playable in the open world, and a
steady 30 rendered frames a second is still the goal. The base project's published figures are below;
they were measured on 2026-12-13 and are Mandy's, not a Victoria benchmark.

| | |
|---|---|
| First start | preparing shaders with an empty cache takes about 30 minutes on a mid-range card. The base project measured about 22 minutes on an RTX 3090 with an i9-13900K and about 92 minutes on an RTX 4060 with a 6-core Ryzen 5 3600 ([details](docs/pipeline-recipes.md)). Later starts take seconds |
| What works | loading a save into the open world; walking and driving; keyboard and mouse, Xbox and PlayStation pads, each with its own button prompts ([controls](docs/controls-and-input.md)) |
| Goal | a steady 30 rendered frames a second. The base project has not reached it yet |

## Playing it

### Before you start

Use only a copy of the title that you obtained lawfully and that you are authorised to use. Victoria
does not help you obtain the title and does not support unlawfully obtained copies; if you do not own a
lawful copy, stop here.

Do not share repackaged builds that bundle proprietary code, assets, keys or cracks. Such a package is
not Victoria. Share this repository's source instead and let each player use their own copy.

### What you need

- **Your own copy** of the Xbox Series title, **version 1.0.2.1**, readable on disk: the folder that
  holds the title's executable. The launcher looks for it on its first start.
- **Windows 10 or 11, 64-bit.** The launcher installs Microsoft's Direct3D 12 Agility SDK runtime beside
  `victoria.exe` by itself.
- **A graphics card with hardware ray tracing: DirectX Raytracing (DXR) tier 1.1**, shader model 6.6
  and mesh shaders. A card or driver without them stops at start with exit code 78 and names what is
  missing. A DXR 1.0 card (GTX 1660) also starts, without ray tracing and with an estimate of its light;
  few players have tried it ([docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md)).
  Victoria is tuned and tested on **NVIDIA GeForce RTX** cards; other cards may work less well, and the
  launcher warns on them.
- **Video memory** picks the console profile:

  | Video memory | Recommended |
  |---|---|
  | under 7 GB | Series S profile, textures two levels down |
  | 7 to 10 GB | Series S profile |
  | 11 GB and more | Series X profile |

  The launcher takes the profile from this table on its very first start (Series S when video memory
  cannot be read). After that the choice is yours: the console profile box on Home (and the profile
  setting) shows the recommendation and never changes a saved setting by itself.
- **16 GB of RAM or more, and a Windows page file.** The title commits far more memory than most PCs
  have; with the page file turned off it crashes.
- **Disk space** for the shader cache and compiled pipelines that the first start writes: about 5 GB on
  the drive of the shader cache. With less space, the title says how much is missing and starts without
  them, with stutters.

### Installing with the Victoria launcher

Victoria v2.2.5 comes as one package, `Victoria-v2.2.5-win64.zip`, with a `SHA256SUMS.txt` that lists
the SHA-256 of every file. In PowerShell, for example:
`Get-FileHash .\Victoria-v2.2.5-win64.zip -Algorithm SHA256`. The launcher is not signed: if Windows
SmartScreen stops it, choose **More info**, then **Run anyway**.

**Extract the whole archive** into a folder of its own (not into the game's folder): `Victoria
Launcher.exe`, `victoria.exe` and the other files must stay together. Then run **`Victoria Launcher.exe`**.
Your saves and the shader cache live in the launcher's own folders under `AppData`
(`%LOCALAPPDATA%\Victoria`), not in the install folder.

On its first start the launcher:

- **finds the game folder by itself**: it looks for the title's executable in your Documents, Desktop,
  Downloads and Games folders, in the Games, XboxGames and Program Files folders, and a few levels down
  from the root of every drive. If it does not find the folder, choose it yourself.
- **prepares the shaders before the first game**. This step is required: `victoria.exe` translates the
  title's shaders and compiles every pipeline in the list shipped with it (`pipeline-recipes.bin`) before
  the title starts, with a progress bar under PLAY. Expect it to take about 30 minutes on a mid-range
  card (the base measurements are in [Status](#status)). The processor decides most of the time: let it
  finish, it is not stuck. It runs once, and again after a graphics driver update (compiled pipelines
  are kept per driver) or a Victoria update that changes the shaders; later starts take seconds.
  Pipelines the shipped list does not hold and the title meets in play are made at the next start. See
  [docs/pipeline-recipes.md](docs/pipeline-recipes.md).
- and then **starts the title**. Saves, settings and caches are kept from one version to the next.
  Victoria has no self-updater: to install a newer package, extract it into the same folder beside the
  existing `Victoria Launcher.exe` and `victoria.exe`; your files live under `AppData`, not there.

### The launcher

The Victoria launcher is a glass window (frosted, refracting, with a rim light) with an icon rail down
the left: **Home**, **Launcher settings**, **Game settings**, **Mods**, **Tools**, **Saves**, **Controls**,
and the round **About** button at the bottom left. There is no title bar: hold an empty part of the
window to move it, drag an edge or corner to resize it, and the top-right corner holds minimise,
borderless full screen and close.

- **Home.** **PLAY** (or **STOP** while the title runs) and **SAFE MODE**, with six glass boxes on the
  right: **CONSOLE PROFILE** (Series S or Series X), **UPSCALER & FG**, **PIPELINE PRELOAD** (shader
  preparation and its progress), **TRAINER & MODS**, **DISPLAY MODE** (Desktop or VR) and the **ENGINE**
  switch (**CLASSIC** or **NATIVE (experimental, off by default)**).
- **Launcher settings.** The launcher's own options: the folders (game, `victoria.exe`, data, cache, Lua
  mods), extra `VICKI_*` variables, the glass look (frost, refraction, specular), and *About Victoria*.
- **Game settings.** The title's options: console profile and engine, startup and pipelines, upscaling
  (DLSS, FSR, DittoSR; XeSS, and ANR 0.2.1 when its package is installed), frame generation (off or 2x to 6x, made by DLSS, FSR, MVFG, DittoSR or XeFG;
  MFG Unlocker for DLSS frame generation on RTX 20 and 30 cards; NVIDIA Reflex), **DLSS 5 (Neural
  Rendering)** on RTX 50 cards (off by default), graphics, display and ray tracing options, and the
  language (English, French, Spanish, Portuguese, German, Russian).
- **Mods.** Native DLL and ASI mods (including Menyoo DX12 and ViceHook), VISE plugins and scripts, and
  Lua mods: install, enable, disable and remove each.
- **Tools.** The Menyoo DX12 folders, the DRED diagnostics run and the logs folder.
- **Saves.** The save files Victoria keeps, with their size and kind.
- **Controls.** Keyboard, mouse and pad bindings (`controls.ini`).
- **About.** What Victoria is, its lineage, versions and credits.

Every third-party file the launcher downloads (DLSS, FidelityFX, XeSS, Streamline, the Agility SDK,
SDL3 and so on) comes from its publisher's own release and is checked against a SHA-256 pinned in the
launcher before it is kept.

ANR 0.2.1 is not bundled and the launcher does not download it: get it from
[apex-compute/ANR](https://github.com/apex-compute/ANR/releases/tag/v0.2.1), put `_nvngx.dll` and the `anr\`
folder beside `victoria.exe`, then pick **ANR** in F1's upscaler row (or the launcher's upscaler setting)
and restart. In `anr\anr.ini`, set `overlay = 0` and `record = 0` so ANR's status HUD and capture keys do
not take Victoria's F11 and F7 keys.

### In the game

- **F1** opens the settings menu over the title. On a pad: View + Menu, or LB + RB + View; on a
  PlayStation pad: Create + Options, or L1 + R1 + Create (Create is Share on a DualShock 4). The
  *Colours* tab has ready-made styles for the picture; **C** held there (LT on a pad) shows the picture
  without them. The *Keys* tab lists every key and lets you change it. View is kept from the title for
  0.1 s so Menu (or LB + RB) can join it: View first, then Menu within 0.1 s, opens F1 without the map
  behind it. Without that, View reaches the title 0.1 s late and stays held as long as it is down; a
  short press is handed back after about 0.15 s. On a PlayStation pad the same applies to Create and the
  touchpad click (also View). Menu first, then View: the title gets Menu at once and may open its pause
  menu behind F1.
- **F11**: under the title's own bars, the frame rate, then the panel (frame times, memory, processor
  and pipelines; Victoria v0.2.0's release performance HUD), then nothing. The next start remembers
  what you left it at. The key can be changed in F1 → *Keys* → *Function keys*; the G29 mod keeps F3.
- **F3** (with the G29 Vice wheel mod): open or close the G29 wheel panel
  ([docs/controls-and-input.md](docs/controls-and-input.md)).
- **VR** (experimental, off by default): choose **VR** in the launcher's **DISPLAY MODE** box, or set
  `VICKI_VR=1`. Needs an OpenXR runtime and a headset; details and limits are in
  [docs/controls-and-input.md](docs/controls-and-input.md).
- **F4** (or on a pad: hold LB + RB, then hold Menu about 0.4 s; on a PlayStation pad: L1 + R1, then
  Options): the debug menu, a re-skinned Menyoo DX12 by joeplenty, single player only
  ([docs/mod-menu.md](docs/mod-menu.md)). A short press of Menu stays the title's pause. F4 is off by
  default: turn on *Trainer menu (F4)* in F1 (*Display*) or in the launcher.
- A mod that uses F4, or F7 (the first-person view), can keep it: F1 → *Keys* → *Function keys* moves
  Victoria's keys to F2 to F12, or to none.
- **Alt+Enter**: borderless window on or off.

None of these pad combinations uses RB with the d-pad: players reported that the title switches the
character with it.

The title first shows its idle screen, which can look like a plain grey screen: press **Enter**
(keyboard) or **Start** / **A** (pad) to go on. Keyboard, mouse and pads:
[docs/controls-and-input.md](docs/controls-and-input.md).

When something goes wrong: [docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md)
(exit codes and what to do), [docs/faq.md](docs/faq.md), and the logs folder on the Tools page for a bug
report. Check any zip before sharing it: it must not hold game files.

### Coming from an earlier launcher

Version 2 has a new launcher. **Install it once**, as above: the earlier launcher does not update to
version 2 and is no longer updated. Then:

- your story saves: the new launcher looks for them the first time it opens and lists what it finds
  with its folder (or pick the earlier install's folder). They are copied over, with your current ones
  kept apart first;
- expect the shader preparation on the first start of version 2, as on any new install;
- remove the earlier launcher from Windows' installed apps when you no longer need it.

### Without the launcher

`victoria.exe` runs without the launcher. Without it you choose the folders yourself, nothing updates
itself, and the NVIDIA, AMD and Intel files the launcher downloads (DLSS, FidelityFX, XeSS and so on)
are not there unless you put them in place yourself ([docs/environment-variables.md](docs/environment-variables.md)
names the folders, for example `VICKI_DLSS_PATH`).

#### Already built: the release archive

1. Get **`Victoria-v2.2.5-win64.zip`** and extract it into a folder of its own. It holds `Victoria
   Launcher.exe` (not needed without the launcher), `victoria.exe`, the runtime packages (DLSS,
   Streamline, MFG Unlocker, FSR, DLSS neural-rendering compatibility, SDL3), `shader-replace\`,
   `pipeline-recipes.bin` (the shipped pipeline list) and the Agility SDK DLLs
   (`d3d12\D3D12Core.dll`, `d3d12\d3d12SDKLayers.dll`), which must stay beside `victoria.exe`.
2. Prepare the shaders, once (this is the step the launcher runs before the first game; see above for
   its length). Point it at the title's own executable in your game folder:

   ```powershell
   .\victoria.exe first-start "D:\path\to\your\game\game.exe"
   ```

   It translates the title's shaders and compiles every pipeline of `pipeline-recipes.bin`. If you skip
   it, `run` does it by itself before the title whenever it is due.
3. Start the title:

   ```powershell
   .\victoria.exe run "D:\path\to\your\game\game.exe" --execute --console series-x
   ```

   `--console series-s` picks the lighter profile; `--` ends `victoria.exe`'s options and passes what
   follows to the title, for example `-- -skipToIIS` to skip the intro movies as the launcher's option
   does. Caches and saves go to `%LOCALAPPDATA%\Victoria\cache` and `%LOCALAPPDATA%\Victoria\data`
   unless `VICKI_CACHE_DIR` and `VICKI_DATA_DIR` say otherwise; `victoria.exe config` shows the folders
   in use. Every subcommand and switch: [docs/environment-variables.md](docs/environment-variables.md).

#### From source

Take the **Source code** archive (zip or tar.gz) attached to each release, or clone the repository.
Those archives hold the repository's files only; the repository has no Git submodules, so nothing else
needs fetching. With the toolchain of [`rust-toolchain.toml`](rust-toolchain.toml) (rustup installs it
by itself) and Visual Studio 2022 Build Tools with *Desktop development with C++*, from the repository
root:

```powershell
git clone <address of this repository> victoria
cd victoria
cargo build --release --locked -p victoria          # target\release\victoria.exe
```

The build also compiles the replacement shaders of [`shaders/replace`](shaders/replace) into
`target\shader-replace` (which `target\release\victoria.exe` reads, as a release reads the
`shader-replace` beside it; `VICKI_SHADER_REPLACE=0` reads none), and the first start finds
`pipeline-recipes.bin` at the root of the source tree it was built from. Then run `first-start` and
`run` as above with `target\release\victoria.exe`. `cargo build --profile diag -p victoria --features
diagnostics` builds the diagnostics variant (debug-level logs, frame capture).

The launcher is the Rust app in [`launcher/victoria-glass`](launcher/victoria-glass) (with the local
`rust-glass` UI crate in `launcher/rust-glass`), built with Cargo:

```powershell
cd launcher\victoria-glass
cargo build --locked --release                     # copy target\release\victoria-glass.exe beside victoria.exe as Victoria Launcher.exe
```

`launcher\build-exe.cmd` does that build and copy in one step. The folders and the first start are
described in [docs/setup-and-quickstart.md](docs/setup-and-quickstart.md), how the pieces fit together
in [docs/architecture.md](docs/architecture.md), and the index of the documentation is
[docs/README.md](docs/README.md).

## Known problems

- **The frame rate** is below the goal of a steady 30 frames a second ([Status](#status)).
- **The first start is long**, and it comes back after a graphics driver update or a Victoria update
  that changes the shaders. A pipeline the shipped list does not hold is made in play the first time it
  is met, which can stutter once; it is made before the title at the next start
  ([troubleshooting](docs/troubleshooting-and-crashes.md), [pipeline list](docs/pipeline-recipes.md)).
- **NVIDIA cards are reset (`0x887A0005`) when the driver's shader heap for `victoria.exe` is left at
  its default** 512 MiB: raise it with `victoria.exe nv-profile --mb 2048` (or `1024` on 8 GB cards)
  from an Administrator prompt ([troubleshooting](docs/troubleshooting-and-crashes.md)).
- **Cards under 10 GB**: green or red fringes along water edges, or coloured blocks in Focus on the
  Series S profile, can come from memory shared between the title's render targets there;
  `VICKI_ALIAS_SHARE=0` turns that sharing off, at the cost of video memory
  ([troubleshooting](docs/troubleshooting-and-crashes.md)).
- **DLSS 5 (Neural Rendering)** has not been tested with frame generation. On the Mandy base, turning
  it on in the middle of a game froze the picture once, for 0.15 to 1.9 s on an RTX 5090; Victoria
  carries the same code.
- **Cards other than NVIDIA GeForce RTX** are not what Victoria is tuned and tested on; the launcher
  warns on them.

## How it fits together

| Piece | What it does | Where |
|---|---|---|
| Victoria launcher | configures and starts the title: Home, Launcher settings, Game settings, Mods, Tools, Saves, Controls and About pages (`Victoria Launcher.exe`) | [`launcher/victoria-glass/`](launcher/victoria-glass/) |
| `victoria.exe` | the command-line front end: `first-start`, `run`, `warm`, `config`, `nv-profile`, `zip-logs` and the others | [`apps/victoria`](apps/victoria) |
| Loader | maps the title's executable, runs its code natively and emulates the console processor's instructions a PC may lack | [`crates/victoria-loader`](crates/victoria-loader) |
| Shader translator | turns the title's Xbox Series shader containers into DXIL for the PC's graphics card | [`crates/victoria-shader`](crates/victoria-shader) |
| Direct3D 12 renderer | the console's graphics objects, command lists and GPU memory on Direct3D 12; pipelines and their cache, upscalers and frame generation, the overlays | [`crates/victoria-gpu`](crates/victoria-gpu) |
| System layer | the console's system software reimplemented, the F1 settings menu and its files | [`crates/victoria-hle`](crates/victoria-hle) |

[docs/architecture.md](docs/architecture.md) describes each piece and how they talk to each other.

## Want to help?

The frame rate is the main open problem: a steady 30 frames a second is the goal
([Status](#status)), then the [known problems](#known-problems).

Read [CONTRIBUTING.md](CONTRIBUTING.md) first (the rules, the claim before a pull request, the tests to
run), and [AGENTS.md](AGENTS.md) before letting a coding agent work on the repository. Never attach
game files, extracted assets, generated shaders, or logs and screenshots that quote them to issues or
pull requests.

## Credits

### Based on Mandy

Victoria's base is **Mandy 2**, made by a small team on their own PCs and in their own time:

- **OreoFR**: maintainer, the releases, the launcher and the Direct3D 12 work.
- **MoonEyes**: maintainer, the translator and the runtime, and the reviews that keep both honest.
- **Enlighted** (underlight3d): tests and measurements on RTX 3090 and RTX 5070 Ti, first starts and pipeline lists.
- **Tweek**: reviews, the release checks, tests on RTX 5090 and launcher work.
- **TheGeogeo**: Direct3D 12 performance work.
- **Vayko**: reviews.

Thank you to the Mandy team, to the players who tested it and sent reports, and to everyone who
contributed to Mandy 1 and the upstream projects below.

### Victoria

Victoria is maintained by **ponker** ([github.com/ponker/Victoria](https://github.com/ponker/Victoria)).
Its glass launcher and reskin, tuning defaults, native-engine ports and release packages are its own
work; the Mandy team's credit above is for the base.

### Upstream projects

- **[larpcity/larp](https://github.com/larpcity/larp)** (GPL-3.0-or-later), by gamingwithhomie and contributors: the base of the Mandy layer, used with its maintainer's written agreement.
- **[XCL](https://github.com/xcl-dev/xcl)** (GPL-2.0-only), by ivall and the XCL team: the console CPU's instruction decoder and emulation, and its Direct3D 12 work.
- **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (GPL-3.0-or-later), many fixes and improvements.
- **[NativeDB from ScriptHook VI](https://github.com/modpapi/scripthook-vi)** (CC BY 4.0), by modpapi: names and natives of the F4 menu.
- [ViceHook](https://github.com/0x000NULL/vicehook) (MIT), by Ethan Aldrich: places, free flight and super jump of the F4 menu.
- **[MrEikka/jaxe](https://github.com/MrEikka/jaxe)** (GPL-3.0), by MrEikka: Intel XeSS frame generation.
- [VIctory](https://github.com/Marvisak/VIctory) by Marvisak and contributors, and its forks.
- [Darner](https://git.gtahub.st/TrustNo1/Darner) by TrustNo1 (GPL-3.0-or-later).
- **[Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued)** (GPL-3.0-or-later), by ClemEsBot1 and contributors.
- [Tequila](https://github.com/recompdev/tequila) by recompdev, [larp-more-better](https://github.com/larp-more-better/larp-more-better), [Coroq](https://git.gtahub.st/InternalEXE/coroq), [Ravana](https://github.com/iamsandakelum/ravana), [yotikz](https://github.com/Kosko4578/yotikz), PengVIn, WingVIn, KittenSX and Hustler (GPL-3.0-or-later): fixes, and the native-engine performance work ported into Victoria.
- [Menyoo DX12](https://github.com/joeplenty/menyoo-dx12) (MIT), by joeplenty: the base of the debug menu.
- [Mesa](https://gitlab.freedesktop.org/mesa/mesa) (MIT) and AMD's [D3D12 Memory Allocator](https://github.com/GPUOpen-LibrariesAndSDKs/D3D12MemoryAllocator) (MIT).
- The files the launcher downloads (Agility SDK, DLSS, Streamline, FidelityFX, XeSS, SDL3…) come from their publishers' own releases, under their own licences.

The third-party notices inside the files are kept. What each project contributed, file by file:
[docs/credits.md](docs/credits.md).

All product names, logos and trademarks are the property of their respective owners. Victoria is not
affiliated with or endorsed by them.

## License

GPL-3.0-or-later, as the base it comes from: see [LICENSE](LICENSE).
