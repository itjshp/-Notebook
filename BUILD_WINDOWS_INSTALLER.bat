@echo off
cd /d "%~dp0"
where npm >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Please install Node.js 20 or newer first.
  pause
  exit /b 1
)
where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Rust is not installed. Install Rust, Microsoft C++ Build Tools and WebView2 first.
  pause
  exit /b 1
)
if not exist node_modules call npm install
call npm run desktop:build -- --bundles nsis,msi
echo.
echo Installer folders:
echo src-tauri\target\release\bundle\nsis
echo src-tauri\target\release\bundle\msi
pause
