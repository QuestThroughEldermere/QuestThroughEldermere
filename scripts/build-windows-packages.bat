@echo off
REM Build Windows Setup v1.0 + portable (run from repo root)
setlocal
cd /d "%~dp0.."
cargo build --release || exit /b 1
"%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe" installer\QuestThroughEldermere.iss || exit /b 1
set PORT=dist\QuestThroughEldermere-portable
if not exist "%PORT%\saves" mkdir "%PORT%\saves"
copy /Y target\release\quest_through_eldermere.exe "%PORT%\quest_through_eldermere.exe"
xcopy /E /I /Y assets "%PORT%\assets"
xcopy /E /I /Y docs "%PORT%\docs"
xcopy /E /I /Y documentation "%PORT%\documentation"
copy /Y README.md "%PORT%\README.md"
copy /Y installer\FREE_TO_PLAY.txt "%PORT%\FREE_TO_PLAY.txt"
powershell -NoProfile -Command "Compress-Archive -Path 'dist\QuestThroughEldermere-portable\*' -DestinationPath 'dist\QuestThroughEldermere-portable-v1.0.zip' -Force"
echo Windows packages ready under dist\