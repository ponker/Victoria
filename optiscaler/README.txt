OptiScaler (XeSS frame generation for RTX 20 and 30 cards)

OptiScaler is not Victoria's work. Its files are fetched from OptiScaler's own release when it is first turned on
(d3d12\scripts\get-optiscaler.ps1, checked against the SHA-256 of the copy tested), free of charge:

  OptiScaler   https://github.com/optiscaler/OptiScaler            GPL-3.0 (Licenses\OptiScaler_LICENSE.txt)
               the release used: https://github.com/optiscaler/OptiScaler/releases/tag/v0.9.5
  fakenvapi    https://github.com/FakeMichau/fakenvapi             MIT (Licenses\fakenvapi_LICENSE.txt)
  Intel XeSS   libxess.dll, libxess_fg.dll, libxell.dll            Licenses\XeSS_LICENSE.txt (fetched with them)

OptiScaler.ini here is OptiScaler's own settings file, set for Victoria: frame generation input DLSSG, output XeFG,
only inside leonida.exe.

What it does: the game's DLSS frame generation request is answered with Intel XeSS frame generation, so RTX 20 and 30
cards get generated frames. Play-Victoria.cmd turns it on by itself on those cards; Enable-OptiScaler.cmd and
Disable-OptiScaler.cmd turn it on and off by hand. Settings that work (F1): the game's own upscaler, DLSS FRAME GEN 2x,
FSR 3 FRAME GEN off. In the game, Insert opens OptiScaler's menu; keep its frame generation input on DLSSG.
