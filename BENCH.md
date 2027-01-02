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


## Vodka Continued 1.1.5 performance ports: XMA, title heap, shader scan (2027-01-01 UTC)

- **Request.** Port over any performance changes from Vodka Continued on GTAHub (`https://git.gtahub.st/ClemEsBot1/vodka-continued`) that suit Victoria. Clone at `D:\Victoria-perf\vodka-continued` (full history; HEAD tag `vodka-continued-1.1.5` `c978c88`); release notes 1.1.0-1.1.5 and its performance commits were compared with Victoria.
- **Ported (working tree, uncommitted; HEAD `7e1d36f8c` on `victoria-mandy-bench`):**
  1. **XMA decoder (`crates/victoria-formats/src/xma.rs`, from `4f5fde4b` by Sinkleberg, in 1.1.4):** expanded vec4 VLC leaves (`signed_vectors`, `Codes::vectors`) consume each direct vector's sign suffix in one lookup; `coefficients` reads signed vectors directly and tracks run-level zeros only when needed; `dequantize` applies the stereo transform and per-band gain in place before `imdct_half`, removing the 512-sample temporary buffer and its write pass. New `crates/victoria-formats/src/xma/subframe_tests.rs` from the same commit (2 active tests + ignored timing test), adapted to `Bits` fields; `stereo_frame_with_step` rebuilds the old wire code from the expanded table (output unchanged).
  2. **Title-heap residency default (`crates/victoria-core/src/bench.rs`, `crates/victoria-gpu/src/residency.rs`, from `d4c75bad`, after Darner PR 1180 by Baphomet):** `VICKI_RESIDENCY_TITLE_HEAP=1` added to `BENCH_DEFAULTS` (five defaults); existing env values still win. The rank was already in `residency.rs`; the bench default turns it on.
  3. **Shader file scan (`apps/victoria/src/translate.rs`, from `fc639879`):** `shader_files` restricts a complete game folder (`game_scarlett_master.exe` + `shaders.rpf`) to those two files and sorted top-level `*.dll`; other paths still read whole. Applied to `run` and `precompile` (named paths kept for unread-file errors). Unit test added.
- **Docs.** `docs/credits.md` credits Vodka Continued (`4f5fde4b`, `d4c75bad`, `fc639879`); `docs/environment-variables.md` lists five Victoria defaults and the title-heap row says `off (1 in Victoria defaults)`; `AGENTS.md` bench-defaults row updated; `BENCH.md` Tuning defaults table names the current `VICKI_*` variables and five defaults.
- **Skipped.** Native-renderer-only changes; warm manifest/exe hash (Victoria has none); ecoqos (absent in Victoria); pipeline wait cap (Victoria has different `wait`/`waits_for_all` rules); empty-page walk pressure change (Victoria's is opt-in); shadow/texture micro-optimisations (code shapes differ).
- **Checks.** `cargo test -p victoria-formats xma`: 31 passed, 0 failed, 5 ignored, both before and after the decoder change (`mixed_tiles_match_original_pcm_through_flush` digests and the stereo pinned samples unchanged). `cargo test -p victoria-core bench`: 3 passed. `cargo test -p victoria --bin victoria translate`: 10 passed. `cargo check -p victoria`: exit 0 (existing warnings only). `python -I tools/no-game-data/check_no_game_data.py`: rc 0. Logs in `D:\Victoria-perf\xma_baseline_test.log`, `xma_test_after.log`, `bench_test.log`, `translate_test.log`, `victoria_check_vodka.log`, `no_game_data_vodka.log`.
- **Not run.** No game/GPU run, no A/B measurement, no release build; root `victoria.exe` and the v2.2.5 package still hold the earlier build.

## Release v2.2.5 package rebuilt with the new launcher and docs; GitHub assets updated (2026-12-31 UTC)

- **Request.** Rebuild the v2.2.5 release package with the new `Victoria Launcher.exe` and updated docs,
  then update the GitHub release assets.
- **Pins and checks.** `python -I tools/release/package.py --write-pins` rewrote `tools/release/pins.json`
  (121 files; one changed pin: `Victoria Launcher.exe` `4abf6664...` -> `5c3fe362...`); `--check` passed
  (pins 121 files match; `victoria.exe`, `Victoria Launcher.exe`, `shader-replace` 911 files; data check rc 0).
  The `pins.json` change stays in the bench working tree (uncommitted).
- **Build.** `python -I tools/release/package.py --build --out D:\Victoria-Release\v2.2.5-rebuild
  --commit 9548e8ae6687db8b6a3610cff253575cdaf2870b` exit 0 (`D:\Victoria-perf\release_build_v225_rebuild.log`):
  1,146 files + `SHA256SUMS.txt`; folder 791,169,445 B; zip `Victoria-v2.2.5-win64.zip` 438,475,099 B,
  SHA-256 `ae3eabc1f39620760e8b10fb868e5364c0b4895b0a64e31458ff36a225047b7a`; outer `SHA256SUMS.txt`
  sha256 `8e7023c783236eb4be137a20c819afd77d77221642fd9663dd238a321c7b96ee`. `--verify` passed on the folder,
  the zip and a fresh extraction (removed after). Staged `Victoria Launcher.exe` = `5c3fe362...` (new About
  strings inside); staged `docs/*.md` and `pages.rs` equal the working tree; `RELEASE.txt`/`BUILD.txt` name
  commit `9548e8ae6687...` (branch `victoria-base`; tag `v2.2.5` stays at `c76c33b9...` / `d598cd75...`).
  Old build kept at `D:\Victoria-perf\backups\release-v2.2.5-first`; new package is in `D:\Victoria-Release\v2.2.5`.
- **GitHub release.** `gh release edit v2.2.5 -R ponker/Victoria --notes-file D:\Victoria-perf\release-notes-v2.2.5.md`
  (new zip size/hash, new launcher checksum, rebuilt note, source commit) and `gh release upload ... --clobber`
  replaced both assets. API check: 2 assets; `Victoria-v2.2.5-win64.zip` 438,475,099 B digest
  `sha256:ae3eabc1...`; `SHA256SUMS.txt` 92 B digest `sha256:8e7023c7...`; body has the new zip and launcher
  hashes. GTA HUB release v2.2.5 (id 29869) was not changed: it still has the old `SHA256SUMS.txt` and no zip;
  **upload the new zip and `SHA256SUMS.txt` to GTA HUB by hand**.
- **Not done:** no new tag, no repo push, no launcher UI run; `pins.json` and the records stay in the bench
  working tree.

## Docs and About wording fixed for Victoria; launcher rebuilt (2026-12-31 UTC)

- **Request.** Change the README SmartScreen line ("choose More info, then Run again") to "Run anyway",
  audit the rest of Victoria's docs and the glass launcher About text for Mandy-leftover wording, rebuild
  `Victoria Launcher.exe` with the new About text, and commit and push the docs changes to both repos.
- **Docs.** `README.md` line 123 now says "choose **More info**, then **Run anyway**." `CONTRIBUTING.md`,
  `.github/PULL_REQUEST_TEMPLATE.md`, `.github/ISSUE_TEMPLATE/config.yml` and `docs/README.md`, `architecture.md`,
  `backlog-maintenance.md`, `credits.md`, `environment-variables.md`, `faq.md`, `native-engine.md`,
  `pipeline-recipes.md`, `releases.md`, `setup-and-quickstart.md`, `troubleshooting-and-crashes.md`, plus
  `native/docs/PC_RENDER.md` and `native/docs/PC_SYSTEM.md` now read as Victoria's own project: repo
  `ponker/Victoria`, branch `victoria-base`, issues/PR links, `VICKI_*` names, your maintainer review rule.
  Kept as base references: credits/provenance, old folder and profile names (`Mandy` Pictures folder,
  `Mandy (shader heap)`, `Mandy/Leonida` data folders), upstream base docs (`where-is-mandy.md`,
  `mandy-restore.md`, `launcher-message.md`), old Leonida-era `docs/launchers/*.bat` templates, base Tauri
  launcher READMEs (`launcher/README.md`, `launcher/README-LINUX.md`), tools README provenance, package base
  credits. Code string `mandy get-xess` kept (matches the code).
- **About page.** `launcher/victoria-glass/src/pages.rs` `about()` rewritten: no "fork of a fork of a fork"
  line, old OptiScaler-only GitHub blurb or "bench build" phrases; Mandy is shown as Victoria's base. The
  built exe embeds the new About strings and no longer the old "fork of a fork of a fork, made to get" line.
- **Build.** `cargo check --offline` passed (warnings only); `cargo build --locked --offline --release
  --manifest-path launcher/victoria-glass/Cargo.toml` exit 0 in 2m 06s (`D:\Victoria-perf\build_glass_about.log`);
  root `Victoria Launcher.exe` copied from `launcher/victoria-glass/target/release/victoria-glass.exe`:
  14,381,568 B, sha256 `5c3fe3625928ca8763b80e13a9b6844e101b0d764120691240c706e611998f27`. Not run: the
  launcher UI (the new About text was not viewed on screen); the v2.2.5 release zip still holds the earlier
  launcher exe and package docs.
- **Commit and push.** Temp index in `D:\Victoria-perf` (`victoria_docs_idx`), read from each remote's
  `victoria-base` head, `git add -A` over the bench working tree (bench index at `7e1d36f8c` and working
  tree untouched; no force push): tree `c1f154e95c7b0cb4f41e575e4b41fbe03a56d03b` (20 files changed over
  the v2.2.5 release tree `b88a7d2f987c`: the docs and About edits plus the `AGENTS.md`/`BENCH.md` records
  of the v2.2.5 source push; 88 insertions, 56 deletions). GitHub `victoria-base`
  `c76c33b96760...` -> `9548e8ae6687db8b6a3610cff253575cdaf2870b`; GTA HUB `victoria-base`
  `d598cd75249d...` -> `5abce86ba25b129e2f0728bde1303e02cefdd118`; message "Victoria docs and launcher
  About: Victoria's own project wording" (`D:\Victoria-perf\msg-v225-docs.txt`), author
  `ponker <ponker@users.noreply.github.com>`; `git ls-remote` confirmed both. No tag, zip or release
  changed; the records of this push stay in the bench working tree (uncommitted).

## Release v2.2.5 built and published; READMEs rewritten for Victoria (2026-12-31 UTC)

- **Request.** Build the release zip, push it to the GitHub repo, set up the GTA HUB release for a manual zip upload,
  and audit the repo READMEs (they read as Mandy's text; Victoria is its own project).
- **README rewrite.** `README.md` rewritten in Victoria's own words: Victoria as its own project, a short lineage line
  (Mandy v2.2.5 base; Mandy team credited), "What Victoria adds", Status with Mandy's 2026-12-13 figures labelled as
  the base's, rewritten Playing it / launcher / In the game / Without the launcher / Known problems / Credits, a
  "Based on Mandy" section and a Victoria section, and no PortWatch comment. `tools/release/package-README.md`,
  `package-AGENTS.md` and `package.py` base wording changed the same way; `package.py` `VERSION`/`BASE_VERSION`
  were still 2.2.4 and are now 2.2.5; `pins.json` rewritten (121 files) and `--check` passed.
- **Release commit and tag.** Temp index in `D:\Victoria-perf` (bench index at `7e1d36f8c` and working tree
  untouched; no force push): tree `b88a7d2f987c8b5ea2183db469842b456fff79b6` (7 files changed over `c4f8a6b0`: `AGENTS.md`,
  `BENCH.md`, `README.md`, `tools/release/package-AGENTS.md`, `package-README.md`, `package.py`, `pins.json`).
  GitHub `victoria-base` `5dc8e27fa` -> `c76c33b96760748bebc92bc971becc541bec1dfc`; GTA HUB `victoria-base`
  `93d2e92d1` -> `d598cd75249d218c625df9ef9c4537a65e51198d`; annotated tag `v2.2.5` on both (GitHub
  `7e49e9939f6684e5cd941c61396aec4456cd4dd7`, GTA HUB `a7011a9c87dc85f9ab9e6bbcbac54c2884e647fd`). `git ls-remote` confirmed.
- **Package.** `python -I tools/release/package.py --build --out D:\Victoria-Release\v2.2.5 --commit c76c33b96760...`
  exit 0: 1,146 files + `SHA256SUMS.txt`; folder 791,169,433 B; zip `Victoria-v2.2.5-win64.zip` 438,474,979 B,
  SHA-256 `791465230bd8d655f122ab08628c1d6b87594d7bd0087c902c64a8fb243bcaa3`. `--verify` passed on the folder, the zip
  and a fresh extraction (all removed after). `--check` passed before the build. Binaries: `victoria.exe` 50,570,752 B
  `103e4923...`, `Victoria Launcher.exe` 14,381,568 B `4abf6664...`, `native\victoria-native.exe` 904,192 B `521dc6af...`,
  `victoria_native.dll` 28,571,136 B `b820ca31...` (unchanged from the v2.2.5 builds).
- **GitHub release.** `v2.2.5` published, latest, "Victoria v2.2.5 - Windows x64" (`D:\Victoria-perf\release-notes-v2.2.5.md`);
  assets `Victoria-v2.2.5-win64.zip` (438,474,979 B) and `SHA256SUMS.txt` (92 B) uploaded. URL:
  https://github.com/ponker/Victoria/releases/tag/v2.2.5
- **GTA HUB release.** Created through the Forgejo API (release id 29869,
  https://git.gtahub.st/rewarded/Victoria/releases/tag/v2.2.5) with the same title and notes and `SHA256SUMS.txt`
  (asset id 28754); the big zip was not uploaded (the old connection cut), so **the zip must be uploaded to GTA HUB by hand**.
- **Also this session:** the GitHub repo short description was replaced earlier (no longer "slop-coded and plaigarized");
  the GTA HUB short description was not changed. No game, launcher or native run; the bench working tree stays uncommitted
  and these two record files are edited after the release commit.

## Source pushed: Mandy v2.2.5 base and Tequila v1.0.0 ports (2026-12-31 UTC)

- **Request.** Commit the source changes to the two Victoria repos.
- **Method.** Temp index in `D:\Victoria-perf` (`victoria_idx`), read from each remote's `victoria-base` head, then `git add -A` over the
  bench working tree (`.gitignore` keeps binaries, runtime packages, game data and run files out); `git write-tree` gave one tree for both
  repos: `c4f8a6b07d812b5807f159bea4455fc199cf2cd2` (3,885 files; 495 changes over the old tree `000f66eb6`: 82 added, 413 modified,
  0 deleted). The bench index (still at HEAD `7e1d36f8c`) and working tree were not touched. Commits made with `git commit-tree` as
  `ponker <ponker@users.noreply.github.com>`; no force push.
- **Heads before:** GitHub `victoria-base` `163092fa0` (READMEs commit); GTA HUB `victoria-base` `6cf2b2ca0` (README edits on its own
  "Update README.md" chain since `80d6d516c`; same tree `000f66eb6` as GitHub).
- **Pushed (`git ls-remote` confirmed):** GitHub `victoria-base` = `5dc8e27fa676cad2c8b8fbbde07715dab93de452` (parent `163092fa0`);
  GTA HUB `victoria-base` = `93d2e92d19ce35bb4e4f8be5c4937589644ad964` (parent `6cf2b2ca0`); both trees `c4f8a6b07d812b580...`. Message
  "Victoria v2.2.5: Mandy v2.2.5 base with the Victoria fork and Tequila v1.0.0 native ports" (`D:\Victoria-perf\msg-v225.txt`).
  No new tag; tags `v2.2.4` stay `cb3ccc064` / `5d723242a`.
- **Contents of the delta:** the Mandy v2.2.5 merge (new `crates/victoria-wide`, `apps/victoria` and `crates/victoria-gpu` modules,
  FSR Ray Regeneration, native updates, locales), the three Tequila ports (`render/residency.rs`, `render/governor.rs`,
  `victoria-native-core/src/memory.rs`, threads priority, `native/docs/PC_RENDER.md`), the glass launcher ENGINE swap control and the
  native MFG Unlocker folder fix since the v2.2.4 source, and the record updates (`AGENTS.md`, `BENCH.md`, `docs/credits.md`,
  `docs/environment-variables.md`). No binaries, runtime packages or game data.
- **Not done:** no release zip, tag, release notes or release body changed; the v2.2.4 release assets still hold the old source. The
  records about this push stay in the bench working tree only (uncommitted, as the bench always is).

## Tequila v1.0.0 performance ports (2026-12-30 local, 2026-12-31 UTC)

- **Source.** The latest recompdev VODKA-lineage release on GTAHub is **Tequila v1.0.0** (`https://git.gtahub.st/github/recompdev--tequila`,
  read-only mirror of `github.com/recompdev/tequila`; release 2026-12-30 04:02 UTC, tag `v1.0.0`, build
  `e5ae11a553eb-20261230034931`). `git.gtahub.st/recompdev` has 0 repos and `skuza/vodka` is the older VODKA; the "VODKA 1.0.0
  Community Revival" hits are other forks. Source tarball kept at `D:\Victoria-perf\tequila\tequila-v1.0.0.tar.gz`, extracted to
  `D:\Victoria-perf\tequila\recompdev--tequila\`. Its native engine is a sibling fork of the same engine as our
  `native/crates/victoria-native-pc` + `victoria-native-core` (heavily diverged), so each change was adapted, not copied. Many of its
  v1.0.0 render items are already in our 2.2.5 base (`VICKI_PIPELINE_WAIT_MS`, `VICKI_KEEP_GRAPHICS_PIPELINES`, vendored
  `fast-bcpack` BC7 decode).
- **Ported (3, `native/` only, no Classic or shader change; credits in `docs/credits.md`; env rows in `docs/environment-variables.md`,
  895 -> 898 `VICKI_*` rows; docs in `native/docs/PC_RENDER.md` "Local residency and the WDDM governor").**
  - **WDDM D3DKMT VRAM governor** — `VICKI_MEMORY_GOVERNOR` (default on). New
    `native/crates/victoria-native-pc/src/render/residency.rs` (this process's local segment group requested/demoted via
    `D3DKMTQueryStatistics`, at most every 50 ms, and the adapter's local total) and `render/governor.rs` (fit estimate: 95 % of
    dedicated memory less other processes' resident bytes, never above the DXGI budget; burst reserve 960 MiB, 640 MiB on cards of
    7 GiB or less, 1,536 MiB from 10 to under 14 GiB; tight when free < reserve or >= 8 MiB demoted, recovers after 750 ms with
    256 MiB more free and < 8 MiB demoted; urgent when free < 400 MiB (750 MiB once urgent) or >= 32 MiB demoted). Fed into
    `card::look()` (`IS_SHORT |= tight || used > target`, `IS_FULL |= urgent`), `card::is_done_with()` (`|| urgent`),
    `card::memory_line()` (WDDM figures ahead of DXGI's), the file worker's short flag (`files_card.rs` `Card::budget`:
    `|| governor::pressured(used)` = tight, over target or urgent) and the host cache (`files.rs` `under_pressure`:
    `|| governor::tight_on(used)`). Off: DXGI policy alone (target `u64::MAX`, no tight/urgent). Unsupported (Wine, unified memory,
    multi-node, inconsistent counters): DXGI alone; a failed query is retried after 30 s. From tequila `render/governor.rs` +
    `render/residency.rs` (after LarpSandwich Native / MochaMishu, GPL-3.0-or-later).
  - **mimalloc purge delay by physical RAM** — `VICKI_MIMALLOC_PURGE_MS` (default `auto`: 5000 ms with > 20 GiB of installed RAM,
    else 200 ms). New `native/crates/victoria-native-core/src/memory.rs` (stack only: `GetPhysicallyInstalledSystemMemory`, fallback
    `GlobalMemoryStatusEx` + 512 MiB; stack-only `GetEnvironmentVariableW`, no allocator) + `pub mod memory` in lib.rs;
    `native/apps/game/src/lib.rs` `begin()` sets `mi_option_set_default(GOES_BACK_AFTER, mimalloc_purge_delay_ms())` instead of the
    fixed 200. From tequila `larp-core/src/large_pages.rs` (`purge_delay_for`), after larp-more-better v0.6.3 (GPL-3.0-or-later).
  - **`ABOVE_NORMAL_PRIORITY_CLASS` process priority** — `VICKI_PC_PROCESS_PRIORITY` (default `auto`: from 14 logical processors;
    `above`/`1`/`on`/`true`/`yes` always; `0`/`off`/`false`/`no`/`normal` never). `native/crates/victoria-native-pc/src/system/threads.rs`
    `process()`: `SetPriorityClass(..., ABOVE_NORMAL_PRIORITY_CLASS)` unless the process is already at idle priority (the launcher
    starts the game that way in tests). From tequila `system/threads.rs` (`want_above_normal_process`); the 5800XT has 8 C / 16 T,
    so it applies here.
- **Skipped (and why).** `fast-bcpack` 0.2.0 -> 0.2.1 (crates.io returns HTTP 403 here; 0.2.1 is not in the local cargo cache);
  DualSense BT haptics wait (our `haptics/bluetooth.rs` already sleeps to the due time, no 1 ms spin); the deep render rewrites
  and tequila-specific or visual items: `LARP_PC_STREAM_SMOOTH`, `LARP_PC_HAND_OVER`, `LARP_PC_BARRIER_V2`, `LARP_PC_ORDER_V2`,
  `LARP_PC_RECORDER_V2`, `LARP_PC_VIEWS_V2`, `LARP_PC_BUFFERS_V2`, `LARP_PC_RT_V2`, `LARP_PC_DMA_FILES_V2`, `LARP_PC_FILE_NEW_MS`,
  `LARP_PC_FILE_FINER_MIB`/`AT_ONCE_MIB`, `LARP_PC_RENDER_NEAR`, `LARP_PC_SL_KEEP_ON_CUT`, `LARP_PC_TEXTURE_FADE`,
  `LARP_PC_VISIBLE_GUARD`, `LARP_PC_EARLY_HEAPS`, `LARP_SHARED_PAGES`, `LARP_PC_TURN_SMOOTH`, DLSS reset retirement, depth
  twins/spare heap, 15 native shaders, XeSS/OptiScaler, RenoDX.4 HDR, full ultrawide, launcher UI/F10/mods.
- **Checks.** `cargo check --locked --offline -p victoria-native-core -p victoria-native-pc -p victoria-native --lib` exit 0 (only
  pre-existing warnings). Focused tests (`cargo test --locked --offline -p victoria-native-pc --lib`, dev profile):
  `render::governor::` 7 passed; `render::residency::` 3 passed, 1 ignored (the live WDDM query test ran ok on this machine's
  card); `system::threads::` 7 passed (incl. `process_priority_gates_auto_to_14_plus_threads_and_honors_overrides`);
  `render::files::tests::` `cache_pressure_threshold_separates_8_and_11_gib_runs` + `governor_pressure_reaches_the_host_cache` 2
  passed; `victoria-native-core` `memory::` 1 passed. Data check rc 0 on the 14 changed/new files. One `freebuff-auditor` pass
  before the build: its main finding (the file worker's `files_card.rs` `Card::budget` short flag and `files.rs` `under_pressure`
  did not see the governor) was fixed and tested; its `PC_RENDER.md` doc gap filled.
- **Build.** `scripts/build_native.ps1 -Out D:\Victoria-Bench\native -Core D:\Victoria-Bench\d3d12\D3D12Core.dll
  -TargetDir D:\Victoria-Bench\native\target` with `VICKI_NATIVE_OPUS_SRC` / `VICKI_NATIVE_DEFLATE_SRC` set, exit 0 (engine
  release 4m 23s, `D:\Victoria-perf\build_native_tequila.log`; pack script cached, `make-pack.exe` unchanged):
  `victoria-native.exe` 904,192 B sha256 `521dc6afbb6dd4dc...`, `victoria_native.dll` 28,571,136 B `b820ca31160534b2...`
  (was `a128066834355e41...` / `d91d3aa73479dfb6...`), `make-pack.exe` 33,526,272 B `4f6ead0b2ba31eb0...` unchanged,
  `D3D12\D3D12Core.dll` 4,874,024 B `70a6d47d...` unchanged; builder-path check passed.
- **Not run / cache.** No game, launcher or native-engine start this session for this port, so no log line and no A/B
  measurement of the governor, priority or purge delay (unit tests + build only). No shader or Classic change: no shader-cache
  impact; the native engine's caches are unchanged. Working tree dirty 1,715 entries, 302 untracked (3 new files: `memory.rs`,
  `governor.rs`, `residency.rs`).

## Tequila v1.1.0 performance ports: WDDM governor refresh, draw binding slot index (2027-01-01 UTC)

- **Source.** Tequila v1.1.0 (`https://git.gtahub.st/github/recompdev--tequila` / `github.com/recompdev/tequila`, tag `v1.1.0`, build
  `156812b6f3e6-20261231111311`, 2026-12-31). Tarball at `D:\Victoria-perf\tequila\tequila-v1.1.0.tar.gz`, extracted at
  `D:\Victoria-perf\tequila\v110\tequila-1.1.0\`. Its native PC renderer is still a much larger sibling of our
  `native/crates/victoria-native-pc`; each change below was adapted.
- **Ported (2, `native/` only, no Classic or shader change; working tree uncommitted, HEAD `7e1d36f8c`):**
  1. **WDDM governor v1.1.0 refresh** (`native/crates/victoria-native-pc/src/render/governor.rs`, `files.rs`): split the single
     target into `burst_target()` (ceiling less the old burst reserve: 1,536 MiB on 10 to under 14 GiB) and `cache_target(legacy)`
     (ceiling less the reserve capped at 1,024 MiB, so 12 GB cards keep ~1 GiB for the texture cache); the tight rule counts 8 MiB
     or more demoted only within 256 MiB of the cache reserve (`RELEASE_MARGIN`; `VICKI_MEMORY_GOVERNOR_FIX=0` uses the old rule
     that counts any 8 MiB demoted); `VICKI_MEMORY_GOVERNOR=watch` reads and logs the counters with no trims. `card::look()` uses
     the burst target (`tight_on`), the host cache (`files.rs` `under_pressure`) and the file worker (`files_card.rs` `pressured`)
     use the cache target (`cache_tight_on`). `VICKI_MEMORY_GOVERNOR_FIX` row added (default on = fix), `VICKI_MEMORY_GOVERNOR`
     row updated (899 `VICKI_*` rows). Tests updated/added: 12 GB burst vs cache targets, demotions only inside the release
     margin, a large demotion with room to return latches only the legacy rule, `watch` trims nothing.
  2. **`SlotIndex` for plan bindings** (`native/crates/victoria-native-pc/src/render/plan.rs`, `rootsig.rs`, `pipelines.rs`,
     `recorder_tests.rs`): `SlotIndex` (u64 bit mask + span slice for slots below 63, `partition_point` fallback at 63 and up)
     replaces the `slot_ranges`/`half_ranges` arrays and their binary search in `Plan::entries_of` / `StagePlan::halves_of`;
     `ranges()` removed. From Tequila v1.1.0's `render/plan.rs` (`#398`/`#404` direct binding lookup); test
     `slot_index_matches_partition_point_across_all_slots` added.
- **Skipped (and why).** Shader kin (`LARP_SHADER_KIN`) needs larp-vr/tequila's warm manifest and pipeline blob names we do not have
  (Victoria's `unless_kept` must translate first); `LARP_PC_KEPT_BY_ROOM` dynamic kept cap (Mandy's 128 MiB fixed cap is tuned for
  this renderer); `LARP_PC_RENDER_GPU_UPLOAD` (`#463`) upload-heap probe needs Tequila's `cvv` probe machinery our fork lacks;
  `#453` 4 GiB tier/WDDM demotion and DXGI overage, `#449` adaptive file pacing, `#506` mip fade, `#491` DLSS SR recreation,
  `LARP_MESH_PACK` (off by default upstream), texture `Live` lock sharding, AVX-512 buffer compares, release-lists/aim-selection
  title patches (RVA-specific); `#465` visibility-heap endless-loop guard (Classic+Native shader translator) is a stability guard,
  not a performance change, left out; Streamline 4-slot input ring (ours already has `KEPT = 4` in `render/streamline.rs`).
- **Checks.** From `native/`: `cargo test --locked --offline -p victoria-native-pc --lib -- render::governor` 11 passed,
  `render::plan` 3 passed, `render::rootsig` 11 passed (2 ignored, need the game pack). No Classic/shader build change. Root
  `victoria.exe` remains the release Classic build with the three Vodka Continued 1.1.5 ports (50,570,752 B,
  sha256 `3e64710419a6ef589aafe7fed81c8eec9f7601b9f26fd9314688da8a246eaef1`, `victoria 2.2.5`).
- **Not run.** No game/GPU run or A/B measurement of the governor or slot index. Working tree dirty; no commits.

## Mandy v2.2.5 base (2026-12-30 local)

- **What came in.** The working tree was brought from Mandy v2.2.4 to v2.2.5
  (`python -I D:\Victoria-perf\mandy_cherry.py apply v2.2.5 --base v2.2.4 --repo D:\Victoria-Bench`; the bench
  folder was renamed from `D:\Victoria-Mandy-Bench` to `D:\Victoria-Bench`, so the script took `--repo`): 489 changed
  files = 79 new, 327 clean, 61 three-way merges, 12 conflicts, 10 upstream removals (left alone; 2 of them were in
  our tree: `native/crates/victoria-native-pc/shaders/rr_skin.hlsl`, `native/crates/victoria-native-pc/src/render/rr/skin.rs`),
  467 files written (`mandy_report_v225.txt`, `mandy_apply_v225.txt`). 2.2.5 (release notes: "Fewer lost cards, a
  finer picture"; the first start prepares some shaders again, once only) brings: a new crate `crates/victoria-wide`
  (11 files: arcade, bars, overlays, pages, ...); new `apps/victoria` modules (`cutscene_question.rs`, `light_cache.rs`,
  `lists_of_returns.rs`, `many_doors.rs`, `named_room.rs`, `no_model.rs`, `sound_effects.rs`, `tree_reflections.rs`,
  `trees.rs`, `vehicle_search.rs`, `world_clear.rs`); `crates/victoria-gpu/src/regeneration/` (`compose.hlsl`,
  `split.hlsl`, `pass.rs`, `sdk.rs`, `tests.rs`) and `regeneration.rs`, `dlss/by_mode.rs`, `cardmem/whole.rs`,
  `queues/one.rs`, `host/upload_prelude.rs`, `ambient/hour.rs`; FSR Ray Regeneration (`victoria-shader` `emit/by_hash/moved.rs`,
  `tests/skin_tiles.rs`, new `shaders/replace/sound_rays.hlsli`); 225 `native/` files (27 new, 189 clean, 6 merge,
  3 removed); 26 new `VICKI_*` rows in `docs/environment-variables.md` (856 -> 882: `VICKI_CABLES_WHOLE`,
  `VICKI_CUTSCENE_QUESTION`, `VICKI_DLSS_NR_FORCE`, `VICKI_FAR_TREES_FADE`, `VICKI_FSR_RR`, `VICKI_LIGHT_CACHE_CLEAR`,
  `VICKI_LISTS_OF_RETURNS`, `VICKI_LOADS_SOONER`, `VICKI_MANY_DOORS`, `VICKI_NAMED_ROOM`, `VICKI_NO_MODEL`,
  `VICKI_PRELUDE_UPLOADS`, `VICKI_QUIET_BEHIND`, `VICKI_RAY_SOUND`, `VICKI_REFLEX_WITHIN`, `VICKI_RR_RAW_GRAIN`,
  `VICKI_RT_TREE_DISTANCE`, `VICKI_SOONER_GRIDS`, `VICKI_SOONER_LINES`, `VICKI_SOONER_MARKS`, `VICKI_SOONER_STAGES`,
  `VICKI_SOUND_EFFECTS`, `VICKI_STATIC_ANISO`, `VICKI_TREES_STAY`, `VICKI_VEHICLE_SEARCH`, `VICKI_WORLD_CLEAR`); the
  2.2.5 release notes JSON (`launcher/src/lib/news/releases/2.2.5.json`); the reference Tauri launcher updates
  (`launcher/src`, `launcher/src-tauri`, `launcher/README.md`, `launcher/package.json`); the active glass launcher is
  not touched by upstream and only got its version lines 2.2.5.
- **Conflicts resolved by hand (12).** `crates/victoria-gpu/src/overlay/panel.rs`: the fork's release-HUD panel
  (`larp_overlay::perf::{Cpu, Full, PerfView}`, `super::perf::{LOWS_SPAN_MS, Times}`, `perf_view::paint`) kept whole;
  2.2.5's rewrite of the F1-look panel (`victoria_menu::hud::{Kinds, PanelData, Ram}`, `Minute`, `preset()`, `kinds()`)
  not taken. `crates/victoria-gpu/src/host.rs`: 2.2.5's `if !ahead.leads { self.copy_early(..) }` guard and comment,
  with the fork's `VICKI_COPY_EARLY`, on by default in this fork. `README.md`: 2.2.5's Tequila credit names (WingVIn,
  KittenSX) and the fork's Menyoo DX12 line ("the base of the debug menu"). `docs/releases.md`: the fork's package text
  with 2.2.5. `docs/troubleshooting-and-crashes.md`: the fork's `series-x` console profile wording plus 2.2.5's arena
  bullet (`rdx = 0x3fa`) and its "before the next version" fix. `docs/controls-and-input.md`: 2.2.5's VISE bullet, with
  `%LOCALAPPDATA%\Victoria\mods` and "Victoria starts `vise\vise_core.dll`". `docs/environment-variables.md`: 2.2.5's
  rows, keeping the fork's "normally started by `Victoria Launcher.exe` with the console profile chosen there",
  "Victoria's own path" and `%LOCALAPPDATA%\Victoria\` paths; the stale fork copy of the `VICKI_CACHE_CLEANUP` row was
  replaced by 2.2.5's (it matches the code: "Older versions' shaders are removed", `recipes-done.txt`).
  `locales/ru.json`: 2.2.5 values plus the fork's 9 branding keys (0 overlap; 1,275 keys); all 11 locale files parse
  and the other 10 kept their 7-13 fork keys and 24 upstream keys each (`loc_check_225.py`). `launcher/src/lib/settings/holds.ts`,
  `holds.test.ts`: raw 2.2.5 (Mandy lifted the `tree_quality` hold). `launcher/src/lib/backend/types.ts`: raw 2.2.5 with
  the fork's `victoria.exe` comment line. `Cargo.lock`: the 2.2.5 lock + `larp-overlay` (2.2.5) and its 8 packages
  (`adler2`, `crc32fast`, `fdeflate`, `flate2`, `miniz_oxide` 0.8.9 and 0.9.1, `png`, `simd-adler32`), then fixed by cargo
  (`cargo metadata`): 168 packages, 22 workspace packages at 2.2.5, no `larp-overlay` lost (`resolve_225.py`).
  `fork_keep_check_225.py`: the only fork lines not carried over are the ones these resolutions replace on purpose
  (the `run` row's launcher wording is kept with 2.2.5's `--card-budget` text, `docs/releases.md` version lines, the
  stale `VICKI_CACHE_CLEANUP` row, and the removed `tree_quality` hold of the reference launcher).
- **Fork fixes found by the build and tests (test code only).** `native/crates/victoria-native-menu/src/tests.rs`:
  `HeardWithPin` (new in 2.2.5) now implements the fork's `Engine` (`restart(small, pro)` and `pro_console`).
  `crates/victoria-gpu/src/overlay/facts.rs`: the `the_processors_use_comes_from_the_second_sample_on` test spun 5M
  turns, which in a release build ends inside one clock tick of the process's own time (own share read 0); it now
  spins 50 ms of wall time. No shipped code changed after the builds.
- **Builds and checks.** Classic `cargo build --release -p victoria`: exit 0 in 5m 47s (`build_classic225.log`); root
  `victoria.exe` = `target\release\victoria.exe` (50,570,752 B, sha256
  `103e49233ff5d66b2325b48bc7b3c3088b57df67a918bbba10902604d0641f7d`, `--version` -> `victoria 2.2.5`); root
  `shader-replace/` equals `target\shader-replace\` (`diff -rq` clean, 911 files; 119 `.dxil` files have new bytes).
  Glass launcher: `cargo test --locked --offline` 84 passed (`glass_test_225.log`); `cargo build --locked --offline --release`
  exit 0 in 2m 09s (`build_glass225.log`); root `Victoria Launcher.exe` = `launcher\victoria-glass\target\release\victoria-glass.exe`
  (14,381,568 B, sha256 `4abf6664d7bea50c2a58910bbda4d9f779b6930e78f9f713a7bcb870521fd517`); the old exe was renamed
  `Victoria Launcher.old.exe` because the previous launcher window (PID 29524) was still open. Native engine:
  `scripts/build_native.ps1 -Out D:\Victoria-Bench\native -Core D:\Victoria-Bench\d3d12\D3D12Core.dll -TargetDir D:\Victoria-Bench\native\target`
  exit 0 in 5m 50s (engine workspace) + 3m 11s (pack), `build_native225.log` (with `VICKI_NATIVE_OPUS_SRC=D:\Victoria-Bench\native\third-party\opus-1.5.2`
  and `VICKI_NATIVE_DEFLATE_SRC=D:\Victoria-Bench\native\third-party\libdeflate-1.27` for the cached build scripts made in
  the old folder name): `victoria-native.exe` 904,192 B (sha256 `a128066834355e41cf45fabb0ce1b1c0e80bc790dd57f2fb19db0cb5d6a36132`),
  `victoria_native.dll` 28,559,360 B (`d91d3aa73479dfb697865111822ffa797b07865d3f475bb772d3167c31ebab06`), `make-pack.exe`
  33,526,272 B (`4f6ead0b2ba31eb025b35f72145a57fad7d5dcd3517c7a6e4a18f9027b87e4a7`), `D3D12\D3D12Core.dll` 4,874,024 B
  (`70a6d47d...`, unchanged); the script's builder-path check passed. Data check `tools/no-game-data/check_no_game_data.py`
  rc 0 on the changed files that exist. Locale JSON files all parse. Focused tests: `cargo test --release -p victoria-gpu --lib -- overlay::`
  71 passed, 2 ignored, 0 failed (`gpu_overlay_test225b.log`); `cargo test --release -p victoria --bin victoria -- first_start:: native::`
  44 passed, 5 ignored, 0 failed (`victoria_test225.log`); `cargo test --locked --offline -p victoria-native-menu` (in `native/`)
  69 passed, 0 failed (`native_menu_test225b.log`, 310 s). README, `docs/faq.md`, `docs/setup-and-quickstart.md`,
  `docs/releases.md`, `tools/release/README.md` and glass launcher `pages.rs` (About/version lines) say 2.2.5.
- **Cache impact and what was not run.** 119 replacement shaders were rebuilt with new bytes and 2.2.5's notes say the
  first start prepares some shaders again, once only; the next Classic start re-translates the changed shaders and
  prepares the affected pipelines again (minutes). The native engine's own cache (`%LOCALAPPDATA%\Victoria\cache\native`)
  prepares again for the new engine; its first start can take minutes. No game, launcher window or native-engine start
  was done in this session; the glass launcher UI, the F1 menu and the reskinned F3 panel were not viewed. `base222` has
  not run; `run_id.txt` stays `base222`.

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
- **Release (done 2026-12-29):** GitHub release `v2.2.4` (https://github.com/ponker/Victoria/releases/tag/v2.2.4)
  holds `Victoria-v2.2.4-win64.zip` (424,330,502 B, SHA-256
  `ef7254af37f5bc4befd8165e6f0fa848fe884275acde9f0b6f5665a05dc84982`) and `SHA256SUMS.txt` (92 B). GTA HUB
  release `v2.2.4` (https://git.gtahub.st/rewarded/Victoria/releases/tag/v2.2.4, id 27130) holds
  `SHA256SUMS.txt` (asset id 26325, 92 B) only: the zip upload through the Forgejo API was cut by the server
  after about 160-190 MB (`ConnectionAbortedError` 10053; the same failure left the v0.2.0 zip asset at 0
  bytes), so **the zip has to be uploaded to the GTA HUB release by hand**. Checks: `--verify` passed on the
  folder, on the zip and on a fresh extraction of the zip (1,146 files in the manifest, every hash; folder
  771,439,088 B including `SHA256SUMS.txt`). Build output: `D:\Victoria-Release\v2.2.4\`.
- **Release commits:** GitHub `victoria-base` = `cb3ccc064af6f95aae187ef0d509b9124d74fe33` (tag `v2.2.4`),
  GTA HUB `victoria-base` = `5d723242afa6ac8358697cb3dc61b710d5415812` (tag `v2.2.4`, same tree); both trees are
  `04de87b0809b7a5d6c0e428e72eb9ffea822d49b`.

## Glass launcher: ENGINE swap control on rust-glass (2026-12-29)

- **Request.** The native switcher (the CLASSIC | NATIVE capsule in the bottom-right ENGINE box on
  Home) did not use rust-glass like the rest of the boxes.
- **Fix (`launcher\victoria-glass\src\pages.rs`, `home_boxes`).** The ENGINE box itself already drew with
  `Glass::new(rect, corner, theme.regular)` like the other five boxes. Its swap control did not: the lit
  half was a flat `p.fill` + `p.stroke` capsule. The lit half is now a rust-glass element: a `Glass`
  capsule with `theme.regular`, tinted white (`0.26 + 0.08 * sel_hov`, strength follows the hover on the
  active half), prepared with `ctx.prepare_glass(Id::new("home-engine-glass"), ...)`, painted with
  `p.glass(&g)` over the dark track, then a thin stroke and the CLASSIC/NATIVE labels. It still slides on
  `home-engine-swap` with the same rectangle. Hit areas, label colours and the switch logic are unchanged.
- **Checks and build.** Launcher `cargo test --locked` 83 passed, 0 failed; `cargo build --locked
  --release --offline` exit 0 (2m 18s); root `Victoria Launcher.exe` = target 14,375,424 B, sha256
  `62b335b57007338a71399288256b9fe59d9d65b887bd9eaa84e8c9921e0a0a41`; data check rc 0. Headless stills
  viewed (1360x860, RTX 2080 Ti): ENGINE box open, CLASSIC lit, NATIVE lit, active half hovered.
  **Not tried by hand:** live window. The v2.2.4 release zip and repos were not rebuilt (they keep the
  launcher before this fix).

## READMEs rewritten without the game title (2026-12-29)

- **Request.** The READMEs of both release repos were all about the game
  (headline, intro, requirements, command examples, credits, Discord link).
  Rewrite them from the GitHub description: a stability and performance
  based fork of a fork of a fork for native GDK titles on older CPU-bound
  hardware; debug menu = re-skinned Menyoo by joeplenty (F4); frame
  generation and upscaling with OptiScaler and MFG Unlocker.
- **User edits already on the remotes.** Before this push, GitHub
  `victoria-base` was `f31c249b4` (3 README commits: headline "Any GDK title
  running on Windows, from your own copy.", removed the "Want to contribute?
  Only at git.getmandy.ch" block, "based on Mandy 2.0.0+") and GTA HUB
  `victoria-base` was `854f61b01` (two of those edits). All kept.
- **Files (tree `000f66eb65ade9ebe14068a178e2295afff382d8` on both repos):**
  `README.md` (rewritten: headline kept from the user edit; intro now uses
  the description wording; no game title, publisher, `game_scarlett_master.exe`,
  Discord invite code `GrandTheftPC` or "upstream Leonida project"; launcher
  section now matches the glass launcher's 7-tab rail + About; `PC Setup`
  references gone; version line "based on Mandy 2.0.0+"),
  `tools/release/package-README.md` (same, launcher page list updated to the
  glass launcher, Discord line removed), `launcher/README-LINUX.md` (one
  line), `docs/launchers/README.md` (one line). Scan of the 4 files: no game
  or publisher title left.
- **Commits and push (no force push; temp index in `D:\Victoria-perf`; bench
  index and working tree untouched apart from the 4 edited files).** The
  first push was rejected because both remotes had moved (the user edits
  above); fetched the new heads and rebuilt the commits on top of them.
  GitHub `victoria-base` = `163092fa0dc873d7bdeeb594adfad68bf0481804` (parent
  `f31c249b4`); GTA HUB `victoria-base` =
  `80d6d516c19c1ac6489db5120d4df7d8a1eb64f3` (parent `854f61b01`); both trees
  `000f66eb65ade9ebe14068a178e2295afff382d8`. `git ls-remote` confirmed both.
  Tags `v2.2.4` not moved (still `cb3ccc064` / `5d723242a`, old README).
- **Not done:** release zip `Victoria-v2.2.4-win64.zip` and its package
  README still hold the old game-named README; `docs/*.md`, `AGENTS.md`,
  `BENCH.md`, `tools/release/package.py`, the release bodies on both repos
  and the launcher About page (`launcher/victoria-glass/src/pages.rs`) still
  name the game.

## Runtime logs: classic and native, and where to start on performance (2026-12-29; reviewed 12:25 local)

- **Logs read.** Native: `%LOCALAPPDATA%\Victoria\cache\native\logs\native.log` (2,433,705 B; one
  session 00:44:37-00:54:09 local / 08:44:37-08:54:09 UTC, started from the glass launcher with
  `VICKI_NATIVE=1`; dev build `7e1d36f8cb8a-dirty`, game 1.0.2.1, RTX 2080 Ti, Ryzen 7 5800XT, 31.9 GiB,
  Windows 11 22631). Classic: `RTXMFG-victoria-10272215B1ADB22C.log` (latest: 22:06:08-22:15:20 local),
  `.previous.log` (21:57:51-22:05:03) and `.previous2.log` (21:54:22-21:56:59), all `victoria.exe` 2.2.4.0
  with MFG Unlocker 1.7.3, Streamline 2.14.16 and DLSS-G 310.9.16. `%LOCALAPPDATA%\Victoria\logs\launcher.log`
  holds only the native start (16 lines): the launcher writes it over the last run, so the 2.2.4 Classic
  runtime output is gone. No run exists after 00:54 local.
- **Settings in all three** (`settings.ini`, mtime 00:46 local; the classic DLSS create line matches output
  and render size): 1920x1080 output; DLSS preset K ultra quality (classic 1472x832, native 1480x832);
  frame generation 3x (classic follow 3x; native 2 generated by DLSS through Streamline); ray tracing on,
  Ray Reconstruction off; reflex 2 / boost; HDR off; `frame_rate = unlimited`, `desired_fps = 60`;
  crowd/traffic 50%, grass_lod 0.25, object_detail_distance 0.25, the texture-distance cuts,
  texture_sharpness full, no_vignette on, hud_scale 75%. This is not the Bench Speed Work target (DLSS
  Quality = 1280x720, grass 0.5): it is 1.37x the pixels.
- **Classic (2.2.4) numbers.** The RTXMFG logs have no frame-time lines. From the State heartbeats (every
  ~60 s; DLSS-G evaluates are ~2.1 per game frame as in the earlier comparisons, and presents = shown =
  3x real): latest session in world (~22:07:03-22:15:20): game line **~24-27 fps** (evaluates 50.0-57.5/s),
  shown 75-86/s; previous session 22:00-22:05: game line **~25.5-28.5 fps** (evaluates 53.5-59.9/s), shown
  80-89/s. No p95/p99, card busy or CPU data for 2.2.4; the latency monitor said `frames=0 ... no_outputs=126..286`
  all session. No frame-time, card-busy or CPU data exists for Classic 2.2.4. The older arms (`base221` on the
  2.2.1 build, 25.33 fps at 1280x720; and the staged, never-run `base222`, a label set for the 2.2.2 build) are
  old bases and are not used for comparison in this review (user, 2026-12-29).
- **Native (2.2.4) numbers, in world (~08:45:50-08:54:09).** Avg **29.3 fps** (5-s window medians 28.7,
  range 15.3-42.0; last two minutes 31.6-33.0), 34.7 ms a frame; half of the frames within 29.9-30.1 ms,
  99 in 100 within ~105 ms, 999 in 1000 within ~205 ms; shown with the generated frames ~87/s (84-99
  typical). Frames over 50 ms: **1,746** in 8m20s (~3.5/s, ~12% of frames; median 63 ms, p90 94 ms); 130
  frames over 100 ms (avg 183 ms); 9 frames of 300 ms or more: 398, 363, 315, 447 ms at 08:46:17-08:49:05,
  1,149 ms at 08:50:37, and 1,121 + 690 + 387 + 472 ms at 08:52:55-08:52:58.
- **Native limiters.** Not the CPU (this program ~1.5-2.0 of 16 processors in usual frames, 4.4 median
  while long frames are served; the driver's own D3D Background threads use 0.8-1.65 CPU-s/s through most
  of the session, 0.24 at the end), not paging (0-0.6 MiB read in long frames), not the 144 Hz screen
  (`stay_under_screen` allows 46 real / 138 shown frames at 3x), not card memory (5.7-6.3 GiB of 10.3 GiB).
  The card worked **19-25 ms per frame** on the graphics queue (median 22.6 ms; probe at 08:52:46: 77%
  busy, 213 W, 69 C, 1910 MHz, PCIe 3 x16, power limit holding once): 65-75% of a 33 ms frame. The engine's
  thread: tick 18.2 ms wall, only 1.0 ms running (17.2 blocked), then a 13.2 ms gap (10.7 not running;
  Reflex sleeps 11.8-13.1 ms before each tick); longest tick 141 ms. Long frames: **87% of the excess over
  usual is "unexplained"**; named: asleep until the card was so far 983 frames (avg 15.1 ms, max 687),
  waiting for graphics programs 72 (avg 96 ms, max 621), handing the picture over 484 (avg 3.5 ms), buffers
  and lists small. Every hitch of 300 ms or more but two (the 690 ms card wait and the 387 ms one in the
  08:52:55 cluster) had a pipeline wait; that cluster also made 78 MiB of textures anew. Pipelines: the
  prepare step compiled everything before play (18,862; 52 cannot be; `native-pipelines2.log`), yet in play
  6,458 more were made from disk (5,948 at 08:44:58 -> 6,458 at 08:54:02; 71.6 s of thread time, longest
  single one 2.6 s; 419 waiting at 08:44:51 -> 0 at 08:44:54). Title and menus ran 150-217 fps; entering
  the world had 0.9-1.1 s pipeline stalls.
- **Where to start.**
  1. **Native: name the blocked tick with one diagnostic run.** `VICKI_NATIVE_RENDER_LOOKS=1` (thread
     stacks and timed driver calls), `VICKI_NATIVE_PHASE_STATS=1`, `VICKI_NATIVE_WAITS=1`
     (`native/docs/PC_RENDER.md`, "Long frames"). The loss is not throughput: the card is ~70% busy, the
     engine thread runs 1 of 18 ms and sleeps ~13 ms in Reflex, yet 12% of frames are over 50 ms and 87%
     of that is unattributed. A quick A/B with frame generation at 2x or off would also show whether the
     3x DLSS-G path is what holds the tick.
  2. **Native: remove the pipeline waits in play.** Deterministic, and the cause of the 1.1 s hitches.
     Find why 6,458 pipelines are still made during play after the 18,862-pipeline prepare (`drawn.bin`
     order, the "usual" and elsewhere lists, `VICKI_NATIVE_PRELOAD`, `VICKI_NATIVE_PIPELINES_IN_PLAY=2`).
  3. **Classic: no frame data exists yet for 2.2.4.** The old `base221` (2.2.1) and `base222` (2.2.2) arms are
     not comparable, so this review draws no Classic conclusion beyond the heartbeat rates. When a Classic
     2.2.4 run is made, keep its runtime output: `app.rs` writes `launcher.log` over the last run, so copy it
     after the run or start Classic through `run_test.cmd` under a fresh run id. Mind the settings: current is
     ultra quality (1472x832) and lower detail, not the A/B target (Quality 1280x720).
  4. **Next action:** the user runs native with the diagnostic launch flags and says when to pull the log.

## Native run 13:41-13:47 local: diagnostic flags did not run, pipeline answers (2026-12-29; reviewed 14:1x local)

- **Run.** `%LOCALAPPDATA%\Victoria\cache\native\logs\native.log` (1,442,015 B, 21:41:28-21:47:38 UTC = 13:41:28-13:47:38 local, 3,559 lines), build `7e1d36f8cb8a-dirty`, RTX 2080 Ti driver 621.47 (32.0.16.2147), 1920x1080 DLSS K from 1480x832, rays on, RR off, 3x FG via Streamline 2.14.16, MFG Unlocker 1.7.3, Resizable BAR off. Started from the glass launcher: `launcher.log` shows `victoria.exe run ... --execute --console series-x -- -skipToIIS`, and its `launch` line lists `VICKI_NATIVE_RENDER_LOOKS=1 VICKI_NATIVE_PHASE_STATS=1 VICKI_NATIVE_WAITS=1`.
- **The three diagnostic flags did not take effect.** No `long frames: every thread is looked at while one goes on` (`render::looks`), no `phases: a line every 10 s ...` (`engine::phases`), and `engine::waits` says `its waits are not counted`. Cause: `%APPDATA%\Victoria\launcher.json` `advanced` = `VICKI_CARD_TIMES=light VICKI_NATIVE_RENDER_LOOKS=1 VICKI_NATIVE_PHASE_STATS=1 VICKI_NATIVE_WAITS=1` (spaces); `parse_advanced` in `launcher/victoria-glass/src/commands.rs` splits only on `;`, `\r`, `\n`, so the whole text became ONE variable `VICKI_CARD_TIMES` with value `light VICKI_NATIVE_RENDER_LOOKS=1 ...` (`header::launch_line` prints `name=value` unquoted, so it looked like four). Fix: `VICKI_CARD_TIMES=light; VICKI_NATIVE_RENDER_LOOKS=1; VICKI_NATIVE_PHASE_STATS=1; VICKI_NATIVE_WAITS=1`. No file was changed. A rerun is needed for stacks, engine waits and phases.
- **Pipelines (this run).** 21:41:35 `up to 5110 pipelines are made while the game loads: 16.5 of 31.9 GiB free, 42.8 with page file` (limit = min((16.5-14) GiB/512 KiB = 5,120; 8,192 - ROOM 2,048 = 6,144) = 5,110). `made ahead: of 3042 pipelines this PC drew with, and 0 more that runs usually draw with`; `2068 pipelines nothing was drawn with yet are made ahead, after 6.0 s` (21:41:43.29). 21:41:44 summary: 5,058 made in 44,541 ms of threads (longest 2,745 ms), all 5,058 from disk, 52 failed, 0 waiting, 0 draws left out. World starts 21:42:03 (745 draws, 107 fps row; 21:42:08 33.7 fps, 3,363 draws). End 21:47:31: **5,456 made** in 62,028 ms of threads, 5,454 from disk in 61,925 ms + 2 compiled new (54.7 ms), 52 failed, 0 draws left out, **waited 15,681 ms, 0 of them were being made ahead**, 1,429 root signatures, 129,026 kept on disk, 3,522 drawn with so far. In play: **+398 made = 396 from disk + 2 compiled** (17,432 ms threads / 396 = **44 ms each**; load: 44,541/5,058 = 8.8 ms each; 5-s averages 2-142 ms).
- **Waits (64 lines = TOLD cap, 21:42:47-21:44:14 only).** All `from disk`; 21-322 ms (median 73, sum 7,066; >=100: 27; >=200: 9; >=300: 2: 319 ms mesh 96666760385f34d6 at 21:42:49, 322 ms mesh 795eb95b2e490311 with quad mask pixel 176f07dcb0b3489d at 21:43:29); its thread at work **79-99 %** (median 97 %); kinds: mesh with pixel 46, mesh alone 4, mesh with quad mask pixel 11, vertex with pixel 3. Frames: 7466 692.7 ms at 21:44:14.26 = 5 program waits, 868.0 ms all threads; 7484 649.9 = 5 waits, 789.9 ms; 7728 657.4 = 4 waits, 630.1 ms; 5158 603.0 = 14 waits, 550.8 ms (longest 87.1); 4931 346.6 = 2 waits, 461.9 ms (longest 318.7). Big `waited` jumps per window: +2,224 ms (21:44:17), +1,626 (21:44:04), +1,540 (21:47:04), +1,286 (21:45:44).
- **World performance (21:42:08-21:47:35, 67 host samples).** Mean 30.85 fps / 33.7 ms; from 21:43: 29.5 fps, 34.3 ms; 33 of 67 samples under 30 fps (29 of 55 after 21:43), min 20.6; shown fps with generated frames mean 91.9 (min 27, max 114); draws/frame mean 3,572 (2,348-5,452). Present windows: median of medians ~27-31 ms; median of p99 107.3 ms; longest up to 692.7 ms. Card worked 22.9 ms/frame on the graphics queue (15.6-29.2). Probe 21:47:37: 1917 MHz, 237 W, 72 C, 90 % busy, power limit 6 of 6 (power-capped). Engine thread: 300 ticks/10 s, avg 15-28 ms with 1.0-1.1 ms at work, longest 89-693 ms; Reflex sleeps 9-16 ms each (longest 17-33). Driver's own threads: 81-1,599 ms CPU/s lately, median 862 (mean 880) = ~0.9 core busy all run. Long frames in world: **866** (all >50 ms; median 73; >=100: 185; >=200: 37; >=300: 18; >=500: 4; excess over usual 53.3 s); Streamline logged `Frame rate over 100.00ms, reseting frame timer` 194 times. Longest hold: **waiting for graphics programs** top in 67 frames (92 frames have one; sum of longest 9,843 ms, up to 377.7 ms; 39 frames with longest >=100 ms; excess of these 92 frames 13.2 s = 25 % of the 53.3 s); **asleep until the card was so far** top in 91 (up to 422 ms; 62 of 91 within 2 s after a program-wait frame); **unexplained** top in 677 (excess 33.4 s = 63 %): in 675 of 677 the engine's tick was >= half the excess (tick median 62.5 ms, 1 ms at work) = the engine's own thread blocked inside its tick, not in any layer-timed wait (waits not counted, no stacks: flags inactive). Only 2 took-lines mention `programs from disk that stood still` (>50 % asleep at Windows' file lock): no standing at the D3DSCache lock here.
- **Why pipelines are still made in play after the prepare.**
  - Prepare (`native-pipelines2.log`, 06:22-06:30 UTC, 14 threads) compiles the recipe list to the driver's blobs: 110,205 recipes = 91,291 there + 18,862 compiled in 7.7 min (6,379,028 ms threads; 52 cannot be); 129,024 kept in `pipelines.bin` (4.55 GB) + `pipelines.list`. It keeps no made PSOs (they live in one device/process only) and on this PC has no finished half: line 12 `neither Windows nor the driver has a place for what is finished`; at its end the driver/Windows files are only `NVIDIA\DXCache\0002a9cd6b24a28b.nvph` and `7c2aa9cd6b24a28c.nvph`. `%LOCALAPPDATA%\D3DSCache` has 55 folders with only `<GUID>.idx/.val/.lock` (5.2 MB), zero `*.dxcache` (`*_VEN_*.dxcache`); `pipelines\pc` has no `finished-*.bin`; `ready-e7c25905e85282dc.bin` (48 B, Dec 28 22:30) is the empty-place marker. `Place::file` (driver.rs:369) needs a `*.dxcache` with `_VEN_` in a `D3DSCache\<number>` folder; `Place::among` (used only by the prepare) gets None.
  - Every start makes PSO objects in its own device: `drawn.bin` (this PC's history) 3,042 + `usual` list 0 + preload `likely()` 2,068 (= 5,110 limit - 3,042; order: `in_order`, no kind 0, compute first, then kind 3 before 4, 4 before rest) = 5,110 asked, 52 refused, 5,058 made = 4.6 % of 110,205. Each PSO costs the driver 0.2-0.5 MB of ordinary memory (8,192 may stay on 32 GiB; 2,048 kept free; preload stops below 14 GiB free RAM at start: 16.5 GiB -> 5,110; the 00:44 run made 5,948 at load). The rest are made on first draw (`Programs::ready` -> `Pipelines::get(..., NOW)`): +398 in 5.45 min here (396 from blob + 2 "no list has" via `met.rs`: mesh dc558575abd66af2, mesh da82357584055c94 with pixel 535d95cf750932c6 at 21:45:17), 3,522 drawn with at the end (+465). 00:44 run: 5,948 at 08:44:58 (load) + 510 in play = 6,458 (the earlier note's "6,458 in play" was the end total; only ~510 were in play). The 2 ahead threads were never on a pipeline a draw wanted (0 ahead hits, `raised` 0 in every summary).
  - Why from disk is slow here: the blob is 5/6 of the compiler's work; the second half (the code the card runs) lives only in Windows' D3DSCache file, and this PC has none, so each make from a blob redoes it: maker thread 79-99 % on CPU inside `CreatePipelineState`, 44 ms avg in play (docs table: 568 blobs = 27.5 s = 48 ms each, second start 0.9 s), driver's background threads ~0.9 CPU-s/s. A draw waits on `Made::wait(5 s)` (`VICKI_NATIVE_RENDER_WAIT=0` disables) for each new pipeline its draws use; a frame with 5-14 such waits takes 0.3-0.9 s here (0.35-0.69 s; 1.1 s in the 00:44 run); right after, 1-3 frames are long with `asleep until the card was so far`.
- **Next:** rerun native with the flags separated by semicolons in the launcher Advanced field; check `native.log` for `its waits are counted`, `long frames: every thread is looked at while one goes on` and `phases: a line every 10 s` before saving the log. Nothing was run or changed for this review.

## Native rerun 14:28-14:38 local with the diagnostic flags on: engine waits, phases, looks (2026-12-29; reviewed 14:55 local)

- **Run.** Game started from the glass launcher after fixing `%APPDATA%\Victoria\launcher.json` `advanced` = `VICKI_CARD_TIMES=light; VICKI_NATIVE_RENDER_LOOKS=1; VICKI_NATIVE_PHASE_STATS=1; VICKI_NATIVE_WAITS=1` and restarting the launcher (the old `Victoria Launcher.exe` pid 35432 sat minimized; graceful close did not end it, `taskkill /F` did). Title screen 22:28:53 UTC (14:28:53 local); left-click in the game window then Space at ~22:29:16 (user's permission); world from 22:29:26; window closed with `taskkill` 22:38:03 (`the game ends: the window was closed`). `native.log`: 9,060,170 B, 15,228 lines, 22:28:13-22:38:03 UTC = 14:28:13-14:38:03 local; build `7e1d36f8cb8a-dirty`, RTX 2080 Ti driver 621.47 (32.0.16.2147), 1920x1080 DLSS 0.770, rays on, RR off, 3x FG via Streamline 2.14.16, MFG Unlocker 1.7.3, Resizable BAR off. **Flags active:** `engine::waits: ... its waits are counted`, `engine::phases: phases: a line every 10 s`, `render::looks: long frames: every thread is looked at while one goes on`; `launcher.log` (14:38:09) launch line lists the variables separately. Log copied to `%TEMP%\vic_run2.log`; temp analysis files deleted after the review.
- **Pipelines.** 22:28:20 `up to 6094 pipelines are made while the game loads: 17.0 of 31.9 GiB free, 42.4 with the page file` (13:41 run: 5,110 at 16.5 GiB); `made ahead: of 3524 pipelines this PC drew with, and 0 more that runs usually draw with`; `2570 pipelines nothing was drawn with yet are made ahead, after 7.2 s`. Load end 22:28:56: **6,042 made in 55,787 ms of threads (longest 2,374 ms), all from disk, 52 failed, 0 waiting, 0 left out, waited 0 ms, 0 ahead**; 1,430 root signatures; 129,026 kept on disk; `8192 may stay` (2 x 4,096 on 32 GiB). Play (22:29:26-22:38:00, 8.6 min): **+56 = 55 from disk + 1 compiled** (vertex 5ec7617b0f7cb43c with pixel 813a7ead7f09ebd7, 24 ms, 22:30:23); end 22:37:59: **6,098 made** in 59,796 ms of threads, 6,097 from disk, 52 failed, 0 waiting, 0 left out, **waited 3,684 ms, 0 of them were being made ahead**. 14 wait lines (TOLD 64 not reached): 13 from disk (3,844 ms) + 1 compiled (24 ms); 21-937 ms, median 130, thread at work 91-99 %. Frames: 01:13.020 #41570 **1,047.2 ms** (usual 1.4; 4 waits, 936.8 ms; one 937 ms wait, mesh f4fa58d124fdc362 with pixel 01444918b01f75f2; first world frame, the g-buffer, grass job 941.9 ms), 04:52.025 #50050 **607.8 ms** (2 waits, 587.1), 04:54.010 #50078 **585.2 ms** (3 waits, 570.7), 01:21.568 #41831 191.8 (24 waits, 147.5), 05:37.147 #51516 135.1 (113.8), 09:30.874 #59509 131.7 (103.7), 05:10.904 #50627 121.0 (72.8), 02:10.202 #44529 85.9 (24.0 + compiling programs 24.0), 05:37.326 #51521 75.9 (46.4), 01:23.680 #43051 57.8 (10.0). 10 long frames have `waiting for graphics programs` (sum 2,612.8 ms; 13:41: 92 frames, 13.2 s).
- **World performance (22:29:54-22:38:00, 98 host samples).** Mean **33.8 fps / 29.8 ms** (13:41: 30.85 / 33.7); min 18.3, max 36.8; 1 of 98 samples under 30 fps; shown fps with generated frames mean 101.4 (min 55); draws/frame mean 4,911 (3,234-6,337). Present gaps over 5 s: longest 1,047.2 (entry), 607.8 (04:56.254), 541.3, 191.8, 179.9. Long frames (world, >50 ms): **1,224**; median 59.4; >=100: 42; >=200: 8; >=300: 6; >=500: 4; excess over usual **49.7 s** (13:41: 866, 53.3 s). Kinds (sum of the longest per frame): asleep until the card was so far 578 frames / 5,148 ms (top 181); waiting for graphics programs 10 / 2,613 (top 9: 2,603); handing the picture over 1,224 / 2,655; long calls of the driver 740 / 1,696; handing lists over 867 / 1,154; buffers 748; memory from Windows 31 / 229 (top 6); making textures 76 / 79. **unexplained 40.5 s = 81 % of the excess** (top in 1,180 frames; 13:41: 33.4 s = 63 %). Engine tick: median **45.7 ms, 1.1 ms at work**; tick >= half the excess in **1,202 of 1,224**; tick sum 62.0 s. 890 frames had pages put in place (1,063,962 in all). Regular tick lines (57 in world): tick 18.3 ms mean (1.1 at work, 17.1 not), longest per 10 s median 82.8 ms, between two ticks 11.2 ms. Slow driver calls >=1 ms: 500 lines (cap; all 22:29, world entry), 1.2-22.7 ms, median 1.8, sum 1,282 ms (the driver putting a recompiled version of a program in place).
- **Engine waits (`VICKI_NATIVE_WAITS=1`; 78 reports 22:29:17-22:38:00, 17,705 frames; per frame).** Main thread 29.47 ms: **goes on 12.69 ms; waits 16.78 ms** at 11 places: +0x7b5a9d 4.31 (1.69 workers busy, two of them at the most 89 % of the time, 0.9 jobs queued, a job beside a sleeper 1 %); +0x6c539a 2.80 (5.14, 27 %, 1.4, 9 %); **world's update wait +0x67b779 2.02** (4.33, 41 %, 6.0 queued, **beside a sleeper 36 %**); +0x8c4ea0 1.63 (4.24, 39 %, 3.8, 33 %); +0x674b2d 1.40 (4.02, 44 %, 3.3, 25 %); +0x3d97378 1.26 (3.41, 61 %, 3.7, 20 %); waits for the render thread (+0x23cf735) 1.15; +0x29e0b25 0.94 (4.37, 33 %, 0.8, 16 %); +0x6c3950 0.90 (2.48, 69 %, 0.8, 11 %); +0xa612ae 0.29 (4.14, 47 %, 0.7, 23 %); +0x1da22f 0.05 (46 %). Per frame 10.1 waits had something to wait for; the 50 us look caught 0.54 of them over; **9.56 slept**. Render thread 29.47 ms: goes on 18.54 ms; **waits for the main thread (+0x23cf5b9) 9.33 ms** (3.14 workers busy, two at most 62 %, 2.0 queued, sleeper 12 %); waits for the frame's list (+0x23cf4dc) 1.60 (3.76, 50 %, 3.7, 21 %). Jobs (30 us look): last 18,456 frames of 27.83 ms, half 26.3, 99/100 76.9, 999/1000 117.6, 4,192 jobs each; found 1,147, nothing 338, looking 19.0 ms; asleep 341 times, up 18.7 us after the call.
- **Phases (`VICKI_NATIVE_PHASE_STATS=1`; 52 lines 22:29:26-22:37:58).** Render thread per frame: **18.57 ms in the recorded phases (14.87 from there to the next = 33.4 ms), 0.02 ms queueing 64 jobs, 12.49 ms waiting for them**; all done 12.50 ms after the first was queued (10.78 at the least). The last job waited for: scene, post effects in 43 of 52 lines (cascade shadows 2: 6; g-buffer, grass 1; job 14 1; scene, water 1). Longest job per line: **scene, water ~9-10 ms** (52 of 52; 99 % on a processor, ~7 ms in 630-770 of our calls), job 78 ~7 ms, lighting ~6.6, cascade shadows 2 ~4.8, g-buffer, batch lod ~4.4, scene, post effects ~2.7-6.5; the threads have a job for ~10 ms each (8). First line (2 frames, world entry): g-buffer, grass 941.9 ms, 941.4 ms in our calls (175).
- **Looks (`VICKI_NATIVE_RENDER_LOOKS=1`; 6,119 lines; 167 looks of usual frames, 692 looks of 611 long frames (1.1 each; after median 40.3 ms, max 172; at most 6 long frames in 5 s); 5,081 stacks, 178 threads).** Thread 44984 = engine main thread (its stacks run through `exe+0x81269b < victoria_native.dll+0xd44f15`); 36736 = render thread (`exe+0x23cf104 < 0x23cf2d3 < ...`); 14 pool workers (pool wait `victoria_native.dll+0xf038b3` / `+0xf03580`); 8 `D3D Background Thread *` (the driver's compiler): **66 % of their looks are in nvgpucomp64 in usual and long frames alike** (5.3 of 8 on average in a long look) = the driver's background compile of what it learnt.
  - Main thread usual looks (167): Reflex sleep (sl.reflex -> nvapi64 -> nvwgf2umx) 52.1 %; job-graph waits ~37 %: +0x7b5a9d 12.0, +0x3d97378 7.8, +0x8c4ea0 6.6, +0x6c539a 4.2, +0x67b779 3.6, +0x6c3950 1.8, +0x674b2d 1.8, +0x29e0b25 1.8, +0xa612ae 0.6; other 7.8.
  - Main thread long looks (692): **job-graph waits 77 %**: +0x7b5a9d 32.8, +0x6c539a 14.3, +0x674b2d 7.2, +0x67b779 6.9, +0x8c4ea0 4.6, +0x29e0b25 3.9, +0x6c3950 3.8, +0x3d97378 2.2, +0xa612ae 1.3; **waits for the render thread 14.7**; other 7.8 (mostly a WaitOnAddress at exe+0x2064e5f); **Reflex sleep 0.4 %**.
  - Render thread usual looks: in the frame-list run, waiting inside `victoria_native.dll+0xe5572b` (exe+0x23cf4f2 -> DLL+0xb93046 -> exe+0x43c3d5d) 38.3 %; another native wait (DLL+0xf87774) 27.5 %; waits for the main thread 18.6 %; other 9.6; waits for the frame's list 3.0; user32 1.8.
  - Render thread long looks: waits for the main thread 34.2 %; in the frame-list run wait 25.0 %; other 16.5; waits for the frame's list 12.1; DLL work (VCRUNTIME) 5.2; other native wait 3.6; user32 3.3.
  - First look of the 611 long frames: +0x7b5a9d with the render thread waiting for main 142; +0x6c539a with the frame-list run 35; waits for render with the frame-list run 35; +0x6c539a with waits for the list 24; other with the frame-list run 21; +0x7b5a9d with the frame-list run 21; +0x674b2d with other 16; +0x7b5a9d with other 15. During +0x7b5a9d looks: 0.9 of 14 workers on an engine job, 0.7 in MenyooDX12 mod code (the mod runs on pool workers).
  - **Reading:** in ordinary frames the main thread is at the Reflex pace sleep half of the time; in long frames it does not get there: it is in its own job-graph waits (77 %) or waiting for the render thread (15 %), and the render thread waits for it (34 %) or sits in its list run (25 %). The unexplained 40.5 s is the engine's own tick blocked on its jobs and threads; the top single stop is +0x7b5a9d, whose graph keeps only 1-2 workers busy (a serial tail), and the world's update wait (+0x67b779) spends 36 % of its time with a job queued beside a sleeping worker.
- **State left.** `launcher.json` `advanced` now has semicolons (the restarted launcher loaded and kept it; `launcher.log` 14:38:09 confirms); the glass launcher (pid 12888) is left open on Home with PLAY; game closed 14:38:03.

## Where the next native speed work goes (from the 14:28 run; written 2026-12-30)

- **What limits the native frame.** 29.5 ms a frame, taken apart from the waits, phases and tick lines: main thread 13.0 ms "goes on" + 16.8 ms in waits; its tick is 18.3 ms wall with 1.1 ms at work (long frames: 45.7 ms, 1.1 at work); Reflex sleeps 9.5-12.7 ms before each tick (301 of 301 frames). Render thread: 18.5 ms in the recorded phases (12.5 of it waiting for 64 recording jobs) + 9.4 ms waiting for main + 1.6 ms for the frame's list = 29.5 ms. So **main is the late thread**; the render side has about 9 ms of slack.
- **Where main's 16.8 ms of waits go.** Job-graph waits sum 15.55 ms/frame: +0x7b5a9d 4.31, +0x6c539a 2.80, +0x67b779 2.02, +0x8c4ea0 1.63, +0x674b2d 1.40, +0x3d97378 1.26, +0x29e0b25 0.94, +0x6c3950 0.90, +0xa612ae 0.29; the rest is 1.15 ms waiting for render and 0.05 at +0x1da22f. Weighted by the last wait report (301 frames): **8.0 ms/frame of the wait is time with two workers at the most busy; 2.7 ms/frame is time with a job queued beside a sleeping worker** (42 % of +0x67b779's 1.73 ms, 43 % of +0x8c4ea0's 2.04, 24-25 % of +0x674b2d and +0x3d97378, 10-23 % of the rest).
- **What the 14 pool workers do during the top wait (+0x7b5a9d; 247 looks, 227 of long frames).** 86 % asleep in the pool sleep, 8 % on an engine job, 1 % looking, ~4-5 % on an ntdll wait inside a hooked engine job that is in MenyooDX12 code (stack 242: MenyooDX12+0x189988 -> MenyooDX12+0x50a5b3 -> exe+0x3cbad3f -> exe+0x3cba758 -> exe+0x63e78 -> exe+0x4eaa05a -> worker loop). Busy workers per look: 1 in 132 looks, 2 in 69, 0 in 16, more in 30. So the graph is mostly a **serial tail** (1-2 jobs), not a shortage of threads. This corrects the 12-29 note: Menyoo runs inside a hooked engine job on a pool worker (~0.6 worker a look), not as its own pool thread.
- **What else has the CPU at that moment.** All 8 D3D Background Threads run nvgpucomp64 in 61-78 % of those looks (6-7 of 8 each); the long-frame lines say "the driver's own threads worked 1,033-1,236 ms a second lately" (about 1.1 processors). This is the driver compiling behind the game after 6,042 pipelines were made from disk at load. `VICKI_NATIVE_DRIVER_ASIDE=1` (confine those 8 to the last 2 of 16 processors and efficiency mode; off by default on NVIDIA) and `VICKI_NATIVE_RENDER_LEARN=0` (discard every 1 s instead of "enough" every 10 s) already exist and have not been tested on this PC.
- **Render side (not the limiter today).** Recording: 58-73 jobs, all done 11.3-12.9 ms, 10.35-10.94 at the least; 4-6 jobs a frame go ahead, 0.00 kept back for pages, builders or distance; longest jobs scene, water 9.3-12.7 ms (7.5-7.8 ms in our calls, 690-707 calls), lighting 6.7-11.6 (4.3-4.4 ms in our calls, 1,250-1,300 calls), job 78 7.7-8.0 (1.4-1.7 ms ours, 215 calls), cascade shadows 2 4.7-5.4, g-buffer batch lod 3.2-4.4. Ordering is already near its floor; only a shorter `scene, water` or `lighting` job (split it, or cut our ~11 us/call and ~3.4 us/call) or a shorter main tick helps.
- **Pipelines in play.** 55 from disk in play = 14 waits, 3,684 ms, 10 long frames (2,613 ms excess; 1,047 / 608 / 585 / 192 ms). The load filled 6,042 of the 6,094 RAM cap; `kept_here` allows 8,192; `preload::fill` stops the 2,570 "likely" list the moment somebody plays (`preload.rs`); `likely()` is compute-first, not route-first, so more preload would not reliably cover the 55 (they were not in `drawn.bin` or the usual list). They are now in `drawn.bin` (3,579), so the next run should show the world-entry 937 ms wait gone; the rest are new-area pipelines.
- **Plan, in order.**
  1. **Clean baseline first.** The 14:28 run had four timing switches on (`CARD_TIMES=light`, `LOOKS=1`, `PHASE_STATS=1`, `WAITS=1`): LOOKS pauses every thread in long frames, PHASE_STATS adds cycle counts per job, WAITS samples at 2 kHz, the light timer adds 1-2 ms. One run with them off gives the true rate and tail.
  2. **Driver's background compile (switch only):** `VICKI_NATIVE_DRIVER_ASIDE=1` in one run, then `VICKI_NATIVE_RENDER_LEARN=0`; measure long frames, excess, the tick in the long-frame lines and the looks share. If one wins, make it the NVIDIA default (`driver_aside.rs` `wanted`, `driver.rs` `told`).
  3. **Worker look and wake (switch only):** `VICKI_NATIVE_JOB_LOOK=30,100,200,0` tests four look times in 10 s turns in ONE run (`engine/jobs.rs`); then `VICKI_NATIVE_WAIT_LOOK=100` or `200` (default 50). Target: fewer sleeps (341 a frame now), less "beside a sleeper" time (2.7 ms/frame), shorter serial hops. If it wins, change `USUAL`/`by_itself` in `jobs.rs` and `USUAL` in `waits.rs`.
  4. **Code: wake sleepers when jobs wait.** Add to `engine/jobs.rs` a pool helper that wakes sleeping workers while jobs are queued, driven by the existing `pc-waits` thread (`engine/waits.rs`, 500 us) or a light loop only while the main thread waits. Needs the worker's event field (`Worker` is 0x40 bytes, `awake` at +0x10; find the event at the engine's wake call 0x4DA_42B1 / sleep 0x221_C3BD). Expected up to ~2.7 ms/frame plus shorter hops.
  5. **Menyoo test:** one run with MenyooDX12 off (it holds ~0.6 of the busy workers at +0x7b5a9d inside a hooked engine job). Decide from the numbers.
  6. **Deeper main tick:** if the tick is still above ~12 ms, name the job kinds inside +0x7b5a9d (worker stacks show job entries 0x4eaa05a, 0x537f832, 0x257035e, 0x256fb83, 0x5207c17, 0x25d7fa8) and either let the waiting main thread run ready jobs of that graph, or split/replace the long job (the `VICKI_NATIVE_SOONER_*` pattern).
  7. **Render jobs last** (once main is under ~18 ms): split `scene, water` / `lighting`, or cut our per-call time in them; add a call-type breakdown inside those two jobs first.
- **Not run or changed for this plan:** no game start, no build, no flag change.

## VR mode for Victoria: route from larp-vr (research only, 2027-01-01 UTC)

- **Source studied.** `https://github.com/egaliTechnology/larp-vr`, clone at `D:\Victoria-perf\larp-vr`, HEAD `ef5627f1`
  (2026-12-31, "Six VR 0.9.8"). OpenXR 1.0 + D3D12 PCVR built into a fork of VODKA v0.7.3 / LC larp, GPL-3.0-or-later.
- **Size and fit.** VR lives in `crates/larp-gpu/src/vr/` (34,254 lines: `mod.rs` 7,753, `openxr.rs` 3,181, `stereo.rs` 1,255,
  `vrstereo.hlsl` 1,429, dual-pass hooks 5,296, plus frame generation/OSR/VRS/comfort/settings), `larp-hle/src/vrcam.rs` (1,268)
  and `stereo_eye.rs` (129), plus calls in about 35 engine files (host/draw/dlssfg/rt/pipeline/queue/overlay, settings menu 310
  calls, input, weapon IK). The launcher's "EngineHook VR" and "Darner Native VR" are separate external runtimes, not in this
  repo. Our Classic engine files differ heavily from larp-vr's (host.rs about 21.9k changed lines, draw.rs about 15.4k; no
  `mouselook.rs`), so `vr/mod.rs` cannot be copied in as is.
- **What fits Victoria.** Same title build 1.0.2.1 and matching seams exist: `Host::present(shown, over, ...)` (scene texture plus
  overlay planes), `dlssfg.rs` depth copy + camera (`Inputs`, `take_for_framewarp`), `framewarp.rs` depth reprojection, and
  `victoria-hle/src/mousehook.rs`'s `look_pull` hook (0x140e4e3d0). GPL-3.0-or-later is compatible; credit larp-vr, VIVR and
  their contributors if code is ported.
- **Route (staged, Classic first; Native later).** New `crates/victoria-gpu/src/vr/` gated by `VICKI_VR=1` (off by default, no
  cost when off) plus `crates/victoria-hle/src/vrcam.rs`:
  1. **OpenXR + virtual screen:** port larp-vr `vr/openxr.rs` (dynamic loader, session, D3D12 swapchains, actions, quad layers)
     and a trimmed display worker; hook `Host::present` to copy `shown` (and the `over` UI plane) into a small VR ring on a
     private D3D12 queue/fence; submit a quad layer. No depth, no camera hooks.
  2. **Depth 3D + head tracking:** port `vr/stereo.rs` + `vr/vrstereo.hlsl`; feed depth/camera from Victoria's `Inputs` /
     `take_for_framewarp`; port a reduced `vrcam` (build 1.0.2.1 RVAs `0x04A2_47E0` PropagateFromCamFrame, camFrame `0x0A02_CF40`)
     and add head yaw/pitch deltas to `mousehook`'s `look_pull` hook; override the camera FOV, use OpenXR IPD, and submit stereo
     projection layers plus the UI quad.
  3. **Input and polish:** OpenXR controllers to Victoria input/gamepad, recenter/menu. True stereo (Synced/AER/Dual Pass),
     per-eye DLSS/RT, frame generation, motion controls and weapon IK are separate large steps; do not start there.
- **Not implemented.** No VR code added yet; a headset and a built `openxr_loader.dll` are needed to test on the user's machine.

## VR mode stage 1: OpenXR virtual screen in Classic and Native (2027-01-01 UTC)

- **Request.** Implement stage 1 of the VR mode behind `VICKI_VR=1`: port larp-vr's `openxr.rs` and a trimmed display
  worker, hook `Host::present` to submit a virtual screen quad, add the env row and credits; make it work in the Native
  engine too.
- **New crate (`crates/victoria-vr`, workspace member; Native path dependency `../crates/victoria-vr`).**
  `src/openxr.rs`: trimmed port of larp-vr `crates/larp-gpu/src/vr/openxr.rs` (GPL-3.0-or-later; credit in
  `docs/credits.md`): runtime loader search (`VICKI_VR_OPENXR_LOADER`, exe directory, Windows system directory, PATH,
  SteamVR default folders), instance `"Victoria VR"` / engine `"victoria"`, `XR_KHR_D3D12_enable` session on the
  engine device and a dedicated display queue, VIEW reference space, event state machine (READY / STOPPING / EXITING /
  LOSS_PENDING), lazy quad swapchain with exact source size and DXGI format (only formats the runtime lists), quad layer
  1.45 m wide 1.35 m ahead, height `(1.45 / aspect).clamp(0.4, 1.45)`. Eye swapchains, stereo projection, controllers,
  haptics and gaze are omitted (stage 2+).
  `src/lib.rs`: `victoria_vr::active()` (`VICKI_VR=1`/`true`/`yes`/`on`, read once; off = no runtime, queue, thread or
  texture); 8-slot default-heap D3D12 copy ring, dedicated queue and copy fence supplied by the engine; up to 4 queued
  frames, latest completed wins. The display worker waits for the engine's copy fence on its own queue, copies the ring
  texture into the acquired quad image with legacy barriers, waits for that copy to finish, releases the image and
  submits the quad layer; it exits cleanly on OpenXR exit.
- **Classic hook (`crates/victoria-gpu/src/host.rs`).** `vr_copy_slot` creates the dedicated queue lazily
  (`queues::Queue::of_kind`) and starts the worker. `Host::present` records `CopyResource` from the composed back buffer
  after the overlay panel and before the present barrier, restores the back state (`state`, or `COPY_DEST` when the
  overlay ran; skips same-state barriers when a capture already left the buffer `COPY_SOURCE`), then after
  `execute_own` / `execute_present_copy` signals the ring fence on the graphics queue (`with_queue`) and commits only when
  the signal succeeds. `dlssfg::present`'s early-return path (frame generation on) does not feed VR yet.
- **Native hook (`native/crates/victoria-native-pc/src/render/screen.rs`).** `Screen::new` creates the dedicated queue
  and starts the worker when enabled. `Screen::show` copies the composed back buffer (after panels and any shot
  read-back) into the ring with enhanced barriers (`COMMON -> COPY_DEST -> COMMON`; buffer `Target`/`CopiedFrom ->
  `CopiedFrom -> Shown`), then signals the fence on the same queue after `air.fly(n, queue)` and commits only on success.
  The early `Screen::generates` frame-generation path and the generated-picture thread do not feed VR yet; with frame
  generation off (default) every present uses the hook.
- **Docs.** `docs/environment-variables.md` adds `VICKI_VR` and `VICKI_VR_OPENXR_LOADER` (899 -> 901 rows);
  `docs/credits.md` adds the larp-vr / VIVR contributors GPL-3.0-or-later credit; `native/docs/PC_RENDER.md` adds "VR
  virtual screen (stage 1)" and a Not done bullet; `AGENTS.md` state bullet; vault `Bench State.md` and `Bench Log.md`.
- **Checks.** `cargo test --offline -p victoria-vr`: 3 passed (truthy values, loader search, aspect/clamp).
  `cargo check --offline -p victoria-gpu` and `cargo check --offline -p victoria`: exit 0. From `native/`:
  `cargo check --offline -p victoria-native-pc` and `-p victoria-native`: exit 0.
  `python -I tools/no-game-data/check_no_game_data.py`: exit 0.
- **Builds.** Classic `cargo build --release --offline -p victoria` exit 0 (5m 55s, log
  `D:\Victoria-perf\build_classic_vr.log`); copied `target/release/victoria.exe` to root `victoria.exe`: 50,666,496 B,
  sha256 `ecf8282ef273f8c87adcd22afb84f0a79b8955a0be99f6d96fc1adb066c2bf65`, equals target; `victoria.exe --version` =
  `victoria 2.2.5` (exit 0). Native `scripts/build_native.ps1 -Out D:\Victoria-Bench\native -Core
  D:\Victoria-Bench\d3d12\D3D12Core.dll -TargetDir D:\Victoria-Bench\native\target` with
  `VICKI_NATIVE_OPUS_SRC=D:\Victoria-Bench\native\third-party\opus-1.5.2` and
  `VICKI_NATIVE_DEFLATE_SRC=D:\Victoria-Bench\native\third-party\libdeflate-1.27` (cached build scripts name
  `D:\Victoria-Mandy-Bench`) exit 0 (engine 7m 29s, pack 3m 18s; log `D:\Victoria-perf\build_native_vr.log`):
  `victoria-native.exe` 903,680 B sha256 `ae486ab292d145292d88e1a9c15de7cd15a665ebc9508a5b28a471bd537249bb`;
  `victoria_native.dll` 28,654,080 B sha256 `2d6baa169b2b90a5923b64e72e458c20cca6cca9e55b3174d011d999c3a2a1e5`;
  `make-pack.exe` 33,526,272 B sha256 `6cb125df9b989fee76f6c46fe06f7e608d84e633cb129705fb37d47a2fe62ac1`;
  `D3D12\D3D12Core.dll` 4,874,024 B sha256 `70a6d47d335b4a15180544c01a35b84474522a369dc582d85fe057313a3aeaa0`
  (unchanged). The script's builder-path check passed.
- **Not run.** No game start, no OpenXR runtime/headset test, no live quad/format check, no performance measurement.
  Stage 2+ (depth, stereo eyes, head tracking/camera hook, controllers) not started.

## Launcher Desktop/VR switch (2027-01-01 UTC)

- **Request.** Add a switch in the launcher using the existing rust-glass kit to swap between desktop and VR mode.
- **Settings (`launcher/victoria-glass/src/settings.rs`).** `Settings` gains `vr: bool` (default `false`, JSON key `vr`,
  saved by serde); `settings_from_json` reads it with `flag("vr", false)` so old `launcher.json` files load as desktop.
  Tests: default off, parse true/missing/wrong type, serialise `"vr":true`.
- **Launch environment (`launcher/victoria-glass/src/commands.rs`).** `VR_SWITCH = "VICKI_VR"`; `base_env` adds
  `VICKI_VR=1` when `vr` is on, before `extra_variables`, so Advanced `VICKI_VR=0` still wins. `runner.rs` keeps
  stripping inherited `VICKI_*`. Tests cover VR on (Classic and Native), desktop unset, and Advanced override.
- **UI (`launcher/victoria-glass/src/pages.rs`).** Home hero gets a Desktop/VR capsule beside SAFE MODE, split into
  `DESKTOP` (left) and `VR` (right) with a sliding rust-glass lit half and a `DISPLAY MODE` caption, drawn like the
  Home engine swap with `Glass::new`/`prepare_glass`; clicks persist `app.settings.vr` and save. Game settings panel
  renamed `CONSOLE, ENGINE & DISPLAY` adds a rust-glass `Segmented` `Desktop`/`VR` row with a stage-1 caption
  (needs OpenXR runtime and `openxr_loader.dll`; both engines; Advanced wins); changes save immediately. Geometry
  test checks the Home capsule is right of SAFE MODE, aligned to the buttons, clear of the box column, and its halves
  stay inside.
- **Docs.** `docs/environment-variables.md` `VICKI_VR` row notes the launcher switch and `vr` key; `AGENTS.md` state
  bullet; vault `Bench State.md`, `Bench Log.md`.
- **Checks and build.** In `launcher/victoria-glass`: `cargo test --locked --offline` 87 passed, 0 failed (log
  `D:\Victoria-perf\launcher_test_vr.log`); `cargo build --locked --release --offline` exit 0 (2m 54s, existing
  warnings only; log `D:\Victoria-perf\build_launcher_vr.log`); copied `target/release/victoria-glass.exe` to
  `D:\Victoria-Bench\Victoria Launcher.exe`: 14,467,072 B, sha256
  `abb129dbd53ae5d9398ba96567d626774c0b9f29a35c02210268778cc83530e2`. `python -I tools/no-game-data/check_no_game_data.py`
  exit 0 (before the final record edits).
- **Not checked.** The launcher window was not opened or viewed (layout, caption fit, hover/slide animation and
  clicks were not tried by hand); no game start and no headset/OpenXR runtime test.

## VR stage 2: Classic first-person stereo view (2027-01-01 UTC)

- **Request.** The stage 1 VR view was only a head-locked virtual-screen quad ("a mirrored monitor with black around"). Make VR show the game from the protagonist's point of view with head look-around.
- **OpenXR stereo (`crates/victoria-vr/src/openxr.rs`).** The session now also creates a LOCAL reference space (`space`), enumerates the PRIMARY_STEREO view configuration, picks the first accepted format of R8G8B8A8_UNORM_SRGB / R8G8B8A8_UNORM / R10G10B10A2_UNORM, and creates two eye swapchains (COLOR_ATTACHMENT | SAMPLED | TRANSFER_DST, recommended size, largest side capped at 2048, multiple of 8). `begin_frame` calls `xrLocateViews` every frame and returns both `XrView`s (pose + FOV); `acquire_eye_images`/`release_eye_images` acquire and release both eyes; `end_frame_projection` releases and submits an `XrCompositionLayerProjection` with the two views. The VIEW space and quad swapchain stay for Native. Init failures clean up through `discard_session`.
- **Stereo warp (`crates/victoria-vr/src/stereo.rs`, `vrstereo.hlsl`).** Trimmed port of larp-vr's `stereo.rs` (GPL-3.0-or-later, credited): `Shared` root signature (63 constants + 9 SRV / 4 UAV table) and `CS_Splat`/`CS_Warp`/`CS_Clear` PSOs compiled with `D3DCompile` (`cs_5_1`, Windows FXC feature) in the worker; `StereoResources` (dmap + land lazily allocated on the first depth frame, cached eye UAV textures keyed by frame id + constants + depth key, splat cache keyed by depth frame + k/cap/near/far) and `record` (clear, splat, warp, CopyResource into the eye swapchain images). Aiming, HUD quad, auto-focus, AER and hand passes are left out; flags are F_HOLE_MIRROR | F_CATMULL_ROM | F_EDGE_GUIDE, plus F_DEPTH_INVERTED, F_FLAT when no depth, F_OUT_LINEAR when the eye swapchain is not sRGB.
- **Frame feed (`crates/victoria-vr/src/lib.rs`, `crates/victoria-gpu/src/host.rs`, `dlssfg.rs`).** `dlssfg::dispatched` now also copies the frame's depth and motion-vector inputs when `victoria_vr::active()`. New `dlssfg::vr_inputs()` peeks the last `SUBMITTED` inputs without taking them (depth copy resource, its size/format, render size, planes, fov, depth_inverted). `Host::present` reads it before frame generation / Frame Warp takes its inputs; `vr_copy_slot` -> `begin_frame_stereo` reserves a color slot plus a depth texture of the title depth copy's size/format; the present list copies the composed picture and the depth copy (transitions the input from NON_PIXEL_SHADER_RESOURCE to COPY_SOURCE and back) into the ring. Frame meta: vertical FOV from the frame's camera (`fov` radians), near/far from the planes sorted, `depth_inverted`, render size. Without submitted inputs (title/menu before a dispatch) the fallback meta is 95 degrees + no depth -> F_FLAT, still head-tracked. Worker constants follow larp-vr: `tw = tan(vfov/2) * src aspect`, `th = tan(vfov/2)`, eye tangents `[-tan(left), tan(right), tan(up), -tan(down)]`, IPD from the two eye positions (fallback 0.063 m), `k = (eye_w/2)/tw * ipd`, `cap = 192 * eye_w/1920`, `rot` = residual rotation from the camera's pose to the headset's current pose, `roll_rad` from it. Native still uses `begin_frame_copy` -> one quad layer.
- **Head tracking (`apps/victoria/src/vr_cam.rs`, `crates/victoria-game/src/hooks.rs`, `apps/victoria/src/run.rs`).** `Hooks::vr_cam` adds `CViewportGame::PropagateFromCamFrame` (RVA `0x04A2_47E0`, prologue `41 56 56 57 53 48 83 EC 48`). When VR is active, `run.rs` sets first person on at start and installs the hook. The hook reads the worker's published relative head yaw/pitch/roll (`victoria_vr::head_yaw/head_pitch/cam_fov_deg`), sets the vertical FOV at `camFrame + 0x50` to the headset's FOV (70-110 degrees derived from the eye FOVs with a 3% margin; only when the game lens is >= 30 degrees, so scopes keep theirs), zeroes the near-field camera DoF at `camFrame + 0xA0` when it does so, rotates the basis rows (right, forward, up) by yaw around the camera up then pitch around the turned right (larp-vr's `third_person_look` math; position column unchanged), and calls `victoria_vr::note_camera_rotation(yaw, pitch)`. The worker computes the camera quaternion from those angles; the warp's residual `conj(camera_q) * head_rel` is therefore the head roll plus head motion since the camera was made (time-warp). The reference pose is the first valid `views[0]` orientation.
- **Docs/launcher.** `docs/environment-variables.md` `VICKI_VR` row rewritten; `docs/credits.md` larp-vr bullet covers stereo/warp/vrcam; `native/docs/PC_RENDER.md` VR section notes Classic stereo and Native stage 1; launcher VA/VR caption and comments updated (`pages.rs`, `settings.rs`, `commands.rs`).
- **Checks.** `cargo test --offline -p victoria-vr`: 8 passed (truthy values, loader search, quad aspect, eye size clamp, constant size, `vrstereo.hlsl` compiles all three entries with FXC, eye tangents, yaw/pitch quaternion + residual roll). `cargo test --offline -p victoria --bin victoria vr_cam::tests`: 2 passed (yaw left / pitch up / position column kept; straight-up and NaN leave the basis alone). `cargo check --offline -p victoria-gpu -p victoria`: exit 0 (new warnings: none in the VR code). Native `cargo check --offline -p victoria-native-pc -p victoria-native`: exit 0. `python -I tools/no-game-data/check_no_game_data.py`: exit 0. Launcher `cargo test --offline` from `launcher/victoria-glass`: 87 passed. Game exe check (read-only): `D:/XBXD/GTA6/game_scarlett_master.exe` 120,181,760 B (1.0.2.1), RVA `0x04A2_47E0` -> file offset `0x4A2_3BE0` (`.text`) bytes `41 56 56 57 53 48 83 ec 48`, equal to `Hooks::vr_cam.entry`.
- **Builds.** Classic `cargo build --release --offline -p victoria` exit 0 (4m 34s; log `D:/Victoria-perf/build_classic_vr2.log`); copied `target/release/victoria.exe` to root `victoria.exe`: 50,744,320 B sha256 `b6fa80f3e33360d87589a570a2bdb9a1b52558b283a4829de5d8d91bbc3d21c5`, equals target; `victoria.exe --version` = `victoria 2.2.5` (exit 0). Native `scripts/build_native.ps1 -Out D:/Victoria-Bench/native -Core D:/Victoria-Bench/d3d12/D3D12Core.dll -TargetDir D:/Victoria-Bench/native/target` with `VICKI_NATIVE_OPUS_SRC` / `VICKI_NATIVE_DEFLATE_SRC` (cached build scripts) exit 0 (log `D:/Victoria-perf/build_native_vr2.log`): `victoria-native.exe` 903,680 B sha256 `e0ae9a15897077d6b5772317fa029414442bbb966bc31ac964d42d336903c0ed`; `victoria_native.dll` 28,764,160 B sha256 `9efc6fd52333c7a5846cd862e30b65898b1cd4b98bc322b67c78418ecf6949a9`; `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged (`6cb125df...`, `70a6d47d...`); builder-path check passed. Launcher `cargo build --release --offline` in `launcher/victoria-glass` exit 0 (log `D:/Victoria-perf/build_launcher_vr2.log`): `launcher/victoria-glass/target/release/victoria-glass.exe` 14,467,584 B sha256 `71fac7a71f1903f7128dbfda78e4aa2943a84257731c2616a5487582f37e2ac5`. Copy over root `Victoria Launcher.exe` failed ("Device or resource busy": the launcher is open); root stays stage 1 14,467,072 B sha256 `abb129dbd5...`. Close the launcher and copy the target exe to show the new VR caption.
- **Limits.** No 6DoF position, controllers, hand/UI planes, recenter key or settings for IPD/FOV; IPD comes from the eye positions. No HUD/menu quad: the whole composed picture (HUD included) is depth-warped into the eyes. No aiming/HUD/auto-focus passes (AER not used). Frame-generation present paths (`dlssfg::present` early return, Native `Screen::generates`) still bypass the VR copy; Frame Warp + VR is untested (the depth input state assumes NON_PIXEL_SHADER_RESOURCE). Menus/pauses without a dispatch reuse the last submitted depth and camera input; Frame Meta falls back to flat only before the first dispatch. Camera head-look is additive on the game's camera each frame and keeps its pitch limit; roll is only in the warp, not the camera; no recenter. Native remains stage 1 (virtual-screen quad) and shares `crates/victoria-vr`. **Not run: game start, headset/OpenXR runtime, stereo/FOV sign tuning, performance.**

## VR stage 2: Native first-person stereo view (2027-01-01 UTC)

- **Request.** Make Native VR work like Classic: full head-tracked stereo, first person, head-turning camera.
- **Camera and first person.** New `native/crates/victoria-native-pc/src/engine/vr_cam.rs` is the Native port of Classic's `vr_cam.rs`: same `CViewportGame::PropagateFromCamFrame` hook (RVA `0x04A2_47E0`, prologue `41 56 56 57 53 48 83 EC 48`; bytes matched in the 1.0.2.1 game exe), installed with `victoria_native_loader::detour` from `engine::install` when `victoria_vr::active()`; it rotates the camera basis with the head yaw/pitch, writes the headset FOV at `frame+0x50` (only when the game lens is >= 30 degrees), zeroes near-field DoF at `+0xA0`, and reports the applied angles with `note_camera_rotation` for the warp residual. `engine::install` also calls `first_person::set(true)` when VR is active (settings load runs first).
- **Feed (`render/generate.rs`, `render/screen.rs`).** `generate::copied` now also runs when VR is active, so the matching DLSS/FSR/XeSS dispatch copies depth and motion vectors; new non-consuming `generate::vr_inputs()` peeks `WAY.ran` (`copies`, `said`, `view`). `Screen::show` reads it before `generates`/take, then copies the engine scene picture (`planes[under]`, no HUD; size `picture_is`, format from `picture.resource.GetDesc()`) and the depth copy into the stereo ring with `begin_frame_stereo`; near-layout pictures are opened with `layouts::lay_open`, copied with enhanced barriers, and closed again, and the depth copy stays alive in `flight.keeps`. `FrameMeta` gets near/far from the matching camera `View` (fallback 0.05/10000), FOV from `said.fov`, `depth_inverted`, render size from `said.render`, and `hdr` when the picture plane is `BRIGHT` (HDR10 PQ). Without inputs the fallback meta is 95 degrees + no depth (`F_FLAT`), still head-tracked. Classic `host.rs` passes `hdr: false`; `crates/victoria-vr` adds `FrameMeta.hdr` and sets `F_HDR` in `stereo_constants`. The old `begin_frame_copy` quad path stays unused.
- **Docs.** `native/docs/PC_RENDER.md` VR section rewritten for Native stereo and limits/not-done updated; `docs/environment-variables.md` `VICKI_VR` row; `docs/credits.md` larp-vr bullet names the Native `vr_cam.rs`; `AGENTS.md`, `BENCH.md`, vault `Bench State.md` / `Bench Log.md`.
- **Checks.** `cargo check --offline -p victoria-native-pc`: exit 0 (pre-existing warnings only). `cargo test --offline -p victoria-native-pc vr_cam`: 2 passed (yaw left/pitch up/position kept; straight-up and NaN leave the basis alone). `cargo check --offline -p victoria-gpu -p victoria`: exit 0. `cargo test --offline -p victoria-vr`: 9 passed (new `tests::hdr_meta_sets_the_hdr_flag`). `python -I tools/no-game-data/check_no_game_data.py`: exit 0.
- **Build.** `scripts/build_native.ps1 -Out D:/Victoria-Bench/native -Core D:/Victoria-Bench/d3d12/D3D12Core.dll -TargetDir D:/Victoria-Bench/native/target` with `VICKI_NATIVE_OPUS_SRC` / `VICKI_NATIVE_DEFLATE_SRC` exit 0 (3m 55s engine; log `D:/Victoria-perf/build_native_vr3.log`): `victoria-native.exe` 903,680 B sha256 `f11b856a518fe4e60e497576cca9d2ba4799ad8e03c089db5b2f1418b97b0a06`; `victoria_native.dll` 28,766,208 B sha256 `947de717152ee830066e4b36c1c16453b32776fb1edee8106cf1a0a868685a4c`; `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged (`6cb125df...`, `70a6d47d...`); builder-path check passed. Classic `victoria.exe` was not rebuilt (only the shared `FrameMeta.hdr` false literal and test changed; source check passes).
- **Limits / not run.** Native VR shows the engine scene picture without the HUD (Classic warps the composed picture with HUD); Native needs a DLSS/FSR/XeSS dispatch for depth (the engine's own upscaler makes no copies and falls back to flat stereo). No 6DoF position, controllers, recenter key, hand/UI planes, aiming/HUD/auto-focus passes or IPD/FOV settings. Frame-generation present paths (`dlssfg::present`, Native `Screen::generates` early return and generated-picture thread) still bypass VR; Frame Warp + VR untested; menus without a dispatch reuse the last depth (or flat before the first). Not tested in a headset and not run in a game; stereo/FOV signs, camera look, depth warp and performance were not viewed.

## VR stage 3: 6DoF, frame-bound warp and smoothness (2027-01-01 UTC)

- **Request.** Looking around in VR was stuttery, the head could only rotate and not move forward or back (the image moved with the head), and VR did not use larp-vr's performance approach.
- **Smoothness and performance (`crates/victoria-vr/src/lib.rs`, `src/openxr.rs`, `Cargo.toml`).** The worker no longer runs `CS_Warp` on every headset refresh with a live camera residual. `begin_frame_stereo` snapshots the camera and head quaternion (`CAMERA_POSE`, `residual = conj(cam_q) * head_q`); the worker builds the constants from that frame and warps once per game frame with only the residual head roll, then submits that frame's head pose (`reference * cur.head_q`) as the OpenXR projection pose so the runtime's late rotation time-warp owns head motion after the frame (larp-vr's Depth 3D approach). Repeated headset frames for the same game frame reuse the cached eye images from `StereoResources` and only copy them. The worker creates a real Win32 event (`CreateEventW`; new `Win32_System_Threading` and `Win32_Security` features) and waits on the previous display fence (`SetEventOnCompletion` + `WaitForSingleObject`) before it resets the command list, resizes textures or reuses a ring slot; the null-event fence wait was removed. `openxr.rs` adds `XR_VIEW_STATE_POSITION_VALID_BIT` and `orientation_valid` / `position_valid` on `AcquiredFrame`. An adaptive camera head filter from larp-vr's `comfort.rs` (`smooth_cam_head`: cutoff `3.5 + 45*angular_velocity`, alpha `0.12..1`, reset above 0.35 rad) smooths small yaw/pitch/roll and head-pose jitter while fast turns pass through; the raw OpenXR pose still drives runtime time-warp.
- **6DoF (`lib.rs`, `apps/victoria/src/vr_cam.rs`, `native/crates/victoria-native-pc/src/engine/vr_cam.rs`).** Port of larp-vr `center.rs` + `vrcam.rs`: the worker takes the midpoint of the two eye positions, applies a 1 cm hold dead-zone and a +/-1.25 m clamp, and converts the offset into the head yaw frame (`room_offset`, `[right, up, back]`), published through `head_offset()`. Both camera hooks read `head_offset()` and shift the camera position row (`f[3][0..3]`) along the level camera axes (`right*dx + up*dy - fwd*dz`), so head forward/back, up/down and strafe move the view while the world stays fixed. Both hooks report `victoria_vr::note_camera_pose(yaw, pitch, roll)` (the old `note_camera_rotation` is gone).
- **Not ported from larp-vr.** Foveated DLSS/VRS, AER/AFW/OSR, frame generation, adaptive LOD/crowd, FPS lock/refresh divider, camera prediction (AER-only), controllers, recenter and HUD/UI planes.
- **Checks.** `cargo check --offline -p victoria-vr` exit 0; `cargo test --offline -p victoria-vr` 12 passed (new `room_offset_is_in_the_head_yaw_frame`, `head_offset_dead_zone_and_clamp`, `camera_head_filter_smooths_small_motion_and_follows_fast_turns`); `cargo check --offline -p victoria-gpu -p victoria` exit 0; `cargo test --offline -p victoria vr_cam` 4 passed (new `head_offset_moves_position_along_level_axes`, `head_offset_stays_level_when_looking_down_and_ignores_garbage`); from `native/`: `cargo check --offline -p victoria-native-pc` exit 0; `cargo test --offline -p victoria-native-pc vr_cam` 4 passed; `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Builds.** Classic `cargo build --release --offline -p victoria` exit 0 (4m 28s; log `D:/Victoria-perf/build_classic_vr3.log`); copied to root `victoria.exe`: 50,758,144 B sha256 `89af907f5f9fc1850e2f2c588b50599e82cdde418706d2afa89cf2460af88585`, equals target; `victoria.exe --version` = `victoria 2.2.5` (exit 0). Native `scripts/build_native.ps1 -Out D:/Victoria-Bench/native -Core D:/Victoria-Bench/d3d12/D3D12Core.dll -TargetDir D:/Victoria-Bench/native/target` with `VICKI_NATIVE_OPUS_SRC` / `VICKI_NATIVE_DEFLATE_SRC` exit 0 (5m 34s engine; log `D:/Victoria-perf/build_native_vr4.log`): `victoria-native.exe` 903,680 B sha256 `c7689d72e8eda2174d3a29485d8b12922129ec798b6326f5a431e1fc7798ba30`; `victoria_native.dll` 28,783,616 B sha256 `58851dbfb4ddccc2964fd75f2fb506d595a6508e17ddecaab3ecd254740c316f`; `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged (`6cb125df...`, `70a6d47d...`); builder-path check passed. Launcher not rebuilt; root `Victoria Launcher.exe` is still the running stage-1 copy with the stale Native caption.
- **Limits / not run.** Head motion after the game frame is left to the OpenXR runtime's late rotation time-warp; no live headset/OpenXR runtime test, no game start, no measurement of warp cost, frame rate or jitter. Foveated DLSS/VRS, AER/AFW/OSR, frame generation, adaptive LOD/crowd, FPS lock, controllers, recenter and HUD/UI planes are not ported. Frame-generation present paths still bypass VR; Native VR has no HUD and needs a DLSS/FSR/XeSS dispatch for depth. Not viewed: camera look/translation signs in the game or headset, macros.

## Launcher Home: rust-glass toggles and DISPLAY MODE box (2027-01-01 UTC)

- **Request.** The Home pop-outs with on/off switches, besides the graphics profile (Series S / Series X / PS5 Pro) switcher, should use the real rust-glass `Toggle` widget; the DLC ENTITLEMENTS box should be replaced by the Desktop/VR mode switcher, and the big Desktop/VR capsule beside SAFE MODE removed from the screen.
- **Home (`launcher/victoria-glass/src/pages.rs`).** Hero: the Desktop/VR capsule and its DISPLAY MODE caption beside SAFE MODE are gone; `home_mode_switch` removed. Box 4 is now DISPLAY MODE (was DLC ENTITLEMENTS): line "Desktop · plays in a window" / "VR · head-tracked stereo view", chip "ACTIVE: DESKTOP" / "ACTIVE: VR". Both box 4 and box 5 (ENGINE, line and chip unchanged) draw a rust-glass `Toggle` (`Toggle::new(...).scale(0.8)`, `TOGGLE_SCALE`, `box_toggle_rect`: bottom right of the box on the chip row) added through `ui.in_rect(("home-box-toggle", i), ...)` with an accessibility label and box-alpha opacity. DISPLAY MODE off = Desktop, on = VR (`app.settings.vr`, saved); ENGINE off = Classic, on = Native (same native-engine question / not-installed flash, saved). The PROFILE box keeps its three-way rust-glass Series S | Series X | PS5 Pro switcher. `engine_swap`, its glass, hover/slide state and hit areas are removed; `ChipMark::Check` removed. Game settings keeps its Desktop/VR `Segmented` row. README.md and tools/release/package-README.md updated.
- **Checks and build.** Launcher `cargo test --locked --offline`: 86 passed, 0 failed (the old hero Desktop/VR and engine-swap geometry tests replaced by `the_rust_glass_box_toggles_sit_inside_the_display_and_engine_boxes`); `cargo build --locked --release --offline` exit 0 (2m 20s, existing warnings only; log `D:\Victoria-perf\build_launcher_toggles.log`); root `Victoria Launcher.exe` = target 14,456,832 B sha256 `170f1341c67f9de17ba4e4dfdf905446ab507f48113533468cf6b8bf476def45`; `python -I tools/no-game-data/check_no_game_data.py` exit 0. Headless stills viewed (1360x860, RTX 2080 Ti, Vulkan; temp test and files removed): Home rest with no big switch, DISPLAY MODE box off (grey track, white thumb left) and on (green pill, white thumb right), ENGINE box with Native on, PROFILE box switcher unchanged. **Not tried by hand:** the live window, toggle clicks/drag, saving from a toggle, spring timing; no game or headset run. Docs: `BENCH.md`, `AGENTS.md`, `README.md`, `tools/release/package-README.md`, vault `Bench Log.md`, `Bench State.md`.

---

## Logitech G29 Vice + VR per-display-frame reprojection (2027-01-01 UTC)

- **Request.** Find and implement the Logitech steering wheel + shifter support mod, and make VR look smoother (the user reported blur and stutter when looking around).
- **G29 Vice installed.** Official release v0.1.0-beta of `shiido-dev/g29-vice` (zip sha256 `57430f31f1e1dbf2f5b1081c08edab234377ffd8c489e3f93960beeab7ada032`), unmodified: `mods/G29Menu.asi` 18,432 B sha256 `384446a1a2f8db45aabc0efd02266d43d59498f2f645ffb31a7297d736a26d59` (ViceHook plugin), `G29-Vice/runtime/SDL3.dll` 7,168 B sha256 `ffc93749abec5c7b547cd9e6c776de698e67c438bd8a0f449b24a341510dc0f5` (adapter), `G29-Vice/runtime/G29SdlRuntime_3_4_22.dll` 2,876,416 B sha256 `6cffcf8abea2d0368ac7685e1e9bdf02a4f8d02bc33f623801f5898de70c9aa1` (real SDL 3.4.22 x64, renamed), upstream `README.md` / `NOTICE.md` in `G29-Vice/`. Root `SDL3.dll` stays 3.4.20.
- **Launcher routing (`launcher/victoria-glass/src/commands.rs`).** `G29_MAPPING` (G29 GUID, leftx = steering, righttrigger = gas, lefttrigger = brake); `base_env` adds `VICKI_SDL_PATH`, `VICKI_NATIVE_SDL_PATH` (both `G29-Vice/runtime`) and `SDL_GAMECONTROLLERCONFIG` when both runtime files exist; Advanced variables override by name. New test `g29_vice_runtime_routes_both_engines_sdl_to_it_and_advanced_wins`.
- **Reduced SDL exports (`crates/victoria-hle/src/modules/gameinput/sdl.rs`, `native/crates/victoria-native-input/src/sdl.rs`, `sdl/gyro.rs`).** The adapter exports 37 functions only. The bind macros now split required and optional exports; missing optional ones (trigger rumble, properties, vendor/product, effects, LED, sensors, joystick list/path/GUID/type helpers) degrade to `None`; `Api::identify` falls back to `(kind 2, 0, 0, false)`. New test `a_reduced_sdl_without_the_optional_exports_still_binds` in both engines.
- **VR smoother (`crates/victoria-vr/src/lib.rs`, `src/vrstereo.hlsl`).** `SharedFrame`/`CopySlot` keep `cam_q` and `head_q` (replaces the residual-roll-only snapshot); `begin_frame_stereo` snapshots both. New `live_head_rel` and `stereo_constants(..., views, live_q, ...)` compute the full rotation `cam_q.conj() * live_q` from the frame camera to the live predicted view (fallback: the frame's head pose); the worker warps the cached splat on every display frame and submits that predicted view pose and FOV. `vrstereo.hlsl` builds the baseline vector from the full `rot`; CAS sharpening `STEREO_SHARPEN = 0.35`. Tests 15 passed (new: warp live pose, fallback frame head roll, `live_head_rel`).
- **Frame generation off in VR.** While `victoria_vr::active()`, Native `render/generate.rs` (`ask` stores 0 and logs) and `render/streamline.rs` (`stays_out` reason) and Classic `dlssfg.rs` (`ask` stores 0) request no generated frames; Classic `host.rs` skips loading the Streamline backend.
- **User config.** Backed up `%APPDATA%\Victoria\launcher.json` to `launcher.json.before-vr-fix-20270101`; cleared `advanced` (`VICKI_CARD_TIMES=light; VICKI_NATIVE_RENDER_LOOKS=1; VICKI_NATIVE_PHASE_STATS=1; VICKI_NATIVE_WAITS=1` to `""`); `engine: classic`, `vr: true` unchanged.
- **Checks.** Launcher `cargo test --locked --offline` 87 passed; Classic `cargo test --offline -p victoria-hle --lib modules::gameinput::sdl` 8 passed; Native `cargo test --offline -p victoria-native-input --lib sdl` 12 passed, 1 ignored (needs SDL3.dll); `cargo test --offline -p victoria-vr` 15 passed. Real wheel through bench `G29-Vice/runtime` (`SDL_GAMECONTROLLERCONFIG` set): adapter lists 2 gamepads (`XInput Controller #1`, `G29 Driving F3`), shared memory `Local\G29Panel_<pid>` magic `0x47323902` cfg 3862 (22 % compensation, 1.5 % centre zone), `G29_AdjustSteering` -32768 -> -32768, -491/0/491 -> 0, 32767 -> 32767.
- **Builds.** Classic `cargo build --locked --release --offline -p victoria` exit 0 (5m 54s; log `D:/Victoria-perf/build_vr_g29_classic.log`); root `victoria.exe` equals target: 50,795,520 B sha256 `0d99b195bffa99e854f9cedc5bdc9fa4b97250ff9c677c330b16f6630e655102`; `victoria.exe --version` = `victoria 2.2.5` (exit 0). Native `scripts/build_native.ps1 -Out D:/Victoria-Bench/native -Core D:/Victoria-Bench/d3d12/D3D12Core.dll -TargetDir D:/Victoria-Bench/native/target` with `VICKI_NATIVE_OPUS_SRC` / `VICKI_NATIVE_DEFLATE_SRC` exit 0 (log `D:/Victoria-perf/build_vr_g29_native.log`): `victoria-native.exe` 903,680 B sha256 `f1d39d8d05bd6260dd7ab4d39a4365a0a4f615824484085859efde7123f9ef80`, `victoria_native.dll` 28,776,448 B sha256 `d39421c76b993080e9f126c7b311ed05bc831f5f069134509e9c9ae357c498a4`; `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged (`6cb125df...`, `70a6d47d...`); builder-path check passed. Launcher `cargo build --locked --release --offline` exit 0 (4m 08s; log `D:/Victoria-perf/build_vr_g29_launcher.log`); copied to root `Victoria Launcher.exe`: 14,460,416 B sha256 `792d8bb4c2476148f50c87e6fda28f4276d022ba5cf66939d79e286f8ab3e043`, equals target.
- **Docs.** `docs/controls-and-input.md` section 4 (G29 Vice files, keys, limits, F3 overlap with the frame-rate panel), `docs/credits.md` (G29 Vice entry; larp-vr entry notes the per-display-frame reprojection), `BENCH.md`, `AGENTS.md`, vault.
- **Not checked.** No game start and no driving with the wheel, F3 panel or shifter in the game; no headset/OpenXR run, so the new VR smoothness, blur and pacing were not seen live. The launcher window was not opened.
## F3 freed for the G29 panel: frame-rate panel moves to F9 (2027-01-01 UTC)

- **Request.** `F3` opened both the G29 Vice panel and Victoria's frame-rate panel; the user asked to rebind it.
- **Fix.** G29 Vice hardcodes `F3` in `G29Menu.asi` and has no key setting, so Victoria's frame-rate panel default moves from `F3` to `F9` in both engines: `crates/victoria-hle/src/modules/gameinput/mouse.rs` (`panel_key` default text `F9`, `FUNCTION_KEYS` panel `0x78`; the native menu takes this table at build time through `native/crates/victoria-native-menu/build.rs`) and `crates/victoria-gpu/src/overlay/perf.rs` (`KEY` `0x78`). `panel_key` stays configurable in `F1` → Keys → Function keys and in `controls.ini`.
- **Mod file.** `G29Menu.asi` was in `plugins\` and ViceHook only loads `.asi` plugins from `mods\` (`ViceHook.log` at 04:09: `no .asi plugins in D:\Victoria-Bench\mods`). Copied it to `mods\G29Menu.asi` (18,432 B sha256 `384446a1a2f8db45aabc0efd02266d43d59498f2f645ffb31a7297d736a26d59`, upstream release); `ViceHook.dll` has all eight exports the plugin imports.
- **Tests.** Classic `cargo test --locked --offline -p victoria-hle --lib modules::gameinput::mouse` 134 passed, 1 ignored. Native `cargo test --offline -p victoria-native-menu controls::tests:: -- --test-threads=1` 17 passed and `tests::a_key_is_bound_by_pressing_it` 1 passed. A full native-menu debug run was stopped after unrelated tests stayed over 60 s each.
- **Builds.** Classic `cargo build --locked --release --offline -p victoria` exit 0 (4m 20s; log `D:/Victoria-perf/build_f9_classic.log`); root `victoria.exe` equals target: 50,795,520 B sha256 `da79ca57f8b6b8c9c1afa8a7cc618aaa36b4cf04098a6d3328db5f05b737f5e7`, `--version` = `victoria 2.2.5`. Native `scripts/build_native.ps1 -Out D:/Victoria-Bench/native -Core D:/Victoria-Bench/d3d12/D3D12Core.dll -TargetDir D:/Victoria-Bench/native/target` with `VICKI_NATIVE_OPUS_SRC` / `VICKI_NATIVE_DEFLATE_SRC` exit 0 (log `D:/Victoria-perf/build_f9_native.log`): `native/victoria-native.exe` 903,680 B sha256 `5c8e09dc81a4c067d8d0832da5f102f562558e5c4a07143fedd08ca8fc37a4b5`, `native/victoria_native.dll` 28,776,448 B sha256 `477001f2b27878294799ef7c0313e42ba1e20bb4c09d18948bd8245d9273a416` (both equal `native/target/x86_64-pc-windows-msvc/release`); `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged; builder-path check passed. Launcher `launcher/victoria-glass` release build exit 0 (2m 09s, log `D:/Victoria-perf/build_launcher_anr.log`, 80 existing warnings): `Victoria Launcher.exe` 14,460,416 B sha256 `039ca71acc1b91f113483a587ce4774794250781bc183fbb42ded74599738fad` (launcher accepts `upscaler` `xess`/`anr`); launcher UI not viewed. Launcher not rebuilt. `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Docs.** `docs/controls-and-input.md` (overlay key `F9`, function keys, G29 section), `docs/controls.example.ini` (`panel_key = F9`), `BENCH.md`, `AGENTS.md`, vault.
- **Not checked.** No game start: the G29 plugin loading in ViceHook, `F3` opening only the G29 panel, and `F9` opening the frame-rate panel were not seen live. The launcher window was not opened.
## F11 for the frame-rate panel; G29 SDL adapter loaded from its own folder (2027-01-01 UTC)

- **Request.** In-game test: `F3` did nothing, `F9` is Menyoo's Spooner key, so the frame-rate HUD had no working key; the user suggested `F4` or `F11`.
- **Frame-rate panel now `F11`.** `F4` is the Victoria trainer menu key, so the default moves to `F11` (`0x7A`): `crates/victoria-hle/src/modules/gameinput/mouse.rs` (`panel_key` text, `FUNCTION_KEYS` panel `0x7A`; native menu reads the table at build) and `crates/victoria-gpu/src/overlay/perf.rs` (`KEY` `0x7A`). `panel_key` stays configurable in `F1` → Keys and `controls.ini`. `docs/controls-and-input.md` and `docs/controls.example.ini` updated.
- **Why F3 did nothing.** Native log: `pads: read by Windows and ourselves: D:\Victoria-Bench\G29-Vice\runtime\SDL3.dll was not loaded: The specified module could not be found. (os error 126)`. The G29 adapter imports `G29SdlRuntime_3_4_22.dll` from the same folder, and plain `LoadLibraryW` does not search the DLL's own folder for dependencies. `ViceHook.log` showed `plugin G29Menu.asi loaded` then `[G29] F3 profile not active, menu idle` because the adapter never ran to create `Local\G29Panel_<pid>`.
- **Fix (`crates/victoria-hle/src/modules/gameinput/sdl.rs`, `native/crates/victoria-native-input/src/sdl.rs`).** Both loaders keep the plain `LoadLibraryW` first and, when it fails, retry with `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS)` so a DLL's sibling runtime is found. Native ignored test `sdl::tests::sdl_starts_and_lists_the_pads` with `VICKI_NATIVE_SDL_PATH=D:\Victoria-Bench\G29-Vice\runtime` and the G29 mapping passed and listed an active pad (the wheel); before the fix the loader returned error 126.
- **Tests.** Classic `cargo test --locked --offline -p victoria-hle --lib modules::gameinput::mouse` 134 passed, 1 ignored. Native `cargo test --offline -p victoria-native-menu controls::tests:: -- --test-threads=1` 17 passed and `tests::a_key_is_bound_by_pressing_it` 1 passed. Native input ignored SDL test 1 passed.
- **Builds.** Classic `cargo build --locked --release --offline -p victoria` exit 0 (3m 27s; log `D:/Victoria-perf/build_f11_classic.log`); root `victoria.exe` equals target: 50,795,520 B sha256 `9ec9c7bf23132963ed843f62ee7d90c1540d445e36dea38a04a836cf2f6e557e`, `--version` = `victoria 2.2.5`. Native `scripts/build_native.ps1` exit 0 (log `D:/Victoria-perf/build_f11_native.log`): `native/victoria-native.exe` 903,680 B sha256 `45c04a6ee8c6ef5a9af6d667aa734b7676598f54d348e5834df12e5c4b646ea1`, `native/victoria_native.dll` 28,775,936 B sha256 `d745bee4340ffcc6ac709801373ad3b9f7d6c7f16b5fa48975728207d87b7f37` (both equal `native/target/x86_64-pc-windows-msvc/release`); `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged. `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Not checked.** No game run after these changes: `F11` opening the frame-rate panel and `F3` opening the G29 panel in game were not seen live. The wheel input test ran outside the game.

## Real G29 gearbox hook and English Victoria panel (2027-01-01 UTC)

- **Request.** User test: manual mode worked, but the car did not change to the gear selected on the H-shifter as in a TikTok manual-gearbox mod; asked for real gear shifting, the F3 G29 panel restyled in Victoria's GUI, and its Portuguese text changed to English.
- **Real gearbox hook (`G29-Vice/src-victoria/src/menu/gearbox.rs`).** Hooks the game's gearbox update at game base + RVA `0x5199c60` for build `1794606036` (Xbox Series 1.0.2.1, stamp `0x6af783d4`); prologue `41 57 41 56 41 55 41 54` checked on the cached `victoria-native-game.exe`; the function takes the gearbox in `rcx`, throttle in `xmm1`, idle/top rad/s in `xmm2`/`xmm3`, engine rad/s at stack `+0x28`. An 8-byte atomic entry patch jumps to a near trampoline; an assembly thunk saves registers and XMM0–5, calls `g29_gear_before`, and a return stub calls `g29_gear_after` to restore `highest`/`lowest`. In manual mode the hook pins `F_HIGHEST`/`F_LOWEST` (0xd8/0xdc) to the held gear for the call, sets `F_DRIVE_STATE` (0x50) to 3 after the update while the clutch is at 18 % or more or the lever is in neutral, negates `xmm1` for reverse, and refuses reverse at speed and over-rev downshifts. Detection records every gearbox update in a 512-slot ring, validates candidates and scores pedal agreement; manual engage requires the clutch at 70 % or more (H gate: bits 0–5 = 1–6, bit 6 = R, none = N; reverse only below 5 km/h). The hook is removed and its bytes restored on plugin unload via `unloadHandlerRegister`; on failure the old simulated transmission stays as fallback. No allocation or lock on the physics thread; credits: Leonida ShiftWorks (MIT, CarbonatedSnot) and Wheel Bridge (GPL-3.0, maruyamajin).
- **Panel and menu (`G29-Vice/src-victoria/src/menu/display.rs`, `menu.rs`, `vehicle.rs`).** Panel rewritten in English with Victoria's ink palette from `crates/victoria-menu/src/settings.rs` (ground/panel/card/line/picked/track, pink/cream/ink/text/muted/sub, ok/warn/bad), header `VICTORIA` / `G29 DRIVING FORCE`, selected and actual gear highlight, engine RPM bar, speed, warnings (clutch, gear not available, stop before reverse, over-rev, brake + throttle, release throttle to change mode). Menu now installs the hook, reads driver telemetry every frame (`mode=1`; `mode=3` only for the simulated fallback) and logs hook/manual state.
- **Build and deploy.** `G29-Vice/src-victoria/build.ps1 -Test` exit 0, no compiler warnings; model tests passed (shift gate/clutch/high-speed changes, stall timing/restart, limiter/overrun/RPM), SDL input tests skipped (adapter unchanged). New `mods/G29Menu.asi` 36,352 B sha256 `b03385525a4c1212381a2fcfb105cfaa06235f6ba293925ae2285c87961e6b99`; old plugin 18,432 B sha256 `384446a1...` backed up at `D:/Victoria-perf/backups/G29Menu.asi.pre-victoria`; modified source copied to `G29-Vice/src-victoria/`.
- **Docs.** `docs/controls-and-input.md` (section 4), `docs/credits.md`, `G29-Vice/VICTORIA.md`, `BENCH.md`, `AGENTS.md`, vault; `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Not checked.** No game run: hook install, any real gear shift, clutch cut, reverse, and the panel's new English/Victoria look were not seen live. User to test: drive, press F3 then M with throttle released, press clutch and shift 1–6/R; log lines `[G29] gearbox hook ready: real manual shifting available`, `[G29] gearbox found for driver`, `[G29] manual enabled for driver`, or `[G29] gearbox hook unavailable: ...` in `mods/ViceHook.log`.

## Rounded Menyoo-style G29 panel and force feedback (2027-01-01 UTC)

- **Request.** User asked to round the F3 G29 panel and make it look more like Menyoo, and to make force feedback work instead of being static.
- **Panel (`G29-Vice/src-victoria/src/menu/display.rs`).** Redrawn in the Menyoo DX12 Victoria theme from `menyooStuff/Themes/Victoria.ini` (BG `197,96,153,238`, title `220,42,148`, selection `74,49,112`, breaks `255,184,223`, accent `255,79,168`, text `251,244,255`): rounded panel and shadow with `drawPoly`, gradient title bar with three accent stripes, rounded LIVE badge, Menyoo-style section breaks, rounded bars and H-pattern gate tiles, purple gradient mode row with accent bar, rounded footer band with thin line, fonts 2 and 3 (Bahnschrift). ViceHook 0.28.1 exports `drawPoly`, `drawLine`, `drawTextFont`, `getTextWidth`; all are resolved with `GetProcAddress`.
- **Force feedback (`G29-Vice/src-victoria/src/menu/ffb.rs`, new).** DirectInput runs on a worker thread (the script thread ticks only about 17–25 times a second): own hidden STATIC window, G29 `046D:C24F` matched by product GUID, exclusive cooperative level (`9`, fallback `5`), data format from `GetdfDIJoystick()`, `DIPROP_AUTOCENTER_OFF`, gain 10000. Effects: Spring, Damper, two periodics (engine; road/limiter) and a one-shot Sine jolt for gear shifts; 1 s effect lifetime renewed every 250 ms. All effects stop when inactive (no driver in seat, adapter telemetry offline, game window not foreground, or telemetry stamp older than 500 ms), on plugin unload and on DllMain detach. No DirectInput call runs on the game thread. Model: spring coefficient 0.16–0.78 scaled by speed and cornering, cut 50 % by side-slip; damper 0.10–0.46 by speed; engine sine 20–90 Hz from RPM (15 Hz buzz ×1.7 on over-rev/limiter) up to ~650; road 24–34 Hz up to 190, limiter 15 Hz/900; shift jolt 26 Hz, magnitude 750 + 1500×throttle (max 2200), 110 ms; 0.3 s fade-in. `vehicle::motion` returns forward and sideways speed in tenths of km/h from the velocity/forward natives; `menu.rs` starts the worker, publishes telemetry each tick and stops it on unload. `menu.rs` also defines local `memcpy`/`memset` because the plugin links without a C runtime.
- **Build and deploy.** `G29-Vice/src-victoria/build.ps1 -Test` exit 0, no compiler warnings; model tests passed (shift gate/clutch/high-speed changes, stall timing/restart, limiter/overrun/RPM), SDL input tests skipped (adapter unchanged). New `mods/G29Menu.asi` 58,368 B sha256 `4f49bb509749a73eeaf1f261e999193d3deb42f03b899722930f916b31753700`; old plugin 36,352 B `b0338552...` backed up at `D:/Victoria-perf/backups/G29Menu.asi.pre-ffb`; modified source copied to `G29-Vice/src-victoria/`. PE check: imports `dinput8.dll` (`DirectInput8Create`, `GetdfDIJoystick`) and exports `DllMain`.
- **Checks.** Outside the game, a DirectInput probe on this PC's G29 with a hidden window returned S_OK for cooperative level, autocenter off, gain, Acquire, CreateEffect (Sine), Start, Stop and StopAll. This confirms the wheel and driver accept the effect chain; it does not run the plugin's Rust code.
- **Docs.** `docs/controls-and-input.md` (section 4), `docs/credits.md`, `G29-Vice/VICTORIA.md`, `BENCH.md`, `AGENTS.md`, vault; `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Not checked.** No game run: the new rounded Menyoo-style panel look and force feedback in game were not seen live. User to test: open F3 and check the panel; drive and check the wheel force feedback; look for `[G29] force feedback ready: spring, damper, engine and road vibration` or `[G29] force feedback unavailable: ... (HRESULT ...)` in `mods/ViceHook.log`.

## G29 plugin load fix: old green Portuguese panel replaced (2027-01-01 UTC)

- **What the user saw.** After the rounded panel + force feedback deploy, the F3 panel was still the old green upstream panel with Portuguese text. `mods\ViceHook.log` showed `plugin G29Menu.asi did not load (Windows error 127)`; `vise.log` showed `loaded plain ASI 'G29Menu.asi'` from `plugins\`.
- **Causes.** (1) `src/menu/ffb.rs` declared `CreateWindowExW` and `DestroyWindow` in the `kernel32` raw-dylib block; both are `user32` exports, so the loader failed with error 127. (2) The old upstream plugin copy `plugins\G29Menu.asi` (18,432 B, `384446a1...`) was still present and VISE loaded it as a plain ASI, drawing the old panel.
- **Fix.** Moved `CreateWindowExW` and `DestroyWindow` to a `user32` raw-dylib block in `src/menu/ffb.rs`; moved `plugins\G29Menu.asi` to `D:\Victoria-perf\backups\G29Menu.asi.plugins-old`. Rebuilt with `build.ps1 -Test` exit 0 (only the SDL-skipped warning); model tests passed. New `mods\G29Menu.asi` 58,368 B sha256 `727d4347671a0cc4cb9ef73739de95d9cb632ef2f5c61b4860793e02f892ad49`; source copied to `G29-Vice\src-victoria\`. PE check: every import resolves; `user32.dll` has `CreateWindowExW` and `DestroyWindow`, `kernel32.dll` has no window calls, `ViceHook.dll` has all 15 imported exports, and `dinput8.dll` has `DirectInput8Create` and `GetdfDIJoystick`.
- **Docs.** `G29-Vice/VICTORIA.md`, `docs/controls-and-input.md`, `BENCH.md`, `AGENTS.md`, vault; `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Not checked.** No game run: the rounded panel look and force feedback in game were not seen live. User to restart the game and test F3 and driving FFB; `mods\ViceHook.log` should show `plugin G29Menu.asi loaded`, `[G29] F3 ready`, and `[G29] force feedback ready: ...` or `[G29] force feedback unavailable: ...`.

## G29 live Victoria gradient panel (2027-01-01 UTC)

- **Request.** User screenshot showed the new panel loaded, but the flat pink ground looked bad; user asked for a live gradient with the Victoria colour scheme.
- **Panel (`G29-Vice/src-victoria/src/menu/display.rs`).** Ground is now a dark plum-to-purple live gradient drawn each tick with `GetTickCount` (112 rounded strips via `drawPoly`): a soft band drifts slowly up and down and shifts between title magenta (220,42,148) and lifted selection violet (142,84,200), peak blend 0.46 so white text keeps contrast. Panel has a soft shadow and a 1px pink hairline ring. Title bar is an animated pink-magenta gradient (`E662B4`/`FF4FA8` to `C0228A`) with dark text shadow, subtitle, LIVE/NO SIGNAL pill and `F3 CLOSE`. White labels, vivid pink bars on dark tracks, semi-transparent dark H-shifter card with dark tiles and pink active tile, purple gradient mode row with accent bar, dark footer band with pink top line. No green: LIVE dot and RPM/engine bar use accent pink; alerts keep amber/red.
- **Build and deploy.** `build.ps1 -Test` exit 0 (only SDL-skipped warning); model tests passed. New `mods\G29Menu.asi` 60,928 B sha256 `61ba1667d9bfa6ef9d83642771685f088a2f56e317641535ff7ed4210593ac16`; source copied to `G29-Vice\src-victoria\`; `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Not checked.** No game run: the live gradient look was not seen live. User to restart the game and open F3. The earlier `[G29] force feedback unavailable: G29 not found` line came from testing without the wheel plugged in, not from a plugin fault.

## G29 panel alignment and slice fix (2027-01-01 UTC)

- **What the user saw.** Zoomed screenshots showed curved "ear" slivers on rounded shapes (H-shifter tiles, card, NO SIGNAL pill), horizontal seams/banding across the gradient, bottom-row H-shifter tiles touching the card edge, and NO SIGNAL text almost touching the pill edge.
- **Causes and fixes (`G29-Vice/src-victoria/src/menu/display.rs`).** (1) `rounded_k` appended the top-left arc in forward order after the bottom-left arc, making a self-intersecting bow-tie at that corner; the loop now runs in reverse and skips the duplicate point on pill shapes. A Python check of the outline (panel, pill, tile, card) shows 0 self-intersections. (2) Gradients are now one-unit strips with a 1.25-unit overlap so antialiased seams are covered; the panel ground uses 666 strips, the header 84. (3) H-shifter card is 120 tall with rows at y 318/374 (14-unit top and bottom margins), gate lines aligned to the tile grid (x 162–354, line y 346), and card/tile/track fills are nearly opaque. (4) NO SIGNAL pill widened to 98 with the dot at x 286 and text at x 297; bars widened to 150.
- **Build and deploy.** `build.ps1 -Test` exit 0 (only SDL-skipped warning), model tests passed. New `mods\G29Menu.asi` 60,416 B sha256 `5017ea6518d6dfccb5ba0c46a2c2754eeb9d82908fb3ff615cba4541a4b254a7`; source copied to `G29-Vice\src-victoria\`; `python -I tools/no-game-data/check_no_game_data.py` exit 0. An offline preview rendered from the same coordinates and colours showed the layout clean; it is not the plugin itself.
- **Not checked.** No game run: the fixed panel was not seen live. User to restart the game and open F3.
## VR stage 5: controller arms and held props, level first-person camera, global camFrame sync (2027-01-01 UTC)

- **What the user saw.** In VR the head alignment was wrong, the VR controllers did not move the character's hands, held items were not in the hands, and character hair sat much higher than it should.
- **Head alignment.** Both `apps/victoria/src/vr_cam.rs` (Classic) and `native/crates/victoria-native-pc/src/engine/vr_cam.rs` (Native) now build the on-foot camera with larp-vr's level first-person anchor instead of rotating the game camera by an additive head offset: `level_basis` (right/forward/up with no roll at `yaw`/`pitch`, position columns kept), `FP_ANCHOR`/`update_fp_anchor` (drawn yaw = anchor yaw + head yaw, drawn pitch = anchor pitch + head pitch; anchor yaw follows the title camera's small yaw changes and reseeds on cuts over 1.2 rad; anchor pitch follows small title pitch changes under 0.8 rad; zoomed optics under 30 degrees keep the title's camera FOV and pitch, and rebase the anchor on exit). Vehicles and cinematic cameras (Classic predicates `victoria_hle::vehicle::seat()` / `is_cinematic_camera_active()`) still turn in place around the camera's own axes. 6DoF position moves along level axes on foot and camera axes otherwise (clamp +/-1.25 m), and `note_camera_pose(head yaw, pitch, roll)` still reports the head pose to the stereo warp. Two new anchor tests per engine.
- **Hair.** The 6DoF position delta is now added to the title's global published `camFrame` (`base + 0x0A02_CF40 + 0x30`) with the previous delta removed first when the title has not rewritten it (`LAST_GLOBAL_SHIFT`, tolerance 1e-3, as larp-vr's `vrcam.rs`); hair, cloth and groom read that frame, so they render at the same shifted eye position as the camera.
- **Controllers and hand pose.** `crates/victoria-vr/src/openxr.rs`: OpenXR action set `victoria_gamepad` (actions, spaces, bindings for `oculus/touch_controller`, `valve/index_controller`, `microsoft/motion_controller`, `htc/vive_controller` and `khr/simple_controller`, plus left/right pointer and grip pose bindings), with `xrStringToPath`, `xrCreateActionSet`, `xrCreateAction`, `xrSuggestInteractionProfileBindings`, `xrAttachSessionActionSets`, `xrSyncActions`, `xrGetActionState*`, `xrCreateActionSpace` and `xrLocateSpace` loaded dynamically; `poll_controllers` (focused session only) returns sticks, triggers, grips, buttons and both hand poses (grip origin, pointer orientation when the runtime has one; `hand_pose`), plus `locate_hands`. `crates/victoria-vr/src/lib.rs`: `GripSample` (offset, forward, up), `controller_state()`, `grip_samples()` (100 ms freshness); the display worker polls controllers each tick and calls `update_grips` (larp-vr's head-relative unrolled basis, wrist tilt -15 degrees, -10 degrees yaw on the right hand, distance^2 0.0001..2.56, off in vehicle/cinematic).
- **Arm IK, fingers and held props.** Ported larp-vr's `crates/larp-hle/src/arm_ik.rs`, `gunplay.rs`, `body.rs` and `weapon_poses.txt` into `crates/victoria-vr/src/arms/` (headers kept: Kestrel Next and VI-vr-port credits; engine-coupled tests stripped; `arms/vr.rs` shim supplies engine predicates, larp-vr's default options (body IK 0, two-hand grab 0, manual reload 0, weapon fingers 1, virtual stock 0, weapon recoil 0, barrel shots 0, shotgun pump 0, weapon sync 1, default calibration pitch -11 degrees, in-memory grip learning) and `VICKI_VR_BODY_SIZE`, `VICKI_VR_WATCH`). Classic adds `arm_palettes`, `prop_matrix`, `prop_lookup` to `victoria_game::hooks::Hooks` (RVA `0x4E33_2B0` entry `41 57 41 56 41 55`; `0x534D_620` entry `41 57 41 56 41 54`; `0x4FAA_1D0` entry `48 89 C8 48 89 D1`; `0x50ED_6C0` entry `B8 11 05 00 00 48 8D 15`). Both `vr_cam.rs` install the two palette detours (`before` guard held across the original call), validate and call `prop_lookup` directly, detour `prop_matrix` (`attached` after a non-zero result), call `arms::enable_for_title(base)` and call `arms::camera(*f, total_delta)` each frame after the 6DoF shift. Not installed: weapon fire, draw and reload hooks (those options stay off).
- **Checks.** `cargo test --offline -p victoria-vr` 34 passed (new `hand_pose_keeps_palm_origin_and_uses_pointer_rotation`, `controller_abi_sizes_match_spec`); `cargo test --offline -p victoria --bin victoria vr_cam::` 7 passed; `cargo test --offline -p victoria-native-pc vr_cam::` 7 passed; `cargo check --offline -p victoria` exit 0; `cargo check --offline -p victoria-native-pc` exit 0; `python -I tools/no-game-data/check_no_game_data.py` exit 0.
- **Builds.** Classic `cargo build --release --offline -p victoria` exit 0 (3m 39s, then 3m 32s after the env-var rename; logs `build_classic_vr5.log`, `build_classic_vr5b.log`); root `victoria.exe` 51,172,352 B sha256 `1d8dde101445ff275d806c47696c386e2a4350c85921dd06897477b007bc8b5d` (equals `target/release/victoria.exe`); `victoria.exe --version` = `victoria 2.2.5` (exit 0). Native `scripts/build_native.ps1 -Out D:/Victoria-Bench/native -Core D:/Victoria-Bench/d3d12/D3D12Core.dll -TargetDir D:/Victoria-Bench/native/target` (with `VICKI_NATIVE_OPUS_SRC` / `VICKI_NATIVE_DEFLATE_SRC`) exit 0 (logs `build_native_vr5.log`, `build_native_vr5b.log`): `victoria-native.exe` 903,680 B sha256 `ffaad9c2f3d66b0e4e0c68e87d2e2ac88a7f27dcf70876bcaefe631b136adbd5`; `victoria_native.dll` 29,154,304 B sha256 `1a16092b39cfcab3821ae8955515064f3f91ccd6e90171027f776b7f6061b2a0`; `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged; builder-path check passed. Launcher `launcher/victoria-glass` release build exit 0 (2m 09s, log `D:/Victoria-perf/build_launcher_anr.log`, 80 existing warnings): `Victoria Launcher.exe` 14,460,416 B sha256 `039ca71acc1b91f113483a587ce4774794250781bc183fbb42ded74599738fad` (launcher accepts `upscaler` `xess`/`anr`); launcher UI not viewed.
- **Docs.** `docs/credits.md` (larp-vr bullet extended; Kestrel Next and VI-vr-port bullets added), `docs/environment-variables.md` (`VICKI_VR` row, new `VICKI_VR_BODY_SIZE` and `VICKI_VR_WATCH` rows), `docs/controls-and-input.md` section 6, `native/docs/PC_RENDER.md` VR section, `AGENTS.md`, vault.
- **Not run.** No game start, no headset/OpenXR runtime test, no controller test: head alignment, hair height, arm/hand tracking and prop grip were not seen in the title. Hook RVAs and entry bytes are from larp-vr's 1.0.2.1 table and are checked at install (a failed hook is logged and leaves the title's arms). Classic vehicle/cinematic predicates rely on `victoria_hle::vehicle` being installed; Native keeps them false. Limits: no recenter, HUD/UI planes, controller button mapping, weapon-calibration saving, or manual reload/pump/recoil/fire hooks; body IK and virtual stock stay off as in larp-vr's defaults.

## ANR 0.2.1, G29 force feedback renewal, F1 upscaler (2027-01-01 UTC)

- **Request.** Add Apex Neural Rendering (ANR) v0.2.1 in both engines and in F1 where it fits; fix Logitech G29 force feedback that felt like maximum power steering with no feedback and random one-second snaps. VR slowness and visual quality were left for another time; VR code was not touched.
- **ANR (Classic).** New `crates/victoria-gpu/src/anr.rs` finds the ANR 0.2.1 standalone package (`_nvngx.dll` + `anr\anr.ini`): `VICKI_ANR_PATH` (folder or its DLL), else `anr-0.2.1\` or `anr\` beside `victoria.exe`, else `victoria.exe`'s folder. `dlss::ANR = 5` (`anr`), `ready`/`name`/`ask_upscaler`/`status`; `dlss::prepare` loads ANR's `_nvngx.dll` (`load_core_at`, `LOAD_WITH_ALTERED_SEARCH_PATH`) and runs the existing `bring_up` NGX init/probe on it, so DLSS Super Resolution, Ray Reconstruction and frame generation go through ANR; on failure or a missing package it falls back to NVIDIA's driver core and `F1` says why. `without_anr` keeps the upscaler there was until the next start when ANR is chosen in play; `upscaler_is_ngx()` makes RR guides/status, sharpening status, `by_dlss` dispatch and `dlss_on` settings treat ANR as the NGX path; Frame Warp is off under ANR (`framewarp.rs`). `dlss::status` shows ANR status/answers. Tests `anr::` (1) and `dlss::answering` (5) pass.
- **ANR (Native).** New `native/crates/victoria-native-pc/src/render/anr.rs` (discovery/status: `VICKI_NATIVE_ANR_PATH`, `VICKI_ANR_PATH`, `anr-0.2.1`/`anr` beside the program or `victoria.exe`, else those folders). `upscaler::Who::Anr`, `ANR = 5`, `anr_asked()`, `may_be_ours` 1..=5, `meant(5)`, `is_dlss`/RR `made_by`/filters-off include ANR, `Who::Dlss` is not "there" when ANR is loaded. `dlss::prepare` tries ANR's core first when asked (`prepare_at(device, models, core, true)`), falls back to the driver's core on failure; `install` logs `ANR: ready`; RR file check is bypassed for ANR; `warp::offered` is off under ANR. `render/mod.rs` adds `anr`; F1 `upscaler` row joins XeSS and ANR status. `apps/victoria/src/native.rs` maps `VICKI_ANR_PATH` -> `VICKI_NATIVE_ANR_PATH` (TOLD 21). Native tests `render::anr::` (1) and `render::upscaler::` (4) pass.
- **F1 menu/settings.** `crates/victoria-game/src/settings.rs` and `native/crates/victoria-native-game/src/settings.rs`: `Upscaler` choices add `anr` = 5.0 and about texts name ANR; `crates/victoria-hle/src/settings.rs`: numeric `4`/`5` for Upscaler in `parse`, `display_choice` `"anr" => "ANR"`; launcher glass normalise/choices include `xess`/`anr`.
- **Installed package.** `D:/Victoria-Bench/_nvngx.dll` (6,113,248 B sha256 `415283cc8776d6a90f49c4a716ac75ac357a3fa119e2225c15cf566cebe26db3`) and `D:/Victoria-Bench/anr/` copied from `D:/Victoria-perf/anr/standalone/game/`; `anr\anr.ini` sets `overlay = 0` and `record = 0` (keeps ANR's F11 HUD and F6/F7 capture keys off Victoria's F11 frame-rate overlay and F7 first-person key); `.gitignore` adds `/_nvngx.dll`, `/anr/` (both ignored, confirmed with `git check-ignore`).
- **G29 FFB.** Root cause in `G29-Vice/src-victoria/src/menu/ffb.rs`: 1 s effects started with `DIEP_START` were updated with `DIEP_NORESTART` every 250 ms, so they expired after 1 s and stayed off until a pause/restart gave a 1 s snap. Now `SEND_FLAGS = DIEP_TYPESPECIFICPARAMS | DIEP_DURATION | DIEP_START` is sent on every refresh/change for spring, damper, engine and vibration; failed sends clear `*_on`/`*_sent` so they restart next tick. Spring weight `0.24 + 0.56*sf + 0.14*load` cap 0.90; damper `0.16 + 0.40*sf` cap 0.60. Rebuilt with `build.ps1 -Test` exit 0 (only the SDL-skipped warning, model tests OK); `mods/G29Menu.asi` 60,416 B sha256 `413dd5e11adac90da334d3b924d9875fe39f77a834290045e9ba2296c3a68434`; backup `D:/Victoria-perf/backups/G29Menu.asi.pre-ffb-fix`.
- **Checks.** Classic check exit 0; `anr::` 1, `dlss::answering` 5, `victoria-hle upscaler` 4 passed; Native check exit 0; `render::anr::` 1, `render::upscaler::` 4 passed; G29 build+model tests exit 0; data check exit 0.
- **Builds.** Classic `cargo build --release --offline -p victoria` exit 0 (4m 02s, log `D:/Victoria-perf/build_classic_anr.log`): root `victoria.exe` 51,253,248 B sha256 `cf8dafce1adc67d2dafc724360731b6d61e32ee94c0b8bf71a5692017ce1d8b2` (equals `target/release/victoria.exe`; `--version` = `victoria 2.2.5`, exit 0). Native `scripts/build_native.ps1` exit 0 (log `D:/Victoria-perf/build_native_anr.log`): `victoria-native.exe` 904,192 B `d39a5c9f05f9308e95d2685be5dc98101444873e966b5f75e3ede3d6f12b7295`, `victoria_native.dll` 29,175,808 B `b7d55196f1b488ca1adeefae3d2ad1a6c056d529900b980e94db9d0ef787dd93`; `make-pack.exe` and `D3D12/D3D12Core.dll` unchanged; builder-path check passed. Launcher `launcher/victoria-glass` release build exit 0 (2m 09s, log `D:/Victoria-perf/build_launcher_anr.log`, 80 existing warnings): `Victoria Launcher.exe` 14,460,416 B sha256 `039ca71acc1b91f113483a587ce4774794250781bc183fbb42ded74599738fad` (launcher accepts `upscaler` `xess`/`anr`); launcher UI not viewed.
- **Docs.** `docs/environment-variables.md` (`VICKI_UPSCALER` row + new `VICKI_ANR_PATH` row), `native/docs/PC_RENDER.md`, `docs/credits.md` (ANR), `G29-Vice/VICTORIA.md`, `BENCH.md`, `AGENTS.md`, vault.
- **Not run.** No game start, no ANR core live test on the GPU path, no F1 menu viewed, no G29 drive test: ANR rendering (SR/RR/FG), the F1 row/switch and wheel feel were not seen live. Test: in `F1` -> Upscaler -> ANR, restart before it loads; drive with the wheel in front.

## Release v2.2.5 rebuilt and published with ANR, VR, G29 Vice and performance ports (2027-01-02 UTC; package built 2027-01-01 local)

- **Request.** "Build a release zip with everything new we just did, make sure its actually ready for release, then post it to the GitHub repo, and make a post in the GTAHub repo like normal, just dont upload the zip for GTAHub, let me do that manually."
- **Release package and docs prep.** `tools/release/package.py`: `MOD_FILES` adds `mods/G29Menu.asi`; `collect` adds `G29-Vice/` (all non-log files except `src-victoria/build/`), skips `menyooStuff/MenuFavourites.tsv`, and `FORBIDDEN` rejects that file; `RELEASE.txt`/`BUILD.txt` list the G29 files and checks, name source commit and state `v2.2.5` tag holds the earlier build (GitHub tree / GTA HUB `/src/commit/<commit>` URLs). `tools/release/pins.json` rewritten: 148 files (was 121). `.gitignore` adds `/G29-Vice/`, `/mods/G29Menu.asi`, `/menyooStuff/MenuFavourites.tsv` (package still copies G29 files from disk). Docs fixed for release: `README.md` feature list (VR, G29, ANR, Tequila v1.1.0, Vodka Continued 1.1.5), F11 in-game list and ANR download note; `docs/controls-and-input.md` (package wording, no bench paths or load-failure history); `docs/environment-variables.md` (ANR external download URL, F11 rows); `docs/releases.md` contents and optional external ANR/XeSS/DittoSR; `docs/setup-and-quickstart.md` layout; F11 wording in `docs/architecture.md`, `docs/credits.md`, `docs/frame-generation.md`, `docs/lua-modding.md`, `docs/native-engine.md`, `docs/troubleshooting-and-crashes.md`, `docs/mandy-restore.md`; `tools/release/package-README.md`, `package-AGENTS.md`, `README.md`, `THIRD-PARTY-NOTICES.txt` (G29 Vice block); `G29-Vice/VICTORIA.md` cleaned for shipping. Optional ANR (`_nvngx.dll`, `anr/`), XeSS and DittoSR stay out of the package; user state `menyooStuff/MenuFavourites.tsv` stays out.
- **Source pushed (temp index, bench index/worktree untouched).** Tree `c63b935492dd12775df6323e0eeea2620f4e2948` over each remote's `victoria-base` head, author/committer `ponker <ponker@users.noreply.github.com>`, message `msg-v225-release.txt` (`D:/Victoria-perf/release_commits_v225.txt`): GitHub `2c83089e6528f1468af9eadcc4fdd234f3e5f0c2` (parent `9548e8ae6687db8b6a3610cff253575cdaf2870b`) and GTA HUB `08dfea74dfc99347da06072e3c335edbc7e073e2` (parent `5abce86ba25b129e2f0728bde1303e02cefdd118`). 97 files changed, 15,930 insertions / 1,118 deletions, no deletions; G29-Vice, `mods/G29Menu.asi`, `MenuFavourites.tsv`, ANR and binaries are not in tree. Both pushes exit 0, non-force; `git ls-remote` confirms both branch heads. Tags `v2.2.5` unchanged (GitHub `7e49e993...` / GTA HUB `a7011a9c...`, earlier commits).
- **Package build and verify.** `--write-pins` (148 files) + `--check` passed; `python -I tools/release/package.py --build --out D:\Victoria-Release\v2.2.5-release --commit 2c83089e6528f1468af9eadcc4fdd234f3e5f0c2` exit 0 (`D:/Victoria-perf/release_build_v225_release.log`): 1,175 files + `SHA256SUMS.txt`; zip `Victoria-v2.2.5-win64.zip` 441,465,421 B sha256 `c4b07740e48f31b582c7d013bbe4156eb5929bd224a9cfc60843b2415acae131`; folder 797,571,450 B; outer `SHA256SUMS.txt` 92 B sha256 `b6514bc87e029a09e5891a701543ff92043e2776e853bef9087e6a007dcba549`. `--verify` passed on folder (1,175 files), zip (1,175 files) and fresh extraction in `D:/Victoria-perf/release_verify_tmp` (removed); `sha256sum -c SHA256SUMS.txt` OK. Staged binary hashes: `victoria.exe` 51,253,248 B `cf8dafce...`, `Victoria Launcher.exe` 14,460,416 B `039ca71a...`, `native/victoria-native.exe` 904,192 B `d39a5c9f...`, `native/victoria_native.dll` 29,175,808 B `b7d55196...`, `mods/G29Menu.asi` 60,416 B `413dd5e1...`, G29 runtime SDL3 `ffc93749...` (7,168 B) and SDL 3.4.22 `6cffcf8a...` (2,876,416 B). Staged G29-Vice has README/NOTICE/VICTORIA, runtime DLLs and `src-victoria/` source/tests/build.ps1 (no `build/`, `.pdb`, `.log`); `menyooStuff` has no `MenuFavourites.tsv`; no ANR files. `shader-replace` 911 files identical to the old zip; `pipeline-recipes.bin` unchanged. Old package moved to `D:/Victoria-perf/backups/release-v2.2.5-pre-anr`; new package is `D:/Victoria-Release/v2.2.5`.
- **GitHub release v2.2.5.** `gh release edit v2.2.5 -R ponker/Victoria --title "Victoria v2.2.5 - Windows x64" --notes-file D:/Victoria-perf/release-notes-v2.2.5.md` exit 0 (old notes backed up at `D:/Victoria-perf/backups/release-notes-v2.2.5-old.md`); `gh release upload ... --clobber` exit 0 for the zip and outer `SHA256SUMS.txt`. API check (`D:/Victoria-perf/gh_release_v225_release.json`): not draft/prerelease; body equals notes; `Victoria-v2.2.5-win64.zip` 441,465,421 B digest `sha256:c4b07740e48f31b582c7d013bbe4156eb5929bd224a9cfc60843b2415acae131`; `SHA256SUMS.txt` 92 B digest `sha256:b6514bc87e029a09e5891a701543ff92043e2776e853bef9087e6a007dcba549`.
- **GTA HUB release v2.2.5 (id 29869, Forgejo 17.0.5).** Script `D:/Victoria-perf/gtahub_release_v225_release.py`, log `gtahub_release_v225_release.log`, exit 0: PATCH title/notes (new zip hash + GTA HUB manual-upload note) status 200; deleted old `SHA256SUMS.txt` asset id 28754 (204); uploaded new `SHA256SUMS.txt` asset id 30504 (201, public download returns `c4b07740...  Victoria-v2.2.5-win64.zip`). `Victoria-v2.2.5-win64.zip` was **not uploaded**; the release still carries the old hand-uploaded zip asset id 30000 (438,475,099 B, old zip sha `ae3eabc1...`): **replace it with the new 441,465,421 B zip by hand** (`D:/Victoria-Release/v2.2.5/Victoria-v2.2.5-win64.zip`). API/body check after update: SHA256SUMS asset 30504, old zip asset 30000, body has new zip SHA and GTA HUB note.
- **Checks not run live.** No game start, no ANR GPU-path run, no F1 menu view, no G29 drive/FFB/reverse test, no headset run, launcher window not opened. Release checks cover package build/verify, SHA-256 manifests, repository pushes, GitHub API digests and GTA HUB API/download checks only.
