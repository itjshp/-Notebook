@echo off
cd /d "%~dp0"
where npm >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Please install Node.js 20 or newer first.
  pause
  exit /b 1
)
if not exist node_modules call npm install
call npm run dev
pause
