@echo off
setlocal DisableDelayedExpansion
chcp 65001 >nul <nul
cd /d "%~dp0"
for %%I in ("%~dp0.") do set "TALLER_RAIZ=%%~fI"
set "VENTANA=%~dp0taller\bin\taller-ventana.exe"
set "CONSOLA=%~dp0taller\bin\taller.exe"
if not exist "%VENTANA%" goto falta
if not exist "%CONSOLA%" goto falta

rem Con doble clic abre la ventana. Con una orden detrás, la hace en la consola: Taller.bat estado
if not "%~1"=="" goto consola
start "" "%VENTANA%"
exit /b 0

:consola
"%CONSOLA%" %*
exit /b %ERRORLEVEL%

:falta
echo No encuentro el programa en "%~dp0taller\bin"
echo Se crea con: pwsh -File scripts\construir-taller.ps1
pause
exit /b 2
