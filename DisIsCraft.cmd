@echo off
setlocal
cd /d "%~dp0"
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cargo run --locked --release --manifest-path desktop/Cargo.toml
if errorlevel 1 pause
