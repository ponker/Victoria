# Victoria Mandy Bench

This folder is a fork of Mandy for the Victoria benchmark. The base is Mandy **v2.2.0**, tag
`v2.2.0` from the Forgejo mirror (`https://clearfieldswimming.com/leonida/mandy/releases/tag/v2.2.0`,
commit `7e1d36f8cb8a99c4b528e0c7bfcc86fa54dabf60`). The branch is `victoria-mandy-bench`. The older Mandy
v2.1.4 base (`80c29097c73ab60922133ad8a26f282f8ecaa945`) is kept as branch `victoria-mandy-bench-v2.1.4`.
The tracked fork edits from before the update are also kept in `stash@{0}` ("fork edits before v2.2.0
update") as a safety copy.

The fork keeps Mandy's runtime, settings and switches. It adds Victoria's tuning defaults, ports
Victoria's glass launcher into this folder, replaces Mandy's built-in F4 trainer with Victoria's
Menyoo DX12 reskin, puts Victoria's release palette and wordmark on Mandy's in-game F1, F3 and
optional F4 menus, and installs VISE 0.9.5 beside `leonida.exe` with its tab in the launcher's Mods
page (see [VISE (mod loader)](#vise-mod-loader)).

## Mandy v2.2.0 update

`victoria-mandy-bench` was fast-forwarded from `80c2909` (v2.1.4) to `7e1d36f8c` (tag `v2.2.0`, 1,373
commits between them), then the fork edits were re-applied on top. Everything is uncommitted working-tree
changes again (no commits, nothing staged). Upstream v2.2.0 changes 1,224 files, including:

- a remade F1 settings menu and a smaller F3 HUD (`crates/leonida-menu/src/settings.rs`, `hud.rs`, and
  `crates/leonida-gpu/src/overlay/{panel,pill,perf}.rs`), now painted through one `ink` palette;
- the F4 trainer off by default;
- new crates `leonida-coop` (packs the Menyoo address tables), `leonida-mp`, `leonida-mp-relay` and
  `leonida-ultrawide`, and the online co-op beta (between friends through a relay; none of it starts unless
  a session is created or joined);
- shader re-translation on the first start and a pipeline list of 100,321 entries on this install (up from
  94,947 in v2.1.4). The old v2.1.4 shader cache and the stopped warm (71,580 of 94,947) do not count for
  v2.2.0: its first start does the work again.

The auto-merged fork edits were kept: `apps/leonida/src/mods.rs` (the checkout's `mods\` folder lookup),
`Cargo.toml` (workspace excludes for `launcher/victoria-glass` and `launcher/rust-glass`), `.gitignore`,
`Launcher.bat`, `docs/environment-variables.md` (bench defaults section), `docs/mod-menu.md`,
`launcher/src/pages/play/PlayPage.test.ts` (glow gradient values), `apps/leonida/src/main.rs`
(`leonida_core::bench::apply_env_defaults();` first in `main()`) and `crates/leonida-core/src/lib.rs`.
Upstream rewrote the menu painting files, so the Victoria look was re-applied to the new code; see
[Visual port](#visual-port).

## Runtime packages (DLSS, Frame Gen, Neural Rendering)

Mandy's own Tauri launcher installs Mandy's runtime packages on a first start (DLSS, Streamline, FSR, MFG
Unlocker, the DLSS neural-rendering compatibility DLL). This bench uses Victoria's glass launcher instead,
so those packages were never installed: `leonida.exe fg-tools` reported `MFGUnlocker missing`, Frame Gen
without DLSS and Neural Rendering unsupported (the F1 menu said a component was missing and to download
the compatibility build of Mandy). They are now installed in the bench root, where the runtime finds them
beside `leonida.exe` with no environment variable. Every SHA-256 matches the pin in
`launcher/src-tauri/src/runtimes.rs`:

| Folder / file | Files | Source |
|---|---|---|
| `dlss/` | `nvngx_dlss.dll` (`d00b5b0a…`), `nvngx_dlssg.dll` (`8d59d49b…`), `nvngx_dlssd.dll` (`b49435ae…`, 48,343,664 B) | Victoria v0.2.0 release `bin/dlss/` (`nvngx_dlssd.dll` from `D:\XBXD\larp-bench\bin\dlss\`) |
| `streamline/` | `sl.interposer.dll` (`b1d7395a…`), `sl.common.dll` (`38eea3b4…`), `sl.dlss_g.dll` (`3ed9538d…`), `sl.reflex.dll` (`443577e8…`), `sl.pcl.dll` (`5698c38e…`), `nvngx_dlssg.dll` (`8d59d49b…`) | Victoria v0.2.0 release `bin/streamline/` |
| `mfg/` | `MFGUnlocker.dll` (`ae31d1d4…`, v1.7.3) | `D:\MFGUnlocker-v1.7.3\` |
| `fsr/` | `amd_fidelityfx_framegeneration_dx12.dll` (`e6843252…`), `amd_fidelityfx_loader_dx12.dll` (`e2191d3c…`), `amd_fidelityfx_upscaler_dx12.dll` (`aad4fccc…`) | Victoria v0.2.0 release `bin/fsr/` |
| `dlss-nr-compat/` | `nvngx_dlssnr.dll` (`cdfa6c1e…`, 276,162,560 B) | `ShyVortex/dlss-unlocked` `NR-v0.10.11` zip (`ccdaeed7…`, 745,405,590 B) |
| root | `SDL3.dll` (`66844f10…`) | `D:\XBXD\larp-bench\bin\SDL3.dll` |

`d3d12/D3D12Core.dll` was already in place (pin `70a6d47d…`). Not installed (on request only): `dlssnr/` (the
signed RTX 50 NR DLL), `xess/`, `dlss-latewarp`, OptiScaler. All of these are local, untracked copies (seen
in `.gitignore`).

Checked on this machine (RTX 2080 Ti, driver 621.47): `./leonida.exe fg-tools --json` now reports
`card: rtx20_30`, `mfg_unlocker: { path: D:\Victoria-Mandy-Bench\mfg\MFGUnlocker.dll, version: 1.7.3 }`,
`chosen: { mfg_unlocker: true, backend: streamline, frame_generation_held: false }`. Its warning line still
says that on RTX 20/30 without OptiScaler the unlocker's DLSS-G start can fail, or to pick the FSR frame
generator instead; that is the runtime's own advice for this card.

## Tuning defaults

`apps/leonida/src/main.rs` calls `leonida_core::bench::apply_env_defaults()` before any other startup work.
It sets these Mandy variables only when they are unset in the process environment:

| Variable | Bench value | Effect |
|---|---|---|
| `LEONIDA_ALIAS_SHARE` | `1` | Share the alias pool's host copies on every card. |
| `LEONIDA_KEPT_MIPS_MB` | `256` | Limit kept mip levels to 256 MiB. |
| `LEONIDA_DRIVER_CACHE_TRIM` | `1` | Trim the NVIDIA driver shader cache from the working set on a background thread. |
| `LEONIDA_MENU` | `0` | Keep Mandy's built-in F4 trainer off; the bench's F4 menu is Menyoo DX12. Set `LEONIDA_MENU=1` to try the built-in trainer again. |

An existing value always wins, including `0`, `off` or `report`, so any default can be turned off or
changed for an A/B run. The bundled `series-s.cmd` / `series-x.cmd` launch path clears inherited
`LEONIDA_*` variables in `Leonida\bin\launch.ps1`; add an override after that cleanup block (see
[docs/environment-variables.md](docs/environment-variables.md#victoria-mandy-bench-defaults)). There is no
launcher switch for these four variables. A direct `leonida.exe run` inherits shell values. The glass
launcher clears inherited `LEONIDA_*` variables before it starts Mandy, so shell overrides do not leak
in; use its **Settings > Folders & Advanced** field to pass any `LEONIDA_*` variable for a start.

Mandy has no `LEONIDA_PACK_COPIES` or `LEONIDA_OPT_RECORD_PRIORITY` switch, so this bench does not invent them.
Mandy already has `LEONIDA_HOSTCOPY_INPLACE` and `LEONIDA_TITLE_PRIORITY_CAP` on by default, and its alias
tiled and owned-format protections stay enabled. Unmeasured priority switches (`LEONIDA_MAIN_PRIORITY`,
`LEONIDA_PHASE_PRIORITY`) are left off.

## Glass launcher

`Launcher.bat` starts `Victoria Launcher.exe` at this folder's root. The exe is built from
`launcher/victoria-glass`, Victoria's glass launcher, with the local `launcher/rust-glass` crate
(`Cargo.toml` and `Cargo.lock` copied from Victoria). This replaces the legacy Mandy `Launcher.bat` stub,
which pointed at a `tools\leonida_launcher.py` that is not in this tree. The older Mandy Tauri launcher
sources under `launcher/src*` remain in the tree for reference and are not used by `Launcher.bat`.

What the glass launcher does with Mandy:

- **Launch:** `leonida.exe run <game exe> --execute --console series-x|series-s [--first-start-tried] -- [-skipToIIS]`.
  It sets `LEONIDA_GAME_DIR`, `LEONIDA_DATA_DIR` (`%LOCALAPPDATA%\Leonida\data` unless changed), 
  `LEONIDA_CACHE_DIR` (`%LOCALAPPDATA%\Leonida\cache` unless changed), `LEONIDA_LOG=info`, `NO_COLOR=1`,
  `LEONIDA_LANGUAGE` when a launcher language is chosen, and the **Advanced** `LEONIDA_*` variables last.
  `LEONIDA_D3D12_DRED=1` is set for diagnostic starts. Inherited `LEONIDA_*` variables from the shell
  are removed first, so only the launcher's values reach Mandy.
- **Warm pipelines before play:** runs `leonida.exe first-start <game exe>` with `MANDY_LAUNCHER=1`, shows
  `@progress` lines in the preload overlay, then starts play with `--first-start-tried`. With the option off,
  `run --execute` runs Mandy's first-start at launch in the console window (no launcher progress overlay).
- **Runtime lookup:** bench root `leonida.exe`, then `bin\leonida.exe`, `leonida.exe` beside the launcher,
  `target\release\leonida.exe`, `target\debug\leonida.exe`. A root `leonida.exe` is preferred so `mods\`,
  `menyooStuff\` and `d3d12\` sit beside the runtime.
- **D3D12 runtime DLLs:** `d3d12\D3D12Core.dll` and `d3d12\d3d12SDKLayers.dll` (Agility SDK 1.620.2, copied
  from the Victoria 0.2.0 package's `bin\D3D12` folder) must sit beside the root `leonida.exe`. They are
  git-ignored local binaries. Without them Mandy falls back to Windows' own D3D12 runtime (SDK 602), which
  lacks the enhanced barriers its host device needs: prewarm workers log `no D3D12 device` /
  `no D3D12 enhanced barriers` and make no pipelines.
- **Settings:** saved in `%APPDATA%\Leonida\launcher.json`. Settings > **Folders & Advanced** sets the data
  folder, Lua mods folder and Advanced `LEONIDA_*` variables (one `NAME=value` per line or separated by `;`).
  When `launcher.json` is missing, the launcher imports the game folder, data folder, cache folder (as
  `LEONIDA_CACHE_DIR`), console, skip intro, Advanced options and language from Mandy's old Tauri config at
  `%APPDATA%\app.mandy.launcher\launcher-config.json` (or a portable `launcher-config.json` beside the exe).
- **Folders:** Saves page reads `<data>\7952987A\saves`. Mods page has Overview, Native, VISE and Lua tabs: it lists
  native `.dll`/`.asi` files in the bench `mods\` folder and `%LOCALAPPDATA%\Leonida\mods`, Mandy's VISE plugins
  and scripts (see [VISE (mod loader)](#vise-mod-loader)), plus Mandy's Lua mod folders (`mods\*\mod.json`). The
  Browse tab from Victoria (the online allgta6mods listing, written for the Larp runtime) is not shown. **Open logs
  folder** writes the launcher and runtime output to `%LOCALAPPDATA%\Leonida\logs\launcher.log` and opens that folder.
  `launcher.log` is also written at the end of every game run: when the title closes, when STOP ends it, or when
  the launcher window closes during a run. The folder does not open then, except for a diagnostic run ended by
  the title closing. Each PLAY clears the output buffer first, so one file holds one run: the `> command` line,
  the preload lines when the preload ran, and the runtime output (the frame line and the every-5-s `frame times
  over ...` percentile line included).
- **Removed LARP-only UI:** the OptiScaler buttons, the F10 `settings.ini` / `menu_style.ini` panel, the
  `-PipelineWorkers` switch and the LARP launch scripts are not used. The Controls page is a reference sheet;
  Mandy's in-game options are in its own F1 menu.

`Launcher.bat` builds the launcher with `launcher\build-exe.cmd` when `Victoria Launcher.exe` is missing. To
build by hand:

```powershell
.\launcher\build-exe.cmd
```

### Launcher fixes (2026-12-25)

- **Docked preload window on Home only:** `pages::preload_overlay` returns while the output window is minimized
  on another page, and `app::Launcher::update` clears `output_dock` each frame, so no stale Home rail rect is
  reused. The preload keeps running unseen and the small window is back in its dock when Home is shown again.
- **Blur behind the large output window:** the overlay painter draws a full-screen `p.blur` (radius `16 * k`, so
  it fades in with the morph) under the dim fill: the rest of the launcher is blurred while the big window is open.
- **STOP PRELOAD alignment:** the output area now reserves the button's full foot (gap above the row, the row's
  own gap, `theme.control_height` and a 4 pt inset), so the button sits inside the window's padding instead of
  hanging below the output area and being clipped.
- **Auto-minimize and one task bar icon:** `game::Watcher::window_open` (EnumWindows over the `victoria.exe` pids;
  the preload workers have no window) makes `app::Launcher::update` call `window::minimise` once when the game's
  window opens. `apps/victoria/src/main.rs` calls `SetCurrentProcessExplicitAppUserModelID("Victoria.Launcher.Glass")`
  (same as the launcher's `window::TASKBAR_APP_ID`) before any window is made, so the game and the launcher share
  one task bar button.
- **Icon:** the new 256 px icon (`D:\Victoria-LARP-Windows-x64\victoria new ico.ico`) is saved as a 13-size
  `victoria-icon.ico` and `victoria-icon-256.png` in `assets\` and `launcher/victoria-glass/assets\`.
  `apps/victoria/build.rs` and `launcher/victoria-glass/build.rs` compile a `.rc` with the Windows Kits `rc.exe`
  (`RC` overrides the path) and link the `.res`, so both `victoria.exe` and `Victoria Launcher.exe` carry the
  icon as their first icon resource (13 icons + 1 group each).
- Built 2026-12-25: launcher tests 71 passed; `Victoria Launcher.exe` 14,296,064 bytes, SHA-256
  `3ddef9c75d6713409e69a99897a8d63e9e16140f9ef61b20ccc25eca4a6cc183`; `victoria.exe` 44,686,336 bytes, SHA-256
  `2c81adf33988a7cce8e5fb582f358bad4f1eaed38b1c684dfff853dff1a49faa` (`--version`: `victoria 2.2.0`).
  UI behaviour (blur, button position, Home-only dock, auto-minimize, task bar grouping) was not viewed live.

### Prewarm progress numbers

Mandy writes two kinds of `@progress` lines during `first-start`, and the glass overlay labels them
separately:

- `@progress shaders <made_kb> <all_kb>` is the shader translation phase. Its numbers are **kilobytes** of
  shader files, not pipelines. On this machine `shaders.rpf` is 411,695,600 bytes, so `all_kb` is 402,046 and
  the overlay shows `... of 402046 KB of shader data`. v2.2.0 translates the shaders again at its first start.
- `@progress pipelines <made> <total>` is the host pipeline warm list. On this install with v2.2.0 the total
  is 100,321 (`... of 100321 pipelines`). With v2.1.4 it was 94,947 (`known-pipelines.bin` 94,388 plus
  `learned-pipelines.bin` 559; shipped recipes 94,156). The stopped v2.1.4 warm reached 71,580 of 94,947; its
  entries and blobs are obsolete for v2.2.0.

Without the `d3d12\D3D12Core.dll` fix above, the pipeline phase looked fast because workers were failing; it
compiles real pipelines (`host device: D3D12 device made`) and writes `warm-done.txt` and pipeline blobs once
the Agility SDK DLLs sit beside the exe. v2.2.0 removes the files an earlier version made once the new list is
whole.

### Warm pipelines before play: shader translate and prewarmed count (2026-12-25)

Before this change a completed warm turned the option into a no-op: `first-start` only translated the shaders
inside `make`, when the pipeline list was due, and the start with nothing to make printed nothing about the
warm cache. "2k prewarmed" was the run's own `made from their blob 2668` (pipelines the game used that run).
The warm cache was already complete: 100,264 of 100,328 keys marked for the current translation and driver.

- `first_start::ensure_with` now calls `Steps::shaders` on every start: `translate::precompile` on
  `shaders.rpf` before the identity and the note, so `victoria.exe first-start` (the launcher's hidden preload
  while "Warm pipelines before play" is on) always shows the `@progress shaders` phase and translates the
  shaders of a new game version or translator before the story starts. Warm on this PC: 25,694 shaders in the
  cache, 195 do not translate, about 1 s. The game's `run` first-start does the same.
- The nothing-to-make branch prints `pipelines: 100264 of 100328 prewarmed for this translation and driver; 64 not
  made (no host pipeline or refused)` before `pipelines: the list was made before, nothing to make`
  (`known::prewarm_state`, `known::driver_mark`; marks in `warm-done.txt` under this executable's mark for the
  union of `known-pipelines.bin`, `learned-pipelines.bin` and the shipped `pipeline-recipes.bin`).
- The game log carries `prewarmed=` and `prewarm_of=` in `title pipelines known from earlier runs`,
  `pipelines: every queued one is made` and `pipeline blobs ... saved / nothing new to write`, so a run that
  says `made from their blob 2668` reads beside `prewarmed=100264 prewarm_of=100328` (the others were passed
  over, kept as blobs already).
- First start after this rebuild went over the list once more (30 s: 100,264 blobs passed over, 14,258 driver
  blobs made again for the new exe mark, 0 compiled) because `precompile::naming` hashes `library.rs`; the
  next preload was `driver blobs: skipped, done already`, the prewarmed line and `nothing to make (996 ms)`.
- Checks: `cargo check -p victoria --tests`; `cargo test -p victoria first_start` 36 passed (5 ignored);
  `cargo test -p victoria launcher_contract` 12 passed; `cargo build --release -p victoria` 3m 28s;
  `victoria.exe` 44,704,768 bytes, SHA-256
  `15c0b895e63e934f256f46e833bb859c784147cf845ce8ec5847f0c963fddaee` (`victoria 2.2.0`);
  `python -I tools/no-game-data/check_no_game_data.py` passed. The launcher was not rebuilt or opened; the game
  was not run, so the overlay and the game-side `prewarmed=` fields were not seen live.


## Menyoo DX12 (F4 menu)

Victoria's Menyoo reskin from the main Victoria 0.2.0 release replaces Mandy's F4 trainer by default. The files
are copied from the Victoria 0.2.0 package (`Victoria-v0.2.0-win64\bin`):

| Bench path | Source in Victoria 0.2.0 | Notes |
|---|---|---|
| `mods\MenyooDX12.dll` | `bin\mods\MenyooDX12.dll` | Patched Menyoo DX12 v4.3.2, SHA-256 `36d968fa98007344d85dd577a228a019fbd447630e22ce5e74e5ecdf515e6746`. Git-ignored; redistributed only with the copyright holder's permission. |
| `mods\MENYOO-LICENSE.txt` | `bin\MENYOO-LICENSE.txt` | MIT notice for Menyoo DX12. |
| `menyooStuff\menyooConfig.ini` | `bin\menyooStuff\menyooConfig.ini` | `open_key = 115` (VK_F4), `waypoint_key = 117` (F6), Victoria colours/font. |
| `menyooStuff\Themes\Victoria.ini` | `bin\menyooStuff\Themes\Victoria.ini` | Victoria palette theme. |
| `menyooStuff\Headers\Victoria.png` | `bin\menyooStuff\Headers\Victoria.png` | Static Victoria banner. |
| `menyooStuff\languages\en-VI.json` | `bin\menyooStuff\languages\en-VI.json` | Victoria English menu wording. |
| `menyooStuff\Fonts\*` | `bin\menyooStuff\Fonts\*` | Metropolis-Black and its license. |
| `menyooStuff\version.txt` | `bin\menyooStuff\version.txt` | Menyoo version marker. |

How it loads:

- `apps/leonida/src/mods.rs` (`mod_dirs_for`, `load_mods`) checks the checkout root's `mods\` (the
  nearest ancestor with `.leonida-root`) before `<root>\mods`, `<exe-dir>\mods` and
  `%LOCALAPPDATA%\Leonida\mods`. This lets a `leonida.exe` in `target\release` load the bench's `mods\`.
  `LEONIDA_NO_MODS=1` disables native mods, as before.
- `menyooStuff\` sits next to `mods\`, matching Victoria's `bin\mods` / `bin\menyooStuff` layout. Keep
  `leonida.exe` at the bench root (the launcher prefers it) so both the runtime and Menyoo see the same folder.
- Mandy's built-in F4 trainer is disabled by the `LEONIDA_MENU=0` bench default, so F4 belongs to Menyoo. The
  Mods page can park Menyoo by renaming `mods\MenyooDX12.dll` to `.disabled`; restart the game after toggling.
- The F4 trainer palette port (below) remains in the tree for Mandy's F1 settings menu and for anyone who sets
  `LEONIDA_MENU=1`.

The Menyoo DLL is a third-party binary from the Victoria 0.2.0 package and is listed in `.gitignore`
(`/mods/MenyooDX12.dll`); it is not committed to this repository.

## VISE (mod loader)

The Larp port (the Victoria v0.2.0 release) ships VISE 0.9.5 in `bin/` beside its runner: `xinput1_4.dll` is VISE's
entry proxy and `vise_core.dll` loads VISE plugins (`.asi`) and Luau scripts (`.luau`) once it finds the mapped
game image. The bench gets the same set beside `leonida.exe` in the bench root. That is the runner folder here:
`leonida.exe` imports `xinput1_4.dll` at load time (read from its PE import table), and Windows resolves that
import from the executable's own folder, so the proxy loads with every `leonida.exe` start.

| Bench path | Files | Source |
|---|---|---|
| `xinput1_4.dll` | VISE entry proxy (`ccc77abc…`), forwards XInput to System32 | Victoria v0.2.0 release `bin/xinput1_4.dll` |
| `vise_core.dll` | VISE core 0.9.5 (`e6be3dd3…`, 3,909,120 B) | release `bin/vise_core.dll` |
| `vise.ini`, `vise-bundle.json`, `VISE-README.md` | config (`tick_hz = 60`, `enable_luau_watch = true`, `enable_overlay = true`, `max_scripts = 64`), bundle manifest, runner guide | release `bin/` |
| `profiles/` | `1.0.2.1.json` (`4716aff9…`), `natives.1.0.2.1.json` (`2ae5631f…`, 6,829 native entries) | release `bin/profiles/` |
| `plugins/` | `vise-luau.asi` (`0e7d1697…`), `vise-mnk.asi` (`b45ef93c…`), `vise-textures.asi` (`0d2ed861…`), `vise-vfs.asi` (`1c26317d…`) | release `bin/plugins/` |
| `scripts/lib/` | 44 Luau libraries and `ui_kit_atlas.png` | release `bin/scripts/lib/` |
| `licenses/VISE_*.txt` | VISE, VISE Luau and VISE ViceHook MIT licenses | release `bin/Licenses/` |

All files are byte-identical copies of the Victoria v0.2.0 release (`cmp` checked). The binaries and runtime
folders are git-ignored (`.gitignore`); the three license texts in `licenses/` are new untracked files.
`profiles/1.0.2.1.json` pins the title's PE identity (`SizeOfImage` 184,995,840 and COFF timestamp `0x6AF783D4`);
`D:\XBXD\GTA6\game_scarlett_master.exe` on this PC has the same two values. Mandy maps a prepared copy of the
game image, and `crates/leonida-loader/src/prepare.rs` keeps those header fields (it sets `IMAGE_FILE_DLL`, clears
the entry point, the import directory and the checksum, but not `SizeOfImage` or `TimeDateStamp`).

Launcher (`launcher/victoria-glass/src/mods.rs`, `pages.rs`): the VISE code that came with the glass launcher pointed
at `<repo>/bin`. It now uses `mods::vise_dir(repo)`, which is the bench root beside `leonida.exe`. The Mods page
shows the VISE chip (`VISE ON/OFF/NOT INSTALLED`), the **VISE** tab (Master switch that renames `xinput1_4.dll` to
`xinput1_4.dll.off`, Luau watch badge, plugin and script lists with `.disabled/` toggles, warnings) and the VISE
block in Overview → FOLDERS & LOADERS. VISE plugins are added by copying `.asi` files into `plugins\` and scripts
by copying `.luau` files into `scripts\` (the VISE tab's Open buttons open those folders); the catalog's Browse tab
stays hidden in the bench, so no listing installs VISE mods from the UI. VISE's default `scripts` folder is the
bench's tracked `scripts\` folder (it holds two build/play `.ps1` files); VISE reads only `.luau` files, so they do
not conflict, and `scripts/lib/` is its library folder. The remaining `bin` references in the launcher are
unrelated: `commands::leonida_exe` lists `bin\leonida.exe` only as a fallback, and `cards::fidelityfx_present` looks
at the Larp SDK checkout folder.

Checked: `./leonida.exe --version` printed `leonida 2.2.0` and wrote `vise.log` in the bench root:
`vise_core bootstrap started; version=0.9.5; root=D:\Victoria-Mandy-Bench`, then `vise.ini`, profile
`build='1.0.2.1' ... image_size=184995840 coff_timestamp=0x6AF783D4` and the native map (`entries=6829`).
`ViceHook.dll` 0.28.1 was copied from the Victoria v0.2.0 release `bin\mods\` into `mods\` during the base-switch
start (2026-12-25), with its notice in `licenses\ViceHook_NOTICE.txt` (its licence text is already tracked at
`docs/licenses/ViceHook.txt`); Menyoo DX12 stays the only trainer (Mandy's loader leaves ViceHook-API `.asi` files to
it). In the 2026-12-25 test run VISE 0.9.5 loaded its 5 plugins (`mandy-love.asi`, `vise-luau.asi`, `vise-mnk.asi`,
`vise-textures.asi`, `vise-vfs.asi`; `vise.log`: `loaded=5, failed=0`) and the AUTOPILOT and SPEEDOMETER Lua mods; the
overlay's look was not reviewed.

## Visual port

Victoria's release look comes from the Victoria v0.2.0 release: the `Theme::VICTORIA` palette of
`larp-overlay` (`crates/larp-overlay/src/theme.rs`) and its embedded artwork
(`crates/larp-overlay/assets/victoria-wordmark.png`). The fork uses those values and that asset directly.

| Area | Mandy subsystem | Change |
|---|---|---|
| Palette | `crates/leonida-menu/src/settings.rs` (`pub mod ink`) | Exact `Theme::VICTORIA` colours: ground `#110722` (alpha 235, as the old fork painted the menu), panel `#1a0e2e`, surface / picked row / field `#271443`, hover `#341f55`, line `#533875`, strong line `#6c4e97`, text `#f7f0ff`, muted `#b9a8d8`, subtle `#9688b0`, pink `#ff57b8`, ok `#7ee0b0`, warn `#ffb454`, bad `#ff5c6c`; cream `#f3eaff` and ink `#12081f` are the fork's retinted tokens, white ring/focus tokens stay as upstream. None of upstream's orange/blue accent colours remain. |
| Wordmark | `crates/leonida-menu/src/mark.rs`, `crates/leonida-menu/src/victoria-wordmark.png` | The release wordmark PNG (`larp-overlay/assets/victoria-wordmark.png`, 640×347, 257,835 bytes, SHA-256 `ad34ce9eda5d265237b66227e66d61b639906dc1d06571b764828cfd3f0565c3`) is embedded byte-for-byte. `mark.rs` now decodes standard PNG row filters (the release file uses filters 1–4) and area-averages it when painting. The old derived `victoria-mark-alpha.txt` mask is removed. |
| F1 settings menu | `crates/leonida-menu/src/settings.rs`, `style.rs` | Victoria v0.2.0's release F10 look (its `larp-hle` `settings/look.rs`): plum gradient background (`#5A2E63`, `#452456`, `#924D8A`, `#5B2565`, see-through by `MenuView::opacity`), slanted white tabs with dark letters on the active one, rows straight on the gradient (picked row ivory to lilac `#FBF3ED → #D5A2D4` with deep ink `#240038`; others white with a white 18 % rule), release-style pink switch, pink gauge, ivory chosen segment, outlined fields and buttons, right-hand help with title, pink line, white text, facts/status, choices list, memory and aside, and the footer with boxed key hints and ghost/primary buttons. `Canvas::polygon` adds the slanted tabs. The launcher window size, `Layout` and `hit` are unchanged; the `ink` palette module stays for the F4 menu and other paints. |
| F3 HUD (compact pill and full panel) | `crates/larp-overlay` (vendored crate), `crates/leonida-gpu/src/overlay/{perf_view.rs,pill.rs,panel.rs}`, `overlay.rs`, `perf.rs`, `facts.rs` | F3 now draws with Victoria v0.2.0's own `larp-overlay` crate (copied from `D:\Victoria\larp\crates\larp-overlay`, GPL-3.0): `Theme::VICTORIA.for_opacity(50)`, `PerfView::draw_with_opacity(&theme, hud::scale(height), 50)`, straight-alpha blended in the same corner. Mandy's numbers feed it: fps and the frame-time graph (last 12 s), DLSS/FSR generator badge and render→output size, limiters (`look.limit.*`), and in the full panel GPU %, PC and process CPU (`GetSystemTimes` + `GetProcessTimes`), RAM (the game's private bytes, `process_memory().1`), VRAM, pipelines (`pipeline::host_counts()`), and the 1 % / 0.1 % lows and longest frame over the last 60 s. The version at the panel head is Mandy's `2.2.0`. Old `hud::paint_pill`/`paint_panel` stay for the `hud_preview` example only. |
| F4 trainer (optional, `LEONIDA_MENU=1`) | `crates/leonida-menu/src/paint.rs`, `mark.rs` | The selected row is `#271443` with the pink edge; the header paints the release wordmark at 28 px high (the wider wordmark keeps Mandy's old logo width, so page titles fit in every language). |
| Legacy Tauri launcher CSS | `launcher/src/styles/tokens.css` | v2.2.0 structure (new tokens `--surface-nav`, `--stepper-bar`, `--row-line`, `--accent`, `--surface-playbar`, `--surface-profile`, `--surface-profile-on`, new font sizes) with the fork's Victoria retint kept: Sunset stops `#350c66 → #8b5cf6 → #ff57b8`, `--accent: #ff57b8`, purple surfaces. Other themes keep their own colours. |
| Glass launcher | `launcher/victoria-glass`, `launcher/rust-glass`, `assets\` | Victoria's launcher UI, icons, wordmark and backdrop, adapted to Mandy's launch commands and folders. Unchanged by this update. |
| F4 menu | `mods\MenyooDX12.dll`, `menyooStuff\` | Victoria's Menyoo DX12 reskin replaces the built-in trainer by default. Unchanged by this update. |

## Build and checks

From this folder with the pinned Rust toolchain:

```powershell
cargo build --release -p leonida
Copy-Item target\release\leonida.exe leonida.exe
cargo test -p leonida-menu
cargo test -p leonida-core bench
cargo test -p leonida --bin leonida mods::
cargo check -p leonida --bin leonida
python -I tools/no-game-data/check_no_game_data.py
```

Build the launcher with `launcher\build-exe.cmd` (or just run `Launcher.bat`, which builds it when missing),
then run `Launcher.bat`. In `launcher/victoria-glass`: `cargo test --locked`. From `launcher/` (the legacy
Tauri launcher): `pnpm install --frozen-lockfile`, then `pnpm check` and `pnpm test` (reference only; the
legacy launcher was not touched except `tokens.css`).

Results in this workspace (2026-12-24, after the v2.2.0 update):

- `cargo test -p leonida-menu`: 189 passed, 0 failed. Three painting tests in `paint.rs` needed palette
  updates: the header-colour test's channel-spread threshold (the purple line colour has a spread of 61), the
  selected-band preview check (ground blue is 31 after premultiplication), and the all-languages fit test
  (the wider release wordmark at 36 px cut some F4 page titles; the F4 logo is now 28 px high, which keeps the
  old width).
- `cargo test -p leonida-core bench`: 3 passed (bench defaults).
- `cargo test -p leonida --bin leonida mods::`: 21 passed (including the source-tree `mods\` folder test).
- `cargo check -p leonida --bin leonida`: passed, 4 warnings (all in upstream code; none in `leonida-menu`).
- `cargo build --release -p leonida`: finished in 5m 19s with the same 4 warnings; `target\release\leonida.exe`
  (43,927,040 bytes) was copied to the bench root as `leonida.exe` (same SHA-256, 2026-12-24 16:27 local).
- `python -I tools/no-game-data/check_no_game_data.py`: passed.
- CPU previews rendered into a temp folder and viewed: `hud_preview` at 1080, English (`pastille.png`,
  `pastille-simple.png`, `pastille-lente.png`, `panneau.png`, `panneau-simple.png`, `panneau-pire.png`) and
  `preview` (`f4.png`). The panel and pill show the deep purple ground, the Victoria release wordmark in the
  panel header, lavender text, amber `24 fps` in the slow pill, red `18 fps` and amber warning bars in the
  worst-case panel; the F4 preview shows the wordmark, the `#271443` picked row and the pink edge. A temporary
  preview example (removed after the check) also rendered the F1 settings menu at 1920×1080, at 95% and 100%
  opacity: the header wordmark, the tabs with the retinted gradient underline, the rows panel, the picked row
  (`#271443` with the `#f3eaff` edge), a hovered row, the fields, switches, slider, segmented gauge, the
  memory / aside / detail cards and the footer all read correctly against the deep purple ground.

Results after the runtime packages and the F3/F1 release ports (2026-12-25):

- `cargo test -p larp-overlay`: 37 passed, 0 failed (the vendored crate's own tests).
- `cargo test -p leonida-gpu overlay::`: 59 passed, 1 ignored, 0 failed (F3 adapters, limiter words,
  pipelines, lows, frame-time windows, CPU/process sampling, compact/full view building).
- After the review pass: the compact graph keeps the last 12 s and the full panel's lows the last 60 s (two
  `Times` windows in `overlay/perf.rs`, as the release has them), `Full.ram` reads the game's private bytes
  (`process_memory().1`; the private working set walks every page on the present path), the old `hud.rs` F3
  paint is marked as the preview-only legacy look, and the test-only display helpers with their
  `allow(dead_code)` markers were removed. F1's last old-palette spots changed (group caption, VRAM bar fill
  in pink with amber only past the budget). `cargo test -p leonida-menu` stayed at 189 passed.
- `cargo test -p leonida-menu`: 189 passed, 0 failed (two F1 paint tests updated for the gradient ground and
  the pink switch).
- `cargo test -p leonida-hle settings::`: 197 passed, 1 failed, 6 ignored. The failure is
  `settings::extra::tests::a_budget_written_by_hand_is_shown_as_it_is`: it expects list entry 2 to be
  `6144 MB`, but this card's list has `8192 MB` there (the list follows the detected 11,264 MiB card). It
  is unrelated to the F1/F3 painting and was not changed.
- `cargo check --workspace`: passed (only pre-existing upstream warnings).
- `cargo build --release -p leonida` (after the review pass): finished in 3m 39s with the same 4 warnings;
  `target\release\leonida.exe` (44,546,048 bytes, SHA-256
  `97faf1d34eb417b0933a07e0efd651ea18e8ea74f7cd3e1954cbd485764a17fb`) was copied to the bench root as
  `leonida.exe` (same SHA-256, 2026-12-24 18:23 local). `./leonida.exe --version` prints `leonida 2.2.0`.
- `./leonida.exe fg-tools --json`: MFGUnlocker 1.7.3 found, `mfg_unlocker: true`, backend `streamline`.
- `python -I tools/no-game-data/check_no_game_data.py`: passed.
- CPU previews rendered into a temp folder and viewed (removed after): the release F3 compact and full views
  from `PerfView` (`larp-overlay` fonts and artwork): Victoria wordmark, `2.2.0`, `124 FPS / 60 real FPS`,
  `1280×720 to 1920×1080`, `DLSS 2x`, limiter text from the F1 words, frame-time graph, lows, GPU/CPU/this
  game/RAM/VRAM bars and `14 ready / In progress 2 building`. The F1 settings menu painted at 1920×1080:
  plum gradient, slanted white tabs, picked row ivory→lilac with dark ink and pink dot, ruled white rows,
  pink switches, slider, level gauge with arrows, outlined fields, right help with pink line and facts,
  boxed key hints and ghost/primary foot buttons.

Results after VISE support (2026-12-25):

- VISE 0.9.5 installed beside `leonida.exe` from the Victoria v0.2.0 release `bin/` (table above; byte-identical
  copies, `cmp` checked). `./leonida.exe --version` printed `leonida 2.2.0` and wrote `vise.log`:
  `vise_core bootstrap started; version=0.9.5; root=D:\Victoria-Mandy-Bench`, `loaded config from 'vise.ini':
  ... plugins_dir='plugins' scripts_dir='scripts'`, `loaded native map build='1.0.2.1' entries=6829`, and
  `loaded profile build='1.0.2.1' ... image_size=184995840 coff_timestamp=0x6AF783D4`. `xinput1_4.dll` in the bench
  root passes the launcher's proxy check (MZ, `vise_core_bootstrap`, wide `VISE_XINPUT_NO_BOOTSTRAP`); `plugins/`
  holds the four `.asi` files and `scripts/lib/` the 45 library files. `./leonida.exe fg-tools` still reports
  MFG Unlocker 1.7.3 on and backend `streamline` with the proxy loaded.
- Glass launcher: `cargo test --locked` in `launcher/victoria-glass`: 66 passed, 0 failed (the VISE tests now use
  the bench-root layout through `vise_dir(repo)`). `cargo check --locked`: passed with pre-existing unused-code
  warnings only (none in `mods.rs` or the VISE tab code). `cargo build --locked --release`
  finished in 2m 22s; the exe (14,168,064 bytes, SHA-256
  `7bbacfcf2b9f6bdf4a5b1821998701ef1f3b2ef67d02bbe17ad19c345c480026`) was copied to `Victoria Launcher.exe` and
  `launcher/victoria-glass/target/release/victoria-glass.exe` (same hash, 2026-12-24 20:38 local). The launcher was
  not opened, so the VISE tab and Master switch were not seen on screen.
- `python -I tools/no-game-data/check_no_game_data.py`: passed. VISE binaries and folders are git-ignored
  (`git check-ignore` on `xinput1_4.dll`, `vise_core.dll`, `vise.ini`, `vise.log`, `profiles/`, `plugins/`,
  `scripts/lib/`); `licenses/VISE_*.txt` are new untracked text files.
- Not verified: no game was started, so VISE loading its plugins in-game, its overlay and its Present hook, and the
  launcher's VISE tab on screen were not seen.

Results after saving the run log (2026-12-25):

- `launcher/victoria-glass/src/app.rs`: `save_log` builds `log_text` (the output lines, or the state note when nothing ran) and `write_launcher_log` writes it to `%LOCALAPPDATA%\Leonida\logs\launcher.log` (making the folder if missing); `open_logs` calls `save_log` and then opens the folder. A game run ends in `settle_game` (title closed), `stop_game` (STOP), or `close_requested` (launcher window closed during a run): each waits for the job's output readers (`Job::join_output` in `runner.rs`, which now stores the reader threads), drains the last lines through `collect_output`, and writes `launcher.log`. No folder opens then, except for a diagnostic run ended by the title closing (it calls `open_logs`). `start_play` clears the output buffer, so one file holds one run (preload lines when the preload ran, then the game's `> command` and runtime output).
- `cargo test --locked` in `launcher/victoria-glass`: 69 passed, 0 failed (3 new tests: `log_text` with output, `log_text` without output, and `write_launcher_log` writing the file into a temp folder).
- `cargo build --locked --release` (target dir `/d/Victoria/launcher/victoria-glass/target`): finished in 2m 42s; the exe (14,170,112 bytes, SHA-256 `2f49af4cbcd7e85f525897796b536520812b891c97da0fa3692f9500983f7e9b`, 2026-12-24 22:20 local) was copied to `Victoria Launcher.exe` and `launcher/victoria-glass/target/release/victoria-glass.exe` (same hash). The build logged the same 82 pre-existing dead-code warnings (none in the new code).
- `python -I tools/no-game-data/check_no_game_data.py`: passed.
- Not verified: the launcher was not opened and no game was run, so the write at the end of a real run, the file's contents from that run, and the buffer clear on PLAY were not seen.

Earlier results (kept for reference): the glass launcher `cargo test --locked` passed 66 tests and was built
on 2026-12-24; `pnpm check` / `pnpm test` passed on the legacy launcher before this update (85 files / 2008
tests); the runtime mod-load smoke test logged the bench defaults and `Mod MenyooDX12 loaded`.

Not verified here: the glass launcher was not opened in this update (its code is unchanged); no game was
started, so the live F1/F3/F4 overlays, the FPS pill over the game and Menyoo's F4 overlay were not seen; the
v2.2.0 first-start / prewarm (shader re-translation, 100,321 pipelines) was not run, and no GPU frame test
was run.

## Log comparison and base decision (2026-12-25)

### Matched-settings A/B: Mandy ahead

A controlled A/B followed the earlier plan: Mandy's `settings.ini` was rewritten to match the Larp settings, and
both bases ran on this PC (RTX 2080 Ti, driver 621.47) with matched settings. Per the user, the game time was set
with the trainer to exactly 12:33, with sunny weather, in both runs (Menyoo DX12 is loaded in both logs). Both
games were played by hand and closed cleanly; both logs are on disk.

| | Mandy bench (`leonida.exe` v2.2.0) | Larp release (`victoria.exe` v0.2.0) |
|---|---|---|
| Session (local, UTC−8) | 23:24:39–23:33:05 (8m26s) | 21:29:36–21:38:59 (9m23s) |
| Steady part compared | 23:25:43–23:33:05 (7m22s): 86 host samples, 87 frame-time windows | 21:33:52–21:38:59 (5m07s): 60 host samples, 60 frame-time windows |
| Logs | `%LOCALAPPDATA%\Leonida\logs\launcher.log`; bench root `RTXMFG-leonida-C3AFE9C28B4342C1.log` | `%LOCALAPPDATA%\Victoria\Larp\logs\play-20261225-052936-402.log`; `bin\RTXMFG-victoria-40FFF4D367E9CC57.log` |
| Injector | MFG Unlocker 1.7.3 (`mfg\MFGUnlocker.dll`); VISE 0.9.5 | MFG Unlocker 1.7.2 (`%LOCALAPPDATA%\darner\mfg-unlocker`); VISE 0.9.5 |
| Settings | 31 of 151 options set. Of Larp's 30 listed options, 29 match; only `frame_rate` differs: `unlimited` (165 Hz monitor cap) vs `165`. Both files also set `first_person = off`; Larp's log does not list it. | 30 of 118 options set (its file also has `first_person = off`, not listed) |
| DLSS / FG | 1920×1080, DLSS quality, preset K (render 1280×720), DLSS FG 3x, Reflex boost | same |
| Real fps, steady | avg **24.66**, median **24.35**, range 19.8–31.2 | avg **19.67**, median **19.50**, range 15.8–31.4 |
| Gap | **+25.4% avg, +24.9% median** | — |
| Draw load, steady | avg 5,821 draws/frame; 23.84 fps at 6,000–6,999 draws, 22.67 at 7,000+ | avg 6,309 draws/frame; 19.48 fps at 6,000–6,999 draws, 18.43 at 7,000+ |
| Frame time, steady | window median avg 37.6 ms; 95th avg 60.7; 99th avg 80.7 (max 146.7); longest avg 102.7 ms (max 388.9) | window median avg 47.9 ms; 95th avg 74.7; 99th avg 94.6 (max 133.0); longest avg 105.1 ms (max 172.2) |
| Frames over 100 ms, steady | 49 (6.6/min), 0 over 1 s | 62 (12.1/min), 0 over 1 s |
| Shown fps (3x FG) | 77.3 shown at 25.8 real (last status sample, 23:32:57) | ≈59 (3 × 19.7) |
| Startup | DLSS SR feature made at 51 s (23:25:30.9); first in-world sample at 58 s (23:25:38) | DLSS SR feature made at 66 s (21:30:43.2); first in-world sample at 73 s (21:30:49.6) |
| Card memory, last steady line | 7,230 of 10,259 MB own, 1,070 MB shared (steady avg 7,002 / 1,064) | 7,313 of 10,259 MB own, 1,380 MB shared (steady avg 7,277 / 1,379) |
| Warnings / errors | 63 WARN, 0 ERROR (breakdown below) | 104 WARN (93 × "Frame rate over 100.00ms" + 11 load/setup notes), 0 ERROR |
| Exit | Clean (`window closed` → `title: ending (suspended)`) | Clean (`window closed` → `title: ending (suspended)`) |

Method: in-world samples are host frame lines with 1,500 draws/frame or more. The steady part starts once the world
is loaded and the inputs settle: for Mandy at the 23:25:43 window (after the FG off/on at 23:25:40–42), for Larp at
21:33:52 (after the last FG toggle at 21:33:51). Mandy's fps, frame times and over-100 ms counts come from its own
host frame lines and `frame times over ... s, N frames: median ...; N over 100 ms, N over 1 s` lines; Larp's fps and
frame times come from its host frame lines and `times between presents over ... frames` lines, and its over-100 ms
count comes from Streamline's "Frame rate over 100.00ms" warnings. The draw bands check the same scene weight on
both sides.

Mandy's 63 warnings: 50 × Streamline "Frame rate over 100.00ms", 4 × other Streamline notes (slGetData, backbuffer
extent, clone alignment, flip feedback), 2 × `shader-replace` folder missing, 2 × MFG Unlocker RTX 20/30 notes,
1 × title-start freeze (frame 377 took 2,205 ms), 1 × `rpcrt4.dll` refused, 1 × no `controls.ini`, 1 × host view
heap null slots, 1 × host buffers not in mapped card memory. No pipeline misses; 5,299 pipelines came from their
blobs in 45.4 s. Larp's 104 warnings are the 93 "Frame rate over 100.00ms" ones plus 11 load/setup notes: 5 other
Streamline notes (3 × flipMetering, d3d12 alignment, backbuffer extent), 2 × `larp_gpu::queue` at load, 1 MFG
Unlocker RTX 20/30 note, 1 `rpcrt4.dll` refused, 1 SDL3.dll missing, 1 host view heap null slots. Its last 5 s
Reflex breakdown: sim 49.3 ms, submit 43.7, driver_present 47.5, queue 54.6, gpu 52.6 (avg); Mandy's runtime logs
no latency breakdown.

Entry and startup hitches: Mandy logged one 1,444.8 ms frame in the world-entry window (23:25:33) and a 388.9 ms
frame when Streamline FG was re-created at 23:32:57 (the input switched from pad to keyboard). Larp logged a
1,491.7 ms frame at 21:30:44 and a 1,128.6 ms frame at 21:30:49 around world entry, with Streamline FG switched off
and on again 22 times between 21:31:31 and 21:33:52 before the steady part.

**Verdict: Mandy is ahead. Switch the main base back to Mandy.** With matched settings, the same game time
(12:33) and the same sunny weather, Mandy's in-world frame rate is about 25% higher (avg 24.66 vs 19.67 fps;
median 24.35 vs 19.50 fps), its 99th-percentile frame time is 14 ms lower (80.7 vs 94.6 ms), and it has about half
the over-100 ms frames (6.6 vs 12.1 per minute). The gain holds in every draw band (+22–23%), so scene weight does
not explain it. That clears the fps and frame-time margins of the earlier bar ("a controlled A/B shows the Larp base
more than ~10% slower in median in-world fps, or clearly worse 99th-percentile frame time, than Mandy under the
same settings, scene and unlocker, with both logs saved") by a wide margin. MFG Unlocker only handles frame generation, so the one-version difference (Larp 1.7.2, Mandy
1.7.3) does not change raw fps and is not a limit here; no confirming unlocker run is needed.

Limits of the A/B: the runs were played by hand, so the scene load differed (avg 5,821 vs 6,309 draws/frame; the
draw bands above control for it), and the two runs were two hours apart. Neither is likely to account for a 25%
gap. MFG Unlocker is only needed for frame generation; the one-version difference (Larp 1.7.2, Mandy 1.7.3) does
not affect raw fps.

### Plan: switch the main base back to Mandy

The Mandy bench becomes the main line again. The Larp checkout (`D:\Victoria`) and the v0.2.0 release folder stay on
disk as the frozen comparison runner. Nothing is deleted; all fork work, branches and local binaries stay. No
commit, push or release cut is part of the switch.

Status (2026-12-25): step 1 (freeze and docs) and step 3 (carry over from Larp) are done, and the user's test run
confirmed them in-game. The current build is still the test build (step 2). Step 5 has a written plan (below);
steps 4 (rename), 5 assembly (packager not written) and 6 (Mandy gaps) remain.

1. **Record the decision and freeze the old main line.**
   - `BENCH.md` (this section) is the decision record. The docs that pointed at Larp as the main line are updated
     (see Switch progress): `D:\Victoria\AGENTS.md`, `D:\Victoria\docs\README.md`, `D:\Victoria\README.md`, and
     the v0.2.0 release `AGENTS.md` and `README.md`.
   - `D:\Victoria` and `D:\Victoria-LARP-Windows-x64\Victoria-v0.2.0-win64\Victoria-v0.2.0-win64`: no new features or
     runtime work. Keep the checkout (`victoria-base`, commit `f303abce8`), the release binaries and
     `%LOCALAPPDATA%\Victoria\Larp` (settings, saves, logs). Fix only what the comparison runner needs.
2. **Make the Mandy bench the build and run target.**
   - Runtime: `cargo build --release -p leonida`, then copy `target\release\leonida.exe` to the bench root
     (Mandy v2.2.0; `./leonida.exe --version` prints `leonida 2.2.0`).
   - Launcher: `launcher/victoria-glass` (Mandy commands) → `Victoria Launcher.exe` at the bench root;
     `cargo test --locked` there.
   - Checks: the commands in Build and checks, `./leonida.exe fg-tools --json` (MFGUnlocker 1.7.3, backend
     `streamline`), and `python -I tools/no-game-data/check_no_game_data.py` after any edit. Step 4 later changes
     these names to `victoria.exe` and `VICKI_*`; until then they keep the `leonida` names.
   - Profiles stay separate: `%LOCALAPPDATA%\Leonida` for Mandy, `%LOCALAPPDATA%\Victoria\Larp` for Larp. Do not
     migrate or delete either.
   - Launcher settings are shared: both glass launchers (the bench and the Larp release) read and write the same
     `%APPDATA%\Leonida\launcher.json`. Back it up before the switch; a folder or command setting changed in one
     launcher shows up in the other. Step 4 moves the bench launcher to `%APPDATA%\Victoria\launcher.json`.
3. **Bring over what Larp has and Mandy lacks.** All local copies; none goes into a commit:
   - `shader-replace\` → bench root beside `leonida.exe`. Mandy's log warns twice that the folder is missing and runs
     without ray-traced shadows and reflections. The bench's own v2.2.0 build output, `target\shader-replace`
     (381 files: 254 top-level, of which `made-files` and `shadow-atlas-layout` are metadata; `heap-2097152\` 101,
     `raw\` 11, `raw\heap-2097152\` 11, `title-ambient\` 2, `nvidia-od\` 1 + 1), was copied to the root. It matches this
     build and has the marks, promoted `.cbvs/.srvs/.tsrvs/.tuavs` files and variant folders the loader reads. The
     Larp release `bin\shader-replace` was copied first and compared, then replaced: it is a different build (322
     files: 164 top-level, `heap-2097152\` 92, `intel\` 26 + 26, `rt-counts\` 6 + 6, `nvidia-od\` 1 + 1), lacks
     `shadow-atlas-layout`, `made-files`, `raw\`, `title-ambient\` and the promoted files, and 252 of the compiled
     files differ; with it Mandy's loader would skip the files of the 7 old shadow-atlas programs and replacements
     that need promoted bindings could be refused at first use. `/shader-replace/` is in `.gitignore`.
   - `ViceHook.dll` (0.28.1, in the Larp release `bin\mods\`) → bench `mods\`, with its notice in
     `licenses\ViceHook_NOTICE.txt`; add it and `ViceHook.log` to `.gitignore`.
   - `controls.ini` (Larp release root) → bench root; it removes the "no controls.ini found" warning.
   - The bench keeps its own settings: F1 menu (151 options), Menyoo on F4, the matched `settings.ini`,
     `LEONIDA_MENU=0`, VISE 0.9.5 in the root, and the four bench env defaults (`LEONIDA_ALIAS_SHARE`,
     `LEONIDA_KEPT_MIPS_MB`, `LEONIDA_DRIVER_CACHE_TRIM`, `LEONIDA_MENU`). Larp's `LARP_PACK_COPIES` and
     `LARP_OPT_RECORD_PRIORITY` have no Mandy switch (see Tuning defaults); leave them out unless a measurement
     asks for them.
   - Left on Larp unless asked: OptiScaler, XeSS, DittoSR, `fakenvapi`, `victoria-diag.exe`, `relay\`, the F10
     settings menu, the `startup-report` subcommand (Mandy's `leonida.exe` has no `startup-report`; `zip-logs` and
     `recommend` are its nearest tools) and the Reflex latency breakdown in the log.
4. **Rename the fork to Victoria, with `VICKI_*` launch flags.** The user has permission from both dev teams to do
   this in this fork, to keep it streamlined, organized and easy to find. Do it on the Mandy bench (the new main
   base) after the base switch; the frozen Larp checkout keeps its `LARP_*` names as the comparison runner, and
   anything carried over from it takes the new names. Rebuild and run the checks after the pass.
   - **Launch flags:** every launch flag the bench reads becomes `VICKI_*`: today's `LEONIDA_*` names (for example
     `LEONIDA_ALIAS_SHARE` → `VICKI_ALIAS_SHARE`, `LEONIDA_GAME_DIR` → `VICKI_GAME_DIR`, `LEONIDA_DATA_DIR` →
     `VICKI_DATA_DIR`, `LEONIDA_CACHE_DIR` → `VICKI_CACHE_DIR`, `LEONIDA_MENU` → `VICKI_MENU`) and any `LARP_*` name
     carried over from the Larp side (`LARP_ALIAS_SHARE` → `VICKI_ALIAS_SHARE`, `LARP_PACK_COPIES` →
     `VICKI_PACK_COPIES`, `LARP_OWNED` → `VICKI_OWNED`). The frozen Larp checkout keeps its `LARP_*` names as the
     comparison runner. The `MANDY_*` flags (`MANDY_LAUNCHER`, `MANDY_SOURCE_TREE`, `MANDY_DUO_*`) become `VICKI_*`
     too. The bench has about 1,028 unique `LEONIDA_*` names (about 4,900 mentions in `apps/` and `crates/`). Update
     the code that reads them and its tests, the four bench defaults (`crates/leonida-core/src/bench.rs`, called
     first in `apps/leonida/src/main.rs`), the glass launcher (`runner.rs` strips inherited `LEONIDA_*`;
     `commands.rs` validates the Advanced field and sets `LEONIDA_GAME_DIR`, `LEONIDA_DATA_DIR`, `LEONIDA_CACHE_DIR`
     and `LEONIDA_LOG`; `settings.rs` holds the default folders), `docs/environment-variables.md`, and the log,
     warning and help lines that name a flag. No `VICKI_*` flag exists today (the only "Vicki" in the tree is the
     title's character in the F4 trainer; leave that alone). Because 255 flag suffixes exist on both sides (for
     example `ALIAS_SHARE`, `DLSS_PRESET`), check that a carried-over `LARP_*` flag means the same as the bench's
     flag with that suffix before renaming it.
   - **Executable, app and crates:** `apps/leonida` and the `crates/leonida-*` crates get Victoria names, and
     `leonida.exe` becomes `victoria.exe` (workspace package and bin names, `--version` and help text, the
     "Mandy's leonida.exe was not found" error and the runtime label "Mandy 2.1.4 bench" in `commands.rs` and
     `pages.rs`). All `use` paths, `Cargo.toml`, `Cargo.lock` and tests follow: about 8,300 lines in `apps/`,
     `crates/` and the glass launcher source name Leonida or leonida.
   - **Folders and profiles:** `%LOCALAPPDATA%\Leonida` → `%LOCALAPPDATA%\Victoria` (data, cache, logs,
     `logs\launcher.log`, `mods`), `%APPDATA%\Leonida\launcher.json` → `%APPDATA%\Victoria\launcher.json` (bench
     launcher `settings.rs`), the old `%APPDATA%\app.mandy.launcher` config import, and the default-path hints in
     the launcher pages. With the game and launcher closed, copy the existing settings, saves and launcher config
     into the new folders and keep the old folders as a backup; do not delete user data.
   - **Text and docs:** window title, launcher pages and labels (they still say "Mandy 2.1.4 bench", "Mandy's
     leonida.exe", "Default: %LOCALAPPDATA%\Leonida\data", `LEONIDA_CACHE_DIR=...` and similar), menu and HUD
     strings, log messages, `README.md`, `AGENTS.md`, `BENCH.md`, comments and file headers (about 320 lines say
     Mandy in `apps/`, `crates/` and the launcher source). Keep "Mandy" only where it is the upstream project
     credit or the base record (for example "based on Mandy v2.2.0", the upstream licence and base commit notes),
     and keep the title's own in-game names where "Leonida" is the game's place name, not the fork's.
   - **Checks:** the bench build and tests in Build and checks, `cargo test --locked` in `launcher/victoria-glass`,
     `python -I tools/no-game-data/check_no_game_data.py`, `./victoria.exe --version` and `./victoria.exe fg-tools
     --json`; then one game run to see the `VICKI_*` flags, the new settings folder and `launcher.log`. Do not
     commit.
5. **Release packaging (new work; the bench has no packager).** Plan written: see "Release package plan (step 5)"
   below. It keeps the bench root layout (after step 4: `victoria.exe`, `Victoria Launcher.exe`, runtime packages,
   VISE, `mods\`, `shader-replace\`, docs and licences) and builds a new package with a packager script, release
   docs and a full `SHA256SUMS.txt`. Do not overwrite the v0.2.0 Larp package or patch its manifest.
   The release docs must use the renamed names from step 4: `victoria.exe` v2.2.0, F1 settings, F3 HUD, F4 Menyoo,
   `%LOCALAPPDATA%\Victoria`, `VICKI_*` switches, and the glass launcher built from the bench.
6. **Close Mandy's gaps the log shows.**
   - No MFG Unlocker retest (see the verdict: it is only needed for frame generation, so 1.7.2 vs 1.7.3 does not
     change raw fps).
   - On Mandy: check `shader-replace` after step 3 (done: works); look at the 2,205 ms title-start freeze, the
     1,444.8 ms world-entry frame, the 388.9 ms frame when FG is re-created (on a focus regain; in the A/B an
     input-device change came with it), and the 6.6 over-100 ms frames per minute in steady play.
   - Restore the user's own look when wanted: the A/B reset `reflection_quality` (was `medium`), `anisotropic_16`
     (was `off`), `frame_warp` (was `on`), `neural_intensity` (was `0.5`), `color_saturation` (was `1.1`),
     `color_clarity` (was `0.4`) and `color_sharpness` (was `0.3`) to default. `settings.ini.before-ab` in the same
     data folder holds the pre-A/B file; copy those values back with the game closed or set them in F1. Keep the
     matched file for further A/B runs.
7. **What does not change.** Both folders keep their branches and uncommitted work (`victoria-mandy-bench` on Mandy
   v2.2.0 tag `7e1d36f8c`; `victoria-base` in `D:\Victoria`). The earlier "keep the Larp base" plan is withdrawn;
   the matched A/B above clears its fps and frame-time margins.

### Release package plan (step 5)

Written 2026-12-25; the packager is not written yet. It runs after step 4, so all names below are the renamed ones
(`victoria.exe`, `%LOCALAPPDATA%\Victoria`, `VICKI_*`). The frozen v0.2.0 Larp package is not touched.

**Package**
- Name: `Victoria v2.2.0` (the renamed runtime's `--version`). Build folder: a new, empty
  `D:\Victoria-Release\Victoria-v2.2.0-win64\`, holding the package folder `Victoria-v2.2.0-win64\`, the zip
  `Victoria-v2.2.0-win64.zip` and a `SHA256SUMS.txt` for the zip. The layout is the bench root layout (runtime and
  packages beside the launcher), not the v0.2.0 `bin\` layout.
- Size before zipping: about 688 MB, or about 412 MB without `dlss-nr-compat\` (276 MB). Other large files: `dlss\`
  115 MB, `fsr\` 87 MB, `pipeline-recipes.bin` 60 MB, `victoria.exe` 45 MB, `mfg\MFGUnlocker.dll` 16 MB,
  `shader-replace\` 14 MB, `Victoria Launcher.exe` 14 MB, `mods\MenyooDX12.dll` 13 MB.
- Launcher root (done in step 4): `is_install_root()` in `launcher\victoria-glass\src\main.rs` accepts a source
  checkout (`.victoria-root` and `apps\victoria\src\main.rs`) or a shipped folder (`victoria.exe` and
  `Victoria Launcher.exe` side by side), and `VICTORIA_HOME` still overrides it. Unit tests cover both shapes. A
  start from another working directory still needs the clean-folder check.

**What goes in (allowlist: the packager copies named paths, not the folder minus ignores)**
- Root: `victoria.exe`, `Victoria Launcher.exe` (the package entry; no `Launcher.bat` is shipped, and the dev
  `Launcher.bat` with the Rust build fallback stays in the repo only), `victoria-icon.ico` (copy of
  `assets\victoria-icon.ico`), `pipeline-recipes.bin`, `SDL3.dll`, `controls.ini`.
- Runtime packages beside the exe: `dlss\` (3 DLLs), `streamline\` (6 DLLs), `mfg\MFGUnlocker.dll`, `fsr\` (3
  DLLs), `dlss-nr-compat\nvngx_dlssnr.dll`, `d3d12\D3D12Core.dll` and `d3d12\d3d12SDKLayers.dll`.
- Shaders: `shader-replace\` (the bench's own build, 381 files; byte-identical to `target\shader-replace`).
- VISE 0.9.5: `xinput1_4.dll`, `vise_core.dll`, `vise.ini` (default), `vise-bundle.json`, `VISE-README.md`,
  `profiles\` (2 JSON files), `plugins\` (the 4 VISE `.asi` files, `mandy-love.asi`, `protagonist-swap.ini`; no
  `.log`), `scripts\lib\` (45 files).
- Trainer: `mods\MenyooDX12.dll` (Victoria reskin), `mods\MENYOO-LICENSE.txt`, the 5 VISE Lua mod folders in `mods\`
  (`autopilot`, `example_lua`, `gate_driver`, `victoria_benchmark`, `speedometer`), `menyooStuff\` (Fonts, Headers,
  Sounds, Themes, languages, plugins, scripts, `menyooConfig.ini`, `version.txt`; no `.log`), `mods\ViceHook.dll`
  (0.28.1).
- Launcher art and UI text: `assets\` (5 files: game logo, 2 Victoria icons, logo, wordmark) and
  `tools\launcher_i18n\` (`de.json`, `es.json`, `fr.json`, `pt.json`: copied from `D:\Victoria\tools\launcher_i18n`
  in step 4 and renamed; without them the launcher falls back to English).
- Docs and licences: the package gets its own `README.md` and `AGENTS.md` (release texts kept under `tools\release\`,
  in the v0.2.0 release style; the bench dev `README.md`, `AGENTS.md` and `BENCH.md` stay repo docs and do not ship),
  `RELEASE.txt`, `BUILD.txt`, `SHA256SUMS.txt` (written last), `LICENSE` (GPL-3.0), `THIRD-PARTY-NOTICES.txt`,
  `licenses\` (`OFL-Archivo.txt`, `VISE_LICENSE.txt`, `VISE_Luau_LICENSE.txt`, `VISE_vicehook_LICENSE.txt`,
  `ViceHook_NOTICE.txt`), and the user pages of `docs\`: `setup-and-quickstart.md`, `controls-and-input.md`,
  `controls.example.ini`, `frame-generation.md`, `recommended-settings.md`, `mod-menu.md`, `lua-modding.md`,
  `troubleshooting-and-crashes.md`, `environment-variables.md`, `faq.md`, `releases.md`, `credits.md`, `licenses\`.
  Step 4 renamed these pages and rewrote them for the fork's root layout; the packager checks them again before shipping. Out: `launchers\`, `mandy-restore.md`, `where-is-mandy*`,
  `launcher-message*`, `online.md`, and the dev pages (`architecture.md`, `design.md`, `asset-policy.md`,
  `backlog-maintenance.md`, `dstorage-submit-benchmark.md`, `pipeline-recipes.md`, `shader_passes.md`,
  `superpowers\`).
- Licence texts for the bundled third-party DLLs (today only the bench's own texts are present): copy from the
  v0.2.0 release `bin\D3D12\LICENSE.txt` and `LICENSE-CODE.txt` (Agility SDK), `bin\streamline\license.txt`,
  `3rd-party-licenses.md`, `reflex.license.txt`, `nvngx_dlss.license.txt`, `bin\Licenses\FidelityFX_v2_LICENSE.md`
  (FSR). No licence text exists in the bench or the release for `MFGUnlocker.dll` and `SDL3.dll`: get their terms
  before the first cut.
- Source: `launcher\victoria-glass\` and `launcher\rust-glass\` without `target\` (the launcher's source, as the
  v0.2.0 release ships it). The runtime is GPL-3.0 too and the fork branch is not published yet, so the package
  carries `source\Victoria-v2.2.0-source.zip` (`apps\`, `crates\`, `shaders\`, `locales\`, `mods\`,
  `launcher\src\assets\fonts\`, `Cargo.toml`, `Cargo.lock`, `.cargo\`, `rust-toolchain.toml`, minus game data).
  `mods\` and the fonts are needed: `crates\victoria-lua\src\files.rs` embeds the `mods\autopilot` and
  `mods\speedometer` Lua mods and `crates\victoria-menu\src\embedded.rs` embeds fonts from
  `launcher\src\assets\fonts\` at build time. When the fork branch is published, `BUILD.txt` names its commit and
  `RELEASE.txt` its URL instead.

**What stays out** (everything not in the allowlist; the non-obvious ones)
- Source and build files: `apps\`, `crates\`, `shaders\`, `locales\`, `target\`, `.git\`, `.github\`, `Cargo.*`,
  `.cargo\`, `rust-toolchain.toml`, `tools\` except `tools\launcher_i18n\`, the legacy Tauri launcher (`launcher\src`
  except the fonts the source zip needs, `launcher\src-tauri`, `launcher\node_modules`, `launcher\package.json`),
  `d3d12\scripts\`, `scripts\build_dist_pgo.ps1`, `scripts\play-d3d12.ps1`, `BENCH.md`, `CONTRIBUTING.md` and the
  docs left out above.
- Logs and run state: every `*.log`, `RTXMFG-*` (`*.previous*.log`, `RTXMFG-Universal.status.json`),
  `RTX40MFG-UI*.ini`, `game-folder.txt`, settings, caches, saves.
- Pristine files: the game rewrites `menyooStuff\menyooConfig.ini` at exit (only its mtime changes; the content stays
  the reskin default, `open_key = 115`). The packager pins the SHA-256 of `menyooConfig.ini` and the other defaults
  and fails if the content drifted.

**How it is assembled** (new `tools\release\package.py`, standard-library Python, like the Larp
`scripts\package-victoria.py`; `tools\release\README.md` holds the commands)
1. Preconditions: post-step-4 tree; `victoria.exe` equals `target\release\victoria.exe`; `Victoria Launcher.exe` is
   newer than its sources; `shader-replace\` equals `target\shader-replace` and its `made-files` list is complete;
   pinned hashes match for every third-party payload (D3D12, DLSS, Streamline, MFG Unlocker, FSR, DLSS NR, SDL3,
   Menyoo, ViceHook, VISE, plugin `.asi` files, `controls.ini`); `check_no_game_data.py` passes; the output folder
   does not exist yet.
2. Make `<out>\Victoria-v2.2.0-win64\`; copy the allowlist; fill the release `README.md` and `AGENTS.md` from
   `tools\release\`; write `RELEASE.txt` and `BUILD.txt` (base commit `7e1d36f8c`, fork state and build date, version,
   binary hashes); copy the launcher source, the source zip and the licence texts.
3. Check the stage before hashing: every required path present; no forbidden path or name; `MZ` header on every exe
   and DLL; `shader-replace` count 381 and every `made-files` entry present; no `settings.ini`, `game-folder.txt`,
   logs or `launcher.json`.
4. Write `SHA256SUMS.txt` last, covering every file in the folder except itself (sorted, upper-case hex, `\` paths,
   two spaces - the v0.2.0 format). Zip the inner folder to `<out>\Victoria-v2.2.0-win64.zip`; write
   `<out>\SHA256SUMS.txt` with the zip's hash. (The v0.2.0 manifest was written before two files changed; generating
   it last and verifying it afterwards is the fix.)
5. `--verify <folder|zip>`: recompute every hash, list missing and extra files, compare the zip entries with the
   folder. The release is not ready while `--verify` fails.

**How it is checked**
- In the repo: the build and test commands in Build and checks, `check_no_game_data.py`, `./victoria.exe --version`
  (`victoria 2.2.0`) and `./victoria.exe fg-tools --json` on the root build (not inside the stage: running the exe
  there writes `vise.log`).
- On the package: `--verify` passes on the folder and the zip; extract the zip to a new temp folder and run
  `--verify` there too; the manifest lists every file; the file count and total size go into `Switch progress`.
- Clean-folder run (the user; agents do not start the game): extract the zip into an empty folder, run
  `Victoria Launcher.exe`, check the launcher opens, start the title from it, check F1 (settings), F3 (HUD), F4 (Menyoo), a short walk and
  drive, close with Alt+F4. Also start `Victoria Launcher.exe` from another working directory (a shortcut with a
  different "Start in", or `cmd /c start` from `C:\`) so the root check is exercised, and check that the language
  picker shows the translated strings. In `%LOCALAPPDATA%\Victoria\logs\launcher.log`: `victoria.exe` 2.2.0 and its
  hash, `shader replacements: folder read ... refused=0`, `loaded custom controls.ini`, `mod ViceHook loaded`, `mod
  MenyooDX12 loaded`, `MFG Unlocker loaded`, `%LOCALAPPDATA%\Victoria` paths, no "folder is missing" or "no
  controls.ini" warning, no error, clean exit. Also check that the package runs with the bench and Larp folders
  absent (rename them for the run, or use another PC).
- Record the result in `Switch progress`; then the package can be offered as the release.

**Choices to confirm before the first cut**
- Version label `v2.2.0` (the binary's version) or `v0.3.0` after the Larp `v0.2.0`.
- Keep `dlss-nr-compat\` (276 MB) or ship without it (about 412 MB).
- Publish the fork branch (URL + commit in the docs) or ship the source zip.

### Switch progress (2026-12-25)

- **Step 1, freeze and docs: done.** `D:\Victoria\AGENTS.md`, `D:\Victoria\docs\README.md` and
  `D:\Victoria\README.md` now call the Larp checkout the frozen comparison runner and point to this bench as the
  main base. The v0.2.0 release `AGENTS.md` and `README.md` carry the same freeze note, with the bench described as
  the Mandy v2.2.0 main base (not v2.1.4). No Larp runtime, launcher or release binary changed; the release manifest
  (`SHA256SUMS.txt`, `BUILD.txt`, `RELEASE.txt`) was not touched.
- **Pre-existing release manifest mismatch:** in the frozen v0.2.0 release, `SHA256SUMS.txt` (2026-12-24 12:25) lists
  older hashes for `Victoria Launcher.exe` (file 13:52) and `Play-Victoria.cmd` (file 13:40): entries `D6990CD6…`
  and `B4288C06…`, files `6429845a…` and `7c6eca8b…`. The other four entries match. This was so before this step;
  the manifest was not edited. Regenerate it before this package is reused as a reference.
- **Step 3, carry over: done.** From the frozen v0.2.0 release, byte-identical (`cmp`): `mods\ViceHook.dll` (0.28.1,
  2,610,176 B, SHA-256 `da4a5764db08ca018e5f50c747fec3d836994f03fd14404fa42aca9a755d5ad4`), `controls.ini` (943 B,
  SHA-256 `1f9c0e41b97d9b7f85ab93473e1ca704c46fd9eab083985e59c8eb6c30f3f5ec`) and
  `licenses\ViceHook_NOTICE.txt` (the `ViceHook.dll` licence text is already tracked at `docs/licenses/ViceHook.txt`;
  it is identical, so no second copy was kept). `shader-replace\` at the root is Mandy's own v2.2.0 build output
  from `target\shader-replace` (381 files, 14 MB, byte-identical to it); see step 3 for why the Larp release copy was
  not kept. `.gitignore` lists `/shader-replace/`, `/controls.ini`, `/mods/ViceHook.dll` and `/mods/ViceHook.log`.
- **Step 4, Victoria names and `VICKI_*` flags: done (2026-12-25).** Renamed: `.victoria-root`; `apps/leonida` →
  `apps/victoria`; the 17 `crates/leonida-*` crates → `crates/victoria-*` (134 `crates/victoria-coop/leonida_*.rs`
  → `victoria_*.rs`); `mods/leonida_benchmark` → `mods/victoria_benchmark`; `tools/leonida_launcher.py` →
  `tools/victoria_launcher.py`; `leonida.exe` → `victoria.exe` (package `victoria`; `./victoria.exe --version`
  prints `victoria 2.2.0`); every `LEONIDA_*` and `MANDY_*` switch → `VICKI_*` (`.cargo/config.toml`
  `VICKI_SOURCE_TREE`, `VICKI_LAUNCHER`, `VICKI_DUO_*` test switches); `%LOCALAPPDATA%\Victoria` and
  `%APPDATA%\Victoria\launcher.json`. `tools\launcher_i18n\` (`de`, `es`, `fr`, `pt`) copied from
  `D:\Victoria\tools\launcher_i18n` and renamed. Old `%LOCALAPPDATA%\Leonida` and `%APPDATA%\Leonida` copied to
  the new folders with the launcher and game closed (file counts equal: cache 109,233, d3d12 48, data 40, logs 1;
  `settings.ini` and `launcher.json` byte-identical); old folders kept as backup. Two old names are kept on
  purpose: the vendored `crates\larp-overlay` crate keeps `Theme::LEONIDA`/`"leonida"`, and the dstorage cache
  magic stays `leonida dstorage` so existing caches stay valid. Launcher: `is_install_root()` accepts a checkout
  (`.victoria-root` + `apps\victoria\src\main.rs`) or a shipped folder (`victoria.exe` beside
  `Victoria Launcher.exe`), with two unit tests; the UI, About and Credits labels say Victoria v2.2.0; the
  missing-exe error and log text say Victoria. Runtime labels: startup log `Victoria: victoria build …`, title
  suffix ` | Victoria …`, NVIDIA profile `Victoria (shader heap)` with `--remove` also cleaning the old
  `Mandy (shader heap)` and `Leonida (shader heap)` profiles, `Victoria Trainer, Victoria {}`, the Streamline
  notice, co-op invite and settings export; `SUPPORTED_GPUS` and the low-commit help point at
  `docs/troubleshooting-and-crashes.md`; locales say Victoria. Kept as base record: upstream Mandy credit and
  comments, the legacy `%APPDATA%\app.mandy.launcher` import, `mandy-love.asi`, title characters (Mandy, Vicki) and
  `South Leonida Real Estate`. Docs: README, AGENTS, releases, setup, FAQ, mod-menu, lua-modding, frame-generation,
  environment-variables, controls example and troubleshooting renamed (upstream links kept); `BENCH.md` history is
  left as written. Release plan: `Launcher.bat` dropped from the package; the entry is `Victoria Launcher.exe`.
- **Step 4 checks (2026-12-25):** `cargo check -p victoria --bin victoria` passed (4 warnings, all upstream);
  `cargo build --release -p victoria` finished in 5m 52s; `target\release\victoria.exe` = root `victoria.exe`
  (44,334,080 B, SHA-256 `cde1e33f5dd73f39ddf9201e14447f6458debd22ff223598930fb1f1facdfbdc`, 03:01 local);
  `./victoria.exe --version` → `victoria 2.2.0`; `./victoria.exe fg-tools --json` → MFG Unlocker 1.7.3, backend
  `streamline`, exit 0; `target\shader-replace` = root `shader-replace` (381 files, `diff -rq` clean).
  `cargo test -p victoria-menu`: 189 passed, 0 failed; `cargo test -p victoria-gpu nvprofile`: passed;
  `cargo test -p victoria-core bench`: 3 passed; `cargo test -p victoria --bin victoria mods::`: 21 passed;
  `cargo test -p victoria-hle settings::share`: 14 passed (one test fixture path shortened for `victoria`);
  `cargo test -p larp-overlay`: passed; `cargo test -p victoria-gpu overlay::`: 59 passed, 1 ignored (one transient
  failure did not repeat). Launcher: `cargo test --locked` in `launcher/victoria-glass`: 71 passed, 0 failed
  (2 new root tests); release build 2m 50s; `Victoria Launcher.exe` 14,170,624 B, SHA-256
  `795edd78ff18bdd3119794e642cc34b8897f0bccb05f18888d940765f0f18ed5` (02:53), same copy in
  `launcher\victoria-glass\target\release\victoria-glass.exe`; `python -I tools/no-game-data/check_no_game_data.py`:
  exit 0. Not verified: the launcher UI was not opened and the game was not run with `victoria.exe` (next: the
  user's run); the shipped-folder root check is unit-tested only. Old root `leonida.exe` (step 2 build) is kept
  beside `victoria.exe`; the release allowlist takes only `victoria.exe`.
- **Step 4 fix pass (2026-12-25, after the auditor pass):** the single auditor run named defects that the first
  build still had; fixed and rebuilt. Code: `victoria-hle/src/modules/gameinput.rs` stand-in device id
  (`id[..7]` -> `id[..8]`; 18 gameinput tests panicked before, `modules::gameinput::` now 340 passed, 0 failed);
  `apps/victoria/src/header.rs` build line spacing (7 spaces, column matches the test);
  `victoria-core/src/title_code.rs` test fixture restored to `leonida--of ours--!!` (synthetic name, the shape
  test pins it); `victoria-gpu/src/planes.rs` keeps the inline shader macro `LEONIDA_GRADE` so the pinned
  FNV-1a shader hashes stay valid (internal macro text only); `tools/shader-replace/` (skipped by the rename
  script) renamed (`ambient.py`; `python -I tools/shader-replace/test_ambient.py`: 11 OK); launcher user
  strings no longer say "bench" ("mods folder beside victoria.exe", "install folder", "Install mods", "Open
  install folder"). Docs: `setup-and-quickstart.md` rewritten for the fork's root layout (launcher, console
  profiles `series-s`/`series-x`, `%LOCALAPPDATA%\Victoria`, `%APPDATA%\Victoria`); `faq.md`,
  `controls-and-input.md`, `environment-variables.md`, `troubleshooting-and-crashes.md`, `controls.example.ini`
  and `mod-menu.md` fixed for the launcher, `controls.ini`/`settings.ini` and the data paths. `.gitignore`
  ignores `/leonida.exe` again. Tests after the fixes: `victoria-core`: 49 + 0 passed; `victoria --bin victoria
  header::`: 7 passed; `victoria-gpu --lib planes::`: 14 passed, 1 ignored; `victoria-hle --lib`: 1090 passed,
  3 failed (known: `settings::extra::tests::a_budget_written_by_hand_is_shown_as_it_is` still fails alone, an
  upstream test; the two `settings::cards::tests` failures were flaky under load and passed alone: 49 passed,
  0 failed); launcher `cargo test --locked`: 71 passed, 0 failed. Rebuilt: runtime `cargo build --release -p
  victoria` 5m 21s; root `victoria.exe` 44,560,896 B, SHA-256
  `ea0d608598dab70c99af47e3f9407e28738ddbc8a39d712b010abe540b92cb2f` (03:26), `--version` -> `victoria 2.2.0`,
  `fg-tools --json` -> MFG Unlocker 1.7.3, backend `streamline`; `shader-replace` = `target\shader-replace`
  (381 files). Launcher release 2m 41s; `Victoria Launcher.exe` 14,170,624 B, SHA-256
  `b5b88fa69a730674304b80dfb204258b6b5c4cf11376b6d03fca27bb32a59599`, same copy in
  `launcher\victoria-glass\target\release\victoria-glass.exe`. `python -I tools/no-game-data/check_no_game_data.py`:
  exit 0 (also after the doc edits). Not verified: the launcher UI was not opened (the new labels and the root
  check are unit-tested only), and the game was not run with the rebuilt `victoria.exe`. The hashes in the
  earlier Step 4 checks bullet are the first build's and are replaced by these.
- **Follow-up fixes (2026-12-25, "fix any current issues"):**
  - `settings::extra::tests::a_budget_written_by_hand_is_shown_as_it_is` failed on this PC only: the
    `card_budget` list offers only budgets at or above half the card's memory (`least_mb`), so the nearest
    entry's position depends on the card (on the 11 GB RTX 2080 Ti the list is `Auto, 6144, 8192, ...`; the
    test hard-coded index 2 = 6144, which is 8192 here). The test now asks the list (`choices::of`) for the
    nearest entry and its position; it passes. Runtime code unchanged.
  - `victoria.exe zip-logs` assumed the old `bin\` layout: it took the exe's parent's parent as the root, so
    on the package layout (exe at the root) it looked for `options.ini`/`BUILD.txt` above the package and
    wrote the zip there, and it never took `%LOCALAPPDATA%\Victoria\logs\launcher.log`. Fixed in
    `apps/victoria/src/ziplogs.rs`: `package_root()` (the exe's folder, unless it is a plain `bin\` folder
    without `Victoria Launcher.exe`/`.victoria-root`), `user_logs_dir()` (`%LOCALAPPDATA%\Victoria\logs`,
    in the zip as `user/logs/`), a folder taken once when root = exe folder, and `options.ini` dropped (not
    read by anything any more). New tests `the_package_root_follows_the_exe_place` and
    `the_package_logs_and_the_user_logs_are_taken_once_each`; `cargo test -p victoria --bin victoria
    ziplogs::`: 27 passed. Run on the bench root: zip in the bench root (1770 KB, removed after the test) with
    `user/logs/launcher.log`, `controls.ini`, `data/7952987A/{crashes.log,settings.ini,last-steps*.txt}`
    and the pipeline notes.
  - The runtime warning for a missing `controls.ini` says "in the package folder (next to victoria.exe)"
    (was "next to options.ini"). Docs: the `zip-logs` rows in `environment-variables.md` and
    `troubleshooting-and-crashes.md` §5, and the last `launch.ps1` mentions in `environment-variables.md`
    and `controls-and-input.md`, now match. `check_no_game_data.py`: exit 0.
  - Rebuilt: `cargo build --release -p victoria` 3m 14s; root `victoria.exe` 44,562,432 B, SHA-256
    `47761beeef686c742dbfe4eae71e4b124610e8c1a29f35ace2592f46461bf1da` (03:45), `--version` -> `victoria 2.2.0`.
    Launcher unchanged, not rebuilt. Not verified: the game was not run and the launcher UI was not opened.
- **Step 2, build for the user's test: current.** No Rust source changed in this step, so the root build was not
  rebuilt. `leonida.exe`: Mandy v2.2.0, 44,546,048 B, SHA-256
  `97faf1d34eb417b0933a07e0efd651ea18e8ea74f7cd3e1954cbd485764a17fb` (2026-12-24 18:23). `Victoria Launcher.exe`:
  14,170,112 B, SHA-256 `2f49af4cbcd7e85f525897796b536520812b891c97da0fa3692f9500983f7e9b` (2026-12-24 22:20).
  `./leonida.exe --version` prints `leonida 2.2.0`; `./leonida.exe fg-tools --json` finds MFG Unlocker 1.7.3 with
  backend `streamline`.
- **Test run (2026-12-25 01:41:15-01:51:29 local, 10m14s; user, walking and driving): step 3 verified in-game.**
  Log: `%LOCALAPPDATA%\Leonida\logs\launcher.log` (3,504 lines), plus `RTXMFG-leonida-C3AFE9C28B4342C1.log`,
  `vise.log` and `mods\ViceHook.log`. Started from the glass launcher as `leonida.exe run ... --execute --console
  series-x -- -skipToIIS`; RTX 2080 Ti (Turing), driver 621.47. Settings: the matched A/B file, unchanged (mtime
  2026-12-24 23:23): 1920x1080, DLSS quality (1280x720 render), DLSS FG 3x, Reflex boost, 31 of 151 options; MFG
  Unlocker 1.7.3 asked for, backend `streamline`.
  - Loads: `shader replacements: folder read ... usable=110 with_structure_views=64 with_interface=6
    with_promoted_bindings=19 with_a_title_form=2 refused=0` (read at 01:41:16 and 01:42:01); 68 programs replaced
    (64 compute, 4 pixel); no "folder is missing" or "not used" warning. `loaded custom controls.ini ...
    entries=47`. Mods: `MFG Unlocker loaded`, MenyooDX12, ViceHook (0.28.1; `ViceHook.log`: game image at 01:42:01,
    natives bound 6,820, script ticks 14.5-24.2 per s). VISE 0.9.5: 5 plugins loaded (`mandy-love.asi`,
    `vise-luau.asi`, `vise-mnk.asi`, `vise-textures.asi`, `vise-vfs.asi`), Lua mods AUTOPILOT and SPEEDOMETER.
  - Frame rate (host frame lines): in world 01:42:45.7-01:51:28 (8m42s, 521.9 s, 12,708 frames): avg 24.35 fps,
    window median 24.23, range 17.7-75.3 (one 75.3 fps window, 01:42:51-56, 384 frames, median 4.4 ms, around the
    first unfocused-window FG pause at 01:42:50.998 and the FG off/on at 01:42:51.57-53.95). Steady part
    01:43:16-01:51:28 (8m06s, 95 windows, 11,682 frames): avg **24.04 fps**, window median **24.31**, range
    17.7-29.6, draws avg 5,782. Frame times (window averages): median 39.4 ms, 95th 61.2, 99th **78.9** (max 148.8),
    longest 90.9 (max 169.7); **34 frames over 100 ms (4.2/min), 0 over 1 s**.
    Draw bands: 26.3 fps under 5,000 draws (19 samples), 24.7 at 5,000-5,999 (33), 23.1 at 6,000-6,999 (30), 21.4 at
    7,000+ (14). The matched A/B Mandy steady part was 24.66 avg, 24.35 median, p99 80.7, 6.6 over 100 ms/min, 0 over
    1 s, 5,821 draws: this run repeats it. Shown fps about 3 x real (~72); last FG line: 112 title presents, 112
    with DLSS-G on, 336 frames shown, 224 generated. Streamline "Frame rate over 100.00ms": 36 (35 in the steady
    part, 4.3/min).
  - Hitches and warnings: 1,548 ms stall in the title/loading window ending 01:42:25.4 (the A/B's title-start
    freeze was 2,205 ms), 570 ms during title setup; world-entry window (01:42:40-45.9) longest 1,367.7 ms (A/B:
    1,444.8 ms); no over-1 s frame after entry. FG cycled off/on 5 times:
    01:42:51 (window not focused), 01:43:09, 01:44:04, 01:45:05 (window got the focus again; the last two with input
    Pad -> KeyboardMouse) and 01:51:28.9 at exit; worst steady frame 169.7 ms, so the A/B's 388.9 ms FG re-create
    frame did not recur. 53 WARN, 0 ERROR: 36 Streamline over-100 ms, 6 x flipMetering FC feedback, 3 x other
    Streamline notes, 2 x MFG Unlocker RTX 20/30 notes, 1 x `rpcrt4.dll` refused, 1 x host view heap null slots, 1 x
    host buffers not in mapped card memory, 2 x storage-reads lock waits at load (1,584 ms, 308 ms), 1 x indirect
    execution dropped at 01:42:48. The A/B warnings `shader-replace folder is missing` (2) and `no controls.ini`
    (1) are gone; no freeze note appears because that warning starts at 2,000 ms and the title/loading stall was
    1,548 ms. Exit clean with Alt+F4 (`window closed` -> `title: ending (suspended)`), no crash or dump.
  - Limits: the log does not mark on-foot and driving time, so the two cannot be split; draw load and fps bands stand
    in for scene weight. One session, hand-played; scene differs slightly from the A/B (5,782 vs 5,821 draws).
  - Step 6 status: `shader-replace` check done (works); the title/loading stall (1,548 ms) and world-entry frame
    (1,367.7 ms) remain, both shorter than in the A/B; FG re-create hitch not seen this run; over-100 ms rate
    4.2/min (was 6.6); the user's old look is not restored (the A/B file is still in place).
- **Step 5, release package plan: written** (see Release package plan (step 5)); the packager is not written yet.
- **Still open:** step 5 assembly (packager, package build, verify, clean-folder run), step 6 (Mandy gaps:
  title-start stall, world-entry frame, FG re-create hitch, over-100 ms rate, restore the user's look). Step 4's
  in-game run with the renamed `victoria.exe` is not done yet.

### Earlier comparison (unmatched settings, superseded)

Before the matched A/B, two sessions were reviewed from the logs after both games closed (no process left). Their
settings, DLSS modes and scene load did not match, and Mandy's runtime output was not saved. The table is kept as
history; the verdict then and the "keep the Larp base" plan are withdrawn (see above).

| | Mandy bench (`leonida.exe`) | Larp release (`victoria.exe`) |
|---|---|---|
| Session (local) | 21:21:33–21:29:08 (7m35s) | 21:29:36–21:38:59 (9m23s) |
| Logs | `RTXMFG-leonida-C3AFE9C28B4342C1.log`, `vise.log`, `RTXMFG-Universal.status.json`; runtime output not saved | `bin\RTXMFG-victoria-40FFF4D367E9CC57.log`, `bin\vise.log`, `%LOCALAPPDATA%\Victoria\Larp\logs\play-20261225-052936-402.log` |
| Injector | MFG Unlocker 1.7.3 (`mfg\MFGUnlocker.dll`); VISE 0.9.5 (5 plugins) | MFG Unlocker 1.7.2 (`%LOCALAPPDATA%\darner\mfg-unlocker`); VISE 0.9.5 (5 plugins) |
| Settings | 1920×1080 output. DLSS mode changed live: 1472×832 q2 → 640×368 q3 → 1472×832 q2 → **1280×720 q2 from 21:25:37**; 4x then **3x**. | 1920×1080 output, **1280×720 q2 all session**, **3x**; FG off/on 22 times 21:31:31–21:33:52, `setOptions=49` after. |
| Settings (other) | `settings.ini` (mtime 21:25:58): `texture_detail = 1 level down`, `crowd_density = 50%`, `traffic_density = 50%`, `frame_rate = unlimited`, `reflection_quality = medium`; `grass_lod = 0.5`, `object_detail_distance = 0.5`. | `settings.ini` (mtime 2026-12-24 11:46:50): `texture_detail = full`, no crowd/traffic change, `frame_rate = 165`, `desired_fps = 60`; texture distance cuts (`texture_distance_all = 0.75`, buildings/low mat 0.5, objects/HD 0.75, `small_cull_threshold = 0.5`, streaming and people textures `medium`); `grass_lod = 0.5`, `object_detail_distance = 0.5`. |
| Real fps | Final 1280×720 q2 3x part (3m30s): heartbeat eval rates 39.4, 44.2, 43.1 per s (≈20 fps at ~2.1 evaluates per frame); `vise.log` last six ticks (~1 min sample): 23.1, 24.3, 21.1, 20.3, 19.5, 20.0 Hz; final status `realFps` 20.466. | Steady part 21:33:52–21:38:59 (5m07s): 60 host samples (5 s, ≥1500 draws), avg **19.67 fps**, median 19.5, min 15.8, max 31.4 (lighter-scene peaks); minute 6–8: 18.7, 20.2, 20.2; eval rates 36.7, 40.4, 40.0, 39.0 per s; `vise.log` last six ticks (~1 min sample) 17.9–22.6 Hz, last 7.1; final status `realFps` 15.696 (sample 500 ms old, at close). |
| Shown fps (3x FG) | 61.4 at the final status sample (≈3 × 20.5). | ≈59 (3 × 19.7); status `dlssFps` 41.2 at the close; 71.8 in the 12:50 session. |
| Frame time / percentiles | The runtime logs a frame line and a "frame times over ... s" line (median, 95th, 99th, longest; over 100 ms; over 1 s) about every 5 s at info, but the glass launcher holds runtime output in memory only: it writes `launcher.log` on "Open logs folder" or after a diagnostic start, and `%LOCALAPPDATA%\Leonida\logs` does not exist. Nothing from this session is on disk (fixed after this review: the launcher now writes `launcher.log` at the end of each run). | Median 47.5 ms; 99th percentile avg 94.6 ms (max 133), longest avg 105.1 ms (5 s windows); 51.3 ms/frame, prepare 7.3 ms, GPU wait 0.0 ms (CPU-bound). |
| Warnings | No faults, no warnings in the RTXMFG log; `crashes.log` last written 2026-12-20. | 93 × Streamline "Frame rate over 100.00ms" (62 after 21:33:52), 2 × `larp_gpu::queue` at load (05:30:41: wait for a memory value not met at a present; queue still held a submission, fence not reached), 3 × flipMetering FC feedback, 1 × d3d12 alignment, 1 × backbuffer extent; startup WARNs: SDL3.dll missing, rpcrt4 refused, host view heap null slots, MFG Unlocker RTX 20/30 note. |
| Reflex latency | The runtime logs a Reflex sleep line each ~5 s (sleeps before a game tick, average, longest) at info, but no latency breakdown; output not saved this session. | Last 5 s breakdown: sim 49.3 ms, submit 43.7, driver_present 47.5, queue 54.6, gpu 52.6 (avg). |
| Memory | The runtime logs card memory each ~5 s and `memory: process ... MB private and resident` once a minute at info; output not saved this session. | VRAM 7,313 of 10,259 MB budget, shared 1,380 MB; process 11,827 MB private and resident; host copies 989 MB; 12 placed textures kept. |
| Start to DLSS SR | 62.6 s after process start. | 66.7 s after session start (72.5 s to first in-world host sample); 46.7 s in the 12:50 session. |
| Exit | No crash, no dump. | Clean (`title: ending (suspended)`), no crash, no dump. |

Earlier runs: Mandy 21:09 and 20:48 had FG-on eval rates of ≈40–58 and ≈40–45 per s (the 21:09 run changed presets live and ended at 4x, so the per-frame factor varies there; the 20:48 run had FG off for 14 min). Larp 20:50 was 23.1 fps in-world at 4,570 draws avg (lighter scene; 41 × >100 ms warnings, 99th avg 80.5 ms); Larp 12:50 was 21.2 fps. Both bases have stayed at ~19–24 fps, following scene weight (draws 4.5k–8.2k), not the base.

**Verdict then (superseded):** no clear FPS gap at those mismatched settings, so the Larp base was kept at the
time. The matched A/B above replaced that verdict: Mandy is ahead, and the plan to keep the Larp base is withdrawn.
Its useful follow-ups (the missing `SDL3.dll` in the Larp release, the queue warnings and hitches in the Larp log)
stay on Larp only as far as the comparison runner needs them.

## New chat handoff

`AGENTS.md` at this folder's root is the short guide for a new chat. It covers the fork's layout, build and check
commands, the preload progress numbers, the local binaries and the rules for agents. The packaged Victoria v0.2.0
release folder (`D:\Victoria-LARP-Windows-x64\Victoria-v0.2.0-win64\Victoria-v0.2.0-win64`) has its own `AGENTS.md`.
Both it and the Larp checkout (`D:\Victoria`) now name this bench as the main base and themselves as the frozen
comparison runner (see Switch progress). The build to test is the root `victoria.exe` plus `Victoria Launcher.exe`
in this folder.

## Save and mods clone, F1 menu frame stalls (2026-12-25)

- **Save.** The 0.2.0 Larp save (`%LOCALAPPDATA%\Victoria\Larp\data\7952987A\saves`, Dec 24 21:38) was cloned
  into the bench data folder (`%LOCALAPPDATA%\Victoria\data\7952987A\saves`): `Player` `v286` and `SARC0015`
  `v777` were added beside the bench's `v292`/`v805` (same slot, migrated and saved by the user's 01:41–01:51
  run; the highest version is the container the game reads), with `saves.before-0.2.0-clone/` as a backup, plus
  `playtime.txt` (64628). Identical `SARC0001` `v12` and `SettingsProfileSettings` `v59` were kept; `settings.ini`
  was not overwritten (bench's migrated 31/151 options stay). The old Larp data folder is untouched.
- **Mods.** The 5 Mandy VISE Lua mods (`first_person`, `mandy_prison_intro` enabled; `lucia_cutscene_model`,
  `mandy_to_monalisa`, `monalisa_player_model` off) were copied from `D:\Victoria\mods` into `mods\`. The old
  0.2.0 `bin\plugins`, `bin\scripts\lib`, `bin\mods` DLLs, `profiles\` and `menyooStuff\` were already in the bench
  (only `menyooConfig.ini`'s `open_key` differs: old F6 = 117, bench F4 = 115, kept; `world_helpers.luau` only
  says Victoria instead of Leonida, kept).
- **F1 FPS drops: cause.** While F1 is open, `settings/menu.rs` calls `cards::show` every `LIVE_EVERY` (500 ms)
  for the live figures; each `show_tracked` gets a new number, so the next present's `overlay::picture` ran the
  tracked painter on the present thread. `cards::paint` → `victoria_menu::settings::paint_scaled` rebuilt the
  1120×790 plum-gradient ground every time: measured 89–116 ms per paint in release (the gradient's per-pixel
  `mix` + `blend` over 885k pixels), plus `compose` 3.3 ms and the upload buffer alloc/copy (8.3 MB) → the
  ~100–180 ms stalls about twice a second in the 13:20 UTC run log (165 → 142.6 → 130.3 fps), not a constant slow
  frame.
- **Fix.** `victoria_menu::settings::paint_scaled` keeps the last ground per (w, h, scale, opacity) in
  `background()` and clones it: measured first paint 122 ms (builds it), later paints 1.2–3.4 ms. The tracked
  middle panel is now painted on its own thread (`overlay::tracked`, latest request wins, one job asked once):
  the present thread only asks and shows the finished picture when ready (the old picture stays meanwhile), so
  the paint never blocks a present. Upload/copy stays on present.
- **Checks.** `cargo test -p victoria-menu`: 189 passed. `cargo test -p victoria-gpu overlay::`: 60 passed, 1
  ignored (new test `a_tracked_panel_is_painted_off_the_present_thread`). `cargo test -p victoria-hle settings::`:
  198 passed, 6 ignored. `cargo build --release -p victoria` (4m01s) → root `victoria.exe` 44,674,048 B
  (05:58), `--version` → `victoria 2.2.0`. `python -I tools/no-game-data/check_no_game_data.py`: exit 0.
  Not verified: the game was not run and the F1 menu was not viewed live; no end-to-end fps measurement after
  the fix. `Victoria Launcher.exe` was left running and untouched.

## Mandy v2.2.1 base and CPU switches (2026-12-26)

- **What came in.** The working tree was brought from Mandy v2.2.0 to v2.2.1 (tag `v2.2.1`, commit
  `a8b5dc7676`) over the renamed fork, uncommitted, keeping every Victoria edit. `D:\Victoria-perf\mandy_cherry.py
  apply v2.2.1` wrote 539 files (127 new, 256 clean, 156 three-way merges); 8 upstream removals were left in
  place. 2.2.1 adds the translator work (79 `shaders/replace` changes: 23 new + 56 changed; 159 `.hlsl` and 14
  `.hlsli` sources), the RR raw shaders, the lighting lists on a layer thread (`VICKI_LISTS_NOTED`, on by
  default where `list/notes/rule.rs` finds 12 logical processors and 6 fast cores, which the 5800XT has, and
  the added recording threads are up), `VICKI_WHOLE_DISPATCHES`, `VICKI_DISPATCH_WATCH`, `VICKI_TEXHEAP_SORTED`,
  the Direct3D 12 runtime in the pipeline key, and other changes; `docs/credits.md` keeps the fog-march credit.
- **Conflicts resolved by hand (17).** `Cargo.lock` (workspace versions 2.2.0 -> 2.2.1); `crates/victoria-gpu/src/overlay.rs`
  (the fork's `overlay::tracked` thread that paints the F1 cards is kept; it now builds a 2.2.1 `Drawing` with
  `Drawing::of`, so the card gets the panel's rectangle and ground instead of the whole output, and logs paint
  time and trimmed bytes through `painting::told`; `a_tracked_panel_is_painted_off_the_present_thread` updated);
  `crates/victoria-gpu/src/pipeline/known.rs` (the fork's `driver_mark`, `recipes_beside_exe`, `prewarm_state`
  plus Mandy's `runtime_into`); `README.md` (fork banner and page line now say v2.2.1); `docs/faq.md` (the
  glass launcher's Advanced fields); `docs/environment-variables.md` (Mandy's new rows, the fork's defaults and
  text for `VICKI_DEEP_BARRIERS`, `VICKI_DISPATCH_SCOPES`, `VICKI_DLSS_PATH`). The legacy Tauri launcher
  (`launcher/src`, `launcher/src-tauri`, `launcher/scripts`, `launcher/package.json`, `launcher/README.md`; 157
  files) is reference only and keeps Mandy's names in this tree, so it was taken raw from v2.2.1; its
  `PlayPage.test.ts` gradient checks stay and its `tokens.css` kept the fork's gradients. Backup of the files
  the update overwrote was kept in `D:\Victoria-perf` during the work and removed after the build.
- **CPU switches now on by default.** `VICKI_COPY_EARLY` and `VICKI_BUSWRITE_WAIT_AT_SEND` in
  `crates/victoria-gpu/src/perf_flags.rs` (`env_asked` -> `env_default_on`, `0`/`off`/`false`/`no` turns them
  off), with the perf_flags tests and their `docs/environment-variables.md` rows updated.
  `VICKI_BUSWRITE_WAIT_AT_SEND` changes nothing while `VICKI_BUSWRITE_GPU_WAIT` (default on) holds a fence
  (`buswrite.rs` `waits_at_send`). `VICKI_DEFERRED_RECORD` stays off: it turns 2.2.1's `VICKI_LISTS_NOTED` off
  (`list/notes.rs`), and that is 2.2.1's own CPU fix for the lighting phase; it is the next A/B arm.
- **Build and checks.** `cargo build --release -p victoria` once: exit 0 in 3m 56s. Root `victoria.exe` equals
  `target/release/victoria.exe` (46,388,736 B, sha256 `11013facea698930b41b7115f2ea24d085943432c45355c378ec0faab4c2b061`,
  `--version` -> `victoria 2.2.1`); root `shader-replace/` equals `target/shader-replace/` (356 `.dxil`, 629
  entries in `made-files`, `diff -rq` clean). `cargo check --release -p victoria`: rc 0. `cargo test --release
  -p victoria-gpu --lib perf_flags::`: 27 passed. The full `victoria-gpu` lib tests: 2,705 passed, 132 ignored,
  2 failed, both upstream/environment on this host (`overlay::facts::tests::the_processors_use_comes_from_the_second_sample_on`,
  a timing check; `rr::gbuffer::tests::on_the_software_adapter_a_copy_keeps_the_texels_of_a_target_let_go`, WARP
  device error; the test exists in v2.2.0 too). `python -I tools/no-game-data/check_no_game_data.py`: rc 0.
- **Not run.** The new `victoria.exe` was not started and the game and launcher were not opened. The first
  start after the base update re-translates the changed shaders and can take minutes. The next run is set to
  `base221` with `VICKI_RT_PREFER_STATIC_TRACE=1` and `VICKI_COPY_BATCH_BARRIERS=1` (`VICKI_RT_FAST_BUILD_TLAS`
  dropped after `gpu2`, `VICKI_DEEP_BARRIERS` at its default 1).

## Mandy v2.2.2 base, native engine and launcher engine picker (2026-12-27)

- **What came in.** The working tree was brought from Mandy v2.2.1 to v2.2.2 (`mandy_cherry.py apply v2.2.2 --base
  v2.2.1`): 1,582 files written, including all of `native/` (1,127 files, the second, experimental engine of
  `docs/native-engine.md`), `scripts/build_native.ps1`, `scripts/saves_between_engines.py` and `docs/native-engine.md`;
  8 real upstream removals were left in place. 2.2.2 brings XeSS (`crates/victoria-gpu/src/xess.rs`), `VICKI_RT`
  (`rtmode.rs`), mesh replacement shaders (`shaders/replace/meshes/`), `no_rays.hlsli`, `VICKI_STEADY_AMBIENT` off
  by default, `VICKI_EXACT_REPLACEMENTS`, `VICKI_NVIDIA_SHADOW_REPLACE`, `VICKI_SHADER_REPLACE_FALLBACK`, the
  `mod_files.rs` split (shared with the native engine) and `apps/victoria/src/native.rs`.
- **Conflicts resolved by hand (59).** `apps/victoria/build.rs` (2.2.2 + fork `stamp_icon`); `apps/victoria/src/mods.rs`
  (2.2.2 + fork doc text; the fork's checkout-root mod folder logic moved into `mod_files.rs` with its test);
  `crates/victoria-gpu/src/rt.rs` (2.2.2; its `rt::running()` is called by 2.2.2 `overlay/panel.rs`);
  `crates/victoria-gpu/src/overlay/pill.rs` (fork's file kept: 2.2.2's XeSS changes were only in an `upscaler()`
  the fork's file does not have); README (2.2.2 + Victoria names, version lines now 2.2.2, upstream `[!IMPORTANT]`
  block kept); `docs/faq.md` (2.2.2 line with the fork's launcher Settings > Folders & Advanced wording and
  `Gamepad only`); `docs/troubleshooting-and-crashes.md` (fork's hunk + 2.2.2 hunk with `series-x` console profile);
  `docs/releases.md` and `docs/environment-variables.md` (fork's hunks, capital `\Victoria\` paths); 11
  `locales/*.json` (2.2.2 values; the fork's 7-13 branding keys per locale kept or fixed with the same rule,
  `Mandy`/`victoria` -> `Victoria`, verified against the 2.2.1 fork files); `Cargo.lock` (19 workspace versions
  2.2.1 -> 2.2.2); 37 legacy Tauri launcher files raw from 2.2.2 with the name transform (reference only; forks
  gradients in `tokens.css` and `PlayPage.test.ts` kept). `AGENTS.md` stayed ours.
- **Native engine build.** `scripts/build_native.ps1 -Out D:\Victoria-Mandy-Bench\native -Core
  D:\Victoria-Mandy-Bench\d3d12\D3D12Core.dll -TargetDir D:\Victoria-Mandy-Bench\native\target`: exit 0 in
  7m 58s, no builder path in the programs: `victoria-native.exe` 699,392 B, `victoria_native.dll` 22,675,968 B,
  `make-pack.exe` 12,752,896 B, `D3D12\D3D12Core.dll` 4,874,024 B (version 1.620). Rebuilt in 4m 31s after the
  `mod_files.rs` case fix: `victoria-native.exe` sha256 `f04c4212...`, `victoria_native.dll` `f5909f02...`,
  `make-pack.exe` `ba1c8e74...`, `D3D12\D3D12Core.dll` `70a6d47d...`. Root `.gitignore` ignores those four and
  `/native/target/`. The engine is off by default: `VICKI_NATIVE=1` on `victoria.exe run ... --execute` runs it
  before Classic's first start and falls back with one line when something is missing. It needs game 1.0.2.1,
  shader model 6.6, binding tier 3, tiled resources tier 2, mesh shaders and enhanced barriers, and about 11 GB
  free the first time; cache `%LOCALAPPDATA%\Victoria\cache\native`, log `...\cache\native\logs\native.log`,
  saves copied to `<data>\7952987A\saves-before-native` before its first start. `native/crates/victoria-native-usual/build.rs`
  copies 27 fork files from `apps/victoria/src`, `crates/victoria-gpu/src/photo` and `crates/victoria-hle`.
- **Glass launcher engine picker.** `launcher/victoria-glass`: `engine` in `launcher.json` (`"classic"` default,
  or `"native"`; anything else normalises to classic). ENGINE row on PLAY and in Settings > Game & console,
  shown only when `native\victoria-native.exe` is there (or Advanced `VICKI_NATIVE_FOLDER`). Picking Native the
  first time opens a box (first start cost, game and card needs, saves copy folder, missing files); confirming
  turns it on and saves.   The row also stays while Native is chosen with its program gone, so Usual can be picked again. Native PLAY sets
  `VICKI_NATIVE=1` and `VICKI_LAUNCHER=1` (Advanced vars win), skips the Classic preload, opens the preload window
  (titled NATIVE ENGINE: PREPARING SHADERS AND PIPELINES) on `native: the game's shaders are made ready...`, moves
  it with `@progress shaders|pipelines` (native shader counts are programs, not KB), closes it on `native: the game
  begins`, and reads `native engine  asked for`, `native: the game ended with exit code: ...` and `native engine  not
  used: ...` (a notice, then Classic starts). The game watcher counts `victoria.exe`, `victoria-native.exe` and
  `victoria-native-game.exe` for Running/STOP.
- **Audit pass (one `freebuff-auditor` run).** Fixes applied and rebuilt: the ENGINE row stays while Native is chosen
  with `victoria-native.exe` gone (no dead end; `engine_row` in `pages.rs`); native `@progress shaders` shown as
  shader programs instead of kilobytes (`Preload.native`, `preload_status`, overlay title and STOP label);
  About page and README version lines 2.2.2; `%LOCALAPPDATA%\Victoria\mods` in `apps/victoria/src/mod_files.rs`
  (doc, code and test); `docs/native-engine.md` launcher lines now match the glass launcher (ENGINE row name,
  notice and Usual choice, STOP ends the three processes at once, Saves page does not list `saves-before-native`);
  unused `sys::is_running`/`sys::pids` removed from `game.rs`; pending box built in one helper `native_pending`.
- **Build and checks.** Classic `cargo build --release -p victoria`: exit 0 in 2m 25s, then 3m 04s after the audit
  fixes; root `victoria.exe` equals target (48,534,016 B, sha256
  `77f9d17242d84c0415b5dee32f2ed44fd0a43ddd90cfd2867a95fa59d40d162f`, `--version` -> `victoria 2.2.2`); root
  `shader-replace/` equals `target/shader-replace/` (`diff -rq` clean, 429 entries, 909 in `made-files`). Glass
  launcher: `cargo test --locked` 74 passed (before and after the audit fixes); `cargo build --locked --release`
  exit 0 in 4m 36s, then 2m 53s after the audit fixes; root `Victoria Launcher.exe` equals
  `launcher/victoria-glass/target/release/victoria-glass.exe` (14,321,664 B, sha256
  `e94cb6d3d007529c7f212394b6a11026ff8cd217c1ca37dc2ad3d6dc5296528c`).
  `cargo test --release -p victoria-gpu --lib -- perf_flags:: overlay::`: 98 passed, 1 failed (the known timing
  test `overlay::facts::tests::the_processors_use_comes_from_the_second_sample_on`), 2 ignored.
  `cargo test --release -p victoria --bin victoria -- mods:: mod_files:: native::`: 26 passed; `mod_files::` after
  the case fix: 1 passed. `python -I tools/no-game-data/check_no_game_data.py`: rc 0. No conflict markers; locales
  parse.
- **Not run.** The new `victoria.exe`, the native engine (its first start takes minutes and about 11 GB) and the
  new launcher were not started; the game and F1 menu were not opened. Next run is set to `base222` with
  `VICKI_RT_PREFER_STATIC_TRACE=1` and `VICKI_COPY_BATCH_BARRIERS=1` (Classic engine).
- **Native engine, second run (2026-12-27, 21:44-21:51 local) and VISE in it.** Launched directly with
  `VICKI_NATIVE=1 VICKI_LAUNCHER=1 VICKI_GAME_DIR=... VICKI_DATA_DIR=... VICKI_CACHE_DIR=... VICKI_LOG=info NO_COLOR=1
  VICKI_FG_LIMIT_FPS=0 VICKI_NATIVE_RENDER_TIMES=1 VICKI_NATIVE_RENDER_EVERY=60` and `victoria.exe run
  D:\XBXD\GTA6\game_scarlett_master.exe --execute --console series-x -- -skipToIIS` (log
  `D:\Victoria-perf\runs\native_mvfg.log`); `settings.ini` set to `frame_generator = mvfg`, `frame_generation = 3x`. The
  engine logged `frame generation: on, 3x by MVFG (3x was asked for)`, `runs as: ... 2 generated a frame by MVFG` and
  `MVFG frame generation: 8 passes compiled ms=692`. No pre-play compile: the 110,153 pipelines were on disk (title:
  1,885 pipelines from disk in 8.7 s; 1,961 by the end, 0 waiting, 0 failed). Title at 165 fps; in the world from
  05:46:20Z: **1.5 fps, 655-680 ms a frame, 5,545 draws** (first run 1.5-2.2 fps), 4 fps shown with 3x. The clock
  (`VICKI_NATIVE_RENDER_TIMES=1`, 05:47:21): **the graphics queue worked 475.94 ms of 483.53 in 42 lists per frame;
  287.07 ms/frame (0.7x) in `cs=c519f7a7946e3702`** (~410 ms a call), then `cs=cfd83392ec9ae408` 40.69 (0.7x),
  `cs=8f9eb68d0c6dd5cf` 20.43 (2.9x), `cs=3cf39f4495b908d0` 18.23 (14.2x); 32.24 ms in 916 other kinds; long frames
  "asleep until the card was so far 626-666 ms". So the 2 fps is the GPU path, not first-run pipeline work. At 640x360
  render (`upscaler_mode = ultra performance`, set in the game menu during the run) the queue was 247 ms/frame
  (`c519f7a7...` 152 ms/frame) but frame time stayed ~600 ms (1.6 fps). The user changed more settings in the menu
  (frame_generation 2x, upscalers, texture detail, frame_rate 60/40/default) and closed the window at 05:50:52Z
  (`the game ends: the window was closed`, exit code 0).
- **VISE in the native engine.** `vise.log` in the first run ended `still waiting for a game image that matches a
  loaded profile`: VISE finds the title only by the PE identity its `profiles/*.json` name (`SizeOfImage` 184,995,840,
  COFF timestamp `0x6AF783D4` for 1.0.2.1), and the native engine runs the game inside
  `%LOCALAPPDATA%\Victoria\cache\native\program\victoria-native-game.exe` - the same code and timestamp with two more
  sections (`.pcdata`, `.pctext`), `SizeOfImage` 185,020,416. Fork fix in `apps/victoria/src/native.rs`:
  `vise_profile_for_native` (called in `run`, before the native engine starts) reads that program's cached header and
  writes `profiles/<build>-native.json` from the title's profile beside it (executable `victoria-native-game.exe`, its
  sha256 with `header::sha256`, `pe_image_size`, `coff_timestamp`, hooks kept) unless it is already there; it does
  nothing without `vise_core.dll` + `profiles/` or before the program exists. `cargo test --release -p victoria --bin
  victoria -- native::`: 8 passed; `cargo build --release -p victoria` exit 0 in 2m 36s; root `victoria.exe` = target
  (48,558,080 B, sha256 `c2b44196a4ae07835f33faa176736a8162f8273a1170f61a5f8717777c15a6cc`, the build the two runs below
  used). In the run: `vise.log`
  `loaded profile ... executable='victoria-native-game.exe' ... from '1.0.2.1-native.json'`, `matched target image
  ... base=0x00007FF628A00000 image_size=185020416`, `loaded plugin` x5 (`mandy-love.asi`, `vise-luau.asi`,
  `vise-mnk.asi`, `vise-textures.asi`, `vise-vfs.asi`), plain `mandy-voice.asi`: `loaded=5, failed=0, plain=1`; Luau
  bridges bound, `script-thread bridge locked`, `script ticks` 1.2-15.3 Hz (frame rate); VISE frame generation safe
  mode on. The Protagonist Swap plugin (`plugins/mandy-love.asi`) loaded at 21:45:08 but stayed off: its own search
  (`find_game`: VirtualQuery + ReadProcessMemory over every committed region) wants a mapped image with the title's
  header - machine x64, TimeDateStamp `0x6AF783D4`, `SizeOfImage` `0xB06D000` - and then checks code at RVAs
  0x2778520, 0xdc3fb0, 0x26738d0, 0x19e4ec8, 0x21f1fe4 (all 5 match in the native program on disk). Local binary patch
  only: 6-byte NOP at file offset 0xA61F (RVA 0xB01F, the `jne` after the `SizeOfImage` compare); backup
  `plugins/mandy-love.asi.orig` (sha256 `3a9ed87faf2335f5...`; patched `709a499769c1df3f...`). Second run (from
  22:01:40, log `D:\Victoria-perf\runs\native_swap.log`, MVFG 3x): `protagonist-swap.log` `game found at
  0x7FF628A00000 (game_scarlett_master.exe 1.0.2.1)`, `5 hooks placed (dress, build, repeat filter, session, every
  frame)`, `peds of Lucia's model 4653 ... are dressed as Mandy ... (model 3853, look 0 of 9)`, `swap places: ...`,
  `  the every-frame hook runs`. The plugin's source needs the same change (accept the native program's `SizeOfImage`,
  or the timestamp alone).
- **Audit pass (one `freebuff-auditor` run) on the VISE fix.** The profile is also written when the native engine says
  `native: <program>, its log: ...` (printed after the program is made and just before the game starts), so a first
  start with an empty cache gets it before the game asks; a profile without the `vise.profile.v1` schema, or naming
  another `SizeOfImage`, timestamp or executable, is written again; a template that is itself a `*-native.json` no
  longer makes a `-native-native` name (found by the new test, fixed); second test
  `a_profile_follows_a_rebuilt_program_and_replaces_a_broken_one`. Left as is: the writer stays in `native.rs`, and
  `launcher.json` still names `classic` as the engine. `cargo test --release -p victoria --bin victoria -- native::`:
  9 passed; `cargo build --release -p victoria` exit 0 in 3m 39s; root `victoria.exe` = target (48,563,712 B, sha256
  `1fa2f07f21f67c7e02f3fff0b701de5d24cd40391b6aee39d98425ef237525d2`). Not run: this last build was not started; the
  first-start path was seen in the unit test only.

## Classic run `base221` (recorded 2026-12-27; run 01:54-02:20 UTC)

- **Run.** The user ran `run_test.cmd` with `base221`, flags `VICKI_RT_PREFER_STATIC_TRACE=1` and
  `VICKI_COPY_BATCH_BARRIERS=1` (log `D:\Victoria-perf\runs\base221.log`, report `.log.report.txt`). The log names
  the exe `victoria.exe 46388736 bytes, SHA-256 11013facea698930b41b7115f2ea24d085943432c45355c378ec0faab4c2b061`:
  the Mandy v2.2.1 build above, run before the v2.2.2 merge. The root exe is now the v2.2.2 build (48,563,712 B,
  sha256 `1fa2f07f...`). First start and run 01:54-02:20 UTC (17:54-18:20 local 2026-12-26); exit 0 (window closed,
  Alt+F4 held).
- **Shaders and pipelines.** `shader replacements: folder read ... usable=144 with_structure_views=64 with_interface=6
  with_promoted_bindings=52 with_a_title_form=36 refused=0`; 245 `shader replaced` lines (97 in `shaders1` and
  `gpu2`); pipeline misses 1 (title pipeline new to the early list 1, on it 0, none 0).
- **Result (report).** Default 180 s steady window (36 windows): 25.33 fps avg (23.10-27.70), 39.60 ms/frame
  (36.10-43.20), preparing 3.07 ms, 7,117 draws (5,154-8,595), card busy 88.86% (79-94), 14 frame times over 100 ms
  in 4,661 frames. Whole run (`compare_runs.py --steady 3600 base221 gpu2`): 25.30 fps avg (median 25.00),
  39.94 ms/frame, preparing 3.33 ms, 6,571 draws, busy 33.64 ms (84.3%), idle 6.31 ms, 87 windows. Against `gpu2`:
  fps +0.33 (median +0.80), ms/frame -0.62, busy +1.89 ms, idle -2.51 ms, preparing +3.29 ms, draws -66. The base
  (2.2.1 against the pre-2.2.1 build of `gpu2`), the shader set (144 usable against 139) and the route differ, so
  this is context, not a verdict. Draw bands (`--bands base221 gpu2`): driving (7,000 or more draws) 33 windows,
  41.29 ms/frame, 24.31 fps (min 20.8), busy 35.77 ms, idle 5.53 ms, 7,658 draws, preparing 3.32 ms, GPU wait
  0.15 ms; 11 windows under 24 fps, 6 of them with idle 5.7 ms or more.
- **Next.** `base222` is set with the same flags and will run on the v2.2.2 build (root `victoria.exe` 48,563,712 B,
  sha256 `1fa2f07f...`); it is the first world run of that build. No `base222.log` yet.


## Mandy v2.2.4 base (2026-12-28 local)

- **What came in.** The working tree was brought from Mandy v2.2.2 to v2.2.4 (2.2.3 and 2.2.4 together;
  `mandy_cherry.py apply v2.2.4 --base v2.2.2`): 802 changed files = 239 new, 477 clean, 66 three-way merges,
  8 conflicts, 6 upstream removals (left alone; the files were not in our tree), 6 already; 782 files written.
  2.2.4 brings a newer native engine (much lower graphics memory use, frame generation and stutter work, AMD/Intel
  protections; 485 `native/` files changed = 175 new + 304 clean + 6 removed + 2 already), two new crates
  (`crates/victoria-time-left`, `crates/victoria-sooner`),
  new `apps/victoria` modules (`allocator.rs`, `title_fixes/`, `sooner.rs`, `spare_jobs.rs`, `detail_points.rs`,
  `missing_part.rs`, `photo_flash.rs`, `script_rate.rs`), new `crates/victoria-gpu` modules (`brightness.rs`,
  `driverwork.rs`, `emptypages.rs`, `host/card_results.rs`, `measured.rs`, `meshfence.rs`, `real_card.rs`,
  `stoodin.rs`, `unwritten.rs`), `build_support/identity.rs`, `VICKI_MERGE_AROUND_TAKEN`, `VICKI_SLAB_MAKE_APART`,
  `VICKI_SLAB_HEAP_AHEAD` (`perf_flags.rs` flags 71 -> 74), 56 `VICKI_*` rows added or reworded in
  `docs/environment-variables.md` (40 new names; VSync, `memory_warning`, `VICKI_SOONER_*`, `VICKI_SCRIPT_*`, ...),
  `scripts/build_native.ps1` `-Train`/`-Profile`/`VICKI_NATIVE_BUILD_ID`, and the 2.2.3/2.2.4 release notes
  (`launcher/src/lib/news/releases/2.2.3.json`, `2.2.4.json`; the launcher's news list picks them up from
  `launcher/src/lib/news/index.ts`).
- **Conflicts resolved by hand (8).** `apps/victoria/src/main.rs` (fork's `claim_taskbar_identity` and
  `victoria_core::bench::apply_env_defaults` kept; 2.2.4's `allocator::settings()` added before them);
  `crates/victoria-gpu/src/low_commit.rs` (2.2.4's new wording and `hidden_by` line; fork's
  `Help: docs/troubleshooting-and-crashes.md` line kept); `crates/victoria-gpu/src/nvprofile.rs` (fork's
  `PROFILE` "Victoria (shader heap)", `BETA_PROFILE` "Leonida (shader heap)", `MANDY_PROFILE` "Mandy (shader heap)"
  and their tests kept; 2.2.4's `victoria-native-game.exe` added to `GAME_EXES`); `docs/troubleshooting-and-crashes.md`
  (fork's `series-s` console profile wording plus 2.2.4's VSync bullet and low-commit text); `locales/ru.json`
  (2.2.4 values plus the fork's 9 branding keys; the other 10 locales merged cleanly the same way, checked key by
  key: 68 upstream keys and the fork's 7-13 keys each); `Cargo.lock` (fixed by cargo: 21 workspace packages at
  2.2.4, `victoria-sooner` and `victoria-time-left` added, mimalloc 0.1.52 -> 3.7.3); and two reference-only
  upstream files taken raw from 2.2.4 with Mandy's names: `.github/workflows/anti-malware-comments.yml` and
  `launcher/src-tauri/src/benchmark.rs`. Fork edit kept in `README.md` (version lines 2.2.4) and glass launcher
  `pages.rs` (About/version lines 2.2.4). The 66 merges were reviewed: fork edits are kept (for example
  `crates/victoria-gpu/src/perf_flags.rs` gains the 3 new flags; `docs/environment-variables.md` keeps 882
  `VICKI_*` lines).
- **Fork fix found by the build.** The fork-only `Steps::shaders` step in `apps/victoria/src/first_start.rs`
  called `crate::translate::precompile(vec![from], None)`; 2.2.4 gives `precompile` a third argument. It now
  passes `&crate::warm::preparation()`. The first `cargo build --release -p victoria` stopped on that call
  (E0061, log `D:\Victoria-perf\build_classic224.log`); the second passed.
- **Builds and checks.** Classic `cargo build --release -p victoria`: exit 0 in 3m 14s
  (`build_classic224b.log`); root `victoria.exe` = `target\release\victoria.exe` (49,971,712 B, sha256
  `6542270de5eb005ca5ffbbf0c65098dd7dd3d48edac0e9e14315be7db83763b4`, `--version` -> `victoria 2.2.4`); root
  `shader-replace/` equals `target\shader-replace\` (`diff -rq` clean, 909 entries in `made-files`, 144 `.dxil`).
  Glass launcher: `cargo test --locked` 74 passed (`test_glass224.log`); `cargo build --locked --release` exit 0
  in 2m 10s (`build_glass224.log`); root `Victoria Launcher.exe` = `launcher\victoria-glass\target\release\victoria-glass.exe`
  (14,321,664 B, sha256 `3013673fb69e0fd30960ff9e7264594e32a3d563a159e2c73d251b83eb2f2524`). Native engine:
  `scripts/build_native.ps1 -Out D:\Victoria-Mandy-Bench\native -Core D:\Victoria-Mandy-Bench\d3d12\D3D12Core.dll
  -TargetDir D:\Victoria-Mandy-Bench\native\target` exit 0 in 6m 39s (engine workspace) + 1m 51s (pack),
  `build_native224.log`:
  `victoria-native.exe` 778,240 B (sha256 `61674c736aa20b0004388bc666acd3e25a14e17c313a29720e861c667cbcb312`),
  `victoria_native.dll` 26,808,320 B (`2edec229e158d74eaf906d36734e308128fc0e8109276f1f41751ddca741ac99`),
  `make-pack.exe` 16,334,848 B (`a75fbae4b6c8d1f19e94c8741a179297c37335568ec4a641feec8c7236b0d515`),
  `D3D12\D3D12Core.dll` 4,874,024 B (`70a6d47d...`, unchanged); the script checked that no builder path is in
  them. Focused tests: `cargo test --release -p victoria-gpu --lib -- low_commit:: nvprofile::` 25 passed,
  0 failed; `cargo test --release -p victoria --bin victoria -- first_start:: native::` 43 passed, 5 ignored,
  0 failed. Data check `tools/no-game-data/check_no_game_data.py` rc 0. Locale JSON files all parse.
- **Cache impact and what was not run.** The 144 replacement shaders are rebuilt and the two source changes
  (`shaders/replace/shadow_atlas_byte.hlsli` new; 7 compute `.hlsl` and `screen_probes_resolve.hlsli` changed)
  can change translated shaders: the next
  Classic start re-translates the changed shaders and prepares the affected pipelines again (minutes). The
  native engine has its own cache (`%LOCALAPPDATA%\Victoria\cache\native`) and prepares again for the new engine;
  its first start can take minutes. No game, launcher or native-engine start was done in this session; the
  glass launcher UI and F1 menu were not viewed. `base222` has not run; `run_id.txt` stays `base222`.

## Glass launcher Home rebuilt (2026-12-28 local, 2026-12-29 UTC)

- **Goal.** Rebuild the rust-glass launcher's Home to copy the user's reference image: live sunset-beach
  background, icon rail on the left, hero column, two top pills, five glass boxes on the right that stay
  hidden and each spring open only when the mouse goes to that box's place, hover effects, light on the GPU;
  then swap in the launcher and compile the launcher, `victoria.exe` and `victoria-native.exe` with the
  existing `assets/victoria-icon.ico` (sha256 `7bdfb035096655e4...`).
- **Background (`launcher/victoria-glass/src/scene.rs`, rewritten).** A procedural golden-hour beach in
  GPU shapes and the shared radial glow texture only (no bitmap): sky bands and afterglow, low sun (horizon
  0.615 of the height, sun at 0.55, 0.552), drifting lit cloud banks, distant islet with tiny palms, sea
  with 20 drifting ripple streaks, 54 twinkling flecks + 9 pinpoints as the sun's path, wet-sand gradients
  with the sun's mirror image, 22 glints + 5 sheen bands, two rolling breakers with teal bodies and lacy
  foam, shore foam and backwash lines, palm silhouettes (about 3,000 cached strokes from a `OnceLock`,
  slow sway, left crown + small left palm + right crown + islet palms), and edge vignettes. Reference
  design space is 1037x649 (aspect 1.59), scaled onto any window.
- **Frame (`shell.rs`, rewritten).** Left icon rail (glass capsule, Home/Mods/Tools/Saves/Controls, 21 pt
  icons; Tools, Save and Controls use custom drawn glyphs), selected tile and hover glow, window controls
  (minimise, close) that slide in at the top-right corner only while the pointer is in that corner, a
  full-window drag hit on the `Background` layer, `page_body` for the other pages, `scale()` and `edges()`.
- **Home (`pages.rs`).** Hero: wordmark (259x142 design), "Victoria Runtime · GTA VI (Xbox Series)",
  three key-hint lines, PLAY (shows STOP while the game is up) with hover rim glow and SAFE MODE
  (`start_play(true)`) with a drawn shield, then one state line. Top pills: preload/intro state and
  "VICTORIA · SERIES X/S PROFILE"; both open Settings. Five right-hand boxes (PROFILE, UPSCALER & FG,
  PIPELINE PRELOAD, TRAINER & MODS, DLC ENTITLEMENTS), width 245, top 110, height 76, gap 12, radius 14
  design points: each rests hidden past the right edge as a 3.4 pt handle and springs open on its own
  `ctx.animate` spring (`Tuning::new(0.42, 0.56)`) only while the pointer is in its own slot; hover
  brightens the glass and adds a glow. Live data: Series X/S toggle (saves the settings), upscaler/FG
  line from settings, "8 Workers · 32 GB RAM Allocation" with the live preload percent bar, script count
  from native + VISE + Lua mods cached for 2 s, DLC text. Boxes 0, 1 open Settings; box 3 opens Mods.
  STARTUP REPORT LOGS pill opens the logs folder. `fallback_dock` now sits in the box column. Settings
  footer has an "About Victoria" button. Old Home helpers (`profile_rows`, `resume_text`, `mods_text`,
  `split`, `RAIL`, `CARD`) removed. `preload_overlay`, `ask`, `morph_rect`, `dock_rect` and
  `preload_status` are unchanged (MINIMIZE/EXPAND, bubble bar, separate shader KB and pipeline labels kept).
- **Icon on the native engine.** `build_support/identity.rs` gains `icon(kind, file, ico)` (writes
  `1 ICON "<ico>"` and compiles it with the newest Windows Kit `rc.exe`, like `identity()`);
  `native/apps/game/build.rs` calls it for `victoria-native.exe` with `../../../assets/victoria-icon.ico`.
- **Audit fixes (`freebuff-auditor`, one pass).** A box line could run past the box with a fuller
  upscaler setting ("OptiScaler v0.9.5 · DLSS Balanced / MFG 2x"): each box line is now scaled down to the
  box's padding with `text_scaled`. The idle preload bar showed a made-up "100%": it now shows `READY` or
  `OFF` at rest and the live percent only while a preload job runs. The hover-revealed window controls
  overlapped the profile pill: the profile pill now fades out from under them while they are shown and
  takes no clicks then (`Header::controls_open` / `Launcher::controls_open`). Dead scaffolding removed
  (`block`, the rail name strings, `let _ = use_eight_pipeline_workers`), `pages.rs` module doc updated,
  chip text takes `&Rc<TextLayout>`. Left as is (known limits): the background is a stylised vector scene,
  not photoreal; "PRELOAD READY" on the pill reflects the precompile setting, not cache warmth.
- **Checks and builds.** Launcher: `cargo test --locked` 77 passed, 0 failed; `cargo build --locked
  --release` exit 0 (2m 50s after the audit fixes; `launcher_final2.log`); root `Victoria Launcher.exe` =
  `launcher/victoria-glass/target/release/victoria-glass.exe` (14,324,736 B, sha256
  `e09e803a14aa8a96205cc5f0002c1d574b257ac7463a1742d630acd15cd7178e`). Headless frame timing (1360x860,
  RTX 2080 Ti, Vulkan): at rest 0.22 ms UI, 0.97 ms encode, 0.61 ms GPU a frame; hovered box + window
  controls 0.17 / 0.83 / 0.39 ms. Native:
  `scripts/build_native.ps1 -Out D:\Victoria-Mandy-Bench\native -Core D:\Victoria-Mandy-Bench\d3d12\D3D12Core.dll
  -TargetDir D:\Victoria-Mandy-Bench\native\target` exit 0 (log `build_native_icon.log`):
  `victoria-native.exe` 901,632 B (sha256 `61b301dfe16c46d791a99698d0ca469cec25db53911bbc67cd5776572f5451e1`),
  `victoria_native.dll` 26,808,320 B (`05da7b9e0337e78e82492333c5acfa9dabbd32fea02340e65e2966d1f4e33a9b`),
  `make-pack.exe` 16,334,848 B (`e5768517933dbedb38a9ee42ce3363311ccffa744afa4de5da3812cabded07e6`),
  `D3D12\D3D12Core.dll` 4,874,024 B (`70a6d47d...`, unchanged). Classic `victoria.exe` not rebuilt: no
  Classic source changed; root exe already equals `target/release/victoria.exe` (49,971,712 B, sha256
  `6542270de5eb005ca5ffbbf0c65098dd7dd3d48edac0e9e14315be7db83763b4`). Icon check (`pe_icons.py`):
  `Victoria Launcher.exe`, `victoria.exe` and `native/victoria-native.exe` each have RT_ICON x13 +
  RT_GROUP_ICON x1. Data check rc 0 (`datacheck_launcher.log`).
- **Visual check.** Rendered in rust-glass `Headless` (1360x860, RTX 2080 Ti, Vulkan) and viewed as 13
  stills in `%TEMP%\vic_shot`: rest state, each of the five boxes hovered in turn, PLAY hover, logs pill
  hover, window controls, Settings, Controls, Mods, About. The first pass showed bare-twig palms, misplaced
  islet palms and faint clouds; the rewritten frond fringe, horizon-placed islet palms and stronger cloud
  contrast fixed them. A second pass after the audit fixes (`%TEMP%\vic_shot2`) confirmed the fitted
  upscaler line, the `READY` label on the idle preload bar and the profile pill gone from under the shown
  window controls. **Not tried by hand:** the live window, the spring timing under a real mouse, and
  drag/window-control clicks.

## Glass launcher follow-up: report pill auto-hide, ENGINE swap, rail tabs, info tab (2026-12-29)

- **Goal.** Two user requests: (1) make the STARTUP REPORT LOGS pill auto-hide and add another spring
  box to swap between the native engine and the Classic engine; (2) add two left-rail tabs (Launcher
  settings under Home, then Game settings), a round rust-glass info button at the far bottom-left that
  opens a project info tab (facts from the Obsidian vault, the GitHub description and GTA HUB), and make
  the selected rail tile a circle that slides live between tabs.
- **Home (`pages.rs`).** `BOXES = 6`: the sixth box is ENGINE at slot 5 (top 550 design), with the
  "Classic engine · Victoria Runtime" / "Native engine · Experimental build" line, an
  "ACTIVE: CLASSIC/NATIVE ENGINE" chip and a two-part CLASSIC|NATIVE capsule at the top right
  (`engine_swap`, sliding highlight on `home-engine-swap`, hit areas only while the box is open past
  0.55). CLASSIC saves `engine = classic`; NATIVE opens the usual native-engine question when
  `native\ictoria-native.exe` is there, else flashes that it is not installed. The logs pill moved to
  `logs_slot` under the hero (left 95, top 550, 168x29 design): it rests off the left edge as a 3.4 pt
  handle and springs out on the `home-logs-open` spring (same 0.42/0.56 tuning as the boxes); a click
  opens the logs folder only when open past 0.55. The hint line now says `[F1] Settings` and the missing
  game-folder line points to Launcher settings. Top pills and boxes 0/1 open Game settings.
- **Frame (`shell.rs`).** Rail is 7 entries (Home, Launcher settings `Icon::Gear`, Game settings
  `Icon::Sliders`, Mods, Tools, Saves, Controls), pitch 41, rail height 307 design. The selected tile is
  a circle (`Corner::Capsule` on the 34k tile) at a spring `rail-hl-y` in design units (so a resize keeps
  it on its tab); it fades in place (`rail-hl-on`) while About is open, kept by `Header.rail_at`. The round
  info button (44 design glass circle, `Icon::Info`, 20 design from the bottom) opens `Page::About`; only
  the circle itself takes hover and clicks. Hovered tabs show a faint circle.
- **Pages (`pages.rs`, `app.rs`).** `Page::GameSettings` added. `settings()` is now "Launcher settings"
  (game folder, folders & advanced, liquid glass, Save, About Victoria button); `game_settings()` holds
  CONSOLE PROFILE & ENGINE (Series S/X tiles + engine row), STARTUP & PIPELINES (prewarm, intro skip,
  status pills) and Save. Both share a `settings_hero` helper. About rewritten on `region` + `ScrollArea`
  + glass panels: WHAT VICTORIA IS, LINEAGE (Leonida → Mandy → VIctory → LARP → Victoria), WHERE TO FIND
  IT (GitHub `ponker/Victoria`, GTA HUB mirror `git.gtahub.st/rewarded/Victoria`, Discord, vault notes),
  BUILD, CREDITS, THIS MACHINE.
- **Audit fixes (`freebuff-auditor`, one pass).** Home routing after the settings split (pills and the
  PROFILE/UPSCALER boxes now open Game settings; hint and missing-folder text renamed); rail highlight
  spring in design units; info button circle-only hit and no hidden toggle-back; the unrequested GAME
  LANGUAGE field removed; About facts corrected (ViceHook 0.28.1 is in `mods\`, Discord is linked from
  the repo only, Menyoo licence wording, procedural backdrop note, Mandy/LARP credit wording); dead
  legacy F10 panel (`runtime_settings_panel`, `section_strip`, `runtime_grid`, `runtime_row`,
  `runtime_label`, about 370 lines) deleted; duplicated settings hero folded into `settings_hero`; two
  geometry unit tests added (`engine_swap`, logs pill rest position).
- **Checks and builds.** Launcher `cargo test --locked` 80 passed, 0 failed; `cargo build --locked
  --release` exit 0 (2m 22s, `launcher_followup2.log`); root `Victoria Launcher.exe` =
  `launcher/victoria-glass/target/release/victoria-glass.exe` (14,368,768 B, sha256
  `cab00ae27d7484975fab30a3fbbb0cadecdcae24b62a11ce765748b346d3ce71`), RT_ICON x13 + RT_GROUP_ICON x1.
  `victoria.exe` (49,971,712 B, `6542270d...`) and `native/victoria-native.exe` (901,632 B, `61b301df...`)
  unchanged. Data check rc 0.
- **Visual check.** Headless `Headless` stills viewed (1360x860, plus 1360x1240 for the long pages):
  Home rest, ENGINE box open (CLASSIC active), logs pill open, highlight mid-slide to Controls, Controls
  settled, Launcher settings, Game settings (short and tall), About (short and tall). Headless click
  checks passed: rail tabs open their pages, the top pill and PROFILE box open Game settings, the info
  button opens About, and a click on the square corner outside the circle does not. **Not tried by hand:**
  the live window, spring feel, drag and real mouse clicks.


## Native runtime: MFG Unlocker and Streamline beside victoria.exe (2026-12-29)

- **Symptom.** Native-engine start from the glass launcher (log `%LOCALAPPDATA%\Victoria\cache\native\logs\native.log`,
  2026-12-29T06:30Z): `VICKI_MFG_UNLOCKER=1` and `VICKI_NATIVE_FG_BACKEND=streamline` came from the menu's file,
  but Streamline stopped with `Streamline's files: sl.interposer.dll is not there`, so frame generation ran
  `2x by FSR (3x was asked for)`.
- **Cause.** The native game runs from `%LOCALAPPDATA%\Victoria\cache\native\program\victoria-native-game.exe`,
  and `render/nvidia_files.rs::above()` took the folder above that program (`...\cache\native`) as `victoria.exe`'s
  folder. `streamline::folders()` and `unlocker(..., above)` looked in `cache\native\streamline` and `cache\native\mfg`
  only. The real `streamline\` (six signed NVIDIA files) and `mfg\MFGUnlocker.dll` sit beside `victoria.exe`
  (`D:\Victoria-Mandy-Bench`). `dlss\` and `fsr\` worked only because `apps/victoria/src/native.rs` passes them
  by `VICKI_NATIVE_DLSS_PATH` / `VICKI_NATIVE_FSR_PATH`.
- **Fix (`native/crates/victoria-native-pc/src/render/nvidia_files.rs`).** `above()` now returns the folder
  `VICKI_NATIVE_BESIDE` names (the folder of `victoria.exe`, already set by `native.rs`) when it is a folder,
  else the old folder above the program. One function fixes both the `streamline` folder and `mfg\MFGUnlocker.dll`;
  the doc comment and `native/docs/PC_RENDER.md` already described the beside-`victoria.exe` place. New test
  `the_folder_of_victoria_exe_counts_above_a_program_in_the_cache`.
- **Checks and build.** `cargo test --release --locked -p victoria-native-pc --lib -- nvidia_files`: 3 passed;
  `-- render::streamline`: 25 passed. `scripts/build_native.ps1 -Out D:\Victoria-Mandy-Bench\native -Core
  D:\Victoria-Mandy-Bench\d3d12\D3D12Core.dll -TargetDir D:\Victoria-Mandy-Bench\native\target` exit 0
  (`build_native_mfg.log`): `victoria_native.dll` 26,805,248 B (sha256 `59b70a77737e4e6a...`), `victoria-native.exe`
  901,632 B (`2e8cd7ca452602f7...`), `make-pack.exe` and `D3D12\D3D12Core.dll` unchanged; builder-path check passed.
  `victoria.exe` and the glass launcher were not rebuilt. **Not run:** no native start with the fix; the next start
  copies the new `victoria_native.dll` to the cache, and the log should say `Streamline: MFG Unlocker is loaded
  before it: ...` and `Streamline: loaded from D:\Victoria-Mandy-Bench\streamline`; frame generation should then
  be DLSS's through Streamline.

## Glass launcher: resizable window, fullscreen button, Tools and Save icons (2026-12-29)

- **Goal.** Three user requests before the next run: make the glass launcher window resizable, add a
  fullscreen option to the minimise and close bar (the top-right window controls), and fix the two
  off-looking left-rail icons (Tools and Save).
- **Resizable (`shell.rs`, `window.rs`).** The edge resize existed but was blocked: `header()` started
  `window::drag` on every background press, including a press on the border, before `edges()` ran, and
  winit ignores `drag_resize_window` while its drag guard is set. One `resize_edge(screen, k,
  press_origin, fullscreen)` helper now answers for both: `header()` skips the drag when the press starts
  on the window controls or on an edge (`press_origin`, not the current pointer, so the two agree), and
  `edges()` calls `window::resize` with that edge. Fullscreen and presses on the controls (their top
  edge meets the top border band) never start a resize or a drag. The controls hover zone is the
  capsule's own place up to the corner, not 146 design points left of it, and each button hit is the
  capsule's full height, so the profile pill stays clickable left of the capsule.
- **Window controls (`shell.rs`, `window.rs`).** The top-right capsule is 96 design points wide and holds
  three buttons: minimise (line), fullscreen (square outline; a restore icon, two offset squares, while
  fullscreen) and close (X, red hover). Fullscreen is winit `Fullscreen::Borderless(None)` on the
  monitor the window is on (`window::toggle_fullscreen`); the same button leaves it and winit puts the
  window back at its earlier place and size. `window::is_fullscreen` reads the state each frame.
- **Rail icons (`rust-glass/src/icon.rs`, `shell.rs`).** `Icon::Tools` (a wrench) and `Icon::Save` (a
  floppy disk) were added to the built-in vector icon set and replace the hand-drawn `glyph_tools` and
  `glyph_save` in `shell.rs`; the rail draws them like the other icons. The Controls glyph stays custom.
- **Audit (`freebuff-auditor`, one pass).** Fixed: edge decision now uses the press start in one shared
  helper (`header` and `edges` agree); controls hover zone tied to the capsule and button hits at full
  capsule height; `window.rs` module doc updated; test for `resize_edge`. Left as is: `glyph_controls`
  remains a custom glyph in `shell.rs`; fullscreen and live resizing were not tried in a running window.
- **Checks and builds.** Launcher `cargo test --locked` 83 passed, 0 failed; `cargo build --locked
  --release` exit 0 (2m 42s, `D:\Victoria-perf\launcher_resize_build.log`); root `Victoria Launcher.exe`
  = `launcher/victoria-glass/target/release/victoria-glass.exe` (14,374,400 B, sha256
  `cb5483485f1756da...`). Data check rc 0. `victoria.exe` and `native/victoria-native.exe` were not
  rebuilt. Headless stills (`%TEMP%\vic_shot3`, `D:\Victoria-perf\shot3.py`, both removed): icon sheet
  (built-ins plus Tools and Save at 96 and 30 px), rail crop at Home, and the top-right controls with
  the three buttons (profile pill faded under them). **Not tried by hand:** the live window: edge and
  corner resizing, the fullscreen toggle and restore icon, fullscreen back to the old size, and real
  clicks on the new button.

## Release v2.2.4 (2026-12-29)

- **Packager:** `tools\release\package.py` (standard-library Python) with `tools\release\README.md`,
  `pins.json`, `package-README.md`, `package-AGENTS.md` and `THIRD-PARTY-NOTICES.txt`. It builds the allowlisted
  package folder, writes the package `SHA256SUMS.txt` last, zips the folder (`Victoria-v2.2.4-win64.zip`) and
  an outer `SHA256SUMS.txt`, and verifies a folder or a zip (`--verify`). `--check` first checks: root
  `victoria.exe` equals `target\release\victoria.exe`; root `Victoria Launcher.exe` equals the built
  `launcher\victoria-glass\target\release\victoria-glass.exe` and is newer than its sources;
  `shader-replace\` equals `target\shader-replace` (911 files); every pinned payload file matches
  `pins.json` (121 files); `tools\no-game-data\check_no_game_data.py` passes.
- **Package contents:** bench root layout: `victoria.exe` 2.2.4, `Victoria Launcher.exe` (glass launcher with
  the resize/controls round), `victoria-icon.ico`, `pipeline-recipes.bin`, `SDL3.dll`, `controls.ini`, runtime
  packages (`dlss\`, `streamline\`, `mfg\`, `fsr\`, `dlss-nr-compat\`, `d3d12\`), `shader-replace\`, the
  experimental native engine (`native\`: `victoria-native.exe` with the MFG Unlocker fix, `victoria_native.dll`,
  `make-pack.exe`, `D3D12\D3D12Core.dll`), VISE 0.9.5 (loader, `profiles\` including the native profile,
  `plugins\`, `scripts\lib\`), Menyoo DX12 reskin, ViceHook 0.28.1, the 5 VISE Lua mods, `menyooStuff\`,
  `assets\`, `tools\launcher_i18n\`, the user docs, the launcher source (`launcher\victoria-glass\`,
  `launcher\rust-glass\`, no `target\`), `README.md`, `AGENTS.md`, `RELEASE.txt`, `BUILD.txt`,
  `THIRD-PARTY-NOTICES.txt` (crates notices + bundled components), `licenses\` and `LICENSE`.
- **No source zip in the package:** the full source is published (below), so `RELEASE.txt`/`BUILD.txt` name the
  repository, tag and commit instead; the launcher source folders still ship.
- **Licences added:** `licenses\` now also holds the third-party texts that were missing from the bench:
  Agility SDK (`D3D12_LICENSE.txt`, `D3D12_LICENSE-CODE.txt` from the v0.2.0 release), Streamline
  (`Streamline_LICENSE.txt`, `Streamline_3rd-party-licenses.md`, `Streamline_reflex.license.txt`,
  `Streamline_nvngx_dlss.license.txt`), `FidelityFX_v2_LICENSE.md` (FSR), `SDL3_LICENSE.txt` (Zlib) and
  `MFG-Unlocker_LICENSE.txt` (MIT, `dashdogy/MFG-Unlocker`). `docs\licenses\VI-Ultrawide.txt` and `ViceHook.txt`
  ship too.
- **Docs updated to v2.2.4:** `docs\releases.md` (package contents; source at tag `v2.2.4` in the two repos),
  `docs\faq.md`, `docs\setup-and-quickstart.md`, `docs\troubleshooting-and-crashes.md`
  (`Victoria-v2.2.4-win64.zip`, Mandy v2.2.4). `.gitignore` now ignores run logs and state beside the exe
  (`RTXMFG-*`, `RTX40MFG-UI*`, `game-folder.txt`, `mods\*.log`, `plugins\*.log`, `plugins\*.orig`,
  `menyooStuff\*.log`, `vise.log`, `launcher\rust-glass\target\`).
- **Repos updated:** `https://github.com/ponker/Victoria` and `https://git.gtahub.st/rewarded/Victoria`, branch
  `victoria-base`, now hold the Mandy v2.2.4-based fork tree as a merge over each repo's old Larp head (old
  history and the `v0.2.0` tags kept; no force push). Tag `v2.2.4` on both repos. No binaries, runtime packages
  or game data are committed; the local bench tag `v2.2.4` and the release commits were made with the
  passthrough identity `ponker <ponker@users.noreply.github.com>`.
- **Release:** GitHub release `v2.2.4` and GTA HUB release `v2.2.4` with `Victoria-v2.2.4-win64.zip` and
  `SHA256SUMS.txt` (the GTA HUB zip upload is attempted; if the server refuses the big zip, the release stays
  there without it for a manual upload). Build output: `D:\Victoria-Release\v2.2.4\`.
