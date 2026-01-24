@echo off
chcp 65001 >nul
title 链上神器 - On-Chain Tool

echo ========================================
echo    链上神器 - 智能链上分析工具
echo ========================================
echo.

:: 检查是否需要导入数据
if not exist "data\addresses.db" (
    echo [1/3] 首次运行，正在导入地址数据...
    cargo run -p server --bin import_csv --release -- final_merged_results.csv
    if errorlevel 1 (
        echo 导入失败，请检查 CSV 文件
        pause
        exit /b 1
    )
    echo 导入完成！
    echo.
) else (
    echo [1/3] 数据库已存在，跳过导入
)

echo [2/3] 正在启动后端服务器...
echo.
echo ========================================
echo    服务器地址: http://127.0.0.1:3000
echo    API 接口:   http://127.0.0.1:3000/api
echo    WebSocket:  ws://127.0.0.1:3000/ws/signals
echo ========================================
echo.

:: 启动服务器
cargo run -p server --bin server --release

pause
