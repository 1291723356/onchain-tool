@echo off
chcp 65001 >nul
title 链上神器 - 前端开发服务器

echo ========================================
echo    链上神器 - 前端开发服务器
echo ========================================
echo.

:: 检查 trunk 是否安装
where trunk >nul 2>nul
if errorlevel 1 (
    echo Trunk 未安装，正在安装...
    cargo install trunk
)

:: 检查 wasm32 目标
rustup target list --installed | findstr wasm32-unknown-unknown >nul
if errorlevel 1 (
    echo 添加 WASM 目标...
    rustup target add wasm32-unknown-unknown
)

echo 前端地址: http://127.0.0.1:8080
echo.

cd crates\frontend
trunk serve --open

pause
