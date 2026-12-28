@echo off
setlocal
cd /d "%~dp0"
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
if not exist node_modules\.bin\tauri.cmd (
  call npm.cmd install --fetch-retries=0
  if errorlevel 1 goto failed
)
call npm.cmd run tauri dev
if errorlevel 1 goto failed
exit /b 0
:failed
echo Unable to start DisIsCraft. See the error above.
pause
exit /b 1
