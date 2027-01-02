# Releases — which one do I download?

Victoria v2.2.5 is published as one package: **`Victoria-v2.2.5-win64.zip`**. Each release holds:

- **`Victoria-v2.2.5-win64.zip`**: the game's runtime (`victoria.exe`), the launcher (`Victoria Launcher.exe`), the
  shipped pipeline list (`pipeline-recipes.bin`), `shader-replace\`, the runtime packages (DLSS, Streamline, MFG
  Unlocker, FSR, DLSS neural-rendering compatibility, SDL3), the Agility SDK DLLs (`d3d12\`), the experimental
  native engine (`native\`), VISE, ViceHook, Menyoo DX12 and the bundled G29 Vice wheel mod (`G29-Vice\` and
  `mods\G29Menu.asi`), the launcher art and translations, the launcher source, the user docs and the licences.
  Extract the whole archive into a folder of its own and run
  `Victoria Launcher.exe` ([README](../README.md#installing-with-the-victoria-launcher)).
- **Optional downloads not included**: ANR 0.2.1 (`_nvngx.dll` and `anr\`) for the `anr` upscaler, XeSS
  (`libxess.dll` for the `xess` upscaler or `libxess_fg.dll` + `libxell.dll` for XeFG) and DittoSR. Put ANR or
  XeSS beside `victoria.exe` (or in `xess\`); the launcher downloads XeSS when needed.
- **`SHA256SUMS.txt`**: the SHA-256 of every file in the package folder, and of the zip.

There is no self-updater in Victoria: a newer package is installed by extracting it into the same folder.
The full source of this build is in this repository on branch `victoria-base` at the release commit
(`v2.2.5`; tag `v2.2.5` marks an earlier v2.2.5 build): [GitHub](https://github.com/ponker/Victoria/tree/victoria-base)
and its mirror on [GTA HUB](https://git.gtahub.st/rewarded/Victoria/src/branch/victoria-base). Upstream Mandy releases remain at
[github.com/MandyFR/mandy](https://github.com/MandyFR/mandy/releases) as the base record. Builds of other projects
are published by those projects, not here.
