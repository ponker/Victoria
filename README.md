<h1 align="center">
  <br>
  <a>
  <img src="assets/victoria-logo.png" alt="Victoria" width="200">
</a>

  <br>
  <b>Victoria</b>
  <br>
</h1>

<h4 align="center">Grand Theft Auto VI (Xbox Series) running on Windows, from your own copy.
</h4>

> **Victoria Mandy Bench fork:** based on Mandy v2.2.4 with Victoria’s tuning defaults, Victoria’s glass
> launcher ported to replace the broken source launcher, Victoria’s Menyoo DX12 reskin as the default F4
> menu, Victoria’s release palette and wordmark on Mandy’s in-game F1/F3/F4 menus, and VISE 0.9.5 beside
> `victoria.exe` with its own tab in the launcher’s Mods page. VISE plugins and scripts go in `plugins\` and
> `scripts\`; ViceHook 0.28.1 is in `mods\`, and `shader-replace\` from the bench build sits beside `victoria.exe`. See
> [BENCH.md](BENCH.md) for the changes, build steps and how to override the defaults.

<p align="center">
  <a href="#where-it-stands">Status</a> |
  <a href="#playing-it">Playing it</a> |
  <a href="#installing-with-the-victoria-launcher">Installing</a> |
  <a href="#in-the-game">In the game</a> |
  <a href="#without-the-launcher">Without the launcher</a> |
  <a href="#known-problems">Known problems</a> |
  <a href="#how-it-fits-together">How it fits together</a> |
  <a href="#want-to-help">Want to help?</a> |
  <a href="#credits">Credits</a> |
  <a href="#license">License</a> |
  <a href="https://discord.gg/GrandTheftPC">Discord</a>
</p>

> [!IMPORTANT]
> **Want to contribute? Only at [git.getmandy.ch/Mandy/Mandy](https://git.getmandy.ch/Mandy/Mandy).** Pull requests are
> taken there and nowhere else: the repositories on GitHub and git.gtahub.st are copies. You can sign in there with your
> GitHub account.

**Victoria** runs the Xbox Series build of Grand Theft Auto VI natively on Windows, on Direct3D 12, from a copy the
player supplies. The console's processor is x86-64 like a PC's, so the game's own code is loaded and run as it is;
the console's system software is reimplemented, and its graphics programs are translated for the PC's graphics card.
`victoria.exe` is that compatibility layer; the **Victoria launcher** (`Victoria Launcher.exe` in the release archive) configures and starts it.

This page describes **Victoria v2.2.4**, based on **Mandy 2.2.4**: the Victoria launcher and the runtime it ships with.

> [!IMPORTANT]
> **This repository contains no game files, code or assets**, no keys and no executable of the game, and it does not
> explain how to get them. You need your own copy, with its files already readable on disk. Nothing here decrypts or
> works around any protection, and nothing connects to Xbox or Rockstar services. Everything Victoria creates from the
> game (translated shaders, compiled pipelines, caches and your saves) comes from your copy and stays on your PC:
> never share those files. Victoria is not affiliated with or endorsed by the game's publisher or by Microsoft.

Discord: https://discord.gg/GrandTheftPC

## Where it stands

**Playable in the open world, below the goal of a steady 30 frames a second.** Version 2.0.0, as the project's
testers found it on 2026-12-13.

| | |
|---|---|
| First start | the shader preparation with an empty cache can take about 30 minutes on a mid-range card. Measured on 2026-12-13: about 22 minutes on an RTX 3090 with an i9-13900K, about 92 minutes on an RTX 4060 with a 6-core Ryzen 5 3600 ([details](docs/pipeline-recipes.md)). Later starts take seconds |
| What works | loading a save into the open world; walking and driving; keyboard and mouse, Xbox and PlayStation pads, each with its own button prompts ([controls](docs/controls-and-input.md)) |
| Players' reports | RTX 4060 Laptop: about 20 to 29 frames a second (a player's first report of 2.0.2, 2026-12-14; settings not stated) |
| Goal | a steady 30 rendered frames a second. **Not reached yet**: the frame rate is what most of the work goes into |

## Playing it

### Before you start

By following these steps you agree to use only a copy of the game that you obtained lawfully, and you confirm that
you own or are otherwise authorised to use the copy you point Victoria at. The project does not help you obtain it and
does not support unlawfully obtained copies. If that is not the case, do not continue.

Do not ask for, link to or distribute repackaged builds that bundle proprietary code, assets, keys or cracks: such a
package is not this project, and problems it causes are out of scope. If you share a build, share this repository's
source and let each player supply their own copy.

### What you need

- **Your own copy** of the Xbox Series package, **version 1.0.2.1**, with its files readable on disk: the folder that
  holds `game_scarlett_master.exe`. The launcher can check every file of it against the package's sizes and SHA-256
  (PC Setup, *Game files*).
- **Windows 10 or 11, 64-bit.** The launcher installs Microsoft's Direct3D 12 Agility SDK runtime beside
  `victoria.exe` by itself.
- **A graphics card with hardware ray tracing: DirectX Raytracing (DXR) tier 1.1**, shader model 6.6 and mesh
  shaders. A card or a driver without them stops at start with exit code 78 and a line that says which one is
  missing. A DXR 1.0 card (GTX 1660) starts too, without ray tracing and with an estimate of its light: few
  players have tried it
  ([docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md)). Victoria is tuned and tested on
  **NVIDIA GeForce RTX** cards; the launcher's PC Setup page warns on other cards.
- **Video memory** decides the console profile the launcher recommends (`launcher/src-tauri/src/pcsetup.rs`):

  | Video memory | Recommended |
  |---|---|
  | under 7 GB | Series S profile, textures two levels down |
  | 7 to 10 GB | Series S profile |
  | 11 GB and more | Series X profile |

  On its very first start the launcher picks the profile from this table (Series S when the video memory cannot be
  read). After that the choice is yours: PC Setup offers the recommendation with an *Apply* button and never changes
  a saved setting by itself.

- **16 GB of RAM or more, and a Windows page file.** The game commits far more memory than most PCs have; with the
  page file turned off it crashes. The PC Setup page checks both.
- **Disk space** for the shader cache and the compiled pipelines, which the first start writes: about 5 GB on the
  drive of the shader cache. With less, the game says how much is missing and starts without them, with stutters.

### Installing with the Victoria launcher

Victoria v2.2.4 comes as one package, `Victoria-v2.2.4-win64.zip`, with a `SHA256SUMS.txt` that lists the SHA-256
of every file. In PowerShell, for example: `Get-FileHash .\Victoria-v2.2.4-win64.zip -Algorithm SHA256`. The
launcher is not signed: if Windows SmartScreen stops it, choose **More info**, then **Run anyway**.

**Extract the whole archive** into a folder of its own (not into the game's folder): `Victoria Launcher.exe`,
`victoria.exe` and the other files must stay together. Then run **`Victoria Launcher.exe`**. Your saves and the
shader cache stay in the launcher's own folders under `AppData` (`%LOCALAPPDATA%\Victoria`), not in the install
folder. Upstream Mandy releases remain at [github.com/MandyFR/mandy](https://github.com/MandyFR/mandy/releases) as
the base record.

On its first start the launcher:

- **finds the game folder by itself**: it looks for `game_scarlett_master.exe` in your Documents, Desktop, Downloads
  and Games folders and in the Games, XboxGames and Program Files folders and the root of every drive, a few levels
  down. If it does not find it, choose the folder yourself;
- **offers to create shortcuts**: `Victoria.lnk` on the Desktop and in the Start menu (also in *Settings*, *Game &
  Paths*);
- **prepares the shaders before the first game**. This step is required: `victoria.exe` translates the game's shaders
  and compiles every pipeline of the list shipped with it (`pipeline-recipes.bin`) before the game starts, with a
  progress bar under PLAY. It can take about 30 minutes on a mid-range card. Measured with an empty cache: about 22 minutes on an RTX 3090 with an
  i9-13900K, about 92 minutes on an RTX 4060 with a 6-core Ryzen 5 3600. The time depends mostly on the processor: let it finish, it
  is not stuck. It is
  done once, and again after a graphics driver update (compiled pipelines are kept per driver) or a Victoria update
  that changes the shaders; later starts take seconds. What the game meets while playing that the list did not hold
  is made at the next start. How the list works: [docs/pipeline-recipes.md](docs/pipeline-recipes.md);

and then **starts the game**. Saves, settings and caches are kept from one version to the next. This fork has no
self-updater: a newer Victoria package is installed by extracting it into the same folder, beside the existing
`Victoria Launcher.exe` and `victoria.exe`; your files live under `AppData`, not in that folder.

### The launcher

Six pages, in the order of the top bar:

- **Play.** PLAY starts the game, after the shader preparation when one is due. The page shows that preparation's
  progress and a quick choice of the main settings, with a button for those recommended for this PC (applied only when
  you click it); *Settings* says beside the rows what is advised.
- **Benchmark.** Drives the same course in the game and compares the frame rates and frame times of your runs
  ([launcher/README.md](launcher/README.md)).
- **PC Setup.** Checks this PC and says what to change: the graphics card and its driver, the preset recommended for
  its video memory (the table above), NVIDIA's shader heap for `victoria.exe` (at the driver's default 512 MiB the
  game fills it and the card is reset, `0x887A0005`; raising it needs an administrator prompt), the card Windows
  gives `victoria.exe` on a PC with two, hardware-accelerated GPU scheduling, the page file, free memory and disk,
  overlays and controller tools that get in the way, and the game's files. A fix is applied when you click it (or
  *Fix all*); nothing is changed without that click. The page also shows the state of the shaders (*Compile now*),
  installs the runtime files the chosen settings need, copies your story saves over from another Mandy install on
  this PC or from the copy the game makes before an online game (your current saves are backed up first, never
  deleted), and exports the logs for a bug report.
- **Settings.** The game's options and the launcher's own:
  - **Upscaling:** DLSS (NVIDIA RTX), FSR (every card) or DittoSR, its quality mode and sharpening, and for DLSS
    its model preset;
  - **Frame generation:** off or 2x to 6x, with DLSS, FSR, MVFG, DittoSR or XeFG making the frames (XeFG 2x only
    off Intel Arc cards), MFG Unlocker for DLSS frame generation on RTX 20 and 30 cards, and NVIDIA Reflex;
  - **DLSS 5 (Neural Rendering)**, GeForce RTX 50 only, **off by default**: it needs NVIDIA's `nvngx_dlssnr.dll`,
    which the launcher downloads only when you click *Download*, from NVIDIA's RTX Remix 1.6.1 release (188 MB
    downloaded, 254 MB kept), and checks by size, SHA-256 and NVIDIA's signature. It has not been tested with frame
    generation yet;
  - graphics, display and ray tracing options, the language (English, French, Spanish, Portuguese, German,
    Russian), the folders (game, `victoria.exe`, data, cache), *Skip the opening film*, the look of the launcher, and
    *Clear shader cache*.

  The NVIDIA, AMD and Intel files these options need (DLSS, FidelityFX, XeSS, Streamline...) are not in the
  repository: the launcher downloads each from its publisher's own release when it is needed, and checks every file
  against a SHA-256 pinned in the launcher before it is kept.
- **Mods.** A catalogue of third-party mods kept by the project: install, update and remove each with a click. Every
  file comes from the mod's official release and is checked against the SHA-256 in the launcher's list before anything is
  written; a mod whose files have not been checked yet is listed as *not installable yet*, with the reason, and one that
  nobody of the project has tried says so before it is installed. *Remove* deletes only the files the
  launcher wrote. Mods are other people's programs and run inside the game with your rights: install only those you
  trust. `victoria.exe` loads every `.dll` and `.asi` of its mods folder at start (`VICKI_NO_MODS=1` turns that
  off); Lua mods are described in [docs/lua-modding.md](docs/lua-modding.md).
- **Log.** The output of the game and of the shader preparation as it comes, filtered by errors, game or
  shaders, and copied in one click for a bug report.

### In the game

- **F1** (or on a pad View + Menu, or LB + RB + View; on a PlayStation pad Create + Options, or L1 + R1 + Create, Create
  being Share on a DualShock 4): the settings menu, over the game. Its *Colours* tab has ready-made styles for the
  picture; **C** held there (LT on a pad) shows it without them. Its *Keys* tab lists every key, and a key is changed
  there. View is kept from the game for 0.1 s, the time for Menu (or LB + RB) to join it: View first, then Menu
  within 0.1 s, opens F1 without the map behind it. Otherwise View reaches the game 0.1 s late and stays down for as
  long as it is held; a short press is handed back for about 0.15 s. On a PlayStation pad the same goes for Create
  and for the touchpad click (which is View too). Menu first, then View: the game gets Menu at once, as before, and
  may open its pause menu behind F1.
- **F3**: under the game's own bars, the frame rate, then the panel (what holds the frame rate, frame times, memory,
  the processor and pipelines; in this fork, Victoria v0.2.0's release performance HUD), then nothing. The next start
  shows what it was left at.
- **F4** (or on a pad LB + RB held, then Menu held about 0.4 s; L1 + R1, then Options held on a PlayStation pad):
  the trainer menu, single player only ([docs/mod-menu.md](docs/mod-menu.md)). A short press of Menu stays the
  game's pause. It is off by default: turn on *Trainer menu (F4)* in F1 (*Display*) or in the launcher
  (*Game & Paths*).
- A mod that uses F4, or F7 (the first-person view), can have it: F1 → *Keys* → *Function keys* gives ours another key
  from F2 to F12, or none.
- **Alt+Enter**: borderless window on or off.

None of these pad combinations uses RB with the d-pad: players reported that the game switches the character with it.

The title first shows its idle screen, which can look like a plain grey screen: press **Enter** (keyboard) or
**Start** / **A** (pad) to go on. Keyboard, mouse and pads: [docs/controls-and-input.md](docs/controls-and-input.md).

When something goes wrong: [docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md) (exit codes
and what to do), [docs/faq.md](docs/faq.md), and PC Setup's *Export logs* for a bug report. Check the zip before
sharing it: it must not hold game files.

### Coming from the earlier launcher

Version 2 has a new launcher. **Install it once**, as above: the earlier launcher does not update to version 2, and
it is not updated any more. Then:

- your story saves: the new launcher looks for them the first time it opens, and lists what it finds with its folder
  (or pick the earlier install's folder). Later, the line about your save under *PLAY* opens the same list. They are
  copied over, your current ones kept apart first;
- expect the shader preparation on the first start of version 2, as on any new install;
- remove the earlier launcher from Windows' installed apps when you no longer need it.

### Without the launcher

`victoria.exe` runs without the launcher. Without it you choose the folders yourself, nothing updates itself, and the
NVIDIA, AMD and Intel files the launcher downloads (DLSS, FidelityFX, XeSS...) are not there unless you put them in
place yourself ([docs/environment-variables.md](docs/environment-variables.md) names the folders, for example
`VICKI_DLSS_PATH`).

#### Already built: the release archive

1. Get **`Victoria-v2.2.4-win64.zip`** and extract it into a folder of its own. It holds `Victoria Launcher.exe`
   (not needed without the launcher), `victoria.exe`, the runtime packages (DLSS, Streamline, MFG Unlocker, FSR,
   DLSS neural-rendering compatibility, SDL3), `shader-replace\`, `pipeline-recipes.bin` (the shipped pipeline
   list) and the Agility SDK DLLs (`d3d12\D3D12Core.dll`, `d3d12\d3d12SDKLayers.dll`), which must stay beside
   `victoria.exe`.
2. Prepare the shaders, once (this is the step the launcher runs before the first game; see above for its length):

   ```powershell
   .\victoria.exe first-start "D:\path\to\your\game\game_scarlett_master.exe"
   ```

   It translates the game's shaders and compiles every pipeline of `pipeline-recipes.bin`. If you skip it, `run`
   does it by itself before the title whenever it is due.
3. Start the game:

   ```powershell
   .\victoria.exe run "D:\path\to\your\game\game_scarlett_master.exe" --execute --console series-x
   ```

   `--console series-s` picks the lighter profile (the table under [What you need](#what-you-need)); `--` ends
   `victoria.exe`'s options and passes what follows to the game, for example `-- -skipToIIS` to skip the intro
   movies as the launcher's option does. Caches and saves go to `%LOCALAPPDATA%\Victoria\cache` and
   `%LOCALAPPDATA%\Victoria\data` unless `VICKI_CACHE_DIR` and `VICKI_DATA_DIR` say otherwise; `victoria.exe
   config` shows the folders in use. Every subcommand and switch: [docs/environment-variables.md](docs/environment-variables.md).

#### From source

Take the **Source code** archive (zip or tar.gz) the releases page attaches to each release, or clone the repository.
Those archives hold the repository's files only; the repository has no Git submodules, so nothing else needs
fetching. With the toolchain of [`rust-toolchain.toml`](rust-toolchain.toml) (rustup installs it by itself) and
Visual Studio 2022 Build Tools with *Desktop development with C++*, from the repository root:

```powershell
git clone <address of this repository> victoria
cd victoria
cargo build --release --locked -p victoria          # target\release\victoria.exe
```

The build also compiles the replacement shaders of [`shaders/replace`](shaders/replace) into
`target\shader-replace` (which `target\release\victoria.exe` reads, as a release's reads the `shader-replace` beside it;
`VICKI_SHADER_REPLACE=0` reads none), and the first start
finds `pipeline-recipes.bin` at the root of the source tree it was built from. Then run `first-start` and `run` as
above with `target\release\victoria.exe`. `cargo build --profile diag -p victoria --features diagnostics` builds the
diagnostics variant (debug-level logs, frame capture).

The launcher is the Rust app in [`launcher/victoria-glass`](launcher/victoria-glass) (with the local `rust-glass` UI
crate in `launcher/rust-glass`), built with Cargo:

```powershell
cd launcher\victoria-glass
cargo build --locked --release                     # copy target\release\victoria-glass.exe beside victoria.exe as Victoria Launcher.exe
```

`launcher\build-exe.cmd` does that build and copy in one step. The folders and the first start are described
in [docs/setup-and-quickstart.md](docs/setup-and-quickstart.md), how the pieces fit together in
[docs/architecture.md](docs/architecture.md), and the index of the documentation is [docs/README.md](docs/README.md).

## Known problems

- **The frame rate** is below the goal of a steady 30 frames a second ([above](#where-it-stands)).
- **The first start is long**, and it comes back after a graphics driver update or a Victoria update that changes the
  shaders. A pipeline the shipped list does not hold is made in the game the first time it is met, which can stutter
  once; it is made before the game at the next start
  ([troubleshooting](docs/troubleshooting-and-crashes.md), [pipeline list](docs/pipeline-recipes.md)).
- **NVIDIA cards are reset (`0x887A0005`) when the driver's shader heap for `victoria.exe` is left at its default**
  512 MiB: PC Setup raises it when you click its fix (an administrator prompt) ([troubleshooting](docs/troubleshooting-and-crashes.md)).
- **Cards under 10 GB**: green or red fringes along water edges, or coloured blocks in Focus on the Series S profile,
  can come from the memory shared between the title's render targets there; `VICKI_ALIAS_SHARE=0` turns that
  sharing off, at the cost of video memory ([troubleshooting](docs/troubleshooting-and-crashes.md)).
- **DLSS 5 (Neural Rendering)** has not been tested with frame generation. Turning it on in the middle of a game
  freezes the picture once, for 0.15 to 1.9 s (measured on an RTX 5090).
- **Cards other than NVIDIA GeForce RTX** are not what Victoria is tuned and tested on; the launcher's PC Setup page
  warns on them.

## How it fits together

| Piece | What it does | Where |
|---|---|---|
| Victoria launcher | configures and starts the game: Play, PC Setup, Settings, Mods, Benchmark, Log, VISE and About pages (`Victoria Launcher.exe`) | [`launcher/victoria-glass/`](launcher/victoria-glass/) |
| `victoria.exe` | the command-line front end: `first-start`, `run`, `warm`, `config`, `nv-profile`, `zip-logs` and the others | [`apps/victoria`](apps/victoria) |
| Loader | maps the game's executable, runs its code natively and emulates the console processor's instructions a PC may lack | [`crates/victoria-loader`](crates/victoria-loader) |
| Shader translator | turns the game's Xbox Series shader containers into DXIL for the PC's graphics card | [`crates/victoria-shader`](crates/victoria-shader) |
| Direct3D 12 renderer | the console's graphics objects, command lists and GPU memory on Direct3D 12; pipelines and their cache, upscalers and frame generation, the overlays | [`crates/victoria-gpu`](crates/victoria-gpu) |
| System layer | the console's system software reimplemented, the F1 settings menu and its files | [`crates/victoria-hle`](crates/victoria-hle) |

[docs/architecture.md](docs/architecture.md) describes each piece and how they talk to each other.

## Want to help?

The biggest open piece is **the frame rate**: a steady 30 frames a second is the goal ([above](#where-it-stands)),
then the [known problems](#known-problems).

Pull requests go to [git.getmandy.ch/Mandy/Mandy](https://git.getmandy.ch/Mandy/Mandy) only, on `main`.

Read [CONTRIBUTING.md](CONTRIBUTING.md) first (the rules, the claim before a pull request, the tests to run), and
[AGENTS.md](AGENTS.md) before letting a coding agent work on the repository. Never attach game files, extracted
assets, generated shaders, or logs and screenshots that quote them to issues or pull requests.

## The people behind Mandy

Mandy 2 was made by a small team, on their own PCs and in their own time:

- **OreoFR**: maintainer, the releases, the launcher and the Direct3D 12 work.
- **MoonEyes**: maintainer, the translator and the runtime, and the reviews that keep both honest.
- **Enlighted** (underlight3d): tests and measurements on RTX 3090 and RTX 5070 Ti, first starts and pipeline lists.
- **Tweek**: reviews, the release checks, tests on RTX 5090 and launcher work.
- **TheGeogeo**: Direct3D 12 performance work.
- **Vayko**: reviews.

Thank you as well to everyone who contributed to the upstream Leonida project and to Mandy 1, whose work this version stands on, to the
players who tested it and sent us their reports, and to the projects listed below.

## Credits

- **[larpcity/larp](https://github.com/larpcity/larp)** (GPL-3.0-or-later), by gamingwithhomie and contributors: the base of Mandy's layer, used with its maintainer's written agreement.
- **[XCL](https://github.com/xcl-dev/xcl)** (GPL-2.0-only), by ivall and the XCL team: the console CPU's instruction decoder and emulation, and its Direct3D 12 work.
- **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (GPL-3.0-or-later), many fixes and improvements.
- **[GTA VI NativeDB from ScriptHook VI](https://github.com/modpapi/scripthook-vi)** (CC BY 4.0), by modpapi: names and natives of the F4 menu.
- [ViceHook](https://github.com/0x000NULL/vicehook) (MIT), by Ethan Aldrich: places, free flight and super jump of the F4 menu.
- **[MrEikka/jaxe](https://github.com/MrEikka/jaxe)** (GPL-3.0), by MrEikka: Intel XeSS frame generation.
- [VIctory](https://github.com/Marvisak/VIctory) by Marvisak and contributors, and its forks.
- [Darner](https://git.gtahub.st/TrustNo1/Darner) by TrustNo1 (GPL-3.0-or-later).
- **[Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued)** (GPL-3.0-or-later), by ClemEsBot1 and contributors.
- [Tequila](https://github.com/recompdev/tequila) by recompdev, [larp-more-better](https://github.com/larp-more-better/larp-more-better), [Coroq](https://git.gtahub.st/InternalEXE/coroq), [Ravana](https://github.com/iamsandakelum/ravana), [yotikz](https://github.com/Kosko4578/yotikz), PengVIn and Hustler (GPL-3.0-or-later).
- [Menyoo DX12](https://github.com/joeplenty/menyoo-dx12) (MIT), by joeplenty: the base of the online play.
- [Mesa](https://gitlab.freedesktop.org/mesa/mesa) (MIT) and AMD's [D3D12 Memory Allocator](https://github.com/GPUOpen-LibrariesAndSDKs/D3D12MemoryAllocator) (MIT).
- The files the launcher downloads (Agility SDK, DLSS, Streamline, FidelityFX, XeSS, SDL3…) come from their publishers' own releases, under their own licences.

The third-party notices inside the files are kept. What each project contributed, file by file: [docs/credits.md](docs/credits.md).

Grand Theft Auto and all related names are trademarks of their owners. This project is not affiliated with or
endorsed by them.

## License

GPL-3.0-or-later, as the source it is based on: see [LICENSE](LICENSE).

<!-- PortWatch verification: portwatch-verify-z0oystngcqao -->
