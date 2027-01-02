# The native engine (experimental, off by default)

`native/` is a second engine beside the usual one. The usual engine answers the game as the console's Direct3D would, call by call.
This one takes the place of the game's own drawing functions and records Direct3D 12 itself, from the state the game keeps in
memory. It is a workspace of its own: nothing in `crates/` or `apps/` depends on it, and `cargo` at the top does not build it. It takes Victoria's menus from there
(`crates/victoria-menu`, `victoria-core`, `victoria-game`) the trainer's actions (`apps/victoria/src/game_actions`) and the session with friends
(`crates/victoria-hle/src/online.rs`).

`VICKI_NATIVE=1` asks for it. Whenever something is missing, `victoria.exe` says why in one line and the usual engine starts.

## In the launcher

PLAY has the row "ENGINE" ("Usual" / "Native (experimental)"), and SETTINGS › Game & console the same row, wherever `native\victoria-native.exe`
lies beside `victoria.exe`. It is off until the player turns it on, in a box that says what is missing, what the first start costs and where the
copies of the saves are. The launcher then sets `VICKI_NATIVE=1` for PLAY and "Compile only" (never for the questions it asks or the
benchmark). A `VICKI_NATIVE` typed in the advanced options goes over it.

What it reads of `victoria.exe` (`launcher/src-tauri/src/native_engine.rs`; a test compares both sides):

| Line | Means |
|---|---|
| `native engine  asked for (VICKI_NATIVE=1)` | it is started |
| `native: the game's shaders are made ready for this card…` | `render.pack` is made |
| `@progress shaders <done> <all> <seconds left>`, `@progress pipelines …` | the bar under PLAY, the one form there is. `make-pack.exe` and the game's process say it with `VICKI_LAUNCHER=1`; `victoria-native.exe play` hands the first one's lines on without a time, for how many pipelines come after it is not known there (but where the `pipelines` folder was deleted by hand). What the steps took is kept in `preparation-times.txt` in this engine's cache folder, which goes with it when that is cleared |
| `native: the game begins` | play counts from here |
| `native: the game ended with exit code: <code>[: <why>]` | a crash of this engine: its report is titled "Native engine: …" |
| `native engine  not used: <why>. The usual engine starts (VICKI_NATIVE)` | a notice with the reason; the ENGINE row stays on PLAY, so Usual can be chosen again |

STOP ends the game's processes (`victoria.exe`, `victoria-native.exe`, `victoria-native-game.exe`) at once. Everything this
engine starts ends with `victoria.exe`, however that one ends.

## What is there

| Folder | What |
|---|---|
| `native/apps/game` | `victoria-native.exe` (`play`, `card`, `pc-program`) and `victoria_native.dll`, the library the game's program begins in |
| `native/crates` | the engine: `-pc` (drawing, system, settings), `-input`, `-sound`, `-loader`, `-game` (the tables of 1.0.2.1), `-recipes` (our list of pipelines as its own), and small ones |
| `native/pack` | what turns the game's shaders into programs for the player's card (`make-pack.exe`). **Nothing else depends on it** but the build of `-pc`, which compiles the seven programs of the lamps' shadows from its `shaders/replace`: it is a program that is run, and `render.pack` is what it leaves. With those sources in place the folder can be replaced |
| `native/docs` | how it works: `PC_RENDER.md`, `PC_SYSTEM.md` |
| `native/NOTICE.md` | where the source comes from, and the licences |

## Building it

Rust as in `rust-toolchain.toml`, a C compiler (Visual Studio's), and `dxc.exe` of the Windows SDK (or `DXC=<path>`).

```powershell
cd native
cargo build --release
```

For a release, `scripts\build_native.ps1` builds them without a path of whoever built them, and `launcher\scripts\make-release.ps1 -Native <folder>` takes them.

Then put these beside `victoria.exe`, in a folder `native`: `victoria-native.exe`, `victoria_native.dll`, `make-pack.exe`, and
`D3D12\D3D12Core.dll` (the same file as in `victoria.exe`'s own `D3D12\`; version 1.620). `VICKI_NATIVE_FOLDER` names another folder.

## A start

`victoria.exe run <game> --execute` with `VICKI_NATIVE=1` runs `victoria-native.exe play <game>`, which looks at each of these in turn:

1. its files are there; 2. the game is version 1.0.2.1; 3. nobody plays with these saves; 4. the card has shader model 6.6, resource
binding tier 3, tiled resources tier 2, mesh shaders and enhanced barriers; 5. the disk has room (11 GB the first time);
6. `render.pack` is made once for this kind of card; 7. the game's program is made into one Windows starts; 8. it runs.

What pipelines to make before play comes from `pipeline-recipes.bin` beside `victoria.exe`, turned into this engine's own list
(`native/crates/victoria-native-recipes`) at every start. The launcher says how far they are, and the game begins when all are made. (Started without the launcher, a window says so.) Without
that file the game plays, stutters at first, and knows more at the next start.

| Where | What |
|---|---|
| `<cache>\native\program` | `victoria-native-game.exe`, `render.pack`: **made of the player's own game. Never to be shared, zipped or uploaded** (`victoria zip-logs` leaves out anything that begins like them) |
| `<cache>\native\pipelines`, `dstorage`, `images` | what can be made again |
| `<cache>\native\logs\native.log` | the log |
| `<data>\7952987A\settings.ini`, `menu_style.ini`, `controls.ini` | the player's settings and keys, for both engines: the launcher and the F1 menu of whichever plays write them, in Victoria's words, and both read them at every start. There is no copy that could go over them |
| `<data>\7952987A\native-settings.ini` | what only this engine has an option for. What it says of anything Victoria's files have does not count |
| `<data>\7952987A\saves`, `storage` | the same saves as the usual engine. Only one of the two can have them open |
| `<data>\7952987A\saves-before-native\saves-<date>` | the saves as they were before a start with this engine, copied when they are not those of the newest copy: the very first copy, and the five newest. Without a copy this engine does not start. The launcher does not list these copies; they stay in that folder to put back by hand |

## The game itself, mods

What the usual engine does to the game itself, picture aside, is done here too, from the same source (`native/crates/victoria-native-usual`, whose `build.rs` takes the
files of `apps/victoria/src` and `crates/victoria-hle/src`): its fixes of the game's crashes and faults, each with the switch it has there (`VICKI_USUAL_FIXES=0`
leaves all out), « Quit game » in the pause menu (`VICKI_QUIT_ENTRY`), and where the photos of the game's camera go (`VICKI_PHOTO_DIR`, `VICKI_PHOTOS`).

Further changes of this engine's own to the game, each with a switch that leaves the game as it was:

| Switch | Without it |
|---|---|
| `VICKI_NATIVE_PHASE_QUEUE_WAIT=0` | a recording job waits for room when 128 of them wait already; the game itself loses it and ends half a minute later |
| `VICKI_NATIVE_QUEUE_PUT_YIELD=0` | a thread that waits for its turn at one of the game's queues lets others go first instead of keeping its processor busy |
| `VICKI_NATIVE_STEADY_PLACES=0` | a place far from the player that the game's scripts name every now and then stays loaded in between, instead of coming and going in that beat |
| `VICKI_NATIVE_ONE_HAND=0` | one thread at a time brings an animated object up to date |
| `VICKI_NATIVE_RENDER_AMD_FIRST=0` | with one of AMD's cards what is missing is compiled before the game opens the card: AMD's driver keeps nothing of it otherwise |
| `VICKI_NATIVE_OBJECT_ROOM=0` | room for 3,000 of the world's objects in full and for 60,000 things by name; the game has 1,500 and 40,000, and ends itself when they are used up |
| `VICKI_NATIVE_HOST_CACHE=0`, `=<MiB>` | textures that leave a full card wait half a minute in the PC's memory, a quarter of it at the most |
| `VICKI_NATIVE_FETCH_BACK=0` | textures Windows moved out of the card's memory are laid into it again when there is room (not on Intel's cards, unless it is `1`) |
| `VICKI_NATIVE_OVER_GOES_FIRST=0` | pictures a frame no longer uses leave a full card before its textures do |
| `VICKI_NATIVE_DRAW_AT_ONCE=0` | what is drawn for the first time is there at once, not a frame or a few later |
| `VICKI_NATIVE_PIECES_STAY=0`, `=1`, `=<MiB>` | with one of AMD's cards up to 3 GiB of the game's memory stay in reach of the card from when they are new; 1: all, 0: none |
| `VICKI_NATIVE_RENDER_RAYS_WAIT=0`, `=1` | with one of AMD's cards work whose structure for rays is not built yet is left out until it is |
| `VICKI_NATIVE_RENDER_RAYS_UNNAMED=0`, `=1` | with one of the RX 6000 cards work that names no structure for rays is left out, too |
| `VICKI_NATIVE_FAST_SIM=1` | a trial, off by itself: what is far or unseen is simulated less often |

Mods are looked for in the same folders. Lua mods have all they have with the usual engine ([lua-modding.md](lua-modding.md)).
`.dll` and `.asi` files are loaded once this engine is in place. One that changes a function of the game's which this engine does itself has no effect there: the log
names the mod and the function. Loaders beside `victoria.exe` (`winmm.dll`) are loaded too, but for MFG Unlocker and OptiScaler.
(On an RTX 20 or 30 the launcher's option **MFG Unlocker** has this engine load that mod itself, before NVIDIA's Streamline: `native/docs/PC_RENDER.md`.)

## Measuring

The log has, every five seconds: `… fps, … ms a frame, the longest … ms`, with what the game has of the card's memory, what Windows
gives it, and what lies beside it in ordinary memory; the long frames and why; and, whenever it is so, `OVER THE CARD'S BUDGET by …`
with what takes it. Once a minute, and whenever it changes, `runs as: …` says what it **really** runs with: the console's settings, the
output, the upscaler with its preset and the size drawn, rays, ray reconstruction, generated pictures, and how much is streamed.

The same conditions as our other measurements:

```powershell
$env:VICKI_NATIVE = "1"
$env:VICKI_NATIVE_CONSOLE = "series-x"
$env:VICKI_NATIVE_RESOLUTION = "2560x1440"
$env:VICKI_NATIVE_UPSCALER = "dlss"
$env:VICKI_NATIVE_UPSCALER_SCALE = "quality"
$env:VICKI_NATIVE_DLSS_PRESET = "K"          # its own choice goes by the quality and the card
$env:VICKI_NATIVE_RAY_TRACING = "hardware"
$env:VICKI_NATIVE_RR = "off"
$env:VICKI_NATIVE_FRAME_GENERATION = "off"
```

The performance overlay (F11) shows how the game runs, as with the usual engine. `VICKI_NATIVE_SCENE=<file>` plays a script (`native/docs/scenes`).

## Rows of the F1 menu that only this engine has

| row | where | values, the first by itself | variable |
|---|---|---|---|
| Smoother fog and smoke | Quality, Water and fog | off, on | `VICKI_NATIVE_FOG_FILTER=0/1` |
| Smoother water reflections (nothing with Ray Reconstruction) | Quality, Water and fog | off, on | `VICKI_NATIVE_WATER_FILTER=0/1` |
| Processor cores (grey without two parts of six cores or more, and on Wine) | Advanced, If something goes wrong | Windows decides, one part | `VICKI_NATIVE_CORES=free/ccd` |
| Frame rate line (grey: nothing draws it yet) | Display, the menu's section | none yet | none yet |

A change counts at once and is kept in `menu_style.ini` under the row's key (`fog_filter`, `water_filter`, `cores`); what is kept there goes before the
variable. A row left at its default shows that default, whatever the variable says. Choosing the default again removes the key: the
variable counts again at the next start.

## What it does not have

Achievements, and any version of the game but 1.0.2.1. Playing with friends is there (F1 > Online, [online.md](online.md)), with
players of either engine; nobody has played so yet. What the F1 menu cannot do here yet is grey and says so, and the launcher's rows say the same
(`native/crates/victoria-native-menu/src/does.rs` has the list, with what is missing).
Add-ons the player owns on a console are not recognised: the game is told there are none.
