mod config;
mod conversation;
mod llm_client;
mod bot_handler;

use config::Config;
use conversation::ConversationManager;
use llm_client::LLMClient;
use bot_handler::BotHandler;
use teloxide::{
    prelude::*,
    utils::command::BotCommands,
    types::Update,
};
use std::sync::Arc;
use log::{info, error};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    env_logger::init();
    
    // 加载配置
    info!("Loading configuration...");
    let config = match Config::load() {
        Ok(config) => {
            if config.telegram_bot_token.is_empty() {
                error!("TELEGRAM_BOT_TOKEN is required!");
                eprintln!("Error: TELEGRAM_BOT_TOKEN environment variable is required");
                std::process::exit(1);
            }
            if config.openai_api_key.is_empty() {
                error!("OPENAI_API_KEY is required!");
                eprintln!("Error: OPENAI_API_KEY environment variable is required");
                std::process::exit(1);
            }
            info!("Configuration loaded successfully");
            config
        }
        Err(e) => {
            error!("Failed to load configuration: {}", e);
            eprintln!("Error: Failed to load configuration: {}", e);
            std::process::exit(1);
        }
    };
    
    // 保存配置到文件
    if let Err(e) = config.save() {
        error!("Failed to save configuration: {}", e);
    } else {
        info!("Configuration saved to config.json");
    }
    
    // 创建LLM客户端
    info!("Creating LLM client...");
    let llm_client = LLMClient::new_with_timeouts(
        config.openai_base_url.clone(),
        config.openai_api_key.clone(),
        config.request_timeout_secs,
        config.connect_timeout_secs,
        config.stream_timeout_secs,
    );
    
    // 创建对话管理器
    info!("Creating conversation manager...");
    let conversation_manager = ConversationManager::new(config.max_history);
    
    // 创建Telegram Bot
    info!("Initializing Telegram bot...");
    let bot = Bot::new(config.telegram_bot_token.clone());
    
    // 创建Bot处理器
    info!("Creating bot handler...");
    let bot_handler = BotHandler::new(config, conversation_manager, llm_client);
    
    // 克隆处理器用于回调查询
    let _handler_clone = bot_handler.clone();
    
    // 设置消息处理器
    let handler = Update::filter_message()
        .branch(
            dptree::entry()
                .filter_command::<CommandHandler>()
                .endpoint(move |bot: Bot, msg: Message, handler: Arc<BotHandler>| async move {
                    if let Err(e) = handler.handle_message(bot, msg).await {
                        error!("Error handling command: {}", e);
                    }
                    Ok::<(), ()>(())
                })
        )
        .branch(
            dptree::entry()
                .endpoint(move |bot: Bot, msg: Message, handler: Arc<BotHandler>| async move {
                    if let Err(e) = handler.handle_message(bot, msg).await {
                        error!("Error handling message: {}", e);
                    }
                    Ok::<(), ()>(())
                })
        );
    
    // 设置回调查询处理器
    let callback_handler = Update::filter_callback_query()
        .endpoint(move |bot: Bot, callback: CallbackQuery, handler: Arc<BotHandler>| async move {
            if let Err(e) = handler.handle_callback_query(bot, callback).await {
                error!("Error handling callback query: {}", e);
            }
            Ok::<(), ()>(())
        });
    
    // 组合处理器
    let combined_handler = dptree::entry()
        .branch(handler)
        .branch(callback_handler);
    
    // 启动机器人
    info!("Starting bot...");
    
    // 注册机器人命令
    info!("Registering bot commands...");
    if let Err(e) = register_commands(&bot).await {
        error!("Failed to register bot commands: {}", e);
    } else {
        info!("Bot commands registered successfully");
    }
    
    // 检查是否使用Webhook模式
    let _webhook_url = env::var("WEBHOOK_URL").ok();
    let _webhook_port = env::var("WEBHOOK_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .unwrap_or(8080);
    
    info!("Using polling mode");
    
    Dispatcher::builder(bot, combined_handler)
        .dependencies(dptree::deps![Arc::new(bot_handler)])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
    
    info!("Bot shutdown");
    Ok(())
}

// 简单的命令处理器结构
#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "These commands are supported:")]
enum CommandHandler {
    #[command(description = "显示当前配置信息")]
    Info,
    #[command(description = "清除对话历史")]
    Clear,
    #[command(description = "配置机器人设置")]
    Config,
    #[command(description = "显示帮助信息")]
    Help,
    #[command(description = "开始使用机器人")]
    Start,
}

// 注册机器人命令到Telegram API
async fn register_commands(bot: &Bot) -> Result<(), Box<dyn std::error::Error>> {
    use teloxide::types::BotCommand;
    
    let commands = vec![
        BotCommand {
            command: "start".to_string(),
            description: "开始使用机器人".to_string(),
        },
        BotCommand {
            command: "help".to_string(),
            description: "显示帮助信息".to_string(),
        },
        BotCommand {
            command: "info".to_string(),
            description: "显示当前配置信息".to_string(),
        },
        BotCommand {
            command: "clear".to_string(),
            description: "清除对话历史".to_string(),
        },
        BotCommand {
            command: "config".to_string(),
            description: "配置机器人设置".to_string(),
        },
    ];
    
    bot.set_my_commands(commands).await?;
    Ok(())
}
