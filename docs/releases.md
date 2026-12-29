# Releases — which one do I download?

Victoria v2.2.4 is published as one package: **`Victoria-v2.2.4-win64.zip`**. Each release holds:

- **`Victoria-v2.2.4-win64.zip`**: the game's runtime (`victoria.exe`), the launcher (`Victoria Launcher.exe`), the
  shipped pipeline list (`pipeline-recipes.bin`), `shader-replace\`, the runtime packages (DLSS, Streamline, MFG
  Unlocker, FSR, DLSS neural-rendering compatibility, SDL3), the Agility SDK DLLs (`d3d12\`), the experimental
  native engine (`native\`), VISE, ViceHook and Menyoo DX12, the launcher art and translations, the launcher
  source, the user docs and the licences. Extract the whole archive into a folder of its own and run
  `Victoria Launcher.exe` ([README](../README.md#installing-with-the-victoria-launcher)).
- **`SHA256SUMS.txt`**: the SHA-256 of every file in the package folder, and of the zip.

There is no self-updater in this fork: a newer package is installed by extracting it into the same folder.
The full source of each release is in this repository at its tag (`v2.2.4`): [GitHub](https://github.com/ponker/Victoria)
and its mirror on [GTA HUB](https://git.gtahub.st/rewarded/Victoria). Upstream Mandy releases remain at
[github.com/MandyFR/mandy](https://github.com/MandyFR/mandy/releases) as the base record. Builds of other projects
are published by those projects, not here.
