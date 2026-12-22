@echo off
setlocal
cd /d "%~dp0"
if exist "target\release\songmixer.exe" goto run
where cargo >nul 2>nul
if errorlevel 1 (
  echo Song Mixer has not been built yet, and Rust ^(cargo^) is not installed.
  echo Install Rust from https://rustup.rs, then double-click this file again.
  pause
  exit /b 1
)
echo Building Song Mixer for the first time. This takes a few minutes...
cargo build --release
if errorlevel 1 (
  echo.
  echo The build failed. See the messages above.
  pause
  exit /b 1
)
:run
start "" "target\release\songmixer.exe"
