@echo off
setlocal
title Agua de Coco
cd /d "%~dp0"

rem ---- Dados e cache DESTA instalacao (nao usa a pasta do Vodka) ----
set "LARP_DATA_DIR=%~dp0data"
set "LARP_CACHE_DIR=%~dp0cache"

rem ---- Tema Agua de Coco ----
rem O motor le preset= e depois cada cor em hex (separador ;). As 14 chaves
rem abaixo reproduzem a paleta inteira num Vodka sem recompilar nada.
set "LARP_OVERLAY_THEME=preset=praia;bg=101d30;bg-elevated=182a42;surface=22395a;surface-hover=2c486f;border=41587a;border-strong=6d83a3;fg=fbeeda;fg-muted=c3bcb4;fg-subtle=93949d;accent=ff7d9a;accent-fg=2b0714;ok=5fd6c3;warn=f5b95a;danger=ff7a7a"

set "MOTOR=%~dp0aguadecoco.exe"
if not exist "%MOTOR%" set "MOTOR=%~dp0vodka.exe"
if not exist "%MOTOR%" goto :erro_motor

if exist "%~dp0jogo.txt" goto :ler_jogo
goto :perguntar

:ler_jogo
set /p JOGO=<"%~dp0jogo.txt"
if exist "%JOGO%" goto :rodar
goto :perguntar

:perguntar
echo Primeira vez: preciso saber onde esta o seu jogo.
echo.
set /p JOGO=Cole o caminho completo do game_scarlett_master.exe: 
if not exist "%JOGO%" goto :erro_jogo
echo %JOGO%>"%~dp0jogo.txt"

:rodar
echo.
echo ============================================================
echo    AGUA DE COCO - iniciando
echo ============================================================
echo    Motor: %MOTOR%
echo    Jogo:  %JOGO%
echo ============================================================
echo.

rem ---- Registro da sessao em logs: esta em X.log, a passada em X-anterior.log ----
rem "Medir a placa.bat" chama este arquivo com outro nome de registro.
if not defined AGUA_LOG set "AGUA_LOG=aguadecoco"
if not exist "%~dp0logs" mkdir "%~dp0logs"
if exist "%~dp0logs\%AGUA_LOG%.log" move /y "%~dp0logs\%AGUA_LOG%.log" "%~dp0logs\%AGUA_LOG%-anterior.log" >nul
set "LARP_LOG_FILE=%~dp0logs\%AGUA_LOG%.log"

"%MOTOR%" run "%JOGO%" --execute

echo.
echo ============================================================
echo    O jogo fechou (codigo %ERRORLEVEL%)
echo ============================================================
echo.
pause
exit /b 0

:erro_motor
echo.
echo ERRO: nao achei o motor nesta pasta.
echo Esperado: aguadecoco.exe
echo.
pause
exit /b 1

:erro_jogo
echo.
echo ERRO: caminho nao encontrado:
echo    %JOGO%
echo.
pause
exit /b 1
