@echo off
setlocal
set "DEST=%LOCALAPPDATA%\Palouse Plunders\v0.2.6"
if not exist "%~dp0Palouse_Plunders.exe" (
  echo Extract the entire Windows release ZIP before running setup.
  pause
  exit /b 1
)
if exist "%DEST%\Palouse_Plunders.exe" (
  echo This version is already installed. Close it before reinstalling.
  choice /M "Reinstall v0.2.6"
  if errorlevel 2 exit /b 0
)
if not exist "%DEST%" mkdir "%DEST%"
copy /Y "%~dp0Palouse_Plunders.exe" "%DEST%\Palouse_Plunders.exe" >nul || goto failed
xcopy "%~dp0assets\*" "%DEST%\assets\" /E /I /Y /Q >nul || goto failed
powershell -NoProfile -Command "$w=New-Object -ComObject WScript.Shell; $desktop=[Environment]::GetFolderPath('Desktop'); $s=$w.CreateShortcut((Join-Path $desktop 'Palouse Plunders v0.2.6.lnk')); $s.TargetPath=(Join-Path $env:DEST 'Palouse_Plunders.exe'); $s.WorkingDirectory=$env:DEST; $s.Save()"
if errorlevel 1 goto failed
echo Installed v0.2.6. Other installed versions were not changed.
pause
exit /b 0
:failed
echo Installation failed. Close any running game and try again.
pause
exit /b 1
