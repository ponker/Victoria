@echo off
title Mandy - Precompile
rem Translates every shader of the game into mandy's cache and makes the pipelines earlier runs drew with,
rem then stops without starting the game. Run it after updating mandy, or before a test run, so the game
rem does not stall on shaders. Uses the same settings a start would (the F1 menu's saved ones).
rem Add the same switches you start with (for example -SeriesS or -RayTracing): shaders depend on them.
echo.
echo  Precompiling shaders and pipelines for mandy (minutes the first time, seconds after) ...
echo.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-d3d12.ps1" -Game "D:\XBXD\GTA6" -WarmAll -PrecompileOnly %*
echo.
pause
