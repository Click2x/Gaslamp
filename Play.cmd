@echo off
rem Opens the launcher: how the game looks, where it is, and Play. It copies the saves before each start; old copies in
rem play-saves-kept may be deleted by hand. What happens in the game is written to logs\play.txt
cd /d "%~dp0"
if not exist target\release\bb-port.exe (echo Not built yet: cargo build --release --offline& pause& exit /b 1)
rem A program of its own, so that building does not disturb a game. While one runs, it stays the one it is.
if not exist play mkdir play
copy /y target\release\bb-port.exe play\ >nul 2>&1
start "" /b play\bb-port.exe
