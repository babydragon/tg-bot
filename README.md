# Telegram Chat Bot

一个基于Rust开发的Telegram聊天机器人，支持与OpenAI兼容的大模型API进行交互，具备流式输出、Markdown渲染和多轮对话功能。

## 开发工具

本项目使用 Vibe Coding 开发，这是一个AI辅助编程工具。

**使用的工具和模型:**
- **IDE**: JetBrains RustRover
- **插件**: Kilo Code
- **AI模型**: GLM-4.6 (智谱AI)
- **版本控制**: Git
- **构建工具**: Cargo

## 功能特性

- 🤖 支持OpenAI兼容的大模型API
- 🔄 多轮对话支持，可配置历史记录数量
- 📝 流式输出展示，实时显示AI回复
- 🎨 Markdown格式渲染支持
- 🔧 灵活的配置管理（环境变量 + JSON文件）
- 👥 用户权限控制（白名单机制）
- 📱 丰富的指令支持
- ⏱️ 可配置的超时设置（请求、连接、流式、上下文）
- 🕐 自动上下文超时清理功能

## 支持的指令

- `/start` - 开始使用机器人，显示欢迎信息
- `/help` - 显示帮助信息和所有可用命令
- `/info` - 显示当前使用的模型信息和配置信息
- `/clear` - 开始新的对话，清除之前的聊天记录
- `/config` - 配置机器人设置
  - `/config model` - 选择模型
  - `/config history <数量>` - 设置历史对话数量 (1-99)
  - `/config prompt <提示内容>` - 设置系统提示
  - `/config timeout <小时>` - 设置上下文超时时间 (1-24小时)

## 快速开始

### 1. 环境要求

- Rust 1.70+
- Telegram Bot Token
- OpenAI API Key (或兼容的API)

### 2. 配置环境变量

复制 `.env.example` 文件为 `.env` 并填入你的配置：

```bash
cp .env.example .env
```

编辑 `.env` 文件：

```env
# Telegram Bot Token (必需)
TELEGRAM_BOT_TOKEN=your_telegram_bot_token_here

# OpenAI API Configuration (必需)
OPENAI_API_KEY=your_openai_api_key_here
OPENAI_BASE_URL=https://api.openai.com/v1

# 可用模型 (逗号分隔)
AVAILABLE_MODELS=gpt-3.5-turbo,gpt-4,gpt-4-turbo

# 当前模型 (可选，默认为AVAILABLE_MODELS中的第一个)
CURRENT_MODEL=gpt-3.5-turbo

# 允许的用户 (逗号分隔的Telegram用户ID，留空表示所有用户都可以使用)
ALLOWED_USERS=123456789,987654321

# 最大对话历史 (默认: 10)
MAX_HISTORY=10

# 系统提示 (可选)
SYSTEM_PROMPT=You are a helpful assistant.

# 超时配置 (可选，单位为秒)
REQUEST_TIMEOUT_SECS=300
CONNECT_TIMEOUT_SECS=30
STREAM_TIMEOUT_SECS=180

# 上下文超时配置 (可选，单位为小时)
CONTEXT_TIMEOUT_HOURS=1
```

### 3. 获取Telegram Bot Token

1. 在Telegram中搜索 [@BotFather](https://t.me/botfather)
2. 发送 `/newbot` 创建新机器人
3. 按提示设置机器人名称和用户名
4. 获取Bot Token并填入环境变量

### 4. 获取用户ID

1. 在Telegram中搜索 [@userinfobot](https://t.me/userinfobot)
2. 发送任意消息获取你的用户ID
3. 将用户ID添加到 `ALLOWED_USERS` 环境变量

### 5. 运行机器人

```bash
# 安装依赖
cargo build --release

# 运行机器人
cargo run --release
```

## 配置说明

### 环境变量优先级

环境变量的优先级高于配置文件。机器人启动时会：

1. 首先读取环境变量
2. 然后读取 `config.json` 配置文件
3. 环境变量会覆盖配置文件中的相同设置

### 配置文件

机器人会自动在程序同目录下创建 `config.json` 文件，保存当前配置：

```json
{
  "telegram_bot_token": "your_bot_token",
  "openai_base_url": "https://api.openai.com/v1",
  "openai_api_key": "your_api_key",
  "available_models": ["gpt-3.5-turbo", "gpt-4"],
  "allowed_users": ["123456789"],
  "max_history": 10,
  "system_prompt": "You are a helpful assistant.",
  "current_model": "gpt-3.5-turbo",
  "request_timeout_secs": 300,
  "connect_timeout_secs": 30,
  "stream_timeout_secs": 180,
  "context_timeout_hours": 1
}
```

### 模型配置

支持任何OpenAI兼容的API，包括：

- OpenAI官方API
- Azure OpenAI
- LocalAI
- 其他兼容的本地模型服务

只需修改 `OPENAI_BASE_URL` 和 `OPENAI_API_KEY` 即可。

## 使用示例

### 基本对话

直接向机器人发送消息即可开始对话：

```
用户: 你好，请介绍一下自己
机器人: 你好！我是一个AI助手，可以帮助你回答问题、提供信息和进行对话。
```

### 配置模型

```
/config model
```

机器人会显示可用模型列表，点击选择即可切换。

### 设置历史记录

```
/config history 20
```

将历史对话数量设置为20条。

### 自定义系统提示

```
/config prompt 你是一个专业的程序员助手，请用代码示例回答问题。
```

### 设置上下文超时

```
/config timeout 2
```

将上下文超时时间设置为2小时，超过这个时间没有新的对话，系统会自动清除历史记录。

### 清除对话历史

```
/clear
```

开始新的对话，不会使用之前的聊天记录。

### 查看配置信息

```
/info
```

显示当前模型的详细配置信息，包括所有超时设置。

## 部署选项

### 1. 本地运行

直接在本地运行，适合开发和测试：

```bash
cargo run --release
```

### 2. Webhook模式

适合生产环境部署：

```env
WEBHOOK_URL=https://your-domain.com/webhook
WEBHOOK_PORT=8080
```

机器人会使用Webhook模式接收消息，而不是轮询。

### 3. Systemd 部署

使用 systemd 服务可以确保机器人在系统启动时自动运行，并在崩溃时自动重启。

创建 systemd 服务文件 `/etc/systemd/system/tg-chatbot.service`：

```ini
[Unit]
Description=Telegram Chat Bot
After=network.target

[Service]
Type=simple
User=telegram
Group=telegram
WorkingDirectory=/opt/tg-chatbot
ExecStart=/opt/tg-chatbot/tg-chatbot
Restart=on-failure
RestartSec=5
Environment=TELEGRAM_BOT_TOKEN=your_telegram_bot_token
Environment=OPENAI_API_KEY=your_openai_api_key
Environment=OPENAI_BASE_URL=https://api.openai.com/v1
Environment=AVAILABLE_MODELS=gpt-3.5-turbo,gpt-4,gpt-4-turbo
Environment=CURRENT_MODEL=gpt-3.5-turbo
Environment=ALLOWED_USERS=
Environment=MAX_HISTORY=10
Environment=SYSTEM_PROMPT=You are a helpful assistant.
Environment=REQUEST_TIMEOUT_SECS=300
Environment=CONNECT_TIMEOUT_SECS=30
Environment=STREAM_TIMEOUT_SECS=180
Environment=CONTEXT_TIMEOUT_HOURS=1

[Install]
WantedBy=multi-user.target
```

或者使用环境变量文件（推荐）：

1. 创建环境变量文件 `/opt/tg-chatbot/.env`：
```env
TELEGRAM_BOT_TOKEN=your_telegram_bot_token
OPENAI_API_KEY=your_openai_api_key
OPENAI_BASE_URL=https://api.openai.com/v1
AVAILABLE_MODELS=gpt-3.5-turbo,gpt-4,gpt-4-turbo
CURRENT_MODEL=gpt-3.5-turbo
ALLOWED_USERS=
MAX_HISTORY=10
SYSTEM_PROMPT=You are a helpful assistant.
REQUEST_TIMEOUT_SECS=300
CONNECT_TIMEOUT_SECS=30
STREAM_TIMEOUT_SECS=180
CONTEXT_TIMEOUT_HOURS=1
```

2. 创建 systemd 服务文件 `/etc/systemd/system/tg-chatbot.service`：
```ini
[Unit]
Description=Telegram Chat Bot
After=network.target

[Service]
Type=simple
User=telegram
Group=telegram
WorkingDirectory=/opt/tg-chatbot
ExecStart=/opt/tg-chatbot/tg-chatbot
Restart=on-failure
RestartSec=5
EnvironmentFile=/opt/tg-chatbot/.env

[Install]
WantedBy=multi-user.target
```

安装和启动服务：

```bash
# 创建用户
sudo useradd -r -s /bin/false telegram

# 创建目录
sudo mkdir -p /opt/tg-chatbot
sudo chown telegram:telegram /opt/tg-chatbot

# 复制程序文件
sudo cp target/release/tg-chatbot /opt/tg-chatbot/
sudo chown telegram:telegram /opt/tg-chatbot/tg-chatbot

# 复制环境变量文件
sudo cp .env /opt/tg-chatbot/
sudo chown telegram:telegram /opt/tg-chatbot/.env
sudo chmod 600 /opt/tg-chatbot/.env

# 重新加载 systemd
sudo systemctl daemon-reload

# 启用服务
sudo systemctl enable tg-chatbot

# 启动服务
sudo systemctl start tg-chatbot

# 查看状态
sudo systemctl status tg-chatbot

# 查看日志
sudo journalctl -u tg-chatbot -f
```

### 4. Docker部署

创建 `Dockerfile`：

```dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/tg-chatbot /usr/local/bin/
WORKDIR /app
COPY .env .
EXPOSE 8080
CMD ["tg-chatbot"]
```

构建和运行：

```bash
docker build -t tg-chatbot .
docker run -d --env-file .env -p 8080:8080 tg-chatbot
```

## 故障排除

### 常见问题

1. **机器人无响应**
   - 检查 `TELEGRAM_BOT_TOKEN` 是否正确
   - 确认网络连接正常
   - 查看日志输出

2. **API调用失败**
   - 检查 `OPENAI_API_KEY` 是否正确
   - 确认 `OPENAI_BASE_URL` 可访问
   - 检查API配额是否充足

3. **权限错误**
   - 检查用户ID是否在 `ALLOWED_USERS` 列表中
   - 确认用户ID格式正确（数字字符串）

4. **请求超时**
   - 适当增加 `REQUEST_TIMEOUT_SECS` 值（默认300秒）
   - 检查网络连接是否稳定
   - 对于长文本生成，可考虑增加 `STREAM_TIMEOUT_SECS` 值（默认180秒）

5. **上下文意外清除**
   - 检查 `CONTEXT_TIMEOUT_HOURS` 设置是否过短
   - 确认用户在超时时间内有活动
   - 可通过 `/info` 命令查看当前超时设置

6. **配置不生效**
   - 检查环境变量格式
   - 确认 `config.json` 文件权限
   - 重启机器人使配置生效

### 日志调试

机器人会输出详细的日志信息：

```bash
RUST_LOG=debug cargo run --release
```

## 开发说明

### 项目结构

```
src/
├── main.rs           # 主程序入口
├── config.rs         # 配置管理
├── conversation.rs   # 对话历史管理
├── llm_client.rs     # 大模型API客户端
└── bot_handler.rs    # Telegram Bot处理器
```

### 添加新功能

1. 在相应的模块中添加功能
2. 更新 `bot_handler.rs` 中的消息处理逻辑
3. 如需新指令，更新 `CommandHandler` 枚举

## 许可证

MIT License

## 贡献

欢迎提交Issue和Pull Request！

## 联系方式

如有问题或建议，请通过GitHub Issues联系。