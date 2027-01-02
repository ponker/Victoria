# Guide for coding agents — Victoria v{{VERSION}} release folder

You are in the packaged **Victoria v{{VERSION}} Windows x64 release folder**, not in a source checkout. This
folder has no `.git`. Read `README.md`, `RELEASE.txt` and `BUILD.txt` first. This file explains what is here,
where the source lives, and what to keep safe.

Source baseline (from `BUILD.txt` and `RELEASE.txt`): `{{GITHUB_URL}}`, branch `victoria-base`,
commit `{{COMMIT}}` (release `{{TAG}}`; tag `{{TAG}}` marks the earlier build), built {{DATE}}. Mirror:
`{{GTAHUB_URL}}`. The modified G29 Vice plugin source is in `G29-Vice\src-victoria\`. Victoria follows Mandy v{{BASE_VERSION}}
(upstream https://github.com/MandyFR/mandy, https://git.getmandy.ch/Mandy/Mandy) as its base; the Victoria fork
began on Mandy v2.2.0 tag `{{BASE_COMMIT}}`.

## What is in this folder

| Path | What it is |
|---|---|
| `Victoria Launcher.exe` | Victoria's glass launcher (release build). The package entry. |
| `victoria.exe` | The packaged Victoria runtime (Mandy 2.2.x base with the Victoria fork changes). |
| `pipeline-recipes.bin` | The shipped pipeline list that the first start compiles. |
| `shader-replace\` | The compiled replacement shaders, read beside `victoria.exe`. |
| `dlss\`, `streamline\`, `mfg\`, `fsr\`, `dlss-nr-compat\`, `d3d12\`, `SDL3.dll` | Runtime packages beside `victoria.exe` (DLSS, Streamline, MFG Unlocker, FidelityFX, DLSS neural-rendering compatibility, Agility SDK 1.620, SDL3). |
| `native\` | The experimental native engine: `victoria-native.exe`, `victoria_native.dll`, `make-pack.exe`, `D3D12\D3D12Core.dll`. Off by default. |
| `xinput1_4.dll`, `vise_core.dll`, `vise.ini`, `vise-bundle.json`, `VISE-README.md`, `plugins\`, `profiles\`, `scripts\lib\` | VISE 0.9.5 loader, plugins, profiles and Lua library. |
| `mods\` | `MenyooDX12.dll` (the F4 trainer), `ViceHook.dll` (0.28.1), `G29Menu.asi` (the G29 Vice plugin), `MENYOO-LICENSE.txt`, the VISE Lua mods (`autopilot`, `example_lua`, `gate_driver`, `victoria_benchmark`, `speedometer`). |
| `G29-Vice\` | G29 Vice wheel mod: `runtime\` (`SDL3.dll` adapter and `G29SdlRuntime_3_4_22.dll`), upstream notes, `VICTORIA.md` (Victoria build notes) and modified plugin source in `src-victoria\`. |
| `menyooStuff\` | Menyoo configuration (`open_key = 115`), Victoria theme, header, font and language. |
| `assets\`, `tools\launcher_i18n\` | Launcher artwork and translations. |
| `docs\` | User documentation; start at `docs\setup-and-quickstart.md`. |
| `launcher\victoria-glass\`, `launcher\rust-glass\` | Source copy of the launcher. |
| `licenses\`, `LICENSE`, `THIRD-PARTY-NOTICES.txt` | GPL-3.0-or-later and third-party licences. |
| `RELEASE.txt`, `BUILD.txt`, `SHA256SUMS.txt` | Release record and manifest. `SHA256SUMS.txt` lists every file except itself. |

The runtime and native-engine sources are not in this package: get them from the repository at the commit
above. The launcher source is in `launcher\`; the modified G29 Vice plugin source is in `G29-Vice\src-victoria\`.

## Running it

- **With the launcher:** run `Victoria Launcher.exe`. It finds the game folder or asks for it. Saves, settings
  and caches go to `%LOCALAPPDATA%\Victoria`, not this folder. The first start prepares shaders and pipelines
  (can take about 30 minutes); later starts take seconds.
- **Without the launcher:** `victoria.exe first-start "<game>\game_scarlett_master.exe"` once, then
  `victoria.exe run "<game>\game_scarlett_master.exe" --execute --console series-x`. Switches and variables:
  `docs\environment-variables.md`.
- **Native engine:** choose *Engine: Native (experimental)* on PLAY, or set `VICKI_NATIVE=1`; see
  `docs\native-engine.md`. It is experimental and off by default.

## What to keep safe

- This package holds no game files. Never add the game folder, extracted assets, generated shaders, caches,
  saves, or logs that quote them to the package or to a share.
- `%LOCALAPPDATA%\Victoria` holds your saves, settings, logs and caches. Do not share it.
- Files written beside the exe while you play (`mods\*.log`, `menyooStuff\*.log`, `plugins\*.log`,
  `RTXMFG-*.log`, `RTXMFG-*.status.json`, `RTX40MFG-UI*.ini`, `game-folder.txt`, `mods\G29Menu.ini`) are runtime state. They are
  not part of the package and must not be committed or shared.
- Do not patch the binaries in this folder. Changes go to the source, then a new package is built with
  `tools/release/package.py` from the repository, verified with `--verify`, and published as a new release.
