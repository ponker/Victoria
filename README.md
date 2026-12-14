<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:b37a2273a7dfc948a238b77f114056d4bbae3c7f1225fdf950e0fac778003cf9 -->

# Victoria

Victoria uses the [LarpCity](https://github.com/larpcity/larp) compatibility layer to run a title from your own Xbox Series game files on Windows. Victoria does not provide game packages or keys.

## Play on Windows

Extract the whole release ZIP, open **Launcher.bat**, and choose the folder containing `game_scarlett_master.exe`. You can also open **Play-Victoria.cmd**. The default is Series X; choose Series S for a lighter profile. Install the Microsoft Visual C++ 2015–2022 x64 Redistributable if Windows reports missing runtime DLLs.

- **F10** opens Victoria’s settings menu. **F3** switches between Victoria’s stats panel and FPS counter. **F9** cycles the HUD modes.
- Optional GPU SDKs go next to the runtime. See [LARP’s SDK layout](larp/README.md#running-a-source-build-in-place).
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:38667d59910c77806fc06d7b04d4f01af342d39d8a69c477517d1e0b7f9253d1 -->

- LARP settings and saves live under `%LOCALAPPDATA%\Victoria\Larp\data`. With the game closed, follow the [save migration guide](larp/docs/setup-and-quickstart.md#4-migrating-game-saves-darner--victory--foxhound--larp) to copy both `saves` and `storage`; keep the old profile and backups. Keep Mandy’s settings and caches separate from LARP.
- The release includes [Travers’s trainer](trainer/README.txt) as a legacy add-on. LARP does not load it automatically; compatibility is unverified.
- [OptiScaler](optiscaler/README.txt) can be installed from Tools or `Enable-OptiScaler.cmd`. See [LARP’s frame generation guide](larp/docs/frame-generation.md) for the other files your GPU needs.

<!-- /coderabbit-ai-generated:v1 -->

## Build from source

On Windows install Rust through rustup, Visual Studio C++ Build Tools, and the Windows SDK with DXC. `Launcher.bat` builds the Victoria window; PLAY builds the locked LARP workspace and replacement shaders. See [integration notes](larp/VICTORIA.md) for the upstream revision and Victoria’s changes.

## Credits

Victoria is built on LarpCity, its contributors, and the [projects credited by LARP](larp/README.md#credits-contributors--license). Mandy was Victoria’s previous base. [GPL-3.0-or-later](LICENSE).


<!-- /coderabbit-ai-generated:v1 -->