@echo off
setlocal DisableDelayedExpansion
chcp 65001 >nul <nul
title Archivador
cd /d "%~dp0"
set "EXE=%~dp0archivador\bin\archivador.exe"
if not exist "%EXE%" (
  echo No encuentro el programa: "%EXE%"
  echo Se crea con: pwsh -File scripts\construir.ps1
  pause
  exit /b 2
)

set "VACIAS=0"
:menu
echo.
echo  ARCHIVADOR  -  solo lee, nunca modifica tus archivos
echo.
echo   1  Comparar dos carpetas (rápido)
echo   2  Comparar dos carpetas también por dentro (más lento)
echo   3  Simular unas reglas de organización
echo   4  Ver qué hay en un ZIP, 7z, RAR, TAR o ISO
echo   0  Salir
echo.
set "OP="
set /p "OP=Elige una opción: "
if not defined OP goto vacia
set "VACIAS=0"
set "OP=%OP:"=%"
if not defined OP goto menu
if "%OP%"=="0" exit /b 0
if "%OP%"=="1" goto comparar
if "%OP%"=="2" goto comparar
if "%OP%"=="3" goto organizar
if "%OP%"=="4" goto listar
echo Esa opción no existe.
goto menu

rem Si no hay teclado (por ejemplo, abierto por otro programa), no se queda dando vueltas.
:vacia
set /a VACIAS+=1 >nul
if %VACIAS% geq 5 exit /b 0
goto menu

:comparar
echo Puedes arrastrar las carpetas a esta ventana.
call :pedir "Primera carpeta: " || goto menu
set "A=%RUTA%"
call :pedir "Segunda carpeta: " || goto menu
echo.
if "%OP%"=="2" ("%EXE%" comparar "%A%" "%RUTA%" --contenido) else ("%EXE%" comparar "%A%" "%RUTA%")
goto fin

:organizar
echo Tienes un ejemplo en archivador\ejemplos\reglas.json. Cópialo y cambia TU_USUARIO por el tuyo.
call :pedir "Archivo de reglas: " || goto menu
echo.
"%EXE%" organizar --reglas "%RUTA%"
goto fin

:listar
echo Puedes arrastrar el archivo a esta ventana.
call :pedir "Archivo: " || goto menu
echo.
"%EXE%" listar "%RUTA%"
goto fin

:fin
echo.
pause
goto menu

:pedir
set "RUTA="
set /p "RUTA=%~1"
if not defined RUTA exit /b 1
set "RUTA=%RUTA:"=%"
if not defined RUTA exit /b 1
if "%RUTA:~-1%"=="\" set "RUTA=%RUTA%."
exit /b 0
