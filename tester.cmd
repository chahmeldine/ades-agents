@echo off
rem Essayer ADES sans installateur : met a jour, construit et ouvre dans le navigateur.
cd /d "%~dp0"
where git >nul 2>nul || (echo Il manque Git : https://git-scm.com/download/win & pause & exit /b 1)
where npm >nul 2>nul || (echo Il manque Node.js : https://nodejs.org & pause & exit /b 1)
where cargo >nul 2>nul || (echo Il manque Rust : https://rustup.rs & pause & exit /b 1)
git pull --ff-only || (pause & exit /b 1)
cd apps\demo
call npm install --no-save || (pause & exit /b 1)
call npx nuxt generate || (pause & exit /b 1)
cd ..
rem Force la prise en compte de la nouvelle interface par le moteur.
pushd engine\src && copy /b lib.rs +,, >nul && popd
cargo build -p ades-engine --example serve || (pause & exit /b 1)
set "ACROM_DATA=%USERPROFILE%\ades-essai\donnees"
set "ACROM_WORKSPACE=%USERPROFILE%\ades-essai\projets"
set ADES_PORT=47300
start "" /b cmd /c "ping -n 4 127.0.0.1 >nul & start http://127.0.0.1:47300/welcome"
echo ADES tourne. Ferme cette fenetre pour l'arreter.
cargo run -q -p ades-engine --example serve
pause
