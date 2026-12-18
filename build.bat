@echo off
rem FolaMC build script (Windows). Prompts for the targets to build:
rem
rem   Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)
rem   > 0 1 3
rem
rem e.g. `0 1 3` builds Windows + Linux + Android and skips 2 (macOS).
rem The logic lives in build.ps1; this wrapper just runs it.
setlocal
cd /d "%~dp0"

where powershell >nul 2>nul
if errorlevel 1 (
    echo error: PowerShell not found on this system.
    exit /b 1
)

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build.ps1" %*
exit /b %errorlevel%
