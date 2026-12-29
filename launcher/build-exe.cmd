@echo off
rem Builds "Victoria Launcher.exe" at the repository root from the Rust glass launcher (launcher\victoria-glass).
rem Needs Rust (rustup, the MSVC toolchain). The exe finds the repository from the folder it sits in: keep it there.
setlocal
cd /d "%~dp0.."
where cargo >nul 2>nul || (echo Rust is needed to build the launcher: https://rustup.rs/& if not defined VICKI_NO_PAUSE pause& exit /b 1)
cargo build --locked --release --manifest-path "%CD%\launcher\victoria-glass\Cargo.toml"
if errorlevel 1 (echo The build failed.& if not defined VICKI_NO_PAUSE pause& exit /b 1)
copy /y "%CD%\launcher\victoria-glass\target\release\victoria-glass.exe" "%CD%\Victoria Launcher.exe" >nul
if errorlevel 1 (echo Could not put "Victoria Launcher.exe" in place: is it running? Close it and build again.& if not defined VICKI_NO_PAUSE pause& exit /b 1)
echo Built: "%CD%\Victoria Launcher.exe"
