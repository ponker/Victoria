<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5ff83492e3edef3924ebe22f844d2562984be8e4c096ad69c5237aa477cda657 -->

# Victoria integration

Source: [LarpCity/larp](https://github.com/larpcity/larp), commit `cf59e510085c49bc54a7580401f6088de9a69f77` (GPL-3.0-or-later). LARP’s replacement shader sources include translations of game shaders; see `shaders/replace/README.md`. Victoria omits LARP’s local achievement recorder to preserve its offline domain rule.

Victoria’s Launcher and Play scripts both use LARP. The release ZIP includes Windows builds of the launcher and runtime, plus the compiled replacement shaders. Play from a source checkout builds the locked workspace. See the [Victoria readme](../README.md) for setup and save migration.

- **F10:** Victoria’s settings look, backed by LARP’s settings and controls.
- **Performance HUD:** Victoria’s reskinned performance panel shows frame rate and frame generation status, with output FPS when frame generation is active. **F9** cycles Off, Compact and Full; **F3** switches between Compact and Full (or opens Compact from hidden).
- **Window caption:** Victoria’s name and frame rate.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:89abf61aa8d50140a59355ecf49f9e8a0f9c01548c32178581d5d75b9f83badf -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:47c3559351f2bb9ce95a6ded54cafb3aaea8e19ad9e6faf68f02ee505639efaf -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:9adb8761b51b827d4dc1115afd2f72044afce34354673766cdc5f539a38143fe -->

Mandy’s settings and shader caches do not carry across. The launcher exposes the profiles for manual paired save and storage migration. The Menyoo package loads the add-on from `bin/mods` through LARP’s normal mod loader. Native `.dll`/`.asi` mods load from `LARP_MODS_DIR` (when set), then `mods`, `bin/mods`, and `%LOCALAPPDATA%\larp\mods`; `.asi` files beside a loaded `ViceHook.dll` are hosted by ViceHook. The release bundles the ViceHook 0.28.1 loader as `bin/mods/ViceHook.dll` and VISE 0.9.5 in `bin/`; VISE plugins and scripts live under `bin/plugins` and `bin/scripts`. Safe Mode and `LARP_NO_MODS=1` disable mod loading; see the [Victoria readme](../README.md) for packaging and installation.

<!-- /coderabbit-ai-generated:v1 --> <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:fe9684263bf29604738830e89590cbd848d6d509b33f1c46d711cdf6c10a92bc -->

The Windows release includes OptiScaler and the signed NVIDIA Streamline runtime. Victoria loads OptiScaler before Streamline, except in Safe Mode and the separate pipeline preload. The launcher and game share a Windows taskbar group and the launcher’s logo.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->


<!-- /coderabbit-ai-generated:v1 -->