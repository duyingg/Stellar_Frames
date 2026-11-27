@echo off
setlocal
set WGPU_BACKEND=vulkan
cd /d "%~dp0"
start "" "%~dp0stellar-frames.exe"
endlocal
