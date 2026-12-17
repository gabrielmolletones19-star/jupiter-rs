@echo off
rem Compila jupiter-rs con el entorno de Visual Studio Build Tools (MSVC) + CMake + Ninja + Rust.
rem Uso: scripts\build.cmd build   (o check, clean, build --release, etc.)
setlocal
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%i"
if not defined VSINSTALL (
  echo No se encontro Visual Studio Build Tools con C++ ^(workload VCTools^).
  exit /b 1
)
call "%VSINSTALL%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64 >nul

rem CMake y Ninja portables en %LOCALAPPDATA%\Programs\cef-tools (si existen)
set "TOOLS=%LOCALAPPDATA%\Programs\cef-tools"
set "CMAKE_BIN="
for /d %%d in ("%TOOLS%\cmake-*") do set "CMAKE_BIN=%%d\bin"
set "PATH=%USERPROFILE%\.cargo\bin;%CMAKE_BIN%;%TOOLS%\ninja;%PATH%"
cargo %*
