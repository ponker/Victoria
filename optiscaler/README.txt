OptiScaler (optional, off until you run Enable-OptiScaler.cmd)

These files are OptiScaler v0.9.5 (build 90d9568) and the files it ships with, unchanged except for OptiScaler.ini,
which is set for Victoria (frame generation input DLSSG, output XeFG, only inside leonida.exe). They are not
Victoria's work and are included free of charge, for convenience.

  OptiScaler   https://github.com/optiscaler/OptiScaler            GPL-3.0 (Licenses\OptiScaler_LICENSE.txt)
               source of this release: https://github.com/optiscaler/OptiScaler/releases/tag/v0.9.5
  fakenvapi    https://github.com/FakeMichau/fakenvapi             MIT (Licenses\fakenvapi_LICENSE.txt)
  Intel XeSS   libxess.dll, libxess_fg.dll, libxell.dll            Licenses\XeSS_LICENSE.txt

What it does with Victoria: the game's DLSS frame generation request is answered with Intel XeSS frame generation,
so RTX 20 and 30 cards (and others) get generated frames. Settings that work (F1 menu): Series X, the game's own
upscaler (not DLSS: that shows a black world for now), DLSS FRAME GEN 2x, FSR 3 FRAME GEN off.
In the game, Insert opens OptiScaler's menu; keep its frame generation input on DLSSG.
