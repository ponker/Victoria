@echo off
rem Fetches what DLSS and frame generation need the first time, so a choice in F1 is not quietly left off:
rem NVIDIA's DLSS and Streamline files (NVIDIA's GitHub) and AMD's FSR 3 frame generation files (AMD's GitHub),
rem each checked by its fetch script. Called by Play-Victoria.cmd and PRECOMPILE.cmd; nothing is fetched once they are there.
set "D3D=%~dp0..\d3d12"
if not exist "%D3D%\nvidia-sdk\DLSS\lib\Windows_x86_64\rel\nvngx_dlss.dll" (
  echo First start: fetching the DLSS files from NVIDIA ...
  powershell -NoProfile -ExecutionPolicy Bypass -File "%D3D%\scripts\get-nvidia-sdks.ps1"
)
if not exist "%D3D%\amd-sdk\FidelityFX\bin\amd_fidelityfx_framegeneration_dx12.dll" (
  echo First start: fetching the FSR 3 frame generation files from AMD ...
  powershell -NoProfile -ExecutionPolicy Bypass -File "%D3D%\scripts\get-amd-fsr.ps1"
)
exit /b 0
