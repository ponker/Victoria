@echo off
rem Starts Victoria on the game in D:\XBXD\GTA6. Extra switches (-SeriesS, -RayTracing, ...) go at the end of the powershell line, before %*.
rem Before the game starts: every shader translated, and every pipeline the game has ever created built (-WarmAll),
rem not only the ones earlier runs drew with. Ones already built are skipped, so after the first time it is quick.
rem Frame generation as the F1 menu has it (on where the card supports it: RTX 40 and 50). Add -NoFrameGen to
rem the powershell line for a run without it.
rem Xbox button glyphs in menus and prompts (also set as a user environment variable).
set "LEONIDA_PROMPTS=xbox"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-d3d12.ps1" -Game "D:\XBXD\GTA6" -WarmAll -Log %*
pause
