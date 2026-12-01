@echo off
rem Diagnostic: the binocular scene (biker gang at the dock) removed the GPU right after two large compute programs
rem were first bound. This start leaves those programs out. If the crash stops, they are the cause (the effect
rem they draw will be missing while looking through the binoculars). Send the newest log either way.
set "LEONIDA_PROMPTS=xbox"
set "LEONIDA_EXTRA_SKIP_PIPELINES=9211a9c1bb57341b,46dc6c870454c7a6,3cf8a8fc81e6458d,9d180fa0ccd52a27"
call "%~dp0..\scripts\victoria-game.cmd" || (echo No game folder given.& pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\scripts\play-d3d12.ps1" -Game "%GAME%" -WarmAll -Log %*
pause
