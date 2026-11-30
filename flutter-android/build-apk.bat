@echo off
REM Vistara Muralis - compila o APK (Android) com um duplo clique.
REM Precisa do Flutter no PATH (o mesmo do Android Studio).
REM O APK sai em build\app\outputs\flutter-apk\app-release.apk
chcp 65001 >nul
title Vistara Muralis - Compilar APK
cd /d "%~dp0"

echo ==============================================
echo  Vistara Muralis - Compilar APK (Android)
echo ==============================================
echo.

where flutter >nul 2>nul
if errorlevel 1 (
  echo [ERRO] O Flutter nao foi encontrado no PATH.
  echo Abra o Flutter pelo Android Studio ou instale o Flutter,
  echo depois rode este arquivo de novo.
  echo.
  pause
  exit /b 1
)

echo [1/3] Baixando as dependencias (flutter pub get)...
call flutter pub get
if errorlevel 1 (
  echo.
  echo [ERRO] O "flutter pub get" falhou. Veja a mensagem acima.
  echo.
  pause
  exit /b 1
)

echo.
echo [2/3] Compilando o APK (pode demorar alguns minutos)...
call flutter build apk --release
if errorlevel 1 (
  echo.
  echo [ERRO] A compilacao falhou. Veja a mensagem acima.
  echo.
  pause
  exit /b 1
)

echo.
echo [3/3] Pronto!
set "APK=build\app\outputs\flutter-apk\app-release.apk"
for %%A in ("%APK%") do echo Tamanho: %%~zA bytes
echo APK: %CD%\%APK%
echo.

where adb >nul 2>nul
if errorlevel 1 (
  echo Para instalar no celular, conecte-o via USB com a depuracao
  echo ativada e rode: flutter install
  echo.
  pause
  exit /b 0
)

choice /C SN /M "Instalar o APK no celular conectado via USB"
if errorlevel 2 goto :fim
echo Instalando no celular...
adb install -r "%APK%"
if errorlevel 1 (
  echo [ERRO] Nao consegui instalar. Veja se o celular esta conectado
  echo e com a depuracao USB ativada.
)

:fim
echo.
pause
