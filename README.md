<div align="center">

<img src="assets/victoria-fin-transparent.png" alt="Victoria" width="320" />

# Victoria

Victoria uses the [LarpCity](https://github.com/larpcity/larp) compatibility layer to run a title from your own Xbox Series game files on Windows. Victoria does not provide game packages or keys.

## Play on Windows

Extract the whole release ZIP, open **Launcher.bat**, and choose the folder containing `game_scarlett_master.exe`. You can also open **Play-Victoria.cmd** which will bypass the launcher and open the game you point Victoria to automatically. The default config mirros Series X consoles, but you can also choose Series S for a lighter-usage profile. Install the Microsoft Visual C++ 2015–2022 x64 Redistributable if Windows reports missing runtime DLLs.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:497b821e49258e3dea42d983c64c628db105bf2527da382d1f54a8fe527e4b3a -->

- **F10** opens Victoria’s settings menu. **F9** cycles the Victoria performance HUD between Off, Compact, and Full; **F3** switches between Compact and Full (or opens Compact from hidden).
- Victoria first runs a separate preload that warms pipelines recorded in earlier runs, then starts play. A temporary game window may appear during preload. New pipelines can still compile when first encountered. Settings can disable preload; after a crash, Victoria starts Safe Mode directly.

<!-- /coderabbit-ai-generated:v1 -->
- Optional GPU SDKs go next to the runtime. See [LARP’s SDK layout](larp/README.md#running-a-source-build-in-place).
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:38667d59910c77806fc06d7b04d4f01af342d39d8a69c477517d1e0b7f9253d1 -->

- LARP settings and saves live under `%LOCALAPPDATA%\Victoria\Larp\data`. With the game closed, follow the [save migration guide](larp/docs/setup-and-quickstart.md#4-migrating-game-saves-darner--victory--foxhound--larp) to copy both `saves` and `storage`; keep the old profile and backups. Keep Mandy’s settings and caches separate from LARP.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:e6fc063a44aed2650636c4b01362b179ddc8a1149093f410fa392e7d5859ffa4 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:2c8167045346b2cb883072327b84b4d610f09a5caf750a60a158fda57bea89ce -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:b718f563760132e0fc6822a55ccebea8909327f6c04a3779281d6fa61e9560e5 -->

- Victoria's Menyoo preview uses the pink gradient and static Victoria banner. Press **F4** to open the menu. It loads from `bin/mods`; Safe Mode disables mods. Extract into a fresh folder to avoid loading an older trainer or DXGI proxy alongside Menyoo.
- The launcher's **Mods** tab manages native `.dll`/`.asi` files, VISE plugins and scripts, and Lua mods. ViceHook 0.28.1 ships as `bin/mods/ViceHook.dll` (loader only, without the ViceHook menu or extra trainers), and VISE 0.9.5 ships in `bin/` (without its menu trainer or Kerosene). MenyooDX12 remains the only bundled trainer. Put ViceHook-API `.asi` plugins in `bin/mods`; put VISE-native plugins and `.luau` scripts in `bin/plugins` and `bin/scripts`.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d9039fe25cb4dee9379808ac723a7d7668dea3f98fdcdbe78d1d1c2f80ca8916 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:1600038471e0cf0576cc8f71f8ab47bb03d4d98f6c8a7ff6b12927fe82fecb3d -->

- The Windows release includes [OptiScaler](optiscaler/README.txt), NVIDIA DLSS and Streamline, AMD FidelityFX, and DittoSR. MVFG is built into LARP. Pick a supported upscaler and frame generator in F10, enable 2x, and load a save. For OptiScaler's DLSS-G input, select DLSS as the frame generator and enable Reflex. Insert opens OptiScaler; Tools can disable or re-enable it.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:a43a066a7ab35879582e3c545367a4ce756d023520379a4d597f94549db7b89a -->

## DLC you own

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:dec126f51da2ddbef0c7fcbd81da8525874ca8a33c3d25070411d6f55d3ee41d -->

Victoria declares the Ultimate Edition Upgrade (`9PN4LLBR8RCH`) and Vintage Vice City Pack (`9PLVSSH8849X`) as owned by default using CNF's offline approach. Victoria does not verify purchases, install DLC files, or include game content. In-game activation has not been verified.

To replace the defaults with a list of add-ons you own, set `LARP_OWNED` to their comma-separated Microsoft Store product IDs and start Victoria from the same PowerShell window:

```powershell
$env:LARP_OWNED = '<first product ID>,<second product ID>'
.\Launcher.bat
```

The runtime reads the list at launch, ignores spaces around IDs, and matches them without regard to case. Set `$env:LARP_OWNED = 'none'` to disable both defaults, or run `Remove-Item Env:LARP_OWNED` to restore them for the next launch.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:0f1642e340f7de5b12b78bf9c80a504205c67b86c4477513ab646fadf21b5971 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:65d7b18d329037437c1d1f0dd49d43bad5b9689f9a8cee6580a2404ec3433431 -->

## Startup settings

The launcher skips the intro video by default, using the same title argument as [Vodka](https://github.com/skuza-oss/vodka/blob/8ae22b02f19c15bf0da60a8f0d4fb076004e88f7/launcher/src-tauri/src/process/environment.rs#L475) and the LARP launch scripts. Clear **Skip the intro video** under **Settings → Pipeline preload** to keep it. The separate preparation run still uses its original arguments.

On a 32 GB system where shader compilation fills RAM and Windows starts paging, try **Use 8 pipeline workers (32 GB RAM)**. This adapts [Vodka’s 32 GB worker limit](https://github.com/skuza-oss/vodka/blob/8ae22b02f19c15bf0da60a8f0d4fb076004e88f7/CHANGELOG.md#054--8-gb-vram-dlss-frame-gen-hotfix-32-gb-compile-ram-guard--pc-setup-pagefile-fix-no-shader-recompile). It requests exactly eight workers; use it only if Auto selects more than eight and fills RAM. Auto can be faster when RAM is available. An explicit `LARP_PRELOAD_THREADS` or `LARP_PRELOAD_CPU` value takes precedence over the checkbox.

On repeat launches with a warm cache, try turning **Preload pipelines before play** off to avoid the separate preparation process. LARP still reads the same cache and compiles what it needs during startup. Compare launches with the same game folder, settings, and save; keep the cache intact. These settings do not change the cache format.

```powershell
.\Play-Victoria.cmd -SkipIntro -PipelineWorkers 8
```

To see where startup time went, open PowerShell in the Victoria folder after a run and use the newest Victoria play log:

```powershell
$log = Get-ChildItem "$env:LOCALAPPDATA\Victoria\Larp\logs\play-*.log" |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($log) { .\bin\victoria.exe startup-report --log $log.FullName }
```

<!-- /coderabbit-ai-generated:v1 -->

## Build from source

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:cd8916387932e28b1ec7705c450d44958130c35875d7d50cc234067b5811106c -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:88296da29ca23f5953f1a14225b3337f5974f3f36e60032ddde464a2e9798b0e -->

Clone with `git clone --recursive https://github.com/ponker/Victoria` to include the submodules used by the legacy tools.

On Windows install Rust through rustup, Visual Studio C++ Build Tools, and the Windows SDK with DXC. `Launcher.bat` builds the Victoria window; PLAY builds the locked LARP workspace and replacement shaders. See [integration notes](larp/VICTORIA.md) for the upstream revision and Victoria’s changes.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:95c588710387858100e0d702593271b4a27116fee2b74ea49a0998ded5d9fa00 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:3402b322f9ab394cace7585e16e9f119faa3948cab966fd628899c84baf45684 -->

To package a release, install 7-Zip (`7z` on PATH) and pass the official archives to `scripts/package-victoria.py`: [Direct3D Agility SDK 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2) with `--agility-sdk`, [OptiScaler 0.9.5](https://github.com/OptiScaler/OptiScaler/releases/tag/v0.9.5) with `--optiscaler`, [x64 Streamline SDK 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) with `--streamline`, and [DittoSR 0.7.1](https://github.com/Vancete/DittoSR/releases/tag/v0.7.1) with `--dittosr`. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:7eee96f16a7c69a300afc6418dee767176f06b45fc7e5d3ddd99b56ad4f12e63 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:f3455a61c8aba44cb0358e0ae26d79317737ebca03339b5b04f89e97ebf81497 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:4300dabd0a7b269a2902c38638d109cb90fd4d1878b21559b878906a93f00025 -->

For a Menyoo build, pass the official pinned [Menyoo DX12 v4.3.2 Windows x64 release zip](https://github.com/joeplenty/menyoo-dx12/releases/tag/v4.3.2) with `--menyoo`. Its core requires the copyright holder’s written permission for redistribution. The packager checks the archive, applies Victoria’s text replacements to the DLL, puts it in `bin/mods`, includes the upstream notices, and uses the Victoria theme, banner, language file, config and font from this repository. Omit the option to build without a trainer. Older builds can still be reproduced with `--trainer` and the verified Travers DLL.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

## Credits

Victoria is built on LarpCity, its contributors, and the [projects credited by LARP](larp/README.md#credits-contributors--license). Mandy was Victoria’s previous base. [GPL-3.0-or-later](LICENSE).


<!-- /coderabbit-ai-generated:v1 -->

</div>
