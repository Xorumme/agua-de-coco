@echo off
setlocal
title Agua de Coco
cd /d "%~dp0"

rem ---- Dados e cache DESTA instalacao (nao usa a pasta do Vodka) ----
set "LARP_DATA_DIR=%~dp0data"
set "LARP_CACHE_DIR=%~dp0cache"

rem ---- Tema Praia de Vice City ----
rem O motor le preset= e depois cada cor em hex (separador ;). As 14 chaves
rem abaixo reproduzem a paleta inteira num Vodka sem recompilar nada.
set "LARP_OVERLAY_THEME=preset=ocean;bg=05161a;bg-elevated=0a2229;surface=0f2f38;surface-hover=164049;border=1d4f5c;border-strong=2f7d8c;fg=f2fbfc;fg-muted=a8ccd4;fg-subtle=6f97a1;accent=1fd6c4;accent-fg=04191b;ok=4ade80;warn=ffc861;danger=ff6b6b"

set "MOTOR=%~dp0aguadecoco.exe"
if not exist "%MOTOR%" set "MOTOR=%~dp0vodka.exe"
if not exist "%MOTOR%" goto :erro_motor

if exist "%~dp0jogo.txt" goto :ler_jogo
set "JOGO=G:\Games\GTA VI\0. Arquivos do jogo\GTA6.Xbox.v1.0.2.1-CYBERLEEK\game_scarlett_master.exe"
if exist "%JOGO%" goto :rodar
goto :perguntar

:ler_jogo
set /p JOGO=<"%~dp0jogo.txt"
if exist "%JOGO%" goto :rodar
goto :perguntar

:perguntar
echo Nao achei o jogo automaticamente.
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
