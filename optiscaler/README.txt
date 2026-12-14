OptiScaler for Victoria's LARP runtime

Enable-OptiScaler.cmd (or Tools > Install OptiScaler in the launcher) fetches
OptiScaler 0.9.5 from its official GitHub release and checks the pinned SHA-256.
The installer places the OptiScaler dxgi.dll proxy and XeSS files alongside
larp.exe and uses OptiScaler-LARP.ini for new installs. It keeps any existing INI.
Disable-OptiScaler.cmd removes only the pinned proxy, retaining settings.
The legacy OptiScaler.ini is for Mandy and is not used by the LARP installer.

See larp/docs/frame-generation.md for GPU requirements, DLSS and NVIDIA
Streamline dependencies and the in-game F10 and Insert controls. This release
does not bundle vendor SDKs or external unlockers.

OptiScaler: https://github.com/optiscaler/OptiScaler (GPL-3.0)
fakenvapi: https://github.com/FakeMichau/fakenvapi (MIT)
Intel XeSS licenses are fetched with the official package.
