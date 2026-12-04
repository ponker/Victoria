@echo off
rem Builds "Victoria Launcher.exe" at the repository root: the Rust launcher (launcher\victoria-native, egui), the main
rem launcher since 2026-12-04 (the Tkinter one, tools\leonida_launcher.py, is started only with LEONIDA_TK_LAUNCHER=1).
rem Needs Rust (rustup, the MSVC toolchain). The exe finds the repository from the folder it sits in: keep it there.
setlocal
cd /d "%~dp0.."
where cargo >nul 2>nul || (echo Rust is needed to build the launcher: https://rustup.rs/& if not defined LEONIDA_NO_PAUSE pause& exit /b 1)
cargo build --release --manifest-path "%CD%\launcher\victoria-native\Cargo.toml"
if errorlevel 1 (echo The build failed.& if not defined LEONIDA_NO_PAUSE pause& exit /b 1)
copy /y "%CD%\launcher\victoria-native\target\release\victoria-launcher.exe" "%CD%\Victoria Launcher.exe" >nul
if errorlevel 1 (echo Could not put "Victoria Launcher.exe" in place: is it running? Close it and build again.& if not defined LEONIDA_NO_PAUSE pause& exit /b 1)
echo Built: "%CD%\Victoria Launcher.exe"
