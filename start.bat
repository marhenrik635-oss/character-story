@echo off
title cs-rs - Character Story Generator
cd /d "%~dp0"
if not exist cs-rs.exe (
  echo Binary belum ada. Jalankan dulu: cargo build --release ^&^& copy target\release\cs-rs.exe .
  pause
  exit /b 1
)
echo Membuka http://127.0.0.1:8787
start "" http://127.0.0.1:8787
cs-rs.exe
pause
