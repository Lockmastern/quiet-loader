@echo off
setlocal enabledelayedexpansion
rem ===================================================================
rem  Quiet Loader - build the shippable single-file exe.
rem
rem  Needs: Rust (MSVC toolchain), Visual Studio C++ build tools,
rem         the .NET SDK (dotnet), and Gorilla Tag installed.
rem
rem  The agent DLL is compiled by build.rs and embedded automatically,
rem  so the finished exe needs no loose files.
rem
rem  If Gorilla Tag is NOT in the default Meta folder, point the build
rem  at your copy before running, e.g. the Steam copy:
rem    set GORILLA_TAG_DIR=C:\Program Files (x86)\Steam\steamapps\common\Gorilla Tag
rem ===================================================================

cd /d "%~dp0"

rem Build output goes outside OneDrive to avoid sync locking files.
if "%CARGO_TARGET_DIR%"=="" set "CARGO_TARGET_DIR=%USERPROFILE%\.cargo-target\quiet-loader"

where cargo >nul 2>nul
if errorlevel 1 (
    echo [X] cargo was not found on PATH. Install Rust from https://rustup.rs and reopen this window.
    pause
    exit /b 1
)

echo Building Quiet Loader ^(release^)...
echo   target dir : %CARGO_TARGET_DIR%
if not "%GORILLA_TAG_DIR%"=="" echo   game dir   : %GORILLA_TAG_DIR%
echo.

cargo build --release --bin quiet-loader-lite
if errorlevel 1 (
    echo.
    echo [X] Build failed. See the error above.
    echo     If it says "Agent build failed", set GORILLA_TAG_DIR to your game folder and try again.
    pause
    exit /b 1
)

set "EXE=%CARGO_TARGET_DIR%\release\quiet-loader-lite.exe"
if not exist "%EXE%" (
    echo [X] Build reported success but the exe was not found at:
    echo     %EXE%
    pause
    exit /b 1
)

if not exist "dist" mkdir "dist"
copy /y "%EXE%" "dist\quiet-loader-lite.exe" >nul

echo.
echo [OK] Done.
echo      %CD%\dist\quiet-loader-lite.exe
echo.
pause
