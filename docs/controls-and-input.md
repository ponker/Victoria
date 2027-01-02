# Controls, Mouse & Keyboard, DualSense & Trainer Guide

---

## 1. Mouse & Keyboard (`VICKI_CONTROLS=auto|mnk|pad`)

Stock `victoria` only supported keyboard-as-gamepad buttons with no mouse input. Our **Enhanced Fork (v2+)** adds Raw Input (`WM_INPUT`) mouse camera look, mouse triggers, scroll-wheel cycling, PC keyboard key-cap prompts, and customizable `controls.ini` keybinds.

### Capturing & Releasing the Mouse
- In `auto`, a controller and the keyboard and mouse count at the same time: hold the weapon wheel with LB and go through it with the mouse, or hold it with its key and use the controller's stick. The prompts show the keys of whichever you used last. A stick of the controller that is pushed goes before the keys and the mouse. A key that goes down within 40 ms of a controller's button or of a push of its stick is taken for a remapper's copy of it and left out until it is let go; with `mnk` every key counts. `pad` (F1's `Gamepad only`) gives the game no key and no mouse at all; `F1`, `F11`, `F4`, `F7` and `Alt+Enter` still work.
- While captured, a sampled short button/trigger press remains available to the next current pad reading for up to 100 ms. This does not change key bindings, extend mouse movement or generate repeated presses.
- **Capture mouse:** Wait for startup shader compilation to finish, then **left-click inside the game window** (in `auto` and `mnk`, with a controller in use or not).
- **Release mouse:** Press **`F1`** (opens the settings overlay) or **`Alt+Tab`** out of the window.

- **The mouse's motion** is read as the mouse sends it, whatever its rate, and not once a frame (`VICKI_MOUSE_THREAD`): the view turns by what the hand did up to the moment the game asks, at any frame rate, a slow frame included.

### Default PC Keyboard & Mouse Bindings

The letters below are those of a US keyboard, and stand for a **place**: the ready-made layouts are under the same fingers on every keyboard. On a French (AZERTY) one you move with `Z` `Q` `S` `D`, take cover with `A` and aim with `W`; on a German (QWERTZ) one `Y` and `Z` change places. The keyboard is the one Windows has for the game's window, and changing it while you play (`Win` + `Space`) takes the keys along. `M` stays `M`, for the map. `F1` → Keys and the key caps show the letters of your own keyboard (in the Stable engine the key caps on the screen follow at the next start, as for any key you change).

| Action | Default Key / Mouse Button | Xbox Equivalent |
|---|---|---|
| **Move / Steer** | `W` `A` `S` `D` | Left Stick |
| **Camera Look / Aim** | **Mouse Movement** | Right Stick |
| **Shoot / Accelerate (Gas)** | **Left Mouse Button** *(or `X`)* | Right Trigger (`RT`) |
| **Aim / Brake / Reverse** | **Right Mouse Button** *(or `Z`)* | Left Trigger (`LT`) |
| **Sprint** | `Shift` | `L3` |
| **Confirm / Accept** | `Enter` | `A` |
| **Jump / Handbrake** | `Space` | `A` |
| **Crouch / Back** | `Ctrl` / `Backspace` | `B` |
| **Melee** | `B` | `X` |
| **Interact / Enter or Exit Vehicle** | `F` or `E` | `Y` |
| **Weapon / Item Wheel** | Hold `Tab` | Left Bumper (`LB`) |
| **Next Inventory Panel** | Middle click while holding `Tab` | `LB` + `RB` |
| **Take Cover** | `Q` or middle click | Right Bumper (`RB`) |
| **Cycle Weapons / D-Pad Left-Right** | **Mouse Scroll Wheel** | D-Pad Left / Right |
| **Look Behind** | `C` | Right Stick Click (`R3`) |
| **Focus / Special** | `CapsLock` *(default; configurable as `focus` in `controls.ini`)* | Left + Right Stick Click (`LS+RS`) |
| **Phone / D-Pad** | `T` for phone, arrow keys for D-pad | D-Pad Up / Down / Left / Right |
| **Map** | `M` or `V` | View |
| **Pause** | `Esc` or `P` | Menu |
| **Victoria Settings Menu** | **`F1`** | View + Menu, or `LB` + `RB` + View (PlayStation: Create + Options, or `L1` + `R1` + Create; Create is Share on a DualShock 4). View first, then Menu (or `LB` + `RB`) within 0.1 s: F1 alone, no map behind it. View alone reaches the game 0.1 s late and stays down as long as it is held; a short press is handed back for about 0.15 s. Same for Create and the touchpad click on a PlayStation pad. Menu first, then View: the game gets Menu at once and may open its pause menu behind F1 |
| **Victoria Trainer Menu** (when turned on) | **`F4`** | Hold `LB` + `RB`, then hold Menu for about 0.4 s (PlayStation: `L1` + `R1`, then hold Options); a short press of Menu still pauses the game |
| **First-person view** (on and off) | **`F7`** | — |
| **Victoria Performance Overlay** | **`F11`** | — |
| **Borderless Window Toggle** | **`Alt + Enter`** | — |

### Function keys a mod uses too
`F1` (the settings menu), `F11` (the frame-rate counter), `F4` (the trainer menu) and `F7` (the first-person view) can be
another key from `F1` to `F12`: `F1` → Keys → Function keys, at once, or `menu_key`, `panel_key`, `trainer_key` and
`first_person_key` in `controls.ini` (`F9`, `none`). A key that already does something here is refused: `F5` and `F6` with
mouse and keyboard, `F8` where it changes the vehicle camera, the others of the four, and one bound to a control. A layout
chosen in F1 leaves them as they are, and the texts that name them name the key that is set. With no key the trainer menu still opens with the pad's buttons. The frame-rate counter is `F11` by default, so that the G29 mod below can keep `F3`.

The settings menu always has a key: Delete does not take it away, and in `controls.ini` a `menu_key` that is `none`, no
function key or not readable is `F1`. Another line on the same key gives way to it. A controller's View + Menu opens it
whatever the key, and with the game closed, taking the `menu_key` line out of `controls.ini` brings `F1` back.

### Controls profiles
`F1` → Keys lists every key: choose one, press Enter, then the key to use; it works at once. Its first row is the **Layout**. **Classic PC** is the default above and uses the game's **Default** controller scheme. **Modern PC** is the previous built-in layout. Choosing a layout replaces every key and keeps the mouse options; changing one key makes it **Custom**.

Pressing either mouse button while `F1` waits for a key binds it, like any other key. The left button shoots and the right one aims by themselves, beside the key those two have; give one to another control and it does that alone. To swap them, bind **Shoot** to the right button and **Aim** to the left one. (A button bound to the horn, the radio, the headlights or the handbrake is taken at the wheel only, and the aircraft's keys go first in the pilot's seat, as before.)

Use `profile = classic`, `profile = modern` or `profile = custom` in `controls.ini`. A file with an older or unknown profile name is recognised by its layout: the Classic PC layout loads as Classic PC, anything else as Custom. Existing Classic PC preset files pick up the inventory and puzzle shortcuts automatically. Edited layouts retain their bindings. Some INI names predate the game's Default layout. For example, `sprint` sends Xbox A, `crouch` sends L3, and `reload` sends Xbox B. The table above lists what those buttons do in the game.

### Keys from another port
Several ports of the game keep their keys in a file named `bindings.ini`. `F1` → Keys → **Import keys from another port** looks for one, says where it is, how many keys it has for here and what it has that does not exist here; a second press takes them, at once. It looks beside `controls.ini` and `victoria.exe` first, so put the file there if it is not found, then in the game's folder, its data folder and each folder of `%LOCALAPPDATA%`, one level deep.

- Your `controls.ini` is copied to `controls.before-import.ini` beside it before anything is written (the copy before that one is kept as `controls.before-import.older.ini`). To go back, put it in place of `controls.ini` with the game closed; **Reset every key** and a ready-made layout work as before.
- A file that names all four ways to move replaces every key. One with a few lines changes only those.
- Taken: moving, aiming, shooting, the pad's buttons, focus, horn, handbrake, headlights, the walk key and how fast it walks (`WalkScale`), the aircraft's keys, the mouse on the right stick, `InvertY`, and `AimSensitivity`, which is the same angle per mouse count as `sensitivity` here (0.0015 there is 1.00 here).
- The buttons go to what they do under the game's **Default** controller scheme, the one Classic PC is made for: with `AutoPadLayout` on, or a file made for the Classic scheme, their `A` is the key that runs and becomes the left stick's click here. Of the lines by the game's own names (`INPUT_RELOAD = R`), those with a control here are added to it, and the aircraft's are taken.
- Not taken, and named: a key on the wheel, actions with no control of their own here (quick throw, shoulder swap, dive, drive-by aim, auto-sprint), a key that is one of this program's function keys, and `Sensitivity`, the speed of an emulated stick, which has no equal here. A line that does not read is passed over.

### Sharing `F1` settings (export / import)
`F1` → Display → **Export settings** writes every `F1` setting to `victoria-settings-export.ini` beside `settings.ini` and shows it in Explorer; **Import settings** (same tab) reads such a file chosen in the Windows file dialog and applies it through the menu's own save. The file has `[victoria-settings]` (`format`, `version = 1`), `[settings]` (the `settings.ini` options), `[menu]` (the menu's own options and start options) and `[controls]` (profile, mouse options, keyboard driving and, for a Custom profile, every binding). Unknown keys are ignored; invalid values are skipped, and the result line says how many were applied, skipped and ignored and whether some wait for the next start. Never exported or imported: folders and paths (`pipeline_cache_dir`, anything `*_dir` / path / DLL / device-like), and the memory budgets (`stream_budget`, `card_budget`), which depend on the machine. An option fixed by an environment variable or the command line is skipped.

### Vehicle Controls
- **Keyboard driving** (on by default in Classic PC, configurable with `keyboard_driving` in `controls.ini`). At the wheel, `W` / `S` are gas / brake, `A` / `D` steer, `Space` is the handbrake, and `Shift` / `Ctrl` lean.
- **No vehicle camera auto-center** (`vehicle_auto_center = 0`, or `VICKI_VEHICLE_AUTO_CENTER=0`): in a vehicle the camera stays where you left it.

- **Horn / radio / headlights** (Classic PC binds `G`, `Q` and `H`). With keyboard driving enabled, these keys sound the horn, open the radio / vehicle menu, and toggle headlights.

- **Flying** (Classic PC, in the pilot's seat only; the `flight_*` lines of `controls.ini`). The two engines do not have the same keys for it:

  | | Stable engine | Native engine |
  |---|---|---|
  | Throttle; climb in a helicopter | left click, `Num+` | `W`, left click, `Num+` |
  | Brake; descend in a helicopter | right click, `Num-` | `S`, right click, `Num-` |
  | Nose up | `S`, `Num5` | `Num5` |
  | Nose down | `W`, `Num8` | `Num8` |
  | Roll left / right | `A` / `D`, `Num4` / `Num6` | `A` / `D`, `Num4` / `Num6` |
  | Rudder left / right | `Q` / `E`, `Num7` / `Num9` | `Q` / `E` |
  | Fire | `Space`, `Num0` | `Space`, `Num0` |
  | Landing gear | `G` | `G` |

  **To take off in a plane:** in the Stable engine hold the left mouse button until the plane is fast, then hold `S` as well to pull the nose up. In the Native engine hold `W` (or the left mouse button), then `Num5` as well. The letters are places, as everywhere in Classic PC: on an AZERTY keyboard `W` is `Z`, `A` is `Q` and `Q` is `A`, so nose down (Native: throttle) is `Z`, roll is `Q` / `D` and the rudder is `A` / `E`; `S`, `E`, `D` and `G` are the same. Turn NumLock on to use the numpad. In the Native engine `W` and `S` stay gas and brake in every seat, which is why the nose has only the numpad there; give it another key in `F1` → Keys → Aircraft, one that no other control has. In the Stable engine `flight_mouse = 1` (or `VICKI_FLIGHT_MOUSE=1`) has the mouse pitch and roll.

These need build 1.0.2.1 (checked at start) and change nothing when left off.

### Puzzle drag (swipe / drag / turn minigames)
When a puzzle shows the **R** stick icon, hold **R** or **Mouse5** and move the mouse in the indicated direction. You can keep the mouse still to hold the angle, or trace a circle to turn the stick. Release the button to center it.

Classic PC uses **Mouse4** for left-stick puzzles. Both drag bindings are editable in `F1` → Keys or with `left_stick_drag` and `right_stick_drag`. The camera pauses during a drag. `stick_drag_range` (default 400 mouse counts) sets how far you move the mouse to reach the edge of the stick's range.

In an [online session](online.md), **Y** opens the chat over the game (`online_chat`): type, Enter sends, Esc cancels. The game gets none of what you type. Out of a session the key does nothing. If your own layout already uses Y, the chat has no key until you give it one. **U** (`online_accept`) takes what another player holds out to you, on the same terms.

### Customizing Keybinds & Sensitivity (`controls.ini`)
`controls.ini` is **optional** (defaults work automatically without creating it). To customize bindings or sensitivity:
1. Copy [`docs/controls.example.ini`](controls.example.ini) into your main **`Victoria\`** folder and rename it to **`controls.ini`** (next to `victoria.exe`).
2. Edit any key or sensitivity value and restart the game. Edited with the game open, the file keeps your lines when F1 changes another one.

F1 and the key caps on the screen show the signs of your own keyboard (`$` and `!` on an AZERTY one). The file has names that are the same on every keyboard, those of a US one: `Semicolon`, or the key's number (`0xDF`) where it has none.

A letter you set, in `F1` or in the file, is the key with that letter: `move_up = Z` is `Z` on any keyboard, and `profile = custom` keeps every line as it is written. Only the ready-made layouts and controls without a line go by place (a control without a line keeps its own letter when another line already has the key at its place). A `profile = classic` file therefore says `move_up = W` on an AZERTY keyboard too, and plays with `Z`; when you change one key of it, `F1` first writes the others as they are on your keyboard. A custom file from before this that still says `W` `A` `S` `D` keeps them: choose the layout again in `F1` → Keys to have it by place.

### Showing PC Key-Cap Button Prompts In-Game
With `VICKI_PROMPTS=auto` (the default) the buttons on the screen follow what you have in hand: a key, a click or a moved mouse shows the keys, a button or a moved stick shows the pad's. Until something is touched they are those of the pad connected, else the keys; with `VICKI_CONTROLS=mnk` always the keys. Mouse buttons, the mouse's movement, Space, Shift, Enter and the arrow keys are shown as drawings. To force the keys (for example with a pad plugged in), set in the launcher's Settings → Folders & Advanced variables (or your shell):
```powershell
$env:VICKI_PROMPTS = 'keys'
```

---

## 2. PlayStation DualSense / DualSense Edge / DualShock 4

Enhanced `victoria.exe` includes **native HID support** over **both USB and Bluetooth** — no third-party remappers needed!

1. **Close DS4Windows and Steam completely** before launching! Both tools intercept or create virtual Xbox controllers that conflict with native HID polling.
2. Connect your DualSense or DualShock 4 via USB or Bluetooth and start the game (launcher PLAY, or `victoria.exe run "<game_exe>" --execute --console series-s` / `series-x`).
3. **PlayStation Prompts** (`Cross`, `Circle`, `Square`, `Triangle`, `L1`–`R2`, `Touchpad`) activate **automatically** with `VICKI_PROMPTS=auto` as soon as a PlayStation controller is in use, and from the start when one is connected.
4. **Full PS5 DualSense Features** activate **automatically** whenever a PlayStation pad is connected — including pads woken from sleep or plugged in **after** `victoria` starts (build `1.0.2.1`; Xbox controllers keep stock Xbox rumble and trigger behavior while no PlayStation pad is connected):
   - **Adaptive Triggers** (`VICKI_DS_TRIGGERS=1`, default auto): byte-accurate PS5 trigger effects (`Weapon`, `Feedback`, `MultiFeedback`, `Slope`, `Vibration`, `MultiVibration`) on L2 & R2 over USB and Bluetooth. Active triggers are automatically released (`0x05`) and rumble motors stopped when the game exits so triggers do not stay stiff.
   - **R2 Vehicle Throttle Notch** & **PS5 Rumble Curve**: authentic PS5 70% R2 car throttle bump and PS5 dual-motor rumble split.
   - **Dynamic Light Bar**: follows the title's live PS5 light bar effects (e.g. flashing red/blue police lights) unless overridden via `VICKI_DS_LIGHTBAR`.
   - **Fine haptics** (`VICKI_DS_HAPTICS`, default auto), **by cable and over Bluetooth**: the PS5's own haptic sounds on the DualSense's actuators, the title's rumble in the same stream, a steady engine felt as a rumble rather than heard. By cable they go to the pad's USB audio and to no other output; over Bluetooth, to the pad's reports. A poor Bluetooth link goes down in quality, then back to plain rumble.
   - **Controller speaker** (`VICKI_DS_SPEAKER`, default on): phone, calls, GPS and police radio play on the DualSense, as on a PS5, by cable and over Bluetooth, and on the usual output too unless the pad alone is chosen. Headphones in the pad turn it off. The game's own sound leaves a DualSense that has no headphones in it, and comes back when some are plugged in; a DualShock 4's output is left as Windows has it.
   - **Capacitive Touchpad** (`VICKI_DS_TOUCHPAD`, default `auto`/`on`, USB and Bluetooth): on the world map (build `1.0.2.1`), **1-finger drag** pans the map and **2-finger pinch** zooms smoothly around the center reticle; during gameplay, deliberate **4-direction 1-finger swipes** emit D-pad taps (up/down/left/right) with deadzone and duration filtering to ignore accidental thumb brushes. Set `VICKI_DS_TOUCHPAD=map` for map pan/pinch only, `split` to also split right-half clicks to `Menu` (left half stays `View`), or `0`/`off` to disable capacitive gestures (physical click stays `View`).
   - **Not with `SDL3.dll`:** haptics over Bluetooth and the pad's speaker need victoria's own HID reader. The trigger effects and the light bar are sent by victoria's own HID reader, which only runs while pads are read through XInput. If `SDL3.dll` is in the package folder beside `victoria.exe` (or in the folder `VICKI_SDL_PATH` names) and starts, SDL becomes the pad source and reads the gamepads it recognizes, a DualSense included, and victoria's HID reader is not started, so the triggers and light bar get nothing from the game. `play.log` tells which path is active: `host pads: from SDL <version> (<path>)` means SDL, while `PlayStation pad connected` and `PlayStation pad active: ...` mean the HID reader. To get them, remove or rename `SDL3.dll`, or point `VICKI_SDL_PATH` in the launcher's Settings → Folders & Advanced (or your shell) at an empty folder. See #1083 for reading PlayStation pads over HID even with SDL present.
5. **Optional Customization** (live in **`F1 → Controls`**, or via the launcher's Settings → Folders & Advanced variables):
   - **DualSense trigger intensity** (`VICKI_DS_TRIGGER_STRENGTH`): scale adaptive trigger strength live between `Strong` (default), `Medium`, `Weak`, or `Off`
   - **DualSense light bar** (`VICKI_DS_LIGHTBAR`): switch live between `Dynamic (game)`, `Off`, `Blue`, `Red`, `Amber`, `Magenta`, `White` (or set any `#RRGGBB` hex color in env)
   - **DualSense haptics**: on or off, their strength, and **Stronger than a PS5** up to about an Xbox controller's
   - **Controller's speaker**: in the pad and on the usual output, in the pad alone, or off; the phone and the police radio apart, its volume, and the mute button to turn it off and on
   - **One strength per trigger**: aiming and shooting on foot, braking and gas at the wheel can each have their own, or follow the strength of the triggers; **Triggers always firm** adds a steady resistance where the game sets none (off by default)
   - **Light bar per character** (Jason, Lucia, with the light on Dynamic; the police lights go first) and **wanted stars** on the DualSense's five small lights (both off by default)
   - **Touchpad**: map, swipes, both or nothing, its speed, the map's way round, and the button each swipe presses, or holds while the finger stays
   - **Cable or Bluetooth** for a pad that has both, and how hard its motors shake
   - While the keyboard and mouse, or another pad, are the ones in use, a PlayStation pad gives no vibration and no trigger resistance; it does again as soon as it is pressed or moved
   - `$env:VICKI_DS_TRIGGER_RUMBLE = 'wall'` (use rigid wall instead of 28–80 Hz vibration for scalar trigger rumble fallback)
   - `$env:VICKI_PROMPTS = 'xbox'` (if you prefer Xbox ABXY icons on a PlayStation pad)

---

### Giving the pad's buttons another press

**`F1 → Keys`** has, under *Controller buttons*, a row for each button of the pad, Xbox or PlayStation, in four sets that open: on foot, at the wheel, in a boat and in the air. Each says what the game gets instead while you play. The last three follow the on-foot one until a button of theirs is changed. The game's menus, its map and F1 keep the buttons as they are, and the icons on the screen keep naming the game's own buttons.

The two paddles and the two Fn buttons of a **DualSense Edge** have a row each below them: the button each also presses, nothing until one is chosen. (Not tried on a real Edge; and not with `SDL3.dll`.)

---

## 3. Other Controllers via SDL3 (Switch Pro, 8BitDo, Generic Bluetooth/USB Pads)

Without extra files, `victoria.exe` reads pads through **XInput**, which only sees Xbox controllers (and pads that pretend to be one). A Nintendo Switch Pro Controller, 8BitDo pads in Switch/Android mode, or a generic Bluetooth gamepad can work everywhere else in Windows and still do nothing in the game.

`victoria.exe` can read those through **SDL3**'s gamepad API. It loads `SDL3.dll` at startup if the file is there; the package does not ship it.

1. Download the official Windows build from the [SDL releases](https://github.com/libsdl-org/SDL/releases): `SDL3-<version>-win32-x64.zip` (victoria is built against SDL 3.4's headers; take a 3.4.x or newer release).
2. Extract **`SDL3.dll`** only, into the package folder (next to `victoria.exe`). To keep it somewhere else, set `VICKI_SDL_PATH` in the launcher's Settings → Folders & Advanced variables (or your shell) to that folder.
3. Start the game as usual. `Victoria\logs\play.log` says which reader is in use:
   - without the DLL: `host pads: from XInput, which sees no DualShock 4 or DualSense: SDL3.dll not loaded from …`
   - with it, when a pad connects: `host pads: connected: <pad name>`
4. As with the DualSense, close Steam (Steam Input) and remappers such as DS4Windows / BetterJoy, so the pad isn't seen twice.

Notes:
- **Button prompts follow the pad as soon as it is used**, also one connected after the start. To keep one style whatever you use, set it in F1 → Controls, or in the launcher's Settings → Folders & Advanced variables: `VICKI_PROMPTS = xbox`. With `VICKI_CONTROLS` at `mnk` they stay on the keys.
- **Input starts once pipeline compilation reaches 100 %**, the same as for any pad.
- **A DualSense read by SDL gets no adaptive triggers or light bar effects** (see section 2). Leave `SDL3.dll` out if you only play with a PlayStation pad.

### Nintendo Layout: Buttons by Printed Letter Instead of Position

SDL reports face buttons **by position**: the bottom button is Xbox **A**, which on a Nintendo pad is printed **B**. So when the game shows "A", you press the button labelled B (and X/Y are swapped the same way). The shoulders, triggers, `+`/`−` and stick clicks already line up (L/R = LB/RB, ZL/ZR = LT/RT, `+` = Menu, `−` = View).

To have the printed letters match the on-screen Xbox letters instead, give SDL a mapping with A↔B and X↔Y swapped. SDL reads `SDL_GAMECONTROLLERCONFIG` from the environment when it starts, and the launcher only clears `VICKI_*` variables, so add this variable in the launcher's Settings → Folders & Advanced (or your shell) next to the other variables. It covers the **Nintendo Switch Pro Controller** over Bluetooth (`0500…`) and USB (`0300…`):

```powershell
$env:SDL_GAMECONTROLLERCONFIG = "0500b7e67e0500000920000000006803,Nintendo Switch Pro Controller,a:b1,b:b0,back:b4,dpdown:h0.4,dpleft:h0.8,dpright:h0.2,dpup:h0.1,guide:b5,leftshoulder:b9,leftstick:b7,lefttrigger:a4,leftx:a0,lefty:a1,rightshoulder:b10,rightstick:b8,righttrigger:a5,rightx:a2,righty:a3,start:b6,x:b3,y:b2,misc1:b11,`n0300b7e67e0500000920000000006803,Nintendo Switch Pro Controller,a:b1,b:b0,back:b4,dpdown:h0.4,dpleft:h0.8,dpright:h0.2,dpup:h0.1,guide:b5,leftshoulder:b9,leftstick:b7,lefttrigger:a4,leftx:a0,lefty:a1,rightshoulder:b10,rightstick:b8,righttrigger:a5,rightx:a2,righty:a3,start:b6,x:b3,y:b2,misc1:b11,"
```

- The mapping is SDL's own default for this pad with only `a`/`b` and `x`/`y` exchanged; `` `n `` separates the two lines.
- Other pads have their own GUID (the first field). Take that pad's default SDL mapping and swap the same four entries.
- Remove the line to go back to positional buttons. It is read only at startup.
- Launcher variables are kept in `%APPDATA%\Victoria\launcher.json` and stay across updates.

---

## 4. Logitech G29 Wheel + H-Shifter (G29 Vice)

The package includes the **G29 Vice** mod (v0.1.0-beta, by shiido-dev, [shiido-dev/g29-vice](https://github.com/shiido-dev/g29-vice)) for the Logitech G29 wheel, pedals and H-shifter (`046D:C24F`). Its files are:

- `mods\G29Menu.asi` — the ViceHook plugin (rounded English panel in the Menyoo Victoria theme, real manual gearbox, steering curve, force feedback). ViceHook loads it from `mods\` with the other `.asi` plugins; keep no copy in `plugins\`, because VISE loads a plain ASI from there as well. Logs `plugin G29Menu.asi loaded`, `[G29] F3 ready`, `[G29] force feedback ready: spring, damper, engine and road vibration` (or `[G29] force feedback unavailable: ... (HRESULT ...)`) and, when the hook installs, `[G29] gearbox hook ready: real manual shifting available` in `mods\ViceHook.log`.
- `G29-Vice\runtime\SDL3.dll` — the mod's SDL adapter (steering compensation and telemetry), and `G29-Vice\runtime\G29SdlRuntime_3_4_22.dll` — the real SDL 3.4.22 x64, renamed. Both files are needed.
- `G29-Vice\README.md` and `G29-Vice\NOTICE.md` — the upstream notes and credits (Portuguese). `G29-Vice\VICTORIA.md` describes this package's modified build (real gearbox hook, rounded Menyoo-style panel, force feedback, credits), with its source in `G29-Vice\src-victoria\`.

The launcher routes SDL to that folder for both engines when both runtime files are present: it sets `VICKI_SDL_PATH` and `VICKI_NATIVE_SDL_PATH` to `G29-Vice\runtime` and `SDL_GAMECONTROLLERCONFIG` to the G29 map (`leftx` = steering, `righttrigger` = gas, `lefttrigger` = brake). Advanced variables in the launcher still override them. The wheel is then read as a standard gamepad, so it drives cars, bikes, boats and aircraft like a pad; the shifter and the manual gearbox are handled by `G29Menu.asi`. The same SDL reader still lists XInput pads and other SDL pads.

1. Connect the G29 (and shifter if you have one), start the game with PLAY (Classic or Native).
2. Press and release the pedals once so the adapter initialises the axes. Keep the game's vibration setting at zero: the adapter blocks controller rumble on the G29; the plugin sends its own force feedback directly to the wheel through DirectInput (centring spring, speed damper, engine and road vibration, and a short kick on each gear change). Force feedback runs only while you are in a driver's seat, the adapter telemetry is live and the game window is in front; it stops otherwise.
3. In the driver's seat, press **F3** to open the panel. The panel has rounded corners and a live gradient ground: a dark plum-to-purple base with a soft magenta/violet band that drifts slowly up and down, a moving pink-magenta title bar, Menyoo-style section breaks, vivid pink bars, rounded H-pattern gate tiles and a rounded footer, all in the colours of the Menyoo DX12 Victoria theme (`menyooStuff\\Themes\\Victoria.ini`, which the plugin does not need at runtime). Text stays near-white on the dark ground for contrast.

| Key | Action |
| --- | --- |
| `F3` | Open or close the G29 panel |
| `M` (panel open, throttle released) | Switch automatic / manual gearbox in the driver's seat |
| `PgDn` / `PgUp` | Steering compensation −1 / +1 percentage point (starts at 22 %) |
| `Num -` / `Num +` | Centre dead zone −0.1 / +0.1 percentage point (starts at 1.5 %) |

The settings are saved in `mods\G29Menu.ini`. In manual mode, the H-shifter selects 1–6, R or N in the car's real gearbox (shifter gate: bits 0–5 = 1–6, bit 6 = R, no bit = N). Press the clutch at least 70 % to change gear; the clutch cuts drive from 18 %; reverse engages only below about 5 km/h. The panel warns and refuses an unavailable gear, reverse at speed, or an over-rev downshift. In the fallback simulated mode, press the clutch at least 70 % to engage a gear; after a stall, release the throttle and hold the clutch fully down for 0.4 s to restart.

Limits: on game build 1794606036 (Xbox Series 1.0.2.1) the plugin hooks the gearbox update at game+`0x5199c60` and pins the transmission to the gear held on the shifter; if the hook is not available (other build or check failed), it falls back to the old simulated gears through the game's throttle and brake commands, where the limiter acts at 6,800 simulated RPM. Force feedback uses DirectInput effects on the G29 and needs the wheel's force feedback enabled (Logitech G HUB installed); the game's vibration setting does not drive it. A user log showed the real gearbox hook installing (`gearbox hook ready`, `gearbox found for driver`, `manual enabled for driver`); reverse, the rounded Menyoo-style panel and the force feedback in game are not yet checked.

`F3` is fixed in the G29 mod. Victoria's frame-rate panel key is **`F11`** by default, so pressing `F3` only opens or closes the G29 panel. To use another key for the frame-rate panel, change it in `F1` → Keys → Function keys, or set `panel_key` (for example `F11` or `none`) in `controls.ini`.

To disable the mod, close the game and remove `mods\G29Menu.asi`. To stop the launcher routing SDL to the adapter, rename or remove either file in `G29-Vice\runtime`, or set `VICKI_SDL_PATH` and `VICKI_NATIVE_SDL_PATH` to another folder (for example an empty one, or the package root for the root `SDL3.dll`) in the launcher's Advanced variables.

---

## 5. Native `mods\` Loader & Trainers (WorldSmith / Z-ROX / Kerosene)

Enhanced `victoria.exe` loads `.dll` and `.asi` mods natively at startup — no `xinput1_4.dll` proxy needed:

1. Create a **`mods`** folder inside your `Victoria\` folder (`Victoria\mods\`).
2. Drop your trainer `.dll` or `.asi` (e.g., `worldsmith.dll`) into `Victoria\mods\`.
   - **VISE:** `mods\vise` is a folder of its own for [VISE](https://github.com/letilav0/VISE), which runs plugins (`vise\plugins\*.asi`) and scripts (`vise\scripts\*.luau`) and lets mods stand in for the game's textures and files (`vise\mods`). Victoria starts `vise\vise_core.dll` from there once the game is in memory, with either engine. The launcher installs it from its list, and puts such mods there when they are imported.
   - **ViceHook plugins:** a mods folder with `ViceHook.dll` in it is a ViceHook plugin folder. ViceHook loads **every** `.asi` beside it itself (its plugins, such as ViceMenu or Kerosene), from a copy in `%TEMP%` so that Insert can reload them. ViceHook hooks `GetModuleFileName` so that each copy still reports its path in the mods folder, and a plugin finds the files beside its `.asi` there. If that hook cannot be enabled, ViceHook loads the plugins in place instead. So once ViceHook has loaded, victoria leaves those `.asi` files to it instead of loading them a second time. If `ViceHook.dll` fails to load, victoria loads them itself, as without ViceHook. To have a standalone `.asi` trainer loaded by victoria alone, put it in another mods folder, such as `%LOCALAPPDATA%\Victoria\mods`.
3. **Z-ROX Controller Hold (`VICKI_TRAINER=1`):** When `VICKI_TRAINER=1` is set, `victoria.exe` maps the shared Z-ROX memory page (`0x5A52_4F58_0000`) so navigating the Z-ROX menu on a gamepad pauses D-Pad / A / B / LB / RB inputs in-game automatically.
4. Set `$env:VICKI_NO_MODS = '1'` if you want to temporarily boot with all mods disabled.

---

## 6. VR (`VICKI_VR=1`)

VR needs an OpenXR runtime and `openxr_loader.dll` (`VICKI_VR_OPENXR_LOADER`). The launcher's Desktop/VR switch sets `VICKI_VR=1`; without it nothing VR runs.

- **Headset:** the head turns the game camera (level first-person anchor: head yaw and pitch sit on the title camera's yaw; scoped lenses under 30 degrees keep the title's camera FOV) and head position moves it 6DoF along level axes (clamp +/-1.25 m). Hair and cloth groom follow the same position. Vehicles and cinematic cameras turn in place.
- **Controllers:** the OpenXR action set binds Touch, Index, WMR, Vive and simple controllers. The two grip poses (grip origin with the pointing orientation) move the character's arms, and anything the right hand holds (weapons and other props) is attached at the posed hand. Without tracked controllers, in a vehicle or under a cinematic camera, the title's own arms stay. `VICKI_VR_BODY_SIZE=0` and `VICKI_VR_WATCH=0` turn off the player-size hand scaling and the left-forearm watch bones.
- **Triggers and grips:** read by the arm and weapon code for hand finger poses and the two-hand hold (left trigger near a weapon takes it; right trigger curls the trigger finger). Controller buttons are not mapped to game actions yet; use the keyboard, mouse or gamepad for movement, firing and menus.
- **Not yet:** recenter key, HUD/UI planes, controller button mapping, weapon-calibration saving, manual reload/pump/recoil hooks.
