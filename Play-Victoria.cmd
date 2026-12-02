@echo off
rem Starts Victoria on your game (the folder is asked for once, then kept in game-folder.txt). Extra switches (-SeriesS, -RayTracing, ...) go at the end of the powershell line, before %*.
rem Before the game starts: every shader translated, and every pipeline the game has ever created built (-WarmAll),
rem not only the ones earlier runs drew with. Ones already built are skipped, so after the first time it is quick.
rem Frame generation as the F1 menu has it (on where the card supports it: RTX 40 and 50). Add -NoFrameGen to
rem the powershell line for a run without it.
rem Xbox button glyphs in menus and prompts (also set as a user environment variable).
set "LEONIDA_PROMPTS=xbox"
call "%~dp0scripts\victoria-game.cmd" || (echo No game folder given.& pause & exit /b 1)
call "%~dp0scripts\victoria-sdks.cmd"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-d3d12.ps1" -Game "%GAME%" -WarmAll -Log %*
pause
