@echo off
setlocal
title Starcord setup
rem Windows marks files from the internet. PowerShell then refuses this unsigned script, and setup keeps that check.
( "%SystemRoot%\System32\findstr.exe" /b "ZoneId=3 ZoneId=4" < "%~dp0install.ps1:Zone.Identifier" >nul && goto blocked ) 2>nul
rem Started from PowerShell 7, Windows PowerShell would load the wrong modules.
set "PSModulePath="
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy RemoteSigned -File "%~dp0install.ps1" %*
set "code=%errorlevel%"
goto end
:blocked
echo Windows has blocked these files because they came from the internet. Nothing was changed.
echo.
echo If you trust this download:
echo   1. Delete this extracted folder.
echo   2. Right-click the Starcord ZIP, choose Properties, tick Unblock, then OK.
echo   3. Extract the ZIP again and run Install.cmd.
set "code=3"
:end
echo.
pause
exit /b %code%
