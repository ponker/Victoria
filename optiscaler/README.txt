OptiScaler for Victoria's LARP runtime

The Windows release includes the OptiScaler 0.9.5 payload, its XeSS and
FidelityFX libraries, and NVIDIA Streamline 2.14.16 with the DLSS and DLSS-G
runtime files. Victoria starts OptiScaler before Streamline on the playable
launch and leaves it out of Safe Mode and the separate pipeline preload.

On a supported NVIDIA GPU, select DLSS as the frame generator in F10, turn
on 2x frame generation and Reflex, and load a save. Insert opens OptiScaler.
OptiScaler takes DLSS-G inputs from Streamline and uses XeFG for output.
See larp/docs/frame-generation.md for GPU requirements. RTX 20/30 systems
may still need the external MFG Unlocker described there; it is separate
from OptiScaler and is not included.

Tools > Disable OptiScaler turns off Victoria's copy and keeps your settings.
Tools > Enable OptiScaler restores it without a download. Source checkouts
can use Enable-OptiScaler.cmd and install the NVIDIA DLLs separately.

Upstream releases and corresponding source:
OptiScaler: https://github.com/optiscaler/OptiScaler/releases/tag/v0.9.5
fakenvapi: https://github.com/FakeMichau/fakenvapi
Streamline: https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16
