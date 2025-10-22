#!/bin/bash

# Telegram Chat Bot 启动脚本

echo "🤖 启动 Telegram Chat Bot..."

# 检查是否存在 .env 文件
if [ ! -f ".env" ]; then
    echo "❌ 错误: .env 文件不存在"
    echo "请复制 .env.example 为 .env 并填入正确的配置"
    exit 1
fi

# 检查必要的环境变量
if ! grep -q "TELEGRAM_BOT_TOKEN=" .env || grep -q "TELEGRAM_BOT_TOKEN=$" .env; then
    echo "❌ 错误: TELEGRAM_BOT_TOKEN 未设置"
    exit 1
fi

if ! grep -q "OPENAI_API_KEY=" .env || grep -q "OPENAI_API_KEY=$" .env; then
    echo "❌ 错误: OPENAI_API_KEY 未设置"
    exit 1
fi

# 启动机器人
echo "✅ 配置检查通过，启动机器人..."
cargo run --release