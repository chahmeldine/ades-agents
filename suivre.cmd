@echo off
rem ADES en direct : chaque nouveaute poussee est recuperee, construite et relancee toute seule.
cd /d "%~dp0"
where git >nul 2>nul || (echo Il manque Git : https://git-scm.com/download/win & pause & exit /b 1)
where npm >nul 2>nul || (echo Il manque Node.js : https://nodejs.org & pause & exit /b 1)
where cargo >nul 2>nul || (echo Il manque Rust : https://rustup.rs & pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "scripts\suivre.ps1"
pause
