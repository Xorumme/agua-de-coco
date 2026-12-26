@echo off
rem Abre o jogo medindo quanto tempo a placa de video gasta em cada etapa do quadro.
rem O jogo fica mais lento enquanto mede: use so para medir, e jogue pelo "Agua de Coco.bat".
rem Fique uns 2 minutos num lugar pesado e feche. O resultado fica em logs\medicao.log.
setlocal
if not exist "%~dp0Agua de Coco.bat" goto :erro
set "LARP_CARD_TIMES=1"
set "AGUA_LOG=medicao"
echo.
echo    MEDINDO A PLACA DE VIDEO: o jogo fica mais lento que o normal.
echo    O resultado fica em logs\medicao.log
call "%~dp0Agua de Coco.bat"
exit /b %ERRORLEVEL%

:erro
echo.
echo ERRO: deixe este arquivo na mesma pasta do "Agua de Coco.bat".
echo.
pause
exit /b 1
