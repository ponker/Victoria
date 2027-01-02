# Guide for coding agents — Victoria Mandy Bench

Read this file before you change anything in `D:\Victoria-Mandy-Bench`. It is written for this local fork
and for new chat sessions. Step 4 (2026-12-25) renamed the fork to Victoria names: `victoria.exe`, `apps/victoria`,
`crates/victoria-*`, `VICKI_*` flags and `%LOCALAPPDATA%\Victoria` / `%APPDATA%\Victoria`. The runtime code is
still Mandy's base. The fork adds Victoria's tuning defaults, Victoria's glass launcher, Victoria's Menyoo DX12
menu, and Victoria's release palette and wordmark on the in-game F1/F3/F4 menus. `BENCH.md` is the full record
of what changed and how it was tested. Read it next.

This folder is a local working tree. The branch `victoria-mandy-bench` was fast-forwarded to Mandy v2.2.0
(tag `v2.2.0`, commit `7e1d36f8cb8a99c4b528e0c7bfcc86fa54dabf60`); the old Mandy v2.1.4 base is kept as branch
`victoria-mandy-bench-v2.1.4` (commit `80c2909`). On 2026-12-26 the working tree was brought up to Mandy
v2.2.1 (tag `v2.2.1`, commit `a8b5dc7676`) over that HEAD, on 2026-12-27 to Mandy v2.2.2 (tag
`v2.2.2`), on 2026-12-28 to Mandy v2.2.4 (tag `v2.2.4`), and on 2026-12-30 to Mandy v2.2.5 (tag `v2.2.5`),
all with `D:\Victoria-perf\mandy_cherry.py --repo D:\Victoria-Bench` (the bench folder was renamed from
`D:\Victoria-Mandy-Bench`; pass `--repo`), uncommitted and keeping every Victoria edit
(see the state bullet in Speed work). The fork is uncommitted
working-tree changes on top of the v2.2.0 commit. Keep those files. Do not reset, clean, overwrite or commit
them unless the user asks. `BENCH.md` owns the full change record and check results; if a short fact here
disagrees with `BENCH.md` or the source, fix this file.

## Agent system and the second brain (since 2026-12-27)

- **Roles and playbooks:** `agents/README.md` indexes the agent system. `agents/roles/` holds short briefs to hand
  to a subagent (scout, speed analyst, runtime dev, launcher dev, shader dev, Mandy updater, reviewer, scribe);
  `agents/workflows/` holds the plays (session start/end, speed A/B, runtime/launcher/shader change, Mandy update,
  vault sync). Use them for multi-step jobs and split work; a small fix needs none.
- **Live snapshot in one command:** `bash agents/preflight.sh` (read-only) prints git branch and dirty counts, the
  built exes, the next A/B run and its flags, the newest run logs, and running Victoria, launcher and Obsidian
  processes.
- **Obsidian vault (second brain):** `D:\vicki`. Start at `D:\vicki\10 Bench\Bench MOC.md`; the live snapshot is
  `Bench State.md`, the run record `Bench Speed Work.md`, the path index `Bench Repo Map.md`, the dated trail
  `Bench Log.md`, and the vault rulebook `D:\vicki\AGENTS.md`. The vault is a map: `BENCH.md`, this file, and the
  source and logs win. Notes outside `10 Bench` are historical (the LARP install and release, up to 2026-12-23).
- **Keep the vault current:** at the end of a session update `Bench State.md` and append to `Bench Log.md`; when a
  short fact here changes, fix it here and in `Bench State.md`; full results go to `BENCH.md`. Do not write under
  `D:\vicki\.obsidian` (Obsidian may be open). No game data in the vault, as in the repo.

## Current context for a new chat

- **Base:** Mandy v2.2.5 files merged in the working tree (from tag `v2.2.5`, 2026-12-30 local; after v2.2.4,
  2026-12-28; v2.2.2, 2026-12-27; v2.2.1, commit `a8b5dc7676`, 2026-12-26) over the HEAD commit Mandy v2.2.0
  (`7e1d36f8cb8a99c4b528e0c7bfcc86fa54dabf60`), branch `victoria-mandy-bench`, uncommitted.
- **Role (since 2026-12-25):** this bench is the main Victoria base. `D:\Victoria` (the Larp checkout) and the
  v0.2.0 release folder are frozen as the comparison runner; do not add features there.
- **Runtime:** `victoria.exe` at the root. It comes from `apps/victoria` and the crates under `crates/`.
  The runtime uses `VICKI_*` switches and `%LOCALAPPDATA%\Victoria` for data and caches.
- **Renamed in step 4 (2026-12-25):** `victoria.exe` (was `leonida.exe`), `apps/victoria` and `crates/victoria-*`
  (was `leonida-*`), `VICKI_*` flags (was `LEONIDA_*` and `MANDY_*`), `.victoria-root`, `mods\victoria_benchmark`,
  `tools\launcher_i18n\` (4 JSON files copied from `D:\Victoria`). `%LOCALAPPDATA%\Victoria` and
  `%APPDATA%\Victoria` were copied from the old `Leonida` folders; the old folders stay as backup. Upstream
  credit keeps its name: Mandy, the legacy `%APPDATA%\app.mandy.launcher` import, `mandy-love.asi`, the title
  characters (Mandy, Vicki) and game place names (South Leonida Real Estate).
- **What v2.2.0 adds:** crates `victoria-coop` (packs the Menyoo address tables), `victoria-mp`,
  `victoria-mp-relay` and `victoria-ultrawide`; the online co-op beta (between friends through a relay; none of
  it starts unless a session is created or joined); a remade F1 settings menu (`crates/victoria-menu/src/settings.rs`),
  a smaller F3 HUD, and the F4 trainer off by default. The first start translates all shaders again and the
  pipeline list grows to 100,321.
- **Active launcher:** `Victoria Launcher.exe` at the root. It is built from `launcher/victoria-glass` and
  the local UI crate `launcher/rust-glass`. `Launcher.bat` starts it and builds it when it is missing; it is a
  dev helper only and is not in the release package (the package entry is `Victoria Launcher.exe`).
  `is_install_root()` in the launcher accepts a source checkout (`.victoria-root` + `apps/victoria/src/main.rs`)
  or a shipped folder (`victoria.exe` beside `Victoria Launcher.exe`).
  The older Tauri launcher under `launcher/src`, `launcher/src-tauri` and `tools/victoria_launcher.py` is
  reference only. Do not edit it for the bench.
- **F4 menu:** `mods\MenyooDX12.dll` and `menyooStuff\` replace Mandy's built-in F4 trainer. The launcher
  default `VICKI_MENU=0` keeps the built-in trainer off. Set `VICKI_MENU=1` to test the built-in one.
- **VISE:** VISE 0.9.5 sits in the bench root beside `victoria.exe` (local, git-ignored copies from the Victoria
  v0.2.0 release `bin/`): `xinput1_4.dll` (entry proxy), `vise_core.dll`, `vise.ini`, `profiles/`, `plugins/`,
  `scripts/lib/`, `vise-bundle.json`, `VISE-README.md`. `victoria.exe` imports `xinput1_4.dll`, so the proxy loads
  from the bench root at start (`./victoria.exe --version` writes `vise.log`). The glass launcher's Mods page has
  the VISE chip and **VISE** tab; its VISE code uses `mods::vise_dir(repo)` = the bench root, not `bin/`.
  Plugins and scripts are added by copying files into `plugins/` and `scripts/` (the online Browse tab stays hidden);
  `scripts/` is shared with the bench's two `.ps1` files and VISE reads only `.luau` files. `ViceHook.dll` 0.28.1
  (from the Larp release `bin\mods\`) is in `mods\`, with its notice in `licenses\ViceHook_NOTICE.txt` (licence
  text at `docs/licenses/ViceHook.txt`); Menyoo DX12 stays the only trainer. **VISE in the native engine:**
  `apps/victoria/src/native.rs` `vise_profile_for_native` (called before the native engine starts and again when it
  says where the program is) writes `profiles/1.0.2.1-native.json` from the cached `victoria-native-game.exe` header
  so VISE matches that program (its `SizeOfImage` is 185,020,416, not the title's
  184,995,840); `plugins/mandy-love.asi` (Protagonist Swap) is patched locally (6-byte NOP at file 0xA61F; backup
  `mandy-love.asi.orig`) to stop requiring the title's exact `SizeOfImage` - see BENCH.md.
- **D3D12 DLLs:** `d3d12\D3D12Core.dll` and `d3d12\d3d12SDKLayers.dll` are local copies from the Victoria
  v0.2.0 release. They must sit beside the root `victoria.exe`. They are git-ignored. Without them the
  prewarm workers log `no D3D12 device` or `no D3D12 enhanced barriers` and make no pipelines.
- **Local game folder:** `%APPDATA%\Victoria\launcher.json` holds the current paths. On this PC the game
  folder is `D:\XBXD\GTA6` (`game_scarlett_master.exe`). Do not hard-code that path in source or tests.
- **Local caches:** `%LOCALAPPDATA%\Victoria\cache\pipelines` and `...\cache\shaders`. Launcher settings are
  in `%APPDATA%\Victoria\launcher.json`. Logs are in `%LOCALAPPDATA%\Victoria\logs\launcher.log` when
  written by the launcher. None of these files belong in the repository.
- **Recent launcher work:** preload progress now labels shader kilobytes and pipeline counts separately.
  The preload output window morphs between the small Home-rail output window and a large centered window.
  The large window has **MINIMIZE** and **EXPAND**, and the progress bar has a live bubble effect. Keep
  these behaviors while editing `pages.rs`, `app.rs` and `rust-glass/src/widgets/progress.rs`.
  Home (rebuilt 2026-12-28, extended 2026-12-29) follows the user's reference layout in `pages.rs` (design
  space 1037x649, scaled by `shell::scale`): the live beach is drawn in `scene.rs` from GPU shapes and the
  shared glow only (palm strokes cached in a `OnceLock`); `shell.rs` draws the icon rail (Home, Launcher
  settings, Game settings, Mods, Tools, Saves, Controls; a lit circle slides between them on a spring and
  fades out on the info tab) and the round glass **info** button at the bottom-left corner (opens About);
  the window controls (minimise, fullscreen, close) slide in at the top-right on hover, the window resizes from its edges and corners, and the rest of the window drags. The six right-hand
  boxes rest hidden past the right edge as small handles and each springs open (`Tuning::new(0.42, 0.56)`)
  only while the pointer is in its own slot; box 4 (DISPLAY MODE, replaced DLC ENTITLEMENTS) and box 5
  (ENGINE) each hold a real rust-glass `Toggle` at the bottom right (`box_toggle_rect`, scale 0.8):
  DISPLAY MODE off = Desktop, on = VR (`vr` saved); ENGINE off = Classic, on = Native (NATIVE asks the
  native-engine question first, or flashes that the native program is not installed). The PROFILE box keeps
  its three-way Series S / Series X / PS5 Pro switcher; Home has no big hero Desktop/VR capsule. The
  STARTUP REPORT LOGS pill sits under the hero at the foot of the left
  column, rests off the left edge as a small handle and springs out on its own `home-logs-open` spring.
  Launcher settings (`Page::Settings`) holds the game folder, folders/advanced, the liquid glass sliders
  and Save; Game settings (`Page::GameSettings`) holds console profile + engine, startup & pipelines and
  Save. The Home top pills and the PROFILE and UPSCALER & FG boxes open Game settings. About
  (`pages::about`, reached from the info button or the **About Victoria** button in the Settings footer)
  reads from the vault notes, the GitHub description and the GTA HUB description, plus build, credits and
  this machine. `native/apps/game/build.rs` stamps `assets/victoria-icon.ico` into `victoria-native.exe`
  through the `icon()` helper in `build_support/identity.rs`.
- **Native engine (since 2.2.2):** `native/` is Mandy's second, experimental engine (`docs/native-engine.md`),
  built by `scripts/build_native.ps1` into `native\victoria-native.exe`, `native\victoria_native.dll`,
  `native\make-pack.exe` and `native\D3D12\D3D12Core.dll` (git-ignored, with `native/target/`). It is off by
  default; PLAY asks for it with `VICKI_NATIVE=1` (the glass launcher's ENGINE row sets it, offered only when
  `native\victoria-native.exe` is there). Do not use it in A/B runs unless the user asks: it is a different
  engine with its own first start (minutes, about 11 GB in `%LOCALAPPDATA%\Victoria\cache\native`).
- **Prewarm state is outside the repo.** A preload can be running when a chat starts. Check with
  `ps -W | grep -i "victoria\|victoria"` before you start a build or launch. Do not kill it or start a
  second game/preload while it runs unless the user asks. Mandy v2.2.0 needs a fresh first-start: it
  translates the shaders again and has a new pipeline list. The old v2.1.4 warm stopped at 71,580 of
  94,947 pipelines and does not count for v2.2.0.

## Speed work (since 2026-12-26)

Goal: a stable 30 fps in play, counted on the game's own frame line (the native rate, before frame
generation): 1920x1080, DLSS Quality, frame generation 3x, ray tracing on, fps limit off.

- **The A/B loop is in `D:\Victoria-perf`, outside the repo** (the user keeps all Victoria work on `D:`).
  `run_test.cmd` (double-click it; `run_test.cmd check` only prints the settings) clears inherited `VICKI_*`,
  sets the launcher base env (`VICKI_GAME_DIR`, `VICKI_DATA_DIR`, `VICKI_CACHE_DIR`, `VICKI_LOG=info`,
  `NO_COLOR=1`, `VICKI_FG_LIMIT_FPS=0`), applies `flags.txt`, runs `victoria.exe first-start`, then
  `victoria.exe run ... --console series-x --first-start-tried -- -skipToIIS`, writes the log named in
  `run_path.txt` (fallback `runs\<run_id>.log`, with `-2`, `-3` when taken), and then writes its report
  from `stage0_report.py`. One run is one game session.
- Set the next run with `python -I D:\Victoria-perf\set_run.py <run_id> [VICKI_NAME=value ...]`; it writes
  `run_id.txt`, `flags.txt` and `run_path.txt`. `runs\control.log` is the flags-off arm (no timing flag);
  `runs\barriers1.log` is `VICKI_DEEP_BARRIERS=1` alone. An arm that must match control sets
  `VICKI_DEEP_BARRIERS=0` and `VICKI_DISPATCH_SCOPES=0`.
- Report tools read logs only, run them with `python -I`: `stage0_report.py [LOG] [steady_s]` (steady
  window: last 180 s of world play, frame lines with 3000 or more draws) and
  `compare_runs.py [--steady SEC] <run> ...` (two runs: one delta; four runs in A B B A order: pair deltas
  and whether both pairs agree in sign). Pass `3600` for the whole run: the default window on control and
  barriers1 holds only the last 36 windows of control and 2 windows of barriers1 (its world frames end
  early). A third number prints the heavy band of the steady window: `stage0_report.py runs\light1.log 3600
  5000` gives the frame lines and card-time rows with 5,000 draws or more.
- **Timer cost:** `VICKI_CARD_TIMES=1` adds about +24 ms/frame of card time (Stage 0 card busy 60.35 ms
  against control 36.63 ms), from about 3,600 marks a frame that are read back. `VICKI_CARD_TIMES=light`
  (added 2026-12-26 in `crates/victoria-gpu/src/cardzones.rs` and `draw.rs` `bind()`) keeps the layer, gap,
  list-start and rest marks and changes only the draws (marked by target set: `draws <size>, <n> targets...`)
  and the compute dispatches (one row `compute all programs (VICKI_CARD_TIMES=light)`): a few hundred
  marks. `VICKI_CARD_TIMES=1` is unchanged; unset means no card timed work. For a light run
  `stage0_report.py` prints a `light split` section (compute, draws by target set, layer, gaps, rest) and a
  `light timer cost` section against `runs\control.log`. **Light1 result (2026-12-26):** the report's timer-check line
  shows a small busy difference (default window: card busy 36.49 ms against control 36.63 ms, -0.15 ms), but two
  rows still hold timer cost: the timer's read-backs show as `between lists: the lists' read-backs of their
  timestamps` 1.03 ms/frame in the default window and 1.07 ms in the heavy band (5,000 or more draws),
  and its compute marks (one per compute block, 103 a frame) about 1.5 ms (rough estimate: Stage 0's
  compute row is 22.1 ms heavier for 1,378 more stretches a frame, about 16 us a stretch). Read the compute
  row as about 1 to 2 ms high and the gaps as including about 1 ms of read-backs. About 60 ms busy still
  means the heavy timer inflates the card time.
- **A/B arms keep timing flags off.** Measure fps with no `VICKI_CARD_TIMES`; use the light timer in its
  own run for the split. This replaces the `docs/design.md` rule that puts `VICKI_CARD_TIMES=1` in both
  arms: the timer inflates the arms by about 24 ms.
- **Results so far (logs in `D:\Victoria-perf\runs\`), whole run (`steady_s` 3600):** control (flags off)
  26.26 fps, 38.19 ms/frame, busy 36.14 ms, idle 2.05 ms, 5,157 draws (104 windows); default 180 s window:
  26.28 fps, 38.17 ms/frame, busy 36.63 ms, idle 1.54 ms, 5,539 draws (36 windows). `barriers1`
  (`VICKI_DEEP_BARRIERS=1` alone) 26.73 fps, 37.60 ms/frame, busy 35.31 ms, idle 2.30 ms, 5,378 draws
  (205 windows), 12 of its 205 world frame lines at 30 fps or more (best 31.9 fps); against control:
  +0.47 fps (median +0.15), -0.59 ms/frame, +221 draws, busy -0.83 ms; the routes differ (draws), so read
  the rates with care. 3 pipeline misses (2 title pipelines new to the early list, 1 on it). The barrier
  counter at the end reads `calls=33554432 joined=19009 left_out=0 narrowed=0` (the call count is a power
  of two, so that figure is not a clean measure of what the switch did). `light1` (`VICKI_CARD_TIMES=light`
  with both defaults `0`: a timer run, not a speed test) whole run: 24.59 fps, 41.08 ms/frame, busy
  38.27 ms, idle 3.63 ms, 4,854 draws (137 windows); default 180 s window: 25.88 fps, 38.71 ms/frame, busy
  36.49 ms, idle 2.22 ms, 4,001 draws (30 frame lines); heavy windows (54): 22.84 fps (20.1-27.4),
  44.0 ms/frame, 5,935 draws, busy 93% (86-97%). Control's heavy windows (55): 25.86 fps (22.8-29.5),
  5,982 draws, busy 95% (89-97%); barriers1's (124): 25.94 fps (22.6-29.6), 6,303 draws, busy 95% (86-98%).
  `gpu1` (`VICKI_TWIN_READ_HOLD=1`, `VICKI_RT_PREFER_STATIC_TRACE=1`, `VICKI_COPY_BATCH_BARRIERS=1`,
  defaults left on, no timing flag) whole run: 26.67 fps, 37.75 ms/frame, busy 34.28 ms, idle 3.47 ms,
  6,684 draws (196 windows); against control +0.41 fps (median +0.25), -0.44 ms/frame, busy -1.86 ms,
  idle +1.42 ms, draws +1,526; against barriers1 -0.06 fps (median +0.10), +0.14 ms/frame, busy -1.03 ms,
  idle +1.17 ms, draws +1,305. Its route was heavier (draws), so read `gpu1` by draw band (next bullet).
- **gpu1 by draw band (`compare_runs.py --steady 3600 --bands gpu1 barriers1 control` prints the table):**
  five bands, 3000-5000 to 8000 or more draws. At equal draws the card busy fell 1.8-4.7 ms against
  barriers1 (1.8-2.6 ms up to 7000 draws, 3.8 at 7000-8000, 4.7 at 8000 or more) while idle rose 0.5-2.1
  ms (1.2-2.1 from 5000 draws on); fps rose +1.8 (3000-5000), +0.7 (5000-6000), +0.1 (6000-7000), +1.2
  (7000-8000), +1.7 (8000 or more). Driving (7000 or more draws): `gpu1` 93 windows, 38.75 ms/frame,
  25.92 fps (min 21.8), busy 35.20 ms, idle 3.55 ms, 7,882 draws, GPU wait 0.08 ms; `barriers1` 19
  windows, 41.11 ms, 24.39 fps, busy 39.50, idle 1.61; `control` 7 windows, 40.76 ms, 24.60 fps, busy
  39.17, idle 1.59. Verdict: the flags cut card busy but lost about half of it to idle, so the whole-run
  fps stayed level with barriers1 (its route had more draws). The 10 gpu1 driving windows under 24 fps
  have idle 2.6-13.1 ms (7 at 5.7 or more) and preparing 7.0-11.2 ms, against barriers1's 10 slow
  windows at idle 1.3-4.3 ms: gpu1's slow windows wait on the CPU, barriers1's on the card. 30 fps is
  33.33 ms; the driving average is 5.4 ms above it (busy 1.9 ms above, idle 3.55 ms). The rows left for a
  big cut are the title's compute (19.2 ms a frame in light1's heavy band) and draws (11.4 ms, timer marks
  included), which need shader-level work (`shaders/replace`, top compute programs `Gather_Classified_6`,
  `_22`, `_23` at 1.97, 1.60, 1.16 ms in Stage 0's window), and the CPU-side preparing that makes the card
  idle (then off by default; `VICKI_COPY_EARLY` and `VICKI_BUSWRITE_WAIT_AT_SEND` are on by default since
  2026-12-26, `VICKI_DEFERRED_RECORD` is still off).
- **What the gpu1 flags did:** `VICKI_TWIN_READ_HOLD` left out no twin copy: the `barriers::twins` lines
  (53, one per 600 frames) average 11.84 twin copies asked a frame, 0.00 left out by
  `VICKI_TWIN_VERSIONING`, 0.00 more by `VICKI_TWIN_READ_HOLD`, 11.84 copied, 3.91 of them a plane's twin.
  `VICKI_RT_PREFER_STATIC_TRACE` and `VICKI_COPY_BATCH_BARRIERS` have no counter of their own. `gpu1` ran
  on the current exe, where `VICKI_DISPATCH_SCOPES` is on by default (`on=true source="default"`); the
  `control` and `barriers1` logs are older runs with it off (`on=false`), so `gpu1` against `barriers1` is
  `VICKI_DISPATCH_SCOPES` plus the two live flags (`VICKI_TWIN_READ_HOLD` did nothing), and no log
  separates them. `gpu1`'s last title-barrier line reads `calls=16777216 joined=483876 left_out=0
  narrowed=0`; `barriers1`'s last reads `calls=33554432 joined=19009 left_out=0 narrowed=0` (more calls
  joined; the cause, a flag or the route, is not known).
- **`shaders1` (the fog-march port, 2026-12-26 13:25, same exe source as `gpu1`, flags
  `VICKI_RT_PREFER_STATIC_TRACE=1`, `VICKI_COPY_BATCH_BARRIERS=1`; no `VICKI_TWIN_READ_HOLD`):** the port
  loads and is used: `usable=139 ... refused=0`, 97 `shader replaced` lines against 68 in `gpu1`, the four
  big classes (`df3aef23` _6, `a76402b7` _23, `481d8caa` _22, `90f66a7c` _7) among them. Whole run: 26.31
  fps, 38.42 ms/frame, busy 33.97 ms, idle 4.45 ms, 5,355 draws (135 windows). Against `gpu1` by draw
  band (`compare_runs.py --steady 3600 --bands shaders1 gpu1`): busy +2.22 (3000-5000), +0.23
  (5000-6000), -0.11 (6000-7000), +0.55 (7000-8000), +3.23 (8000 or more, 6 windows); the median of the
  windows' busy is level in the first three bands (shaders1 against gpu1: 31.24 against 31.21, 33.85
  against 33.76, 34.87 against 34.97 ms); idle +0.93 to +1.23 ms in every band (median +0.3 to +1.6);
  fps -2.3, -1.0, -0.7, -1.2, -2.5. Driving (7000 or more draws): 16 windows, 41.42 ms/frame, 24.24 fps (min 21.1), busy
  36.76 ms, idle 4.67 ms, preparing 8.03 ms against `gpu1`'s 93 windows, 38.75 ms, 25.92 fps, busy
  35.20 ms, idle 3.55 ms, preparing 6.79 ms. Verdict: the fog-march shaders cut no card time on this
  card; the card busy is level with `gpu1` in the first three bands (higher in the two heaviest bands,
  few windows) and the lower fps came with +1 ms idle (CPU-side gap; the
  shaders cannot add it, and the runs differ in route: 16 against 93 driving windows). 30 fps is still
  5.4 ms off `gpu1`'s driving 38.75 ms. Next: `gpu2`.
- **`gpu2` (`VICKI_RT_PREFER_STATIC_TRACE=1`, `VICKI_COPY_BATCH_BARRIERS=1`, `VICKI_RT_FAST_BUILD_TLAS=1`,
  `VICKI_DEEP_BARRIERS=2`, 2026-12-26 14:08, same exe as `shaders1`, no `VICKI_TWIN_READ_HOLD`):** the port loads
  (`usable=139 ... refused=0`, 97 `shader replaced` lines). Whole run: 25.64 fps, 39.33 ms/frame, busy 35.53 ms,
  idle 3.80 ms, 6,505 draws (91 windows). Against `shaders1`: fps -0.68 (median -0.30), ms/frame +0.91, busy
  +1.56, idle -0.65. Against `gpu1`: fps -1.03, ms/frame +1.58, busy +1.25, idle +0.33. By draw band
  (`compare_runs.py --steady 3600 --bands gpu2 shaders1 gpu1`; median of windows' busy ms, gpu2 / shaders1 /
  gpu1, windows): 3000-5000 32.58 / 31.24 / 31.21 (17/60/25); 5000-6000 33.45 / 33.85 / 33.76 (16/30/37);
  6000-7000 34.94 / 34.87 / 34.97 (21/29/41); 7000-8000 36.74 / 36.32 / 34.54 (18/10/58); 8000 or more 41.41 /
  38.93 / 35.62 (19/6/35; gpu2's mean draws there 8,404 against gpu1's 8,782). Median idle 2.97-4.77 ms (gpu1
  2.76-3.21, shaders1 3.39-4.35): back at gpu1's level. Driving (7000 or more draws): 37 windows, 42.54
  ms/frame, 23.59 fps (min 20.7), busy 38.76 ms, idle 3.77 ms, preparing 7.80 ms, 7,992 draws; 22 windows under
  24 fps, idle 1.7-8.2 ms (2 at 5.7 or more). Verdict: no gain. Busy is level with gpu1 in 5000-7000 and higher
  elsewhere, 2.2 and 5.8 ms by median in the two heaviest bands; `VICKI_RT_FAST_BUILD_TLAS` trades trace speed
  for build speed (`PREFER_FAST_BUILD` in place of a fast trace; a ray may take longer to find what it meets),
  the likely cause. `VICKI_DEEP_BARRIERS=2` left out 19,440 barriers of 8,388,608 calls (0.23%; `joined=257363`;
  `gpu1` `left_out=0` of 16,777,216) and shows no gain. Next: drop `VICKI_RT_FAST_BUILD_TLAS`, use the new base.
- **Stage 0 (`stage0_run.log`, `VICKI_CARD_TIMES=1`, default 180 s window, 36 windows):** compute programs
  39.13 ms (1,481 stretches/frame) and draws 10.51 ms (1,695), layer's own work 3.73 ms (32), between
  lists 7.92 ms (212, of which the timer's read-back 1.19 ms, so about 6.7 ms is real gaps), rest 0.24 ms;
  together 61.53 ms. The top compute programs by average: `compute df3aef23e6df0b24` 1.97 ms (in 35 of 36
  windows), `compute 481d8caa494c661c` 1.60 ms (35), `compute a76402b7158613cf` 1.16 ms (26),
  `compute 8bbcbda6008eaa37` 0.66 ms (35).
- **Light1 split (`VICKI_CARD_TIMES=light`; `stage0_report.py runs\light1.log` for the default 180 s
  window, `stage0_report.py runs\light1.log 3600 5000` for the heavy band, 5,000 or more draws; ms/frame):**
  default window (36 report windows): compute 17.03, draws 9.34 in 40 target sets (1280x720 with 6 targets
  and depth 3.34; 1024x1024 depth only 1.13), layer 3.62 (DLSS upscaling 1.40, depth textures and their
  twins 0.77, ray-tracing structure builds 0.59, copies back behind the lists 0.24, the present's copy
  0.22, NIS 0.15), gaps 7.53 (sent and not begun 4.60, of it after the layer's present's copy 3.61 at 1.0 a
  frame; a submission not yet sent 1.90; lists of one submission 1.04), rest 0.24. Heavy band (54 frame
  lines, 43.97 ms/frame, 22.84 fps, card busy 41.08 ms a frame, idle 2.89 ms, 5,935 draws): compute
  19.23, draws 11.38 (1280x720 with 6 targets and depth 4.35), layer 4.41 (DLSS 1.40, ray-tracing builds
  0.94, twins 0.72, uploads into texture objects 0.45), gaps 8.58 (after the present's copy 3.67, after
  the title's-waits list 0.94, behind a wait for the copy queue 0.80, not yet sent 2.26, lists of one
  submission 1.07), rest 0.23. In driving (the 14:17:24 window: 6,417
  draws, 48.2 ms) 512x512 depth-only draws add 2.13 ms and the gap after the title's-waits list is
  2.13 ms. Card busy averages 93.1% (light1), 93.9% (barriers1) and 94.7% (control) over whole runs;
  single windows go down to 78%. The title's compute and draws take 26.4 ms of the 38.7 ms default frame
  and 30.6 ms of the 44.0 ms heavy frame (timer marks included), the layer's own work 3.6-4.4 ms; the
  rows flags could cut (twins 0.72-0.77, ray-tracing builds 0.59-0.94, copies back 0.23-0.24, the
  copy-queue wait 0.80-0.84) add up to about 2.4-2.7 ms, an upper bound. Fps needs less GPU work per
  frame, not less CPU time.
- **`base221` (the Mandy 2.2.1 build run, 2026-12-27 01:54-02:20 UTC; 17:54-18:20 local 2026-12-26; flags
  `VICKI_RT_PREFER_STATIC_TRACE=1`, `VICKI_COPY_BATCH_BARRIERS=1`; log `D:\Victoria-perf\runs\base221.log`):** the
  log names the exe `46388736` B, sha256 `11013facea698930...` (the 2.2.1 build; the root exe is now the 2.2.2 build
  `1fa2f07f...`). `usable=144 ... refused=0`, 245 `shader replaced` lines, 1 pipeline miss (title pipeline new to
  the early list), exit 0. Default 180 s window (36 windows): 25.33 fps (23.1-27.7), 39.60 ms/frame, 7,117 draws
  (5,154-8,595), busy 88.86% (79-94), 14 frame times over 100 ms in 4,661 frames. Whole run (`steady_s` 3600, 87
  windows): 25.30 fps (median 25.00), 39.94 ms/frame, preparing 3.33 ms, busy 33.64 ms (84.3%), idle 6.31 ms, 6,571
  draws. Against `gpu2`: fps +0.33 (median +0.80), busy +1.89 ms, idle -2.51 ms, preparing +3.29 ms, draws -66;
  base, shader set (144 usable against 139) and route differ, so no verdict. Driving (7,000+ draws): 33 windows,
  41.29 ms/frame, 24.31 fps, busy 35.77 ms, idle 5.53 ms, 7,658 draws, preparing 3.32 ms, GPU wait 0.15 ms.
  Recorded in `BENCH.md` under "Classic run `base221`".
- **New defaults since 2026-12-26:** `VICKI_DEEP_BARRIERS` (level 1 by default, `2` for the wider cut) and
  `VICKI_DISPATCH_SCOPES` (on by default) in `crates/victoria-gpu/src/perf_flags.rs`; `0`, `off`, `false`
  or `no` turns them off; rows in `docs/environment-variables.md`. The user reported both as a success on
  fps; there is no `scopes1` log in `D:\Victoria-perf\runs\` yet, so the dispatch-scopes gain rests on
  the user's word, not on a log here. Tests: `cargo test --release -p victoria-gpu --lib perf_flags::` and
  `... cardzones::` (device tests cannot run here: the test host has no D3D12 device). Added 2026-12-26 with
  the 2.2.1 base: `VICKI_COPY_EARLY` and `VICKI_BUSWRITE_WAIT_AT_SEND` are on by default too (`0`, `off`,
  `false`, `no` turns them off). `VICKI_BUSWRITE_WAIT_AT_SEND` changes nothing while `VICKI_BUSWRITE_GPU_WAIT`
  (default on) has a fence (`buswrite.rs` `waits_at_send`). `VICKI_DEFERRED_RECORD` stays off: it turns
  Mandy 2.2.1's own CPU fix off (`list/notes.rs`: "not with ... DEFERRED_RECORD"), `VICKI_LISTS_NOTED`
  (lighting lists noted on a layer thread; on by default where `list/notes/rule.rs` finds 12 logical
  processors and 6 fast cores, which the 5800XT has, and phases are hooked; measured 3.74 ms/frame less on
  the reference laptop). It is the next A/B arm after the base 2.2.1 run.
- **Rules the user set for this work:** decide the test first and build once, not twice; wait for the
  auditor before building; prove causes from old logs unless one run can show it; keep the bench
  uncommitted. Keep scratch files in `D:\Victoria-perf`, remove them when done.
- **State after the fog-march port and its A/B (2026-12-26 13:25):** root `victoria.exe` and `shader-replace/` hold the
  new build (root equals target; 139 `.dxil` in `shader-replace/`, 266 dxil lines in `made-files`, 101 in
  `heap-2097152/`; a dxil for all 32 Gather_Classified classes; new dxils 45,640 B `df3aef23`, 51,408 B
  `a76402b7`, 45,240 B `481d8caa`, 51,076 B `90f66a7c`). 147 new files in `shaders/replace/` (137 from
  Mandy 2.2.1: header, burst, 27 wrappers x 5 files; 10 from tequila: `_22` and `_7` x 5);
  `docs/credits.md` names recompdev/tequila.   Built once: `cargo build --release -p victoria`, exit 0 in
  4m 04s. `shaders1` ran on it (2026-12-26 13:25): `usable=139 ... refused=0`, 97 `shader replaced` lines
  (68 in `gpu1` and `control`), `df3aef23`, `a76402b7`, `481d8caa`, `90f66a7c` among them; result in the
  `shaders1` bullet above (no GPU gain). `run_id.txt` is `gpu2`; `flags.txt` is
  `VICKI_RT_PREFER_STATIC_TRACE=1`, `VICKI_COPY_BATCH_BARRIERS=1`, `VICKI_RT_FAST_BUILD_TLAS=1`,
  `VICKI_DEEP_BARRIERS=2` (the next A/B against `shaders1`, same shaders, and the older-shader baseline
  `gpu1`; `VICKI_TWIN_READ_HOLD` is dropped, it left out no copy). The wrappers, `_22` and `_7` do not include view_heap_layout.hlsli: no heap-2097152 variant for
  them, so `missing_wide_variants` goes 9 -> 38 and the run stays on the 1,000,000-view heap as before.
  Checked before the run: build; every ported file's git blob equals its upstream blob; `made-files` 524
  entries all on disk; data check rc 0.
- **State after `gpu2` and the Mandy 2.2.1 base merge (2026-12-26 15:00 UTC):** the working tree carries Mandy
  v2.2.1 over the renamed fork, uncommitted (`mandy_cherry.py apply v2.2.1`: 539 files written = 127 new + 256
  clean + 156 merge; 8 upstream removals left in place; 17 conflicts resolved by hand: `Cargo.lock` workspace
  versions 2.2.0 -> 2.2.1, `crates/victoria-gpu/src/overlay.rs` (fork's threaded tracked painter kept, now
  drawing through 2.2.1's `Drawing::of` and logging through `painting::told`, its test updated),
  `crates/victoria-gpu/src/pipeline/known.rs` (fork's `driver_mark`, `recipes_beside_exe` and `prewarm_state`
  plus Mandy's `runtime_into`), `README.md` (fork version lines say 2.2.1), `docs/faq.md`,
  `docs/environment-variables.md` (Mandy's new rows; fork's defaults/text for `VICKI_DEEP_BARRIERS`,
  `VICKI_DISPATCH_SCOPES`, `VICKI_DLSS_PATH`). Legacy Tauri launcher (`launcher/src`, `launcher/src-tauri`,
  `launcher/scripts`, `launcher/package.json`, `launcher/README.md`; 157 files) came raw from v2.2.1 because
  the fork keeps Mandy's names there; its `PlayPage.test.ts` gradient checks stay, `tokens.css` kept the fork's
  gradients. 2.2.1 brings the translator changes, 79 `shaders/replace` changes (23 new + 56 changed; 159 `.hlsl`
  and 14 `.hlsli` sources), RR raw shaders, the lighting lists on a layer thread (`VICKI_LISTS_NOTED`, on by
  default for this CPU and NVIDIA card, needs the added recording threads), `VICKI_WHOLE_DISPATCHES`,
  `VICKI_DISPATCH_WATCH`, `VICKI_TEXHEAP_SORTED`, the Direct3D 12 runtime in the pipeline key, and more.
  CPU switches on by default in this build: `VICKI_COPY_EARLY` and `VICKI_BUSWRITE_WAIT_AT_SEND`; the second
  does nothing while `VICKI_BUSWRITE_GPU_WAIT` (default on) has a fence. `VICKI_DEFERRED_RECORD` stays off
  (it turns `VICKI_LISTS_NOTED` off). Built once: `cargo build --release -p victoria`, exit 0 in 3m 56s; root
  `victoria.exe` equals target (46,388,736 B, sha256 `11013facea698930...`, `--version` -> `victoria 2.2.1`);
  root `shader-replace/` equals target (356 `.dxil`, 629 entries in `made-files`, `diff -rq` clean). Checks:
  `cargo check --release -p victoria` rc 0; `cargo test --release -p victoria-gpu --lib perf_flags::` 27
  passed; tracked painter test passes; the full `victoria-gpu` lib tests: 2,705 passed, 132 ignored, 2 failed
  and both are upstream/environment here (`overlay::facts::tests::the_processors_use_comes_from_the_second_sample_on`,
  timing; `rr::gbuffer::tests::on_the_software_adapter_a_copy_keeps_the_texels_of_a_target_let_go`, WARP
  device error, the test is in v2.2.0 too); data check rc 0. Next run set: `base221`, flags
  `VICKI_RT_PREFER_STATIC_TRACE=1`, `VICKI_COPY_BATCH_BARRIERS=1` (no `VICKI_RT_FAST_BUILD_TLAS`;
  `VICKI_DEEP_BARRIERS` default 1). Not run: the new exe; the first start after the update re-translates the
  changed shaders and may take minutes; the game and F1 menu were not started.
- **State after the Mandy 2.2.2 base merge and the native engine (2026-12-27):** the working tree carries Mandy
  v2.2.2 over the renamed fork, uncommitted (`mandy_cherry.py apply v2.2.2 --base v2.2.1`: 1,582 files written,
  including all of `native/` (1,127 files), `scripts/build_native.ps1`, `scripts/saves_between_engines.py` and
  `docs/native-engine.md`; 8 upstream removals left in place; 59 conflicts resolved by hand: `apps/victoria/build.rs`
  (2.2.2 + fork `stamp_icon`), `apps/victoria/src/mods.rs` (2.2.2 + fork doc text; the fork's checkout-root mod
  folder logic moved into `mod_files.rs` with its test), `crates/victoria-gpu/src/rt.rs` (2.2.2),
  `crates/victoria-gpu/src/overlay/pill.rs` (fork's file kept: 2.2.2's XeSS changes were in an `upscaler()` the
  fork's file does not have), README (2.2.2 + Victoria names, version lines 2.2.2), `docs/faq.md`,
  `docs/troubleshooting-and-crashes.md`, `docs/releases.md`, `docs/environment-variables.md` (fork rows kept,
  `\Victoria\` paths), 11 `locales/*.json` (2.2.2 values; the fork's 7-13 branding keys per locale kept or fixed
  by the same rule: `Mandy`/`victoria` -> `Victoria`), `Cargo.lock` (19 workspace versions 2.2.1 -> 2.2.2), and
  37 legacy Tauri launcher files raw from 2.2.2 (reference only). 2.2.2 brings XeSS (`xess.rs`), `VICKI_RT`
  (`rtmode.rs`), mesh replacement shaders (`shaders/replace/meshes/`), `no_rays.hlsli`, `VICKI_STEADY_AMBIENT` off
  by default, `VICKI_EXACT_REPLACEMENTS`, `VICKI_NVIDIA_SHADOW_REPLACE`, `VICKI_SHADER_REPLACE_FALLBACK`, the
  `mod_files.rs` split, `apps/victoria/src/native.rs` and the native engine. **Native engine:** separate workspace
  `native/` built with `scripts/build_native.ps1 -Out <bench>\native -Core <bench>\d3d12\D3D12Core.dll -TargetDir
  <bench>\native\target` (7m 58s, rc 0; rebuilt in 4m 31s after the `mod_files.rs` case fix): `victoria-native.exe`
  699,392 B (sha256 `f04c4212...`), `victoria_native.dll` 22,675,968 B (`f5909f02...`), `make-pack.exe`
  12,752,896 B (`ba1c8e74...`), `D3D12\D3D12Core.dll` 4,874,024 B (`70a6d47d...`); `.gitignore` ignores those four and `/native/target/`. Off by
  default; `VICKI_NATIVE=1` on `victoria.exe run ... --execute` runs it before Classic's first start and falls
  back with one line when something is missing; it needs game 1.0.2.1, shader model 6.6, binding tier 3, tiled
  resources tier 2, mesh shaders and enhanced barriers, and about 11 GB free the first time; its cache is
  `%LOCALAPPDATA%\Victoria\cache\native`, its log `...\cache\native\logs\native.log`, and before its first start
  it copies the saves to `<data>\7952987A\saves-before-native`. `native/crates/victoria-native-usual/build.rs`
  copies 27 fork files from `apps/victoria/src`, `crates/victoria-gpu/src/photo` and `crates/victoria-hle`.
  **Glass launcher engine picker:** `engine` in `launcher.json` (`"classic"` default or `"native"`); the ENGINE row
  on PLAY and in Settings > Game & console shows when `native\victoria-native.exe` is there (or Advanced
  `VICKI_NATIVE_FOLDER`), and stays while Native is chosen with its program gone so Usual can be picked again;
  picking Native the first time opens a box (first start costs and needs, saves copy folder, missing files);
  native PLAY sets `VICKI_NATIVE=1` and `VICKI_LAUNCHER=1` (Advanced wins), skips Classic preload, reads
  `native engine  asked for`, `native: the game's shaders are made ready...` (opens the preload window titled
  NATIVE ENGINE: PREPARING SHADERS AND PIPELINES), `@progress shaders|pipelines` (moves it; native shader counts
  are programs, not KB), `native: the game begins`, `native: the game ended with exit code: ...` and
  `native engine  not used: ...`; the game watcher counts `victoria.exe`, `victoria-native.exe` and
  `victoria-native-game.exe` for Running/STOP. **Build and checks:** Classic `cargo build --release -p victoria`
  exit 0 (2m 25s; 3m 04s after the audit fixes; rebuilt 2026-12-27 with the VISE profile writer in 2m 36s, then after
  the audit fixes in 3m 39s); root `victoria.exe` equals target (48,563,712 B, sha256 `1fa2f07f21f67c7e...`; the
  native runs used 48,558,080 B, `c2b44196a4ae0783...`); root `shader-replace/` equals `target/shader-replace/`
  (`diff -rq` clean, 429 entries, 909 in `made-files`). Glass launcher: `cargo test --locked` 74 passed; `cargo build
  --locked --release` exit 0 (4m 36s; 2m 53s after the audit fixes); root `Victoria Launcher.exe` equals
  `launcher/victoria-glass/target/release/victoria-glass.exe` (14,321,664 B, sha256 `e94cb6d3d007529c...`). Tests:
  `cargo test --release -p victoria-gpu --lib -- perf_flags:: overlay::` 98 passed, 1 failed (the known timing
  test `overlay::facts::tests::the_processors_use_comes_from_the_second_sample_on`, 2 ignored); `cargo test
  --release -p victoria --bin victoria -- mods:: mod_files:: native::` 26 passed, and `mod_files::` again after
  the case fix: 1 passed. Data check rc 0. Audit fixes after the first build: ENGINE row stays while Native is
  chosen without its program; native shader progress counted as programs; About and README versions 2.2.2;
  `%LOCALAPPDATA%\Victoria\mods` in `mod_files.rs`; `docs/native-engine.md` launcher lines match the glass
  launcher; unused `game::sys::is_running`/`pids` removed. **On the VISE build before these audit fixes**
  (48,558,080 B, sha256 `c2b44196a4ae0783...`), the user ran the native engine twice directly (05:44-05:50 and 06:01
  UTC on 2026-12-27; `BENCH.md`, logs `native_mvfg.log`, `native_swap.log`; about 1.5 fps in the world; the VISE
  native profile and Protagonist Swap hooks are in `vise.log` and `plugins/protagonist-swap.log`). The glass launcher
  UI was not viewed and the F1 menu was not opened. **Not run yet:** the final build (48,563,712 B, `1fa2f07f...`) or
  any Mandy 2.2.2 Classic build in the game. Next run set: `base222`, flags `VICKI_RT_PREFER_STATIC_TRACE=1`,
  `VICKI_COPY_BATCH_BARRIERS=1` (Classic engine; the first run of the 2.2.2 build).
- **Release v2.2.5 rebuilt and published (2027-01-02 UTC):** source pushed on `victoria-base` from a temporary index (bench index/worktree untouched): GitHub `2c83089e6528f1468af9eadcc4fdd234f3e5f0c2`, GTA HUB `08dfea74dfc99347da06072e3c335edbc7e073e2`, both tree `c63b935492dd12775df6323e0eeea2620f4e2948` (97 files changed since `9548e8ae`, no deletions; tags `v2.2.5` unchanged). Release package `tools/release/package.py` now allowlists `mods/G29Menu.asi` and `G29-Vice/` (runtime DLLs, README/NOTICE/VICTORIA, `src-victoria/` without `build/`), pins 148 files, excludes `menyooStuff/MenuFavourites.tsv` and optional `_nvngx.dll`/`anr/`; `.gitignore` adds `/G29-Vice/`, `/mods/G29Menu.asi`, `/menyooStuff/MenuFavourites.tsv`. Docs fixed for release: README/docs F11 key, ANR external download, G29/VR/package contents, package README/AGENTS/THIRD-PARTY-NOTICES, G29-Vice/VICTORIA.md wording. Built `--commit 2c83089e...` into `D:\Victoria-Release\v2.2.5` (old package in `D:\Victoria-perf\backups\release-v2.2.5-pre-anr`): 1,175 files, folder 797,571,450 B; zip 441,465,421 B sha256 `c4b07740e48f31b582c7d013bbe4156eb5929bd224a9cfc60843b2415acae131`; outer `SHA256SUMS.txt` 92 B sha256 `b6514bc87e029a09e5891a701543ff92043e2776e853bef9087e6a007dcba549`. `--write-pins`, `--check`, `--build`, `--verify` (folder, zip, fresh extraction) and `sha256sum -c` passed. GitHub release v2.2.5 title/notes replaced; zip and `SHA256SUMS.txt` re-uploaded (API digests `c4b07740...` and `b6514bc8...`). GTA HUB release id 29869 title/notes PATCHed and new `SHA256SUMS.txt` uploaded (asset id 30504, public download verified); **old zip asset id 30000 (438,475,099 B, old zip) was left untouched: replace it with the new zip by hand** (the agent uploaded no zip to GTA HUB). Not checked live: ANR GPU path, F1 ANR row, G29 panel/FFB/reverse gear, VR arms/props and launcher window; package build and checks only. Details: `BENCH.md`, [[Bench Log]], [[Bench State]].
- **ANR 0.2.1 + G29 force feedback renewal (2027-01-01 UTC):** Apex Neural Rendering v0.2.1 is a new F1 `Upscaler` choice `anr` (= 5) in both engines: Classic `crates/victoria-gpu/src/anr.rs` + `dlss::ANR` + `dlss::prepare` loads ANR's standalone `_nvngx.dll` (from `VICKI_ANR_PATH`, `anr-0.2.1`/`anr` beside `victoria.exe`, or its own folder) and runs the existing NGX init/probe on it, so SR/RR/FG run through ANR; missing/failed falls back to NVIDIA's core and F1 says why; ANR chosen in play waits for the next start (`without_anr`); `upscaler_is_ngx()` covers RR guides/status, sharpening, `by_dlss` dispatch and `dlss_on`; Frame Warp off under ANR. Native `render/anr.rs` + `Who::Anr` (5) + `prepare_at` tries ANR first then the driver; RR/filters/`is_dlss` include ANR; F1 upscaler row joins XeSS and ANR status; `native.rs` maps `VICKI_ANR_PATH` -> `VICKI_NATIVE_ANR_PATH`. F1 choices/about in `crates/victoria-game/src/settings.rs` and `native/crates/victoria-native-game/src/settings.rs`, `parse` 4/5 and `display_choice` `ANR` in `victoria-hle/src/settings.rs`, launcher glass choices `xess`/`anr`. Installed `D:/Victoria-Bench/_nvngx.dll` + `anr/` (sha256 `415283cc...`), `anr.ini` `overlay = 0`, `record = 0`; `.gitignore` `/_nvngx.dll`, `/anr/`. G29 `src/menu/ffb.rs`: `DIEP_NORESTART` after `DIEP_START` let 1 s effects expire (the random snap); every send is now `DIEP_TYPESPECIFICPARAMS | DIEP_DURATION | DIEP_START`, failed sends clear `*_on`/`*_sent`, spring `0.24+0.56*sf+0.14*load` cap 0.90, damper `0.16+0.40*sf` cap 0.60; `mods/G29Menu.asi` 60,416 B `413dd5e1...`, backup `G29Menu.asi.pre-ffb-fix`. **Checks:** Classic check exit 0; `anr::` 1, `dlss::answering` 5, `victoria-hle upscaler` 4 passed; Native check exit 0; `render::anr::` 1, `render::upscaler::` 4 passed; G29 build+model tests exit 0; data check exit 0. **Builds:** Classic release exit 0 (4m 02s, `build_classic_anr.log`), root `victoria.exe` 51,253,248 B `cf8dafce1adc67d2...`, `--version` `victoria 2.2.5`; Native exit 0 (`build_native_anr.log`): `victoria-native.exe` 904,192 B `d39a5c9f05f9308e...`, `victoria_native.dll` 29,175,808 B `b7d55196f1b488ca...`, `make-pack.exe`/`D3D12Core.dll` unchanged. Launcher glass release exit 0 (2m 09s, `build_launcher_anr.log`): `Victoria Launcher.exe` 14,460,416 B `039ca71a...`. Docs: env vars (`VICKI_UPSCALER`, new `VICKI_ANR_PATH`), `native/docs/PC_RENDER.md`, credits, G29 `VICTORIA.md`, `BENCH.md`, vault. Not run: no game start, no ANR GPU-path test, no F1 view, no wheel drive test.
- **VR stage 4: controller arms and held props, level first-person camera, global camFrame sync (2027-01-01 UTC):** addresses the VR head-alignment, controller-hand, held-item and high-hair faults. Both `vr_cam.rs` (Classic `apps/victoria`, Native `engine/vr_cam.rs`) replace the additive head rotation with larp-vr's level first-person anchor (`level_basis`, `FP_ANCHOR`, `update_fp_anchor`; zoomed optics under 30 degrees keep the title lens/pitch; vehicles and cinematic cameras still turn in place), shift the camera position along level axes on foot, sync the 6DoF delta into the title's global `camFrame` position (`base + 0x0A02_CF40 + 0x30`, previous delta undone first: hair/cloth/groom position fix), call `victoria_vr::arms::camera(*f, total_delta)`, and install the arm IK hooks (two palette builders `0x4E33_2B0`/`0x534D_620`, `prop_matrix` `0x4FAA_1D0`, direct `prop_lookup` `0x50ED_6C0`; Classic fields `arm_palettes`, `prop_matrix`, `prop_lookup` in `victoria-game` `Hooks`). `crates/victoria-vr/src/openxr.rs` adds the `victoria_gamepad` action set, bindings (Touch, Index, WMR, Vive, simple), controller polling and hand poses; `src/lib.rs` adds `GripSample`, `controller_state()`, `grip_samples()` and `update_grips` in the worker. New `crates/victoria-vr/src/arms/` holds larp-vr's ported `arm_ik.rs`, `gunplay.rs`, `body.rs`, `weapon_poses.txt` with `vr.rs` shim (defaults from larp-vr; `VICKI_VR_BODY_SIZE`, `VICKI_VR_WATCH`); fire/draw/reload hooks and weapon calibration saving are not installed. Cargo: `windows-sys` `Win32_System_Diagnostics_Debug`, `Win32_System_Memory`. Checks: `cargo test --offline -p victoria-vr` 34 passed; Classic `vr_cam::` 7 passed; Native `vr_cam::` 7 passed; `cargo check --offline -p victoria` and from `native/` `-p victoria-native-pc` exit 0; data check exit 0. Builds: Classic release `cargo build --release --offline -p victoria` exit 0 (`build_classic_vr5b.log`), root `victoria.exe` 51,172,352 B sha256 `1d8dde101445ff27...`, `--version` = `victoria 2.2.5`; Native `scripts/build_native.ps1` exit 0 (`build_native_vr5b.log`): `victoria-native.exe` 903,680 B `ffaad9c2f3d66b0e...`, `victoria_native.dll` 29,154,304 B `1a16092b39cfcab3...`; `make-pack.exe`/`D3D12Core.dll` unchanged. Docs: credits (larp-vr extended, Kestrel Next and VI-vr-port added), `VICKI_VR` row plus two new env rows, `docs/controls-and-input.md` section 6, `native/docs/PC_RENDER.md`, `BENCH.md`, vault. Not run: no game start, no headset/OpenXR runtime or controller test; camera alignment, hair and arm/prop tracking not seen live.
- **VR stage 3: 6DoF, frame-bound warp and smoothness (2027-01-01 UTC):** `crates/victoria-vr/src/lib.rs` + `openxr.rs` + `Cargo.toml` now follow larp-vr's Depth 3D display approach: `begin_frame_stereo` snapshots `CAMERA_POSE` (`head_q`, `residual = conj(cam_q) * head_q`); the worker warps once per game frame with residual head roll only (no live camera residual per headset refresh), submits the frame's head pose (`reference * cur.head_q`) as the OpenXR projection pose for runtime late rotation time-warp, copies cached eye images on repeated frames for the same game frame, and waits on a real Win32 event (`CreateEventW`, `SetEventOnCompletion`, `WaitForSingleObject`; adds `Win32_System_Threading` + `Win32_Security`) for the previous display fence before resetting its command list or reusing a ring slot (null-event wait removed). `openxr.rs` adds `XR_VIEW_STATE_POSITION_VALID_BIT` and `orientation_valid`/`position_valid`; `publish_head` exposes 6DoF from the eye-position midpoint (1 cm dead-zone, +/-1.25 m clamp, yaw-frame `room_offset` `[right, up, back]`, `head_offset()`), a gravity/validity check and larp-vr's adaptive camera head filter (`smooth_cam_head`, cutoff `3.5 + 45*ang_vel`, alpha `0.12..1`); `stereo_constants` no longer takes a live head rotation. Classic `apps/victoria/src/vr_cam.rs` and Native `native/crates/victoria-native-pc/src/engine/vr_cam.rs` shift the camera position row (`f[3][0..3]`) along the level camera axes (`right*dx + up*dy - fwd*dz`) and report `note_camera_pose(yaw, pitch, roll)` (replaces `note_camera_rotation`). Not ported: larp-vr foveated DLSS/VRS, AER/AFW/OSR, frame generation, adaptive LOD/crowd, FPS lock, camera prediction, controllers, recenter, HUD planes. Docs: `BENCH.md` stage 3 section, `docs/environment-variables.md` `VICKI_VR` row, `docs/credits.md` larp-vr bullet, `native/docs/PC_RENDER.md`, vault. Checks: `cargo check --offline -p victoria-vr` exit 0; `cargo test --offline -p victoria-vr` 12 passed (new `room_offset_is_in_the_head_yaw_frame`, `head_offset_dead_zone_and_clamp`, `camera_head_filter_smooths_small_motion_and_follows_fast_turns`); `cargo check --offline -p victoria-gpu -p victoria` exit 0; `cargo test --offline -p victoria vr_cam` 4 passed (new `head_offset_moves_position_along_level_axes`, `head_offset_stays_level_when_looking_down_and_ignores_garbage`); from `native/`: `cargo check --offline -p victoria-native-pc` exit 0; `cargo test --offline -p victoria-native-pc vr_cam` 4 passed; data check exit 0. Builds: Classic release `cargo build --release --offline -p victoria` exit 0 (4m 28s, log `D:/Victoria-perf/build_classic_vr3.log`), root `victoria.exe` 50,758,144 B sha256 `89af907f5f9fc185...`, `--version` = `victoria 2.2.5` (exit 0); Native `scripts/build_native.ps1` exit 0 (5m 34s engine, log `D:/Victoria-perf/build_native_vr4.log`): `victoria-native.exe` 903,680 B `c7689d72e8eda217...`, `victoria_native.dll` 28,783,616 B `58851dbfb4ddccc2...`; `make-pack.exe`/`D3D12Core.dll` unchanged. Not run: no game start, no headset/OpenXR runtime test, no measurement of warp cost or frame rate; camera signs/macros not viewed. Launcher not rebuilt.
- **VR stage 2: Native first-person stereo view (2027-01-01 UTC):** Native `VICKI_VR=1` now matches Classic on the shared `crates/victoria-vr` worker (LOCAL space, two eye swapchains, `xrLocateViews`, projection layer, depth-based stereo warp via `stereo.rs` + `vrstereo.hlsl`) instead of the stage 1 quad. New `native/crates/victoria-native-pc/src/engine/vr_cam.rs` hooks `CViewportGame::PropagateFromCamFrame` (same RVA `0x04A2_47E0`, prologue `41 56 56 57 53 48 83 EC 48`; bytes matched in the 1.0.2.1 game exe), and `engine::install` calls `first_person::set(true)` when VR is active. `render/generate.rs` includes `victoria_vr::active()` in the `copied` gate and adds the non-consuming `vr_inputs()` peek of `WAY.ran`; `render/screen.rs` reads it before `generates`/take, copies the engine scene picture (`planes[under]`, no HUD; format from the resource desc) and the depth copy into the ring with `begin_frame_stereo` (enhanced barriers plus `layouts::lay_open` around the near-layout picture), and builds `FrameMeta` (near/far from the matching `View` else 0.05/10000, FOV from `said.fov`, `depth_inverted`, render size, `hdr` when the picture is HDR10 PQ); without inputs it passes the 95-degree flat meta, still head-tracked. `crates/victoria-vr` adds `FrameMeta.hdr` and sets `F_HDR`; Classic passes `hdr: false` (`host.rs`). Docs: `native/docs/PC_RENDER.md` VR section, `VICKI_VR` row, credits, `BENCH.md`, vault. Checks: `cargo check --offline -p victoria-native-pc` exit 0; `cargo test --offline -p victoria-native-pc vr_cam` 2 passed; `cargo check --offline -p victoria-gpu -p victoria` exit 0; `cargo test --offline -p victoria-vr` 9 passed (new `hdr_meta_sets_the_hdr_flag`); `python -I tools/no-game-data/check_no_game_data.py` exit 0. Native release rebuilt (`scripts/build_native.ps1`, log `D:\Victoria-perf\build_native_vr3.log`, 3m 55s engine): `victoria-native.exe` 903,680 B sha256 `f11b856a...`, `victoria_native.dll` 28,766,208 B sha256 `947de717...`; `make-pack.exe` and `D3D12Core.dll` unchanged. Classic `victoria.exe` not rebuilt (shared change is `hdr: false` plus test; source checks pass). Not run: game start, headset/OpenXR runtime, stereo/FOV sign or live check. Limits: Native VR has no HUD, needs a DLSS/FSR/XeSS path for depth (else flat stereo), frame-generation present paths skip VR, menus reuse the last depth.
- **Launcher Home toggles and DISPLAY MODE box (2027-01-01 UTC):** `launcher/victoria-glass/src/pages.rs` removes Home's big hero Desktop/VR capsule (`home_mode_switch`) and turns box 4 from DLC ENTITLEMENTS into DISPLAY MODE (Desktop/VR); box 4 and box 5 (ENGINE) now use the real rust-glass `Toggle` widget (`Toggle::new(...).scale(0.8)` inside `ui.in_rect(("home-box-toggle", i), box_toggle_rect(rect, k))`, bottom right on the chip row). DISPLAY MODE off = Desktop, on = VR (`app.settings.vr`, saved); ENGINE off = Classic, on = Native (same native-engine question / not-installed flash, saved); `engine_swap` and `ChipMark::Check` removed; PROFILE keeps its three-way Series S | Series X | PS5 Pro switcher; Game settings keeps its Desktop/VR `Segmented`. README.md and tools/release/package-README.md updated. Launcher `cargo test --locked --offline` 86 passed; `cargo build --locked --release --offline` exit 0; root `Victoria Launcher.exe` 14,456,832 B sha256 `170f1341c67f9de17ba4e4dfdf905446ab507f48113533468cf6b8bf476def45`; data check exit 0. Headless stills viewed; live window, toggle clicks and saving not tried by hand; no game or headset run.
- **Launcher Desktop/VR switch (2027-01-01 UTC):** `launcher/victoria-glass/src/settings.rs` adds persisted `vr: bool` (default off, JSON key `vr`, read by `settings_from_json`); `commands.rs` adds `VR_SWITCH = "VICKI_VR"` and `base_env` sets `VICKI_VR=1` when `vr` is on before `extra_variables` (Advanced wins; `runner.rs` still strips inherited `VICKI_*`). `pages.rs`: Home hero has a Desktop/VR rust-glass capsule beside SAFE MODE (sliding lit half, saves on click, geometry test); Game settings panel `CONSOLE, ENGINE & DISPLAY` has a rust-glass `Segmented` Desktop/VR row with stage-1 caption, saves on change. `docs/environment-variables.md` `VICKI_VR` row notes the switch. Rebuilt `Victoria Launcher.exe`: 14,467,072 B sha256 `abb129dbd53ae5d9398ba96567d626774c0b9f29a35c02210268778cc83530e2`; launcher `cargo test --locked --offline` 87 passed; release build exit 0; `check_no_game_data.py` exit 0. Not viewed live; no game or headset run.
- **VR stage 1: OpenXR virtual screen in Classic and Native (2027-01-01 UTC):** `VICKI_VR=1` enables `crates/victoria-vr` (new workspace crate shared by both engines; trimmed port of larp-vr's `openxr.rs` and display worker, credits in `docs/credits.md`): runtime-loaded OpenXR 1.0 + D3D12 session, VIEW reference space, one head-locked quad layer (1.45 m wide at 1.35 m, height clamped from the aspect), 8-slot D3D12 ring with dedicated display queue and fence. Classic `Host::present` (`crates/victoria-gpu/src/host.rs`) and Native `Screen::show` (`native/crates/victoria-native-pc/src/render/screen.rs`) copy the final composed frame (including overlays) into the ring; the worker copies the latest completed frame into the OpenXR quad swapchain and waits for the copy before ending the frame. Off by default (no queue, thread or allocation). Limits: head-locked flat virtual screen only (no depth/stereo/head tracking/controllers), exact source DXGI format must be accepted by the OpenXR runtime, frame-generation present paths (`dlssfg::present`, Native `generates`) bypass the VR copy. Env rows `VICKI_VR` and `VICKI_VR_OPENXR_LOADER` (899 -> 901), `BENCH.md`, `native/docs/PC_RENDER.md`, vault and credits updated. Builds: root `victoria.exe` 50,666,496 B sha256 `ecf8282e...` (`victoria 2.2.5`), Native engine rebuilt in 7m 29s + 3m 18s (`victoria-native.exe` 903,680 B `ae486ab2...`, `victoria_native.dll` 28,654,080 B `2d6baa16...`, `make-pack.exe` 33,526,272 B `6cb125df...`); `BENCH.md` has the exact records. Not run: no game start, no headset/OpenXR runtime test.
- **Classic exe rebuilt with Vodka ports; Tequila v1.1.0 native ports; VR research (2027-01-01 UTC):** root `victoria.exe` was the release Classic build with the three Vodka Continued 1.1.5 ports before the VR stage 1 rebuild above (`cargo build --release -p victoria` exit 0, 4m 40s; 50,570,752 B, sha256 `3e647104...`, `victoria 2.2.5`; equals `target/release/victoria.exe`). Two Tequila v1.1.0 native-only ports are in the working tree (uncommitted, no Classic/shader change): WDDM governor refresh in `native/crates/victoria-native-pc/src/render/governor.rs` (+ `files.rs`, `card.rs`, `files_card.rs` call sites): split burst/cache targets, cache reserve capped at 1,024 MiB on 10 to under 14 GiB cards, demoted heaps counted only within 256 MiB of the release margin, `VICKI_MEMORY_GOVERNOR=watch`, legacy via `VICKI_MEMORY_GOVERNOR_FIX=0`; and `SlotIndex` in `render/plan.rs` (bit mask + spans, `partition_point` at slots 63 and up) replacing `slot_ranges`/`half_ranges` in `Plan::entries_of` / `StagePlan::halves_of` (`rootsig.rs`, `pipelines.rs`, `recorder_tests.rs`). Credits in `docs/credits.md`; env rows 898 -> 899 (`VICKI_MEMORY_GOVERNOR_FIX`); `native/docs/PC_RENDER.md` governor section updated. Tests from `native/`: `render::governor` 11 passed, `render::plan` 3 passed, `render::rootsig` 11 passed (2 ignored). Skipped Tequila v1.1.0 items and the VR route from larp-vr (research only, not implemented) are in `BENCH.md`. Not run: no game/GPU run or A/B; native exe not rebuilt then.
- **Vodka Continued 1.1.5 performance ports (2027-01-01 UTC):** three Classic/runtime changes from `D:\Victoria-perf\vodka-continued` (`c978c88`, tag `vodka-continued-1.1.5`) in the working tree, uncommitted: XMA decoder signed-vector VLC expansion + in-place dequantization (`4f5fde4b`, Sinkleberg, 1.1.4) in `crates/victoria-formats/src/xma.rs` with new `xma/subframe_tests.rs` and updated stereo test wire code; `VICKI_RESIDENCY_TITLE_HEAP=1` added to the five bench defaults (`d4c75bad`, after Darner PR 1180 by Baphomet) in `crates/victoria-core/src/bench.rs`, docs in `crates/victoria-gpu/src/residency.rs`; `shader_files` scan in `apps/victoria/src/translate.rs` (`fc639879`) for `run` and `precompile` with unit test. Credits in `docs/credits.md`; `docs/environment-variables.md` five defaults; `AGENTS.md` bench row; `BENCH.md` Tuning defaults table + state section. Skipped: native-only changes, warm manifest (none here), ecoqos (absent), pipeline wait cap (different wait rules), empty-page walk change (opt-in), shadow/texture micro-optimizations (different shapes). Checks: `cargo test -p victoria-formats xma` 31 passed / 5 ignored before and after (output digests unchanged), `cargo test -p victoria-core bench` 3 passed, `cargo test -p victoria --bin victoria translate` 10 passed, `cargo check -p victoria` exit 0, data check rc 0. Not built or run: no release build, no game/GPU run or A/B. Details: `BENCH.md`.
- **v2.2.5 package rebuilt; GitHub assets updated (2026-12-31 UTC):** `package.py --write-pins` changed only the `Victoria Launcher.exe` pin (`4abf6664...` -> `5c3fe362...`); `--check` passed; built with `--commit 9548e8ae6687db8b6a3610cff253575cdaf2870b` to `D:\Victoria-Release\v2.2.5-rebuild`, verified (folder, zip, extraction) and swapped into `D:\Victoria-Release\v2.2.5` (old build in `D:\Victoria-perf\backups\release-v2.2.5-first`). Zip `Victoria-v2.2.5-win64.zip` 438,475,099 B sha256 `ae3eabc1f396...` (folder 1,146 files, 791,169,445 B; `RELEASE.txt`/`BUILD.txt` name commit `9548e8ae6687...`). GitHub release v2.2.5 body and both assets replaced (`gh release upload --clobber`; API digest `sha256:ae3eabc1...` zip, `sha256:8e7023c7...` outer `SHA256SUMS.txt`). GTA HUB release v2.2.5 still has the old `SHA256SUMS.txt` and no zip: upload the new zip + `SHA256SUMS.txt` by hand. No tag move, no repo push; `pins.json` and records stay uncommitted. Details: `BENCH.md`.
- **Docs and About wording fixed; pushed (2026-12-31 UTC):** README SmartScreen line now says "choose More info, then Run anyway"; `CONTRIBUTING.md`, `.github` PR/issue templates, `docs/*.md` (README, architecture, backlog-maintenance, credits, environment-variables, faq, native-engine, pipeline-recipes, releases, setup-and-quickstart, troubleshooting-and-crashes), `native/docs/PC_RENDER.md` and `PC_SYSTEM.md`, and the glass launcher `about()` in `launcher/victoria-glass/src/pages.rs` read as Victoria's own project (Mandy shown as the base; base/upstream references and old Leonida-era launcher templates kept). Rebuilt root `Victoria Launcher.exe` 14,381,568 B sha256 `5c3fe3625928ca87...` (equals target; new About strings embedded, UI not viewed). Temp-index push from `D:\Victoria-perf\victoria_docs_idx`: tree `c1f154e95c7b0cb4...` (20 files, +88/-56 over release tree `b88a7d2f...`, including the v2.2.5 source-push records), GitHub `victoria-base` `c76c33b96760...` -> `9548e8ae6687db8b...`, GTA HUB `victoria-base` `d598cd75249d...` -> `5abce86ba25b129e...`; no force push, no tag/zip/release change; bench index and working tree untouched. Details: `BENCH.md`.
- **Release v2.2.5 published (2026-12-31 UTC):** README rewritten for Victoria (its own project, Mandy team credited as the base) plus package README/AGENTS/`package.py` wording; `package.py` `VERSION`/`BASE_VERSION` 2.2.4 -> 2.2.5, pins rewritten; tree `b88a7d2f...` committed on both repos: GitHub `victoria-base` `c76c33b96760748b...` and GTA HUB `victoria-base` `d598cd75249d218c...`, annotated tag `v2.2.5` on both. Package `D:\Victoria-Release\v2.2.5\Victoria-v2.2.5-win64.zip` 438,474,979 B sha256 `791465230bd8d655...` (folder 1,146 files, 791,169,433 B); `--verify` passed on folder, zip and a fresh extraction. GitHub release v2.2.5 has the zip + `SHA256SUMS.txt`; GTA HUB release v2.2.5 (id 29869) has `SHA256SUMS.txt` only, so **the zip must be uploaded to GTA HUB by hand**. Details: `BENCH.md`.
- **Source pushed (2026-12-31 UTC):** the working-tree source (Mandy v2.2.5 base + the three Tequila v1.0.0 native ports + records) was committed on both Victoria repos from a temp index in `D:\Victoria-perf` (bench index and working tree untouched; no force push): GitHub `victoria-base` `5dc8e27fa676cad2...` (parent `163092fa0`), GTA HUB `victoria-base` `93d2e92d19ce35bb...` (parent `6cf2b2ca0`, README edits made there since); both trees `c4f8a6b07d812b580...`, 3,885 files (82 added, 413 modified, 0 deleted over the old tree `000f66eb6`). Message "Victoria v2.2.5: Mandy v2.2.5 base with the Victoria fork and Tequila v1.0.0 native ports". No tag, zip or release changed. Details: `BENCH.md`.
- **State after the Tequila v1.0.0 performance ports (2026-12-30 local, 2026-12-31 UTC):** the latest recompdev VODKA-lineage release on GTAHub is Tequila v1.0.0 (`git.gtahub.st/github/recompdev--tequila`, tag `v1.0.0`, build `e5ae11a553eb-20261230034931`; tarball kept in `D:\Victoria-perf\tequila\`). Three native-engine-only ports are in the working tree (uncommitted; no Classic or shader change): `VICKI_MEMORY_GOVERNOR` (WDDM `D3DKMTQueryStatistics` VRAM governor: new `render/residency.rs` + `render/governor.rs`, wired into `card.rs` `look`/`is_done_with`/`memory_line`, `files_card.rs` `Card::budget` and `files.rs` `under_pressure`), `VICKI_MIMALLOC_PURGE_MS` (new `victoria-native-core/src/memory.rs`: 5000 ms purge delay above 20 GiB of RAM, else 200 ms; called from `apps/game/src/lib.rs`), `VICKI_PC_PROCESS_PRIORITY` (`ABOVE_NORMAL_PRIORITY_CLASS` from 14 logical CPUs, not when started at idle; `system/threads.rs`). Credits in `docs/credits.md`; 3 new rows in `docs/environment-variables.md` (895 -> 898); `native/docs/PC_RENDER.md` has "Local residency and the WDDM governor". Skipped: `fast-bcpack` 0.2.1 (crates.io HTTP 403 here, not in the local cargo cache), DualSense BT haptics wait (ours already sleeps to the due time), tequila's deep render rewrites and tequila-only/visual items (`BENCH.md`). **Checks:** `cargo check` exit 0; focused tests all passed: `render::governor::` 7, `render::residency::` 3 (+1 ignored, live WDDM query ok on this card), `system::threads::` 7, `render::files::tests::` `cache_pressure_threshold...` + `governor_pressure_reaches_the_host_cache` 2, `victoria-native-core` `memory::` 1; one `freebuff-auditor` pass before the build, its file-worker/host-cache finding fixed; data check rc 0. **Build:** `scripts/build_native.ps1 -Out D:\Victoria-Bench\native -Core D:\Victoria-Bench\d3d12\D3D12Core.dll -TargetDir D:\Victoria-Bench\native\target` exit 0 (4m 23s, `D:\Victoria-perf\build_native_tequila.log`): `victoria-native.exe` 904,192 B (sha256 `521dc6afbb6dd4dc...`), `victoria_native.dll` 28,571,136 B (`b820ca31160534b2...`), `make-pack.exe` 33,526,272 B (`4f6ead0b2ba31eb0...`) and `D3D12\D3D12Core.dll` unchanged. **Not run:** no game, launcher or native-engine start this session for this port; no A/B of the three changes. No shader or Classic change, so no shader-cache impact. History: the v2.2.5 base state is the bullet below.
- **State after the Mandy 2.2.5 base merge (2026-12-30 local):** the working tree carries Mandy v2.2.5 over
  the renamed fork, uncommitted (`mandy_cherry.py apply v2.2.5 --base v2.2.4 --repo D:\Victoria-Bench`: 489 changed
  files = 79 new + 327 clean + 61 merge + 12 conflict + 10 removed; 467 written; 10 upstream removals left alone,
  2 of them were in our tree and stay on disk: `native/crates/victoria-native-pc/shaders/rr_skin.hlsl` and
  `native/crates/victoria-native-pc/src/render/rr/skin.rs`). 2.2.5 brings a new crate `crates/victoria-wide` (11 files),
  new `apps/victoria` modules (`cutscene_question.rs`, `light_cache.rs`, `lists_of_returns.rs`, `many_doors.rs`,
  `named_room.rs`, `no_model.rs`, `sound_effects.rs`, `tree_reflections.rs`, `trees.rs`, `vehicle_search.rs`,
  `world_clear.rs`), the regeneration module in `crates/victoria-gpu/src/regeneration/` (`compose.hlsl`, `split.hlsl`,
  `sdk.rs`, `pass.rs`, `tests.rs`, ...), FSR Ray Regeneration, total frame-rate cap, quiet behind, ultrawide fixes,
  new native code (225 `native/` files: 27 new, 189 clean, 6 merge, 3 removed), 26 new `VICKI_*` rows in
  `docs/environment-variables.md` (856 -> 882), the 2.2.5 release notes in `launcher/src/lib/news/releases/2.2.5.json`,
  and the reference Tauri launcher (`launcher/src`, `launcher/src-tauri`, `launcher/README.md`; the active
  glass launcher only gets its version lines 2.2.5). Conflicts resolved by hand (12): `crates/victoria-gpu/src/overlay/panel.rs`
  (the fork's release-HUD `larp_overlay::perf` panel kept whole; 2.2.5's F1-look `victoria_menu::hud` panel not taken),
  `crates/victoria-gpu/src/host.rs` (2.2.5's `if !ahead.leads` guard + the fork's "on by default in this fork" note),
  `README.md` (2.2.5's Tequila credit + the fork's Menyoo DX12 "debug menu" line), `docs/releases.md` (fork package text,
  2.2.5), `docs/troubleshooting-and-crashes.md` (fork's `series-x` console profile wording + 2.2.5's arena bullets),
  `docs/controls-and-input.md` (2.2.5's VISE bullet with `%LOCALAPPDATA%\Victoria\mods` and "Victoria starts"),
  `docs/environment-variables.md` (2.2.5 rows with the fork's "normally started by `Victoria Launcher.exe` with the
  console profile chosen there", "Victoria's own path" and `%LOCALAPPDATA%\Victoria\` paths; the stale
  `VICKI_CACHE_CLEANUP` row replaced by 2.2.5's, which matches the code), `locales/ru.json` (2.2.5 values + the fork's
  9 branding keys; the other 10 locales merged cleanly the same way, 0 overlap, keys 1,258 -> 1,275),
  `launcher/src/lib/settings/holds.ts`, `holds.test.ts`, `launcher/src/lib/backend/types.ts` (reference launcher raw
  2.2.5, keeping the fork's `victoria.exe` comment), `Cargo.lock` (2.2.5 + `larp-overlay` and its 8 packages `adler2`,
  `crc32fast`, `fdeflate`, `flate2`, `miniz_oxide` 0.8.9 and 0.9.1, `png`, `simd-adler32`; fixed by cargo: 168 packages,
  22 workspace packages at 2.2.5). Fork fixes found by the build and tests: `native/crates/victoria-native-menu/src/tests.rs`
  `HeardWithPin` (new 2.2.5 mock) adapted to the fork's `Engine` (`restart(small, pro)`, `pro_console`);
  `crates/victoria-gpu/src/overlay/facts.rs` test spins 50 ms of wall time so the process's own CPU delta is never 0
  (test only). **Builds:** Classic `cargo build --release -p victoria` exit 0 (5m 47s, `D:\Victoria-perf\build_classic225.log`);
  root `victoria.exe` = target (50,570,752 B, sha256 `103e49233ff5d66b...`, `--version` -> `victoria 2.2.5`); root
  `shader-replace/` equals `target/shader-replace/` (`diff -rq` clean, 911 files; 119 `.dxil` files have new bytes).
  Glass launcher: `cargo test --locked --offline` 84 passed (`glass_test_225.log`); `cargo build --locked --offline --release`
  exit 0 (2m 09s, `build_glass225.log`); root `Victoria Launcher.exe` = target (14,381,568 B, sha256
  `4abf6664d7bea50c...`; its About/version lines say 2.2.5). Native engine: `scripts/build_native.ps1 -Out D:\Victoria-Bench\native
  -Core D:\Victoria-Bench\d3d12\D3D12Core.dll -TargetDir D:\Victoria-Bench\native\target` exit 0 (5m 50s engine + 3m 11s pack;
  `build_native225.log`): `victoria-native.exe` 904,192 B (sha256 `a128066834355e41...`), `victoria_native.dll` 28,559,360 B
  (`d91d3aa73479dfb6...`), `make-pack.exe` 33,526,272 B (`4f6ead0b2ba31eb0...`), `D3D12\D3D12Core.dll` 4,874,024 B
  (`70a6d47d...`, unchanged); the script's builder-path check passed. The build passed `VICKI_NATIVE_OPUS_SRC` and
  `VICKI_NATIVE_DEFLATE_SRC` (the `third-party` folders under `native\`): the cached build-script binaries in `native\target`
  were compiled in the old folder name `D:\Victoria-Mandy-Bench`. Data check rc 0; locale JSON files all parse. Focused
  tests: `victoria-gpu` `overlay::` 71 passed, 2 ignored, 0 failed; `victoria` bin `first_start:: native::` 44 passed,
  5 ignored, 0 failed; `victoria-native-menu` 69 passed, 0 failed (310 s). README, `docs/faq.md`,
  `docs/setup-and-quickstart.md`, `docs/releases.md`, `tools/release/README.md` and the glass launcher `pages.rs` say 2.2.5.
  **Not run:** no game, launcher or native-engine start this session. **Cache impact:** the first Classic start
  re-translates the changed shaders and prepares the affected pipelines again (119 `.dxil` rebuilt, `shaders/replace/sound_rays.hlsli`
  new; the 2.2.5 notes say "The first start prepares some shaders again, once only"), and the native engine prepares its
  own cache again. History: the v2.2.4 base state is the bullet below.
- **State after the Mandy 2.2.4 base merge (2026-12-28 local):** the working tree carries Mandy v2.2.4 over
  the renamed fork, uncommitted (`mandy_cherry.py apply v2.2.4 --base v2.2.2`: 802 changed files = 239 new +
  477 clean + 66 merge + 8 conflict + 6 removed + 6 already; 782 written; 6 upstream removals left alone, the
  files were not in our tree). 2.2.3 + 2.2.4 bring the newer native engine (much lower graphics memory use,
  frame generation and stutter work, AMD/Intel protections; new `VICKI_NATIVE_*` switches and F1 rows in
  `docs/native-engine.md`; 485 `native/` files changed: 175 new, 304 clean, 6 removed, 2 already), two new crates (`crates/victoria-time-left`,
  `crates/victoria-sooner`), new `apps/victoria` modules (`allocator.rs`, `title_fixes/`, `sooner.rs`,
  `spare_jobs.rs`, `detail_points.rs`, `missing_part.rs`, `photo_flash.rs`, `script_rate.rs`, ...),
  `build_support/identity.rs`, `VICKI_MERGE_AROUND_TAKEN`, `VICKI_SLAB_MAKE_APART`, `VICKI_SLAB_HEAP_AHEAD`
  and 56 `VICKI_*` rows added or reworded in `docs/environment-variables.md` (40 new names; VSync, `memory_warning`, ...),
  `scripts/build_native.ps1` `-Train`/`-Profile`, and the 2.2.3/2.2.4 release notes in
  `launcher/src/lib/news/releases/`. Conflicts resolved by hand (8): `apps/victoria/src/main.rs` (fork's
  `claim_taskbar_identity` and `bench::apply_env_defaults` kept, 2.2.4's `allocator::settings()` added before
  them), `crates/victoria-gpu/src/low_commit.rs` (2.2.4 wording; fork's `Help: docs/troubleshooting-and-crashes.md`
  line kept), `crates/victoria-gpu/src/nvprofile.rs` (fork's `PROFILE`/`BETA_PROFILE`/`MANDY_PROFILE` names and
  tests kept, 2.2.4's `victoria-native-game.exe` in `GAME_EXES` added), `docs/troubleshooting-and-crashes.md`
  (fork's `series-s` console profile wording + 2.2.4's VSync bullet), `locales/ru.json` (2.2.4 values + the
  fork's 9 branding keys; the other 10 locales merged cleanly the same way), and two reference-only upstream
  files taken raw from 2.2.4 (`.github/workflows/anti-malware-comments.yml`,
  `launcher/src-tauri/src/benchmark.rs`, keeping Mandy's names there). `Cargo.lock`: updated by cargo
  (21 workspace packages 2.2.4; `victoria-sooner` and `victoria-time-left` added; mimalloc 0.1.52 -> 3.7.3).
  Fork fix found by the build: the fork-only `Steps::shaders` step in `apps/victoria/src/first_start.rs` now
  calls the 3-argument `translate::precompile(paths, jobs, &crate::warm::preparation())`. **Builds:** Classic
  `cargo build --release -p victoria` exit 0 (3m 14s after the fix; the first try stopped on that call); root
  `victoria.exe` = target (49,971,712 B, sha256 `6542270de5eb005c...`, `--version` -> `victoria 2.2.4`); root
  `shader-replace/` equals `target/shader-replace/` (`diff -rq` clean, 909 entries in `made-files`, 144
  `.dxil`). Glass launcher: `cargo test --locked` 74 passed, `cargo build --locked --release` exit 0
  (2m 10s); root `Victoria Launcher.exe` = `launcher/victoria-glass/target/release/victoria-glass.exe`
  (14,321,664 B, sha256 `3013673fb69e0fd3...`; its About/version lines now say 2.2.4). Native engine:
  `scripts/build_native.ps1 -Out D:\Victoria-Mandy-Bench\native -Core D:\Victoria-Mandy-Bench\d3d12\D3D12Core.dll
  -TargetDir D:\Victoria-Mandy-Bench\native\target` exit 0 (6m 39s engine workspace + 1m 51s pack): `victoria-native.exe`
  778,240 B (sha256 `61674c736aa20b00...`), `victoria_native.dll` 26,808,320 B (`2edec229e158d74e...`),
  `make-pack.exe` 16,334,848 B (`a75fbae4b6c8d1f1...`), `D3D12\D3D12Core.dll` 4,874,024 B (`70a6d47d...`,
  unchanged). Data check rc 0. Focused tests: `cargo test --release -p victoria-gpu --lib -- low_commit::
  nvprofile::` 25 passed, 0 failed; `cargo test --release -p victoria --bin victoria -- first_start:: native::`
  43 passed, 5 ignored, 0 failed. README version lines, glass launcher
  `pages.rs` and the upstream docs now say 2.2.4. **Not run:** no game, launcher or native-engine start this
  session; the first start after the update prepares shaders and pipelines again, and the native engine's
  cache prepares again for the new engine. History: the v2.2.2 base state is the bullet below.
- **Glass launcher Home rebuilt (2026-12-28 local, uncommitted):** the launcher now copies the user's
  reference layout. `scene.rs` is a procedural golden-hour beach drawn on the GPU (sky, low sun, drifting
  clouds, sea with ripple streaks and the sun's glitter path, wet-sand reflections, two rolling breakers,
  palm silhouettes from a `OnceLock` cache that sway slowly); it uses no bitmap backdrop. `shell.rs` is the
  new frame: icon rail (Home, Mods, Tools, Saves, Controls), window controls that slide in at the top-right
  corner on hover, full-window drag on the background layer. `pages.rs` Home: wordmark (259x142 design),
  runtime line, three key-hint lines, PLAY (STOP while the game is up) and SAFE MODE buttons with hover
  glow, one state line, two top pills (preload/intro state, profile; both open Settings), five right-hand
  glass boxes (PROFILE with the Series X/S toggle, UPSCALER & FG, PIPELINE PRELOAD with live percent bar,
  TRAINER & MODS with script count cached 2 s, DLC ENTITLEMENTS) that rest hidden past the right edge as
  small handles and each spring open individually while the pointer is in that box's slot, the STARTUP
  REPORT LOGS pill (opens the logs folder), and an **About Victoria** button in the Settings footer.
  Preload window behaviours (MINIMIZE/EXPAND, bubble bar, separate shader KB and pipeline labels) are kept.
  `build_support/identity.rs` gains `icon()` (stamps an `.ico` as the first icon via `rc.exe`), used by
  `native/apps/game/build.rs` for `victoria-native.exe`. **Audit fixes (one `freebuff-auditor` pass):** box
  lines shrink to fit the box padding (`text_scaled`; the fuller upscaler line no longer runs out); the idle
  preload bar shows `READY` or `OFF` instead of a made-up `100%` (live percent only while a job runs);
  the profile pill fades out from under the window controls while they are shown and takes no clicks then;
  dead scaffolding removed (`block`, rail name strings, discarded setting), `pages.rs` module doc updated.
  `Header` gained `controls_open` (filled by `header()`, kept on `Launcher`). **Builds and checks:**
  final launcher `cargo test --locked` 77 passed and `cargo build --locked --release` exit 0 (2m 50s;
  `D:\Victoria-perf\launcher_final2.log`); root `Victoria Launcher.exe` =
  `launcher/victoria-glass/target/release/victoria-glass.exe` (14,324,736 B, sha256
  `e09e803a14aa8a96...`). Timing in `Headless` (1360x860, RTX 2080 Ti, Vulkan): at rest 0.22 ms UI,
  0.97 ms encode, 0.61 ms GPU a frame; hovered box + controls 0.17 / 0.83 / 0.39 ms. Native
  `scripts/build_native.ps1` (same args) exit 0
  (2m 37s incl. pack; `D:\Victoria-perf\build_native_icon.log`): `victoria-native.exe` 901,632 B (sha256
  `61b301dfe16c46d7...`; +123,392 B = the 122,717 B icon + resource overhead, RT_ICON x13 + RT_GROUP_ICON
  x1 + RT_VERSION), `victoria_native.dll` 26,808,320 B (`05da7b9e0337e78e...`), `make-pack.exe` 16,334,848 B
  (`e5768517933dbedb...`), `D3D12\D3D12Core.dll` unchanged (`70a6d47d...`); the script's builder-path check
  passed. `victoria.exe` was not rebuilt: no Classic source changed and root `victoria.exe` already equals
  `target/release/victoria.exe` (49,971,712 B, sha256 `6542270de5eb005c...`) and carries the same icon.
  Icon check (`D:\Victoria-perf\pe_icons.py`): all three exes have RT_ICON x13 + RT_GROUP_ICON x1. Data
  check rc 0. **Visual check:** Home rendered through rust-glass `Headless` (1360x860, RTX 2080 Ti, Vulkan)
  in 13 stills: rest state, each box hovered in turn (only that box opens), PLAY hover, logs pill hover,
  window controls revealed, and Settings/Controls/Mods/About with the new rail; after the audit fixes a
  second pass checked the fitted upscaler line, the `READY` bar and the faded profile pill under the window
  controls. The temporary ignored shot test was removed before the final test run. **Not tried by hand:**
  the live window, the spring feel and the drag/window-control clicks. The background is a stylised vector
  scene (shapes + glows), not a photoreal render.
- **Shader work plan (2026-12-26; port built, state above):** the next lever is the Gather_Classified family
  (volumetric cloud and atmosphere march: 32 class programs of one source). Stage 0 default window top-40
  compute rows: family 6.45 ms/frame; unreplaced `df3aef23` _6 1.97 (1.0/frame, 35/36 windows), `481d8caa`
  _22 1.60 (1.0, 35/36), `a76402b7` _23 1.16 (0.7, 26/36); replaced `8bbcbda6` _2 0.66, `776d835d` _18 0.26;
  `90f66a7c` _7 0.44. Stage 0 heavy lines (whole run: the 36 report lines after a frame of >=5000 draws;
  top-40 rows only, an absent row counts 0, heavy timer): family 8.1 ms/frame; _6 1.44, `0a4eca09` _31
  1.09, _22 1.04, `ede59e0c` _30 1.00, `b3077d23` _14 0.99, _23 0.53, _2 0.38, `90f66a7c` _7 0.30. The steady
  window alone (15 heavy lines, `stage0_report.py stage0_run.log 180 5000`): _6 2.34, _22 1.68, _2 0.68,
  _23 0.60, _7 0.59. Only _2, _4, _18 are replaced here. Most promising first: copy recompdev/tequila main's
  `gather_classified.hlsli` (1,119 lines; commit 4132e909, 2026-12-22) and `gather_classified_burst.hlsli`
  with the 27 four-line wrappers (`#define GATHER_CLASS N`: _6, _23, _10, _14, _15, _30, _31 and the rest),
  each one's .cbvs/.srvs/.tsrvs/.tuavs (all 27 have all four), plus its standalone _22 (4,014 lines) and _7
  (281,858 B); reachable at raw.githubusercontent.com (HTTP 200), GPL-3.0-or-later (add to docs/credits.md).
  Its header hardcodes the 1M-heap clamps (0xf423f) and has no view_heap_layout.hlsli include, so the
  wrappers get no heap-2097152 variant; the run already uses the 1M heap (`missing_wide_variants=9` in
  gpu1.log). Fallback: GLinnik21's pr-gather-classified (mirror issue #6308 = GitHub #6812: all 32 from a
  unified _4 decompile, +1710/-4164 lines, 3.41 ms/frame on RTX 2060 SUPER, cross-checked on RX 9070 XT),
  not reachable from here (github.com HTTP 451). Own plan if both fail: one VICKI_SHADER_SAVE run, dxc
  -dumpbin triage, write _6 first. Build: edit shaders/replace, `cargo build --release -p victoria`, copy
  `victoria.exe` and `target/shader-replace` to root; log shows `shader replaced hash=...` and refused=0. Superseded 2026-12-26: Mandy 2.2.1 ships 27 of these wrappers and a newer header (next bullet);
  taken in the port (state above).
- **Mandy 2.2.1 has the fog march (checked 2026-12-26 at git.getmandy.ch/Mandy/Mandy):** tag `v2.2.1`
  (`a8b5dc7676`, release 2026-12-25) ships `gather_classified.hlsli`, `gather_classified_burst.hlsli` and 27
  class wrappers (0, 1, 3, 5, 6, 8-17, 19-21, 23-31; `_6` `df3aef23` and `_23` `a76402b7` among them) with
  their .cbvs/.srvs/.tsrvs/.tuavs. Wrappers, sidecars and burst are byte-identical to tequila main
  (`2dc2158`); the header is tequila's with two code changes (and a credit comment) from OreoFR's commits
  `1b08e0f2` (classes 3, 11, 10) and `964b9564` (24 more), both 2026-12-25: it includes
  view_heap_layout.hlsli and clamps with `HEAP_VIEW_SLOT` and `NULL_SLOT` in place of the hard numbers, and
  adds `precise float tNext = dt + t;` (without it class 3 was 3 parts in 10,000 off the translation; with
  it 1 in 10 million). Classes _7 `90f66a7c` and _22 `481d8caa` are NOT in 2.2.1: its `shaders/replace` has
  30 of the 32 (27 wrappers + _2, _4, _18). Mandy's `apps/leonida/build.rs` 355-369 has our rule
  (`apps/victoria/build.rs` 411-425): only a source whose own `#include` names view_heap_layout.hlsli gets
  the heap-2097152 copy, so the wrappers get the 1M variant only there too. Their `docs/credits.md` at
  v2.2.1 does not name the fog march; ours must name tequila. OreoFR's numbers (made inputs, 3,600-tile
  dispatch, RTX 4070 Laptop): 42-70% less time (class 3 84.7 to 32.8 ms, 11 90.0 to 34.3, 10 30.0 to 13.5);
  not measured in game at commit time. 2.2.1 also carries the lighting lists on a second CPU thread
  (release: on for NVIDIA cards with a processor of 6 fast cores and 12 threads or more; the 5800XT has 8
  and 16) and 256 commits (1,521 distinct files changed; 5,169 entries in the compare list) since our
  v2.2.0 HEAD (`7e1d36f8c`); our working tree is a rename (crates/victoria, apps/victoria) plus local work,
  uncommitted (1,065 deleted, 126 modified, 46 untracked), so a base update is a merge job; first start
  after it re-translates about 7,800 shaders (release: about 17 min on a 4070 laptop). Taken from it on
  2026-12-26: its 27 wrappers, header and burst only; the rest of 2.2.1 is reported, not taken (next two
  bullets).

- **Updating from Mandy without rebuilding the fork (2026-12-26):** personal work is not lost by an
  update. HEAD is Mandy's `v2.2.0` commit; on top of it the tree is Mandy's tree, renamed, plus our
  edits, uncommitted (about 126 tracked files modified; untracked `crates/victoria-*`, `apps/victoria`,
  `launcher/victoria-glass`, `launcher/rust-glass`, assets, mods). Rename rules (`mandy_cherry.py`):
  paths `leonida` -> `victoria`; text in `crates/`, `apps/`, `docs/`, `tools/` and root files `leonida` ->
  `victoria`, `LEONIDA` -> `VICKI`, `MANDY_` -> `VICKI_`, `Leonida` -> `Victoria` (`docs/where-is-mandy.md`
  only the first two); text under `launcher/` and elsewhere only `leonida` -> `victoria`, `LEONIDA` ->
  `VICKI` (`launcher/src-tauri` and `launcher/scripts` keep Mandy's names; `nvprofile.rs` keeps "Leonida
  (shader heap)"). So an update is per file: Mandy's old file -> our copy -> Mandy's new file, renamed the
  same way. `D:\Victoria-perf\mandy_cherry.py` does that for one tag: Mandy's archives (cached in
  `mandy_cache\archive`), the old file from `git show HEAD:<path>`; `--repo DIR` points it at a scratch
  copy. It calls a file `new` (we lack it), `clean` (we never touched it), `already` (same), `merge` (we
  edited it; 3-way merge keeps our edits, written only with apply), `conflict` (same lines touched; left
  for a hand merge), `removed` (left alone). `python -I D:\Victoria-perf\mandy_cherry.py report v2.2.1`
  is read-only; `apply v2.2.1 --only <substr>` writes the `new`, `clean` and `merge` files of the chosen
  paths only (CRLF, no git state changed, no commits); `--list` names the files. Example: `--only
  crates/leonida-gpu/src/perf_flags.rs`. Our `VICKI_` flags sit in `crates/victoria-gpu/src/perf_flags.rs`
  and other edited files; a merge keeps them (scratch test 2026-12-26: new, clean and merge of
  perf_flags.rs written, conflict skipped). Nothing is reset to take an update.
- **Mandy 2.2.1 report (`mandy_cherry.py report v2.2.1`, 1,521 changed files, 2026-12-26):** new 127,
  clean 256, already 957, merge 156, conflict 17, removed 8. Conflict files: `Cargo.lock`, `README.md`,
  `crates/victoria-gpu/src/overlay.rs`, `crates/victoria-gpu/src/pipeline/known.rs`,
  `docs/environment-variables.md`, `docs/faq.md`, `launcher/package.json`, `launcher/src-tauri`
  (`Cargo.lock`, `Cargo.toml`, `config.rs`, `pcsetup.rs`, `start_check.rs`), `launcher/src` (5 files).
  By area: `crates/victoria-gpu` new 40, clean 78, merge 16, conflict 2, already 134; `launcher/src` new
  16, clean 28, merge 68, conflict 5, removed 5; `shaders/replace` new 23, clean 56, already 303 (the fog
  march; 2.2.1's other 79 shader changes are not taken); `crates/victoria-hle` new 10, clean 21, merge
  6, already 54; `apps/victoria` new 10, clean 17, merge 7, already 43; `launcher/src-tauri` new 4,
  clean 5, merge 20, conflict 5; `crates/victoria-shader` new 11, clean 20, removed 1;
  `crates/victoria-coop` clean 8, merge 1, already 147. The report is in
  `D:\Victoria-perf\mandy_report_v221.txt` and `..._list.txt`.
- **Mandy 2.2.4 report (`mandy_cherry.py report v2.2.4 --base v2.2.2`, 802 changed files, 2026-12-28):** new 239,
  clean 477, already 6, merge 66, conflict 8, removed 6. Conflicts: `.github/workflows/anti-malware-comments.yml`,
  `Cargo.lock`, `apps/victoria/src/main.rs`, `crates/victoria-gpu/src/low_commit.rs`,
  `crates/victoria-gpu/src/nvprofile.rs`, `docs/troubleshooting-and-crashes.md`,
  `launcher/src-tauri/src/benchmark.rs`, `locales/ru.json`. By area: `native/crates` new 161, clean 231,
  removed 6; `native/pack` new 14, clean 63; `crates/victoria-gpu` new 10, clean 45, merge 7, conflict 2;
  `launcher/src` new 2, clean 31, merge 21; `apps/victoria` new 14, clean 13, merge 6, conflict 1;
  `launcher/src-tauri` new 1, clean 18, merge 6, conflict 1; new `crates/victoria-time-left` 11 and
  `crates/victoria-sooner` 8; `shaders/replace` new 1, clean 8. Report in
  `D:\Victoria-perf\mandy_report_v224_list.txt`; the 66 merges were reviewed (fork edits kept; `perf_flags.rs`
  71 -> 74 flags with `VICKI_MERGE_AROUND_TAKEN`, `VICKI_SLAB_MAKE_APART`, `VICKI_SLAB_HEAP_AHEAD`). Removals
  (left alone, not in our tree): 3 `shorter` shaders, `shorter/alike/764ca63daec9c616.txt`, `src/engine/aim.rs`,
  `src/render/antilag.rs`. Backup of the overwritten files: `D:\Victoria-perf\backups\pre224` (scratch).

## Hard rules

These rules come from Mandy's `CONTRIBUTING.md` and upstream `AGENTS.md`. They still apply here.

- **No game data, ever**: no archives, executables, carved files, shaders in any binary form (DXBC, DXIL, FSSM,
  SPIR-V, compiled pipelines), textures, audio, saves, screenshots, or logs and reports that quote them, in commits,
  issues, pull requests or test fixtures. The title's disassembled or decompiled code may be quoted. A test that needs
  a shader builds its input by hand; a test that needs the game reads `VICKI_GAME_DIR` and skips when it is unset.
  Run `python -I tools/no-game-data/check_no_game_data.py` after any file change (or pass the files): it reads the
  first bytes of each file, so it catches a renamed file the extension check in CI misses. The rules in full:
  [docs/asset-policy.md](docs/asset-policy.md).
- **No keys, decryption or protection workarounds.** If a format is encrypted, document that and stop.
- **Nothing online.** No Xbox Live or Rockstar services or domains.
- **Fix, don't disable.** Fix the cause. Do not add a skip list or hide a crash by turning a feature off.
- **No binaries or proprietary SDK files in the repository.** Root `victoria.exe`, `Victoria Launcher.exe`,
  `mods/MenyooDX12.dll`, the two D3D12 DLLs, the VISE files beside `victoria.exe` and build output are local and
  git-ignored. Keep it that way.
  Tracked `d3d12/scripts/*.ps1` files must stay tracked.
- **Do not commit, push, reset, deploy or change production data unless the user asks.** Never push
  directly to `beta` or `main`, and never merge your own pull request. Upstream PRs need a claim in the Forgejo
  coordination issue and follow `CONTRIBUTING.md`; launcher PRs need OreoFR's review or written OK.
- **Protect the user's files.** Do not delete caches, saves, logs, settings, local binaries or untracked
  work. Do not use `sudo`; on Windows use an approved elevation prompt when truly needed.

## Where things are

| Area | Files | Notes |
|---|---|---|
| Bench defaults | `crates/victoria-core/src/bench.rs`, call in `apps/victoria/src/main.rs` | Sets only unset variables: `VICKI_ALIAS_SHARE=1`, `VICKI_KEPT_MIPS_MB=256`, `VICKI_DRIVER_CACHE_TRIM=1`, `VICKI_RESIDENCY_TITLE_HEAP=1`, `VICKI_MENU=0`. Existing values win. No launcher switch. |
| Speed work (A/B loop) | `D:\Victoria-perf\` (outside the repo); source `crates/victoria-gpu/src/cardzones.rs` (card time marks, light mode), `perf_flags.rs` (`VICKI_DEEP_BARRIERS`, `VICKI_DISPATCH_SCOPES`), `barriers.rs` (narrower waits), `draw.rs` (light compute mark) | Runs through `run_test.cmd`, `set_run.py` and `flags.txt` into `runs\`; analysis with `stage0_report.py` and `compare_runs.py`. See "Speed work" below. |
| Victoria runtime | `apps/victoria/src/`, `crates/` | `first_start.rs` and `warm.rs` run shader translation and pipeline prewarm. `mods.rs` loads native mods and finds the checkout's `mods/` folder. |
| Glass launcher | `launcher/victoria-glass/src/` | `commands.rs` builds Victoria commands and parses `@progress`; `app.rs` holds state (`Preload`, `output_dock`); `pages.rs` holds pages and `preload_overlay`; `shell.rs` draws chrome; `settings.rs` loads/saves `launcher.json`; `runner.rs` starts jobs and filters env. |
| Glass framework | `launcher/rust-glass/src/` | Local copy of Victoria's `rust-glass`. `widgets/progress.rs` has `ProgressBar::bubbles`. `animation.rs` has `Spring`, `Tuning`. `widgets/dialog.rs` has the older `modal` helper. |
| Launcher assets | `assets/` | Icons, Victoria wordmark/logo and game logo. Root `assets/victoria-icon.ico` is used by the launcher. |
| Menyoo reskin | `mods/`, `menyooStuff/` | `MenyooDX12.dll` is git-ignored. `MENYOO-LICENSE.txt`, `menyooConfig.ini` (`open_key = 115`), Victoria theme, banner, font and `languages/en-VI.json` are kept. |
| Visual port | `crates/victoria-menu/src/settings.rs`, `style.rs`; `crates/larp-overlay/` (vendored Victoria v0.2.0 crate); `crates/victoria-gpu/src/overlay/{perf_view,pill,panel,perf,facts}.rs`; `crates/victoria-menu/src/{ink via settings.rs, mark.rs, victoria-wordmark.png, paint.rs, hud.rs}`; legacy `launcher/src/styles/tokens.css` | F1 paints Victoria v0.2.0's release F10 look (`larp-hle` `settings/look.rs`): plum gradient, slanted white tabs, ivory→lilac picked row with deep ink, pink switch/gauge, outlined fields, right help with pink line, boxed key hints and ghost/primary buttons; `release` module in `settings.rs` holds those colours, the `ink` palette module (`Theme::VICTORIA`) stays for the F4 trainer and other paints. F3 draws with the vendored `larp-overlay` crate itself (`Theme::VICTORIA.for_opacity(50)`, compact panel and full panel) from Mandy's numbers. `mark.rs` paints the release wordmark (`larp-overlay/assets/victoria-wordmark.png`, copied as shipped) in the F4 header. The legacy Tauri launcher's Sunset theme is retinted with the same stops. |
| Runtime packages | `dlss/`, `streamline/`, `mfg/`, `fsr/`, `dlss-nr-compat/`, `SDL3.dll` in the bench root | Local, git-ignored copies installed by hand because the glass launcher does not install the runtime packs: DLSS + DLSS-G + DLSS-D, Streamline, MFGUnlocker 1.7.3, FSR, the DLSS neural-rendering compatibility DLL and SDL3. Every SHA-256 matches `launcher/src-tauri/src/runtimes.rs`; sources and pins are in `BENCH.md`. `./victoria.exe fg-tools --json` finds them with no env var. |
| Bench extras beside the root build | `shader-replace/`, `mods/ViceHook.dll`, `controls.ini`, `licenses/ViceHook_NOTICE.txt` | `shader-replace/`, `mods/ViceHook.dll`, `controls.ini` and `mods/ViceHook.log` are local and git-ignored; `licenses/ViceHook_NOTICE.txt` is untracked fork text. `shader-replace/` is Mandy's own v2.2.0 build output (`target/shader-replace`, 381 files) beside `victoria.exe` so the loader reads it; `ViceHook.dll` (0.28.1) and `controls.ini` come from the frozen Victoria v0.2.0 release. See `BENCH.md` → Switch progress. |
| D3D12 runtime DLLs | `d3d12/D3D12Core.dll`, `d3d12/d3d12SDKLayers.dll` | Local, git-ignored, must stay beside root `victoria.exe`. Version 1.620.2.0 from the Victoria v0.2.0 package. |
| VISE | Root `xinput1_4.dll`, `vise_core.dll`, `vise.ini`, `profiles/`, `plugins/`, `scripts/lib/`, `vise-bundle.json`, `VISE-README.md`; `licenses/VISE_*.txt`; `launcher/victoria-glass/src/mods.rs` (`vise_dir`, `scan_vise`, toggles), `pages.rs` (VISE chip and tab) | Local, git-ignored VISE 0.9.5 from the Victoria v0.2.0 release `bin/`. `xinput1_4.dll` is imported by `victoria.exe`, so the proxy loads from the bench root beside it; the launcher's VISE paths use `vise_dir(repo)` = bench root. Details and hashes in `BENCH.md`. |
| Docs | `BENCH.md`, `README.md`, `docs/` | `BENCH.md` describes fork changes and checks. `docs/environment-variables.md` lists every `VICKI_*` variable. `docs/pipeline-recipes.md` describes first-start. |

The legacy Tauri launcher and its pnpm workspace are not used by `Launcher.bat`. Do not run `pnpm` checks for
the glass launcher. Its checks are Cargo commands.

## Build and checks

Use Git Bash on this machine. Paths in commands use `/d/...` style. Keep the exit status; do not hide a
failed check behind a pipe.

### Glass launcher

```sh
cd /d/Victoria-Mandy-Bench/launcher/victoria-glass
CARGO_TARGET_DIR=/d/Victoria/launcher/victoria-glass/target cargo test --locked
CARGO_TARGET_DIR=/d/Victoria/launcher/victoria-glass/target cargo build --locked --release
```

The release build takes about 2 to 3 minutes. After a successful build, copy the exe to both places and
check the timestamps:

```sh
cp /d/Victoria/launcher/victoria-glass/target/release/victoria-glass.exe /d/Victoria-Mandy-Bench/"Victoria Launcher.exe"
cp /d/Victoria/launcher/victoria-glass/target/release/victoria-glass.exe /d/Victoria-Mandy-Bench/launcher/victoria-glass/target/release/victoria-glass.exe
ls -l --time-style=long-iso "/d/Victoria-Mandy-Bench/Victoria Launcher.exe" /d/Victoria-Mandy-Bench/launcher/victoria-glass/target/release/victoria-glass.exe
```

`launcher\build-exe.cmd` is the portable path: it builds into `launcher/victoria-glass/target` and copies
the result to the root. Use it when `/d/Victoria` is not available or when you want the local target folder.
A separate `CARGO_TARGET_DIR` is faster for repeat builds but must still be copied back to both paths.

Do not claim a UI change looks right unless you opened the launcher and looked at it. If the UI was not
opened, say so in the final report.

### Victoria runtime

```sh
cd /d/Victoria-Mandy-Bench
cargo test -p larp-overlay
cargo test -p victoria-gpu overlay::
cargo test -p victoria-menu
cargo test -p victoria-core bench
cargo test -p victoria --bin victoria mods::
cargo check -p victoria --bin victoria
cargo build --release -p victoria
cp target/release/victoria.exe victoria.exe
```

Run `cargo test -p larp-overlay` and `cargo test -p victoria-gpu overlay::` after any change to F3
(`crates/larp-overlay`, `crates/victoria-gpu/src/overlay/`); they cover the vendored HUD crate and Mandy's
`PerfView` adapter, sampler and CPU facts. Run `cargo test -p victoria-menu` after any change to the F1 menu
(`settings.rs`, `style.rs`), the F4 trainer or the wordmark painting; it covers the F1 layout and paint, the
legacy F3 `hud` paint, the F4 trainer and the `ink` palette. Run only the smallest test that
covers the changed logic while editing. Run the build and copy when the root `victoria.exe` must include the
change. The root exe is git-ignored. Do not run the full workspace suite unless the change crosses many
crates or the user asks.

### Data check

Run this after any edit, including docs and agent files:

```sh
cd /d/Victoria-Mandy-Bench
python -I tools/no-game-data/check_no_game_data.py
```

## Preload and prewarm notes

`victoria.exe first-start <game exe>` runs two very different stages. Do not compare their raw numbers.

- `@progress shaders <made_kb> <all_kb>` counts **kilobytes of shader files**. On this PC
  `shaders.rpf` is 411,695,600 bytes, so `all_kb` is 402,046. This stage is fast. The overlay shows
  `... of 402046 KB of shader data`. Mandy v2.2.0 translates the shaders again at its first start; copy the
  number from that run's log if it differs.
- `@progress pipelines <made> <all>` counts **host pipelines**. On this install with v2.2.0 the list is
  100,321 pipelines (v2.1.4 had 94,947: `known-pipelines.bin` 94,388 plus `learned-pipelines.bin` 559;
  shipped recipes 94,156).
  Each pipeline is a real GPU compile. This stage is slow and can take tens of minutes on the first
  complete warm. The overlay shows `... of 100321 pipelines`.
- Every `first-start` translates `shaders.rpf` into the cache before the note check (`Steps::shaders`, about
  1 s warm), so the preload overlay always shows the shaders stage. A start with nothing to make prints
  `pipelines: <prewarmed> of <known> prewarmed for this translation and driver; <n> not made ...` before
  `nothing to make`. The game log has `prewarmed=` and `prewarm_of=` on `title pipelines known from earlier
  runs`, `pipelines: every queued one is made` and `pipeline blobs ...`. `made from their blob N` is only the
  pipelines that run used; the prewarmed ones it did not need were passed over.
- A new translation or driver mark starts the list again. The marks are stored in `warm-done.txt`.
  Made pipelines are recorded as they finish, so a stopped preload keeps its progress and the next run
  resumes. The blob-store and driver-blob steps run after the compile pass. A v2.2.0 first start removes
  the files an earlier version made once the list is whole.
- On this PC during the first complete warm, the pipeline stage runs at roughly 20 to 35 pipelines per
  second with 10 workers on an RTX 2080 Ti. A growing `warm-done.txt` means it is working, not stuck.
- Preload commands from the glass launcher:

  ```text
  preload: victoria.exe first-start <game exe>            (env VICKI_LAUNCHER=1)
  play:    victoria.exe run <game exe> --execute --console series-x|series-s --first-start-tried -- -skipToIIS
  ```

  The launcher clears inherited `VICKI_*` variables, sets `VICKI_GAME_DIR`, `VICKI_DATA_DIR`,
  `VICKI_CACHE_DIR`, `VICKI_LOG=info`, `NO_COLOR=1`, then applies the **Advanced** variables last.
  `VICKI_D3D12_DRED=1` is added for diagnostic starts. With prewarm off, `run --execute` does first-start
  itself in the console window.

Read-only inspection while a preload runs:

```sh
P="$LOCALAPPDATA/Victoria/cache/pipelines"
wc -l "$P/warm-done.txt"
awk '{print $1}' "$P/warm-done.txt" | sort | uniq -c
cat "$P/recipes-done.txt"
tail -5 "$P/warm-children.log"
ps -W | grep -i "victoria\|victoria"
```

`recipes-done.txt` uses `started <id>`, `done <id>` and `failed <id>`. Do not edit these files by hand.
Do not start a second preload or the game while the preload runs. Do not run a real preload just to test
a UI change unless the user asks.

## Upstream rules that still apply

When preparing a change for upstream Mandy (`clearfieldswimming.com/victoria/mandy`), read
`CONTRIBUTING.md` and the upstream `AGENTS.md` from git (`git show v2.2.0:AGENTS.md`) first.

- Claim the work in the Forgejo coordination issue before opening a PR. Check open issues and PRs first.
- Never push directly to `beta` or `main`. Every change goes through a branch and a PR.
- State the shader cache impact: `NONE`, `PARTIAL` or `FULL`. A translator change may make players
  translate or compile again.
- Register new translator modules in `victoria_shader::sources()`.
- Keep compiled pipelines scoped per card and driver (`crates/victoria-gpu/src/pipeline/blobs.rs`).
- Keep vendor workarounds gated (`is_amd()`, `on_wine()`). Do not change NVIDIA Windows behavior for an
  AMD or Wine workaround.
- A new `VICKI_*` switch needs a line in `docs/environment-variables.md` and a plan to make it default
  or remove it. Do not invent switches that Mandy does not have.
- Public text calls this version "version 2" or "V2". Report AI assistance, models, tests, GPU and driver
  in the PR, and have a separate read-only reviewer check the diff.

## Working style for agents

- Read `BENCH.md`, the module's `//!` documentation and the relevant docs before guessing. Quote the file
  and line for a claim, or call it a hypothesis.
- Batch searches and reads. Keep one writer per file when work is split across agents. Give a read-only
  reviewer the full diff before finishing a multi-file change, and fix real findings.
- Never claim behavior you did not see. A build or unit test does not prove the live launcher or game
  works. Say what was not run: UI not viewed, game not started, preload not finished, GPU test ignored.
- Keep temporary files in the system temp folder, not in the repo or next to the game. Remove them when
  done.
- The final reply should be short and in the user's language. State what changed, what passed, what failed,
  and what was not checked.
- Roles and playbooks: `agents/README.md`. Start a chat with `agents/workflows/session-start.md`; close it with
  `session-end.md`. The vault (`D:\vicki\10 Bench\`) is the memory; see "Agent system and the second brain" above.

- **VR stage 2: Classic first-person stereo view (2027-01-01 UTC):** `crates/victoria-vr` now opens a LOCAL space, two eye swapchains (recommended, largest side <= 2048 px, R8G8B8A8_UNORM_SRGB preferred) and submits an OpenXR projection layer (`xrLocateViews` -> `XrCompositionLayerProjection`); `stereo.rs` + `vrstereo.hlsl` (trimmed larp-vr GPL-3.0-or-later port, FXC `D3DCompile` cs_5_1, `CS_Splat`/`CS_Warp`/`CS_Clear`, cached splat/eye textures) depth-warps the frame into both eyes; head pose/FOV and camera rotation shared through atomics. Classic feed: `dlssfg::dispatched` copies depth when VR is on, `dlssfg::vr_inputs()` peeks `SUBMITTED` (depth copy, render size, planes, fov, inverted), `Host::present` copies colour + depth into the ring via `begin_frame_stereo(DepthCopy, FrameMeta)`; worker computes larp-vr stereo constants (`tw/th` from frame FOV/aspect, eye tangents, IPD from eye positions, k/cap, rot = residual of camera yaw/pitch to head pose, roll_rad, flags). `apps/victoria/src/vr_cam.rs` hooks `CViewportGame::PropagateFromCamFrame` (`Hooks::vr_cam`, RVA `0x04A2_47E0`, prologue `41 56 56 57 53 48 83 EC 48`) turning the camera basis with head yaw/pitch, setting `camFrame+0x50` FOV to 70-110 deg from the headset (only when game lens >= 30) and zeroing DoF at `+0xA0`, reporting the applied angles back (`note_camera_rotation`); `run.rs` forces first person on and installs the hook when `VICKI_VR` is on. Native stays stage 1 (`begin_frame_copy` -> quad layer). Docs: `VICKI_VR` row, credits, `native/docs/PC_RENDER.md`, `BENCH.md`, launcher VA/VR caption. Limits: no 6DoF, controllers, recenter, HUD/UI planes or aiming/auto-focus passes; whole composed frame is warped; frame-gen present paths still bypass VR; menus keep last depth; not run in a game or headset.
- **G29 Vice + VR per-display-frame reprojection (2027-01-01 UTC):** `mods/G29Menu.asi` + `G29-Vice/runtime/{SDL3.dll,G29SdlRuntime_3_4_22.dll}` (G29 Vice v0.1.0-beta, upstream `README.md`/`NOTICE.md`); launcher `G29_MAPPING` + `base_env` routes `VICKI_SDL_PATH`, `VICKI_NATIVE_SDL_PATH`, `SDL_GAMECONTROLLERCONFIG` to it when both files exist (Advanced wins); Classic/Native SDL binders treat the adapter's missing exports as optional (`Api::identify` fallback); `victoria-vr` warps the cached splat every display frame with the full rotation to the live predicted view and submits that pose, CAS sharpening 0.35, frame generation off in VR on both engines; `launcher.json` `advanced` cleared (backup `.before-vr-fix-20270101`). Tests: launcher 87, `victoria-vr` 15, HLE SDL 8, Native SDL 12 passed (1 ignored); real G29 through bench runtime lists `G29 Driving F3` with panel mapping magic `0x47323902`. Built and copied 2027-01-01 UTC: `victoria.exe` 50,795,520 B `0d99b195...`, `victoria_native.dll` 28,776,448 B `d39421c7...`, `victoria-native.exe` 903,680 B `f1d39d8d...`, `Victoria Launcher.exe` 14,460,416 B `792d8bb4...`. No game start with the wheel and no headset run. Details: `BENCH.md`, `docs/controls-and-input.md` section 4, `docs/credits.md`, vault.
- **F3 freed for the G29 panel (2027-01-01 UTC):** Victoria's frame-rate panel default moves from `F3` to `F9` in both engines (`crates/victoria-hle/src/modules/gameinput/mouse.rs` `panel_key` text and `FUNCTION_KEYS` panel `0x78`; native menu takes the table at build time; `crates/victoria-gpu/src/overlay/perf.rs` `KEY` `0x78`). `G29Menu.asi` hardcodes `F3`; it was under `plugins\` (not loaded by ViceHook) and was copied to `mods\G29Menu.asi`. Tests: HLE mouse 134 passed (1 ignored), Native menu controls 17 and key-binding 1 passed. Rebuilt Classic `victoria.exe` 50,795,520 B `da79ca57f8b6b8c9c1afa8a7cc618aaa36b4cf04098a6d3328db5f05b737f5e7` and Native `victoria-native.exe` 903,680 B `5c8e09dc81a4c067d8d0832da5f102f562558e5c4a07143fedd08ca8fc37a4b5` / `victoria_native.dll` 28,776,448 B `477001f2b27878294799ef7c0313e42ba1e20bb4c09d18948bd8245d9273a416`; data check exit 0. No game run.
- **F11 frame-rate panel; G29 SDL loader fix (2027-01-01 UTC):** user test showed `F9` is Menyoo's Spooner key and `F3` did nothing; panel default moved to `F11` (`0x7A`) in `crates/victoria-hle/src/modules/gameinput/mouse.rs` and `crates/victoria-gpu/src/overlay/perf.rs` (F4 is the trainer key). G29 panel failed because native log showed `G29-Vice\runtime\SDL3.dll was not loaded ... os error 126`: the adapter needs `G29SdlRuntime_3_4_22.dll` beside it, so both SDL loaders now fall back to `LoadLibraryExW` with `LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS`. Native ignored SDL test with the G29 runtime passed and listed the wheel; `ViceHook.log` had shown `plugin G29Menu.asi loaded` / `[G29] F3 profile not active, menu idle`. Tests: HLE mouse 134 passed (1 ignored), Native menu controls 17 + key-binding 1 passed, native SDL ignored test 1 passed. Rebuilt Classic `victoria.exe` 50,795,520 B `9ec9c7bf23132963ed843f62ee7d90c1540d445e36dea38a04a836cf2f6e557e`, Native `victoria-native.exe` 903,680 B `45c04a6ee8c6ef5a9af6d667aa734b7676598f54d348e5834df12e5c4b646ea1`, `victoria_native.dll` 28,775,936 B `d745bee4340ffcc6ac709801373ad3b9f7d6c7f16b5fa48975728207d87b7f37`; data check exit 0. No game run.

- **G29 real gearbox hook + English Victoria panel (2027-01-01 UTC):** `mods/G29Menu.asi` is now a local modified G29 Vice build (source `G29-Vice/src-victoria/`, backup `D:/Victoria-perf/backups/G29Menu.asi.pre-victoria`): `src/menu/gearbox.rs` hooks the gearbox update at game base + `0x5199c60` for build `1794606036` (pins `highest`/`lowest` to the held H-shifter gear during the call, restores them on return, drive state 3 for clutch/neutral, reverse throttle sign), with ring-buffer/score gearbox detection, fallback to the old simulated transmission, and `unloadHandlerRegister` cleanup; `src/menu/display.rs` and `menu.rs` draw an English panel in Victoria colours (palette from `crates/victoria-menu/src/settings.rs`). Built with `G29-Vice/src-victoria/build.ps1 -Test` (36,352 B, `b0338552...`, no warnings); hook approach credited to Leonida ShiftWorks (MIT) and Wheel Bridge (GPL-3.0) in `G29-Vice/VICTORIA.md` and `docs/credits.md`. Not checked in game yet.

- **Rounded Menyoo-style G29 panel + force feedback (2027-01-01 UTC):** user asked for a rounder panel more like Menyoo and real force feedback instead of static. `src/menu/display.rs` redrawn in the Menyoo DX12 Victoria theme (`menyooStuff/Themes/Victoria.ini`: BG 197,96,153,238, title 220,42,148, selection 74,49,112, breaks 255,184,223, accent 255,79,168, text 251,244,255) with rounded `drawPoly` window, gradient title bar and three accent stripes, rounded LIVE badge, section breaks, rounded bars and gate tiles, purple highlighted mode row and rounded footer (ViceHook 0.28.1 `drawPoly`/`drawLine`/`drawTextFont`/`getTextWidth` resolved with `GetProcAddress`). New `src/menu/ffb.rs`: DirectInput worker thread with its own hidden STATIC window, G29 `046D:C24F` by product GUID, exclusive cooperative level (`9`, fallback `5`), format from `GetdfDIJoystick()`, autocenter off, gain 10000; Spring, Damper, two periodics (engine; road/limiter) and a one-shot gear jolt, 1 s lifetime renewed every 250 ms, stopped when inactive (no driver, telemetry offline, game not foreground, stamp older than 500 ms), on unload and DllMain detach; no DirectInput calls on the game thread. Model: spring 0.16–0.78 by speed/cornering cut 50 % by side-slip, damper 0.10–0.46 by speed, engine sine 20–90 Hz from RPM (15 Hz overrev), road 24–34 Hz, limiter 15 Hz/900, shift jolt 26 Hz 750+1500×throttle (max 2200) for 110 ms, 0.3 s fade-in. `vehicle::motion` returns forward/side tenths km/h for slip; `menu.rs` publishes telemetry per tick. Local `memcpy`/`memset` added in `menu.rs` (no CRT). Built with `G29-Vice/src-victoria/build.ps1 -Test` exit 0, no warnings; model tests passed, SDL skipped. Plugin `mods/G29Menu.asi` 58,368 B sha256 `4f49bb509749a73eeaf1f261e999193d3deb42f03b899722930f916b31753700` (imports dinput8.dll `DirectInput8Create`/`GetdfDIJoystick`), backup `D:/Victoria-perf/backups/G29Menu.asi.pre-ffb`, source copied to `G29-Vice/src-victoria/`. Outside the game, a DirectInput probe on the G29 with a hidden window returned S_OK for cooperative level, autocenter off, gain, Acquire, CreateEffect, Start, Stop and StopAll. Not checked in game: panel look and FFB feel.

- **G29 plugin load fix (2027-01-01 UTC):** user screenshot showed the old green Portuguese panel. `mods/ViceHook.log` had `plugin G29Menu.asi did not load (Windows error 127)`; `vise.log` showed VISE loaded the old upstream plain ASI from `plugins/G29Menu.asi`. Causes: `CreateWindowExW` and `DestroyWindow` were in the `kernel32` raw-dylib block in `src/menu/ffb.rs` (they belong to `user32`), and the stale `plugins/G29Menu.asi` was still loaded by VISE. Fix: moved both declarations to a `user32` block; moved `plugins/G29Menu.asi` to `D:/Victoria-perf/backups/G29Menu.asi.plugins-old`. Rebuilt `build.ps1 -Test` exit 0, model tests passed, SDL skipped. Deployed `mods/G29Menu.asi` 58,368 B sha256 `727d4347671a0cc4cb9ef73739de95d9cb632ef2f5c61b4860793e02f892ad49`, all PE imports resolve; source copied to `G29-Vice/src-victoria/`; docs and vault updated; `python -I tools/no-game-data/check_no_game_data.py` exit 0. No game run: rounded panel and FFB still not seen live.

- **G29 live Victoria gradient panel (2027-01-01 UTC):** user screenshot showed the panel loaded, but the flat pink ground looked bad; user asked for a live gradient in Victoria colours. `src/menu/display.rs` ground redrawn as a dark plum-to-purple live gradient (112 rounded `drawPoly` strips, `GetTickCount` phase): a magenta/violet band drifts up and down, peak blend 0.46 for text contrast; pink hairline ring, animated pink-magenta title bar with text shadow, white labels, vivid pink bars on dark tracks, dark H-shifter card with pink active tile, purple gradient mode row, dark footer band; no green. Rebuilt `build.ps1 -Test` exit 0, model tests passed, SDL skipped; deployed `mods/G29Menu.asi` 60,928 B sha256 `61ba1667d9bfa6ef9d83642771685f088a2f56e317641535ff7ed4210593ac16`; source copied to `G29-Vice/src-victoria/`; docs and vault updated; data check exit 0. No game run: gradient panel not seen live. The `force feedback unavailable: G29 not found` log line was from testing without the wheel plugged in.

- **G29 panel alignment and slice fix (2027-01-01 UTC):** user screenshots showed slivers on rounded shapes, gradient seams/banding, H-shifter bottom-row tiles touching the card edge, and tight NO SIGNAL padding. `src/menu/display.rs`: `rounded_k` top-left arc loop reversed (was self-intersecting; Python outline check 0 self-intersections), gradients rebuilt as 1-unit strips with 1.25-unit overlap (666 ground strips, 84 header), H-shifter card 120 tall with rows at y 318/374 and 14-unit margins, gate line y 346 spanning x 162–354, pixel grid aligned to tiles, opaque card/tile/track fills, NO SIGNAL pill 98 wide with text at x 297, bars 150 wide. Rebuilt `build.ps1 -Test` exit 0, model tests passed, SDL skipped; deployed `mods/G29Menu.asi` 60,416 B sha256 `5017ea6518d6dfccb5ba0c46a2c2754eeb9d82908fb3ff615cba4541a4b254a7`; source copied to `G29-Vice/src-victoria/`; docs and vault updated; data check exit 0. No game run: fixed panel not seen live; an offline preview showed the layout clean.
