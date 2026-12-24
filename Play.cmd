@echo off
rem Starts the title in a window, without a time limit. The folder with eboot.bin stands in folder.txt.
cd /d "%~dp0"
if not exist target\release\bb-port.exe (echo Not built yet: cargo build --release --offline& pause& exit /b 1)
if not exist folder.txt (echo Write the folder with eboot.bin into folder.txt first.& pause& exit /b 1)
if not exist logs mkdir logs
if exist logs\play.txt move /y logs\play.txt logs\play-before.txt >nul
if not defined BB_SAVES set BB_SAVES=play-saves
rem A copy of the saves before each start, about 15 MB; old ones may be deleted by hand.
for /f %%t in ('powershell -NoProfile -Command "Get-Date -Format yyyy-MM-dd-HHmmss"') do if exist "%BB_SAVES%" xcopy /e /i /q /y "%BB_SAVES%" "play-saves-kept\%%t" >nul
rem A program of its own, so that building does not disturb a game.
if not exist play mkdir play
copy /y target\release\bb-port.exe play\ >nul
echo Playing. This window closes with the other one. What happens is written to logs\play.txt
play\bb-port.exe play > logs\play.txt 2>&1
if %errorlevel% neq 0 (echo.& echo It stopped by itself. The last lines:& findstr /b "CRASH GAP STOP NOTE" logs\play.txt | more +0 > logs\play-end.txt& powershell -NoProfile -Command "Get-Content logs\play-end.txt -Tail 6"& pause)
