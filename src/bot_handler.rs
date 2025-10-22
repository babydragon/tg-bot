use crate::config::Config;
use crate::conversation::ConversationManager;
use crate::llm_client::{LLMClient, ChatMessage, ChatCompletionRequest};
use teloxide::{
    prelude::*,
    types::{
        Message as TelegramMessage,
        ParseMode,
        InlineKeyboardButton,
        InlineKeyboardMarkup,
        CallbackQuery,
        MessageId,
    },
};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::{RwLock, mpsc};
use futures::StreamExt;
use log::{info, error, debug};
use std::time::Duration;

#[derive(Clone)]
pub struct BotHandler {
    pub config: Arc<RwLock<Config>>,
    pub conversation_manager: Arc<RwLock<ConversationManager>>,
    pub llm_client: Arc<LLMClient>,
}

impl BotHandler {
    pub fn new(
        config: Config,
        conversation_manager: ConversationManager,
        llm_client: LLMClient,
    ) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            conversation_manager: Arc::new(RwLock::new(conversation_manager)),
            llm_client: Arc::new(llm_client),
        }
    }
    
    pub async fn handle_message(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        // 检查用户权限
        let user_id = msg.from().unwrap().id.to_string();
        let config = self.config.read().await;
        
        if !config.is_user_allowed(&user_id) {
            bot.send_message(msg.chat.id, "❌ 您没有使用此机器人的权限。").await?;
            return Ok(());
        }
        
        drop(config);
        
        // 处理指令
        if let Some(text) = msg.text() {
            if text.starts_with('/') {
                return self.handle_command(bot, msg).await;
            }
        }
        
        // 处理普通消息
        self.handle_chat_message(bot, msg).await
    }
    
    async fn handle_command(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let text = msg.text().unwrap();
        let parts: Vec<&str> = text.splitn(2, ' ').collect();
        let command = parts[0].to_string();
        let chat_id = msg.chat.id;
        
        let result = match command.as_str() {
            "/info" => self.handle_info_command(bot.clone(), msg.clone()).await,
            "/clear" => self.handle_clear_command(bot.clone(), msg.clone()).await,
            "/config" => self.handle_config_command(bot.clone(), msg.clone()).await,
            "/help" => self.handle_help_command(bot.clone(), msg.clone()).await,
            "/start" => self.handle_start_command(bot.clone(), msg.clone()).await,
            _ => {
                bot.send_message(chat_id, "❌ 未知指令。可用指令：/start, /help, /info, /clear, /config").await?;
                return Ok(());
            }
        };
        
        if let Err(e) = result {
            error!("Error handling command {}: {}", command, e);
            self.send_error_message(bot, chat_id, &format!("❌ 执行指令时出错: {}", e)).await?;
        }
        
        Ok(())
    }
    
    async fn handle_info_command(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let config = self.config.read().await;
        let user_id = msg.from().unwrap().id.to_string();
        let conversation_manager = self.conversation_manager.read().await;
        
        let conversation = conversation_manager.get_conversation(&user_id);
        let history_count = conversation.map(|c| c.messages.len()).unwrap_or(0);
        
        let info_text = format!(
            "🤖 **机器人配置信息**\n\n\
            📊 **当前模型**: {}\n\
            📚 **可用模型**: {}\n\
            💬 **历史对话数量**: {}/{}\n\
            🔧 **API地址**: {}\n\
            📝 **系统提示**: {}\n\
            ⏱️ **请求超时**: {}秒\n\
            🌐 **连接超时**: {}秒\n\
            📡 **流式超时**: {}秒\n\
            ⏰ **上下文超时**: {}小时\n\
            👤 **用户ID**: {}",
            config.current_model,
            config.available_models.join(", "),
            history_count,
            config.max_history,
            config.openai_base_url,
            config.system_prompt,
            config.request_timeout_secs,
            config.connect_timeout_secs,
            config.stream_timeout_secs,
            config.context_timeout_hours,
            user_id
        );
        
        bot.send_message(msg.chat.id, info_text)
            .parse_mode(ParseMode::MarkdownV2)
            .await?;
        
        Ok(())
    }
    
    async fn handle_clear_command(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let user_id = msg.from().unwrap().id.to_string();
        let mut conversation_manager = self.conversation_manager.write().await;
        
        conversation_manager.clear_conversation(&user_id);
        
        bot.send_message(msg.chat.id, "🗑️ 对话历史已清除，开始新的对话。").await?;
        
        Ok(())
    }
    
    async fn handle_help_command(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let help_text = format!(
            "🤖 **机器人帮助**\n\n\
            **可用命令：**\n\
            /start - 开始使用机器人\n\
            /help - 显示此帮助信息\n\
            /info - 显示当前配置信息\n\
            /clear - 清除对话历史\n\
            /config - 配置机器人设置\n\n\
            **配置选项：**\n\
            `/config model` - 选择模型\n\
            `/config history <数量>` - 设置历史对话数量 (1-99)\n\
            `/config prompt <提示内容>` - 设置系统提示\n\
            `/config timeout <小时>` - 设置上下文超时时间 (1-24小时)\n\n\
            💡 直接发送消息即可开始对话！"
        );
        
        bot.send_message(msg.chat.id, help_text)
            .parse_mode(ParseMode::MarkdownV2)
            .await?;
        
        Ok(())
    }
    
    async fn handle_start_command(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let user_name = msg.from().unwrap().first_name.clone();
        let welcome_text = format!(
            "👋 欢迎, {}!\n\n\
            我是一个AI聊天机器人，可以回答你的问题和进行对话。\n\n\
            使用 /help 查看所有可用命令。\n\n\
            💡 直接发送消息即可开始对话！",
            user_name
        );
        
        bot.send_message(msg.chat.id, welcome_text)
            .parse_mode(ParseMode::MarkdownV2)
            .await?;
        
        Ok(())
    }
    
    async fn handle_config_command(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let text = msg.text().unwrap().to_string();
        let parts: Vec<&str> = text.splitn(3, ' ').collect();
        let chat_id = msg.chat.id;
        
        if parts.len() < 2 {
            let help_text = format!(
                "⚙️ **配置指令帮助**\n\n\
                用法：\n\
                `/config model` - 选择模型\n\
                `/config history <数量>` - 设置历史对话数量 (1-99)\n\
                `/config prompt <提示内容>` - 设置系统提示\n\
                `/config timeout <小时>` - 设置上下文超时时间 (1-24小时)"
            );
            
            bot.send_message(chat_id, help_text)
                .parse_mode(ParseMode::MarkdownV2)
                .await?;
            return Ok(());
        }
        
        let subcommand = parts[1].to_string();
        
        let result = match subcommand.as_str() {
            "model" => self.handle_config_model(bot.clone(), msg.clone()).await,
            "history" => {
                if parts.len() == 3 {
                    if let Ok(count) = parts[2].parse::<usize>() {
                        self.handle_config_history(bot.clone(), msg.clone(), count).await
                    } else {
                        bot.send_message(chat_id, "❌ 请输入有效的数字。").await?;
                        Ok(())
                    }
                } else {
                    bot.send_message(chat_id, "❌ 请提供历史对话数量。用法：`/config history <数量>`").await?;
                    Ok(())
                }
            }
            "prompt" => {
                if parts.len() == 3 {
                    self.handle_config_prompt(bot.clone(), msg.clone(), parts[2].to_string()).await
                } else {
                    bot.send_message(chat_id, "❌ 请提供系统提示内容。用法：`/config prompt <提示内容>`").await?;
                    Ok(())
                }
            }
            "timeout" => {
                if parts.len() == 3 {
                    if let Ok(hours) = parts[2].parse::<u64>() {
                        self.handle_config_timeout(bot.clone(), msg.clone(), hours).await
                    } else {
                        bot.send_message(chat_id, "❌ 请输入有效的数字。").await?;
                        Ok(())
                    }
                } else {
                    bot.send_message(chat_id, "❌ 请提供超时时间。用法：`/config timeout <小时>`").await?;
                    Ok(())
                }
            }
            _ => {
                bot.send_message(chat_id, "❌ 未知配置选项。可用选项：model, history, prompt, timeout").await?;
                Ok(())
            }
        };
        
        if let Err(e) = result {
            error!("Error handling config subcommand {}: {}", subcommand, e);
            self.send_error_message(bot, chat_id, &format!("❌ 配置设置时出错: {}", e)).await?;
        }
        
        Ok(())
    }
    
    async fn handle_config_model(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let config = self.config.read().await;
        let mut keyboard = Vec::new();
        
        for model in config.available_models.iter() {
            let row = vec![InlineKeyboardButton::callback(
                if model == &config.current_model {
                    format!("✅ {}", model)
                } else {
                    model.clone()
                },
                format!("select_model:{}", model),
            )];
            keyboard.push(row);
        }
        
        let reply_markup = InlineKeyboardMarkup::new(keyboard);
        
        bot.send_message(msg.chat.id, "🤖 选择模型：")
            .reply_markup(reply_markup)
            .await?;
        
        Ok(())
    }
    
    async fn handle_config_history(&self, bot: Bot, msg: TelegramMessage, count: usize) -> Result<()> {
        let user_id = msg.from().unwrap().id.to_string();
        let count = count.min(99);
        
        {
            let mut config = self.config.write().await;
            config.set_max_history(count);
            config.save()?;
        }
        
        {
            let mut conversation_manager = self.conversation_manager.write().await;
            conversation_manager.set_max_history_for_user(&user_id, count);
        }
        
        bot.send_message(msg.chat.id, &format!("✅ 历史对话数量已设置为：{}", count)).await?;
        
        Ok(())
    }
    
    async fn handle_config_prompt(&self, bot: Bot, msg: TelegramMessage, prompt: String) -> Result<()> {
        {
            let mut config = self.config.write().await;
            config.set_system_prompt(prompt.clone());
            config.save()?;
        }
        
        bot.send_message(msg.chat.id, &format!("✅ 系统提示已设置为：{}", prompt)).await?;
        
        Ok(())
    }
    
    async fn handle_config_timeout(&self, bot: Bot, msg: TelegramMessage, hours: u64) -> Result<()> {
        {
            let mut config = self.config.write().await;
            config.set_context_timeout(hours);
            config.save()?;
        }
        
        bot.send_message(msg.chat.id, &format!("✅ 上下文超时时间已设置为：{}小时", hours)).await?;
        
        Ok(())
    }
    
    async fn handle_chat_message(&self, bot: Bot, msg: TelegramMessage) -> Result<()> {
        let user_id = msg.from().unwrap().id.to_string();
        let user_message = msg.text().unwrap().to_string();
        
        info!("Handling chat message from user: {}", user_id);
        info!("Message length: {} characters", user_message.len());
        
        // 发送"正在思考"消息
        info!("Sending thinking message...");
        let thinking_msg = bot.send_message(msg.chat.id, "🤔 正在思考...").await?;
        
        // 获取配置和对话历史
        info!("Loading configuration and conversation history...");
        let config = self.config.read().await;
        let mut conversation_manager = self.conversation_manager.write().await;
        let conversation = conversation_manager.get_or_create_conversation_with_timeout(&user_id, config.context_timeout_hours);
        
        // 添加用户消息到对话历史
        info!("Adding user message to conversation history");
        conversation.add_message("user", user_message.clone());
        
        // 构建API请求消息
        info!("Building API request with {} messages in history", conversation.get_messages().len());
        let mut messages = vec![ChatMessage {
            role: "system".to_string(),
            content: config.system_prompt.clone(),
        }];
        
        for msg in conversation.get_messages() {
            messages.push(ChatMessage {
                role: msg.role.clone(),
                content: msg.content.clone(),
            });
        }
        
        // 创建API请求
        info!("Creating API request for model: {}", config.current_model);
        let request = self.llm_client.create_request(
            config.current_model.clone(),
            messages,
            Some(0.7),
            Some(2000),
        );
        
        // 处理流式响应
        let stream_timeout = config.stream_timeout_secs;
        drop(config);
        
        let result = self.process_stream_response_with_timeout(bot.clone(), msg.chat.id, thinking_msg, request, stream_timeout).await;
        
        // 根据结果处理
        match result {
            Ok(response_text) => {
                // 添加助手回复到对话历史
                if !response_text.is_empty() {
                    info!("Adding assistant response to conversation history");
                    conversation.add_message("assistant", response_text);
                } else {
                    error!("Empty response received from LLM");
                    self.send_error_message(bot, msg.chat.id, "❌ 收到空回复，请重试").await?;
                }
            }
            Err(e) => {
                error!("Error processing stream response: {}", e);
                self.send_error_message(bot, msg.chat.id, &format!("❌ 处理响应时出错: {}", e)).await?;
            }
        }
        
        Ok(())
    }
    
    #[allow(dead_code)]
    async fn process_stream_response(
        &self,
        bot: Bot,
        chat_id: teloxide::types::ChatId,
        thinking_msg: teloxide::types::Message,
        request: ChatCompletionRequest,
    ) -> Result<String> {
        // 使用默认超时时间
        self.process_stream_response_with_timeout(bot, chat_id, thinking_msg, request, 180).await
    }
    
    async fn process_stream_response_with_timeout(
        &self,
        bot: Bot,
        chat_id: teloxide::types::ChatId,
        thinking_msg: teloxide::types::Message,
        request: ChatCompletionRequest,
        timeout_secs: u64,
    ) -> Result<String> {
        // 创建流
        info!("Creating stream with timeout {} seconds...", timeout_secs);
        let mut stream = self.llm_client.chat_completion_stream_with_timeout(request, timeout_secs).await?;
        info!("Stream created successfully, processing chunks...");
        
        // 创建生产者-消费者通道
        let (tx, rx) = mpsc::channel::<String>(100);
        let bot_clone = bot.clone();
        let chat_id_clone = chat_id;
        let handler_clone = self.clone();
        
        // 启动消费者任务
        let consumer_handle = tokio::spawn(async move {
            handler_clone.message_update_consumer(bot_clone, chat_id_clone, rx).await
        });
        
        let mut response_text = String::new();
        let mut chunk_count = 0;
        let mut first_chunk_sent = false;
        
        // 处理流式响应（生产者）
        while let Some(chunk_result) = stream.next().await {
            match chunk_result {
                Ok(chunk) => {
                    if !chunk.is_empty() {
                        chunk_count += 1;
                        response_text.push_str(&chunk);
                        
                        debug!("Processing chunk #{} with length: {}", chunk_count, chunk.len());
                        
                        // 第一次收到内容时，删除"思考中"消息并发送初始消息
                        if !first_chunk_sent {
                            info!("Deleting thinking message after receiving first chunk...");
                            if let Err(e) = bot.delete_message(thinking_msg.chat.id, thinking_msg.id).await {
                                error!("Failed to delete thinking message: {}", e);
                            }
                            
                            // 发送初始消息
                            let initial_text = self.convert_to_markdown(&response_text);
                            if let Err(e) = tx.send(initial_text).await {
                                error!("Failed to send initial text to consumer: {}", e);
                                return Err(anyhow::anyhow!("Failed to send initial text to consumer: {}", e));
                            }
                            
                            first_chunk_sent = true;
                        } else {
                            // 发送更新内容到消费者
                            let updated_text = self.convert_to_markdown(&response_text);
                            if let Err(e) = tx.send(updated_text).await {
                                error!("Failed to send update to consumer: {}", e);
                                // 如果通道已关闭，停止处理
                                break;
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Stream error: {}", e);
                    // 通知消费者出错
                    let _ = tx.send(String::new()).await;
                    return Err(anyhow::anyhow!("Stream error: {}", e));
                }
            }
        }
        
        // 关闭通道，通知消费者流结束
        drop(tx);
        
        // 等待消费者完成
        match consumer_handle.await {
            Ok(final_text) => {
                info!("Stream processing completed. Received {} chunks total.", chunk_count);
                info!("Final response length: {} characters", final_text.len());
                Ok(final_text)
            }
            Err(e) => {
                error!("Consumer task failed: {}", e);
                Err(anyhow::anyhow!("Consumer task failed: {}", e))
            }
        }
    }
    
    // 消费者任务：负责实际的消息编辑
    async fn message_update_consumer(
        &self,
        bot: Bot,
        chat_id: teloxide::types::ChatId,
        mut rx: mpsc::Receiver<String>,
    ) -> String {
        let mut current_msg_id: Option<MessageId> = None;
        let mut last_text = String::new();
        let mut last_edit_time = std::time::Instant::now();
        let mut buffer = String::new();
        
        // 配置批处理参数
        let batch_timeout = Duration::from_millis(500); // 500ms批处理间隔
        let max_batch_size = 100; // 最大批处理字符数
        
        loop {
            tokio::select! {
                // 接收新的文本更新
                text = rx.recv() => {
                    match text {
                        Some(new_text) => {
                            if new_text.is_empty() {
                                // 空字符串表示错误，退出循环
                                break;
                            }
                            
                            buffer = new_text.clone();
                            let now = std::time::Instant::now();
                            
                            // 检查是否应该立即更新（第一次或批处理条件满足）
                            let should_update = current_msg_id.is_none() || // 第一次更新
                                buffer.len() - last_text.len() >= max_batch_size || // 达到批处理大小
                                now.duration_since(last_edit_time) >= batch_timeout; // 超过批处理时间间隔
                            
                            if should_update {
                                if let Err(e) = self.update_message(&bot, chat_id, &mut current_msg_id, &buffer).await {
                                    error!("Failed to update message: {}", e);
                                } else {
                                    last_text = buffer.clone();
                                    last_edit_time = now;
                                }
                            }
                        }
                        None => {
                            // 通道已关闭，流结束
                            break;
                        }
                    }
                }
                // 批处理超时，强制更新
                _ = tokio::time::sleep(batch_timeout) => {
                    if !buffer.is_empty() && buffer != last_text {
                        if let Err(e) = self.update_message(&bot, chat_id, &mut current_msg_id, &buffer).await {
                            error!("Failed to update message on timeout: {}", e);
                        } else {
                            last_text = buffer.clone();
                            last_edit_time = std::time::Instant::now();
                        }
                    }
                }
            }
        }
        
        // 最后一次更新，确保显示完整内容
        if !buffer.is_empty() && buffer != last_text {
            if let Err(e) = self.update_message(&bot, chat_id, &mut current_msg_id, &buffer).await {
                error!("Failed to update final message: {}", e);
            }
        }
        
        buffer
    }
    
    // 更新消息的辅助函数
    async fn update_message(
        &self,
        bot: &Bot,
        chat_id: teloxide::types::ChatId,
        current_msg_id: &mut Option<MessageId>,
        text: &str,
    ) -> Result<()> {
        // 尝试解析Markdown，如果失败则使用纯文本
        let (content, parse_mode) = if self.is_valid_markdown(text) {
            (text.to_string(), Some(ParseMode::MarkdownV2))
        } else {
            // 如果Markdown无效，尝试修复或使用纯文本
            let fixed_text = self.fix_incomplete_markdown(text);
            if self.is_valid_markdown(&fixed_text) {
                (fixed_text, Some(ParseMode::MarkdownV2))
            } else {
                // 使用纯文本
                (text.to_string(), None)
            }
        };
        
        match *current_msg_id {
            Some(msg_id) => {
                // 编辑现有消息
                debug!("Editing message {}", msg_id);
                let edit_result = match parse_mode {
                    Some(mode) => {
                        bot.edit_message_text(chat_id, msg_id, &content)
                            .parse_mode(mode)
                            .await
                    }
                    None => {
                        bot.edit_message_text(chat_id, msg_id, &content)
                            .await
                    }
                };
                
                if let Err(e) = edit_result {
                    error!("Failed to edit message: {}", e);
                    // 如果编辑失败，尝试使用纯文本
                    if parse_mode.is_some() {
                        debug!("Attempting to edit message with plain text");
                        if let Err(e2) = bot.edit_message_text(chat_id, msg_id, text).await {
                            error!("Failed to edit message even with plain text: {}", e2);
                            return Err(anyhow::anyhow!("Failed to edit message: {}", e2));
                        }
                    } else {
                        return Err(anyhow::anyhow!("Failed to edit message: {}", e));
                    }
                }
            }
            None => {
                // 发送新消息
                info!("Sending new message with response");
                let send_result = match parse_mode {
                    Some(mode) => {
                        bot.send_message(chat_id, &content)
                            .parse_mode(mode)
                            .await
                    }
                    None => {
                        bot.send_message(chat_id, &content)
                            .await
                    }
                };
                
                match send_result {
                    Ok(sent_msg) => {
                        *current_msg_id = Some(sent_msg.id);
                    }
                    Err(e) => {
                        error!("Failed to send message: {}", e);
                        // 如果发送失败，尝试使用纯文本
                        if parse_mode.is_some() {
                            debug!("Attempting to send message with plain text");
                            match bot.send_message(chat_id, text).await {
                                Ok(sent_msg) => {
                                    *current_msg_id = Some(sent_msg.id);
                                }
                                Err(e2) => {
                                    error!("Failed to send message even with plain text: {}", e2);
                                    return Err(anyhow::anyhow!("Failed to send message: {}", e2));
                                }
                            }
                        } else {
                            return Err(anyhow::anyhow!("Failed to send message: {}", e));
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    // 检查Markdown是否有效（简单的检查）
    fn is_valid_markdown(&self, text: &str) -> bool {
        // 检查常见的未闭合的Markdown格式
        let mut bold_count = 0;
        let mut italic_count = 0;
        let mut code_count = 0;
        let mut code_block_count = 0;
        
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            match chars[i] {
                '*' => {
                    if i + 1 < chars.len() && chars[i + 1] == '*' {
                        bold_count += 1;
                        i += 2;
                    } else {
                        italic_count += 1;
                        i += 1;
                    }
                }
                '`' => {
                    if i + 2 < chars.len() && chars[i + 1] == '`' && chars[i + 2] == '`' {
                        code_block_count += 1;
                        i += 3;
                    } else {
                        code_count += 1;
                        i += 1;
                    }
                }
                _ => i += 1,
            }
        }
        
        // 检查是否所有格式都已闭合
        bold_count % 2 == 0 &&
        italic_count % 2 == 0 &&
        code_count % 2 == 0 &&
        code_block_count % 2 == 0
    }
    
    // 尝试修复不完整的Markdown
    fn fix_incomplete_markdown(&self, text: &str) -> String {
        let mut result = text.to_string();
        
        // 简单的修复策略：补全未闭合的格式
        let mut bold_count = 0;
        let mut italic_count = 0;
        let mut code_count = 0;
        let mut code_block_count = 0;
        
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            match chars[i] {
                '*' => {
                    if i + 1 < chars.len() && chars[i + 1] == '*' {
                        bold_count += 1;
                        i += 2;
                    } else {
                        italic_count += 1;
                        i += 1;
                    }
                }
                '`' => {
                    if i + 2 < chars.len() && chars[i + 1] == '`' && chars[i + 2] == '`' {
                        code_block_count += 1;
                        i += 3;
                    } else {
                        code_count += 1;
                        i += 1;
                    }
                }
                _ => i += 1,
            }
        }
        
        // 补全未闭合的格式
        if bold_count % 2 == 1 {
            result.push_str("**");
        }
        if italic_count % 2 == 1 {
            result.push('*');
        }
        if code_count % 2 == 1 {
            result.push('`');
        }
        if code_block_count % 2 == 1 {
            result.push_str("```");
        }
        
        result
    }
    
    async fn send_error_message(&self, bot: Bot, chat_id: teloxide::types::ChatId, error_text: &str) -> Result<()> {
        info!("Sending error message to user: {}", error_text);
        if let Err(e) = bot.send_message(chat_id, error_text).await {
            error!("Failed to send error message: {}", e);
            return Err(anyhow::anyhow!("Failed to send error message: {}", e));
        }
        Ok(())
    }
    
    pub async fn handle_callback_query(&self, bot: Bot, callback: CallbackQuery) -> Result<()> {
        if let Some(data) = callback.data.as_ref() {
            if data.starts_with("select_model:") {
                let model = data.strip_prefix("select_model:").unwrap();
                let user_id = callback.from.id.to_string();
                
                let result = {
                    let mut config = self.config.write().await;
                    config.set_current_model(model.to_string());
                    config.save()
                };
                
                match result {
                    Ok(_) => {
                        let text = format!("✅ 模型已切换到：{}", model);
                        
                        if let Some(message) = callback.message {
                            bot.edit_message_text(message.chat.id, message.id, text).await?;
                        } else {
                            bot.answer_callback_query(callback.id).await?;
                            return Ok(());
                        }
                        
                        bot.answer_callback_query(callback.id).await?;
                    }
                    Err(e) => {
                        error!("Error switching model for user {}: {}", user_id, e);
                        let error_text = format!("❌ 切换模型时出错: {}", e);
                        
                        if let Some(message) = callback.message {
                            bot.edit_message_text(message.chat.id, message.id, error_text).await?;
                        }
                        
                        bot.answer_callback_query(callback.id).await?;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    fn convert_to_markdown(&self, text: &str) -> String {
        // 简单的Markdown转换，可以根据需要扩展
        text.replace("**", "*")
            .replace("```", "```\n")
    }
}