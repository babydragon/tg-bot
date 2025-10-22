use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use anyhow::{Result, Context};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub telegram_bot_token: String,
    pub openai_base_url: String,
    pub openai_api_key: String,
    pub available_models: Vec<String>,
    pub allowed_users: Vec<String>,
    pub max_history: usize,
    pub system_prompt: String,
    pub current_model: String,
    pub request_timeout_secs: u64,
    pub connect_timeout_secs: u64,
    pub stream_timeout_secs: u64,
    pub context_timeout_hours: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            telegram_bot_token: String::new(),
            openai_base_url: "https://api.openai.com/v1".to_string(),
            openai_api_key: String::new(),
            available_models: vec!["gpt-3.5-turbo".to_string()],
            allowed_users: Vec::new(),
            max_history: 10,
            system_prompt: "You are a helpful assistant.".to_string(),
            current_model: "gpt-3.5-turbo".to_string(),
            request_timeout_secs: 300, // 5 minutes
            connect_timeout_secs: 30,  // 30 seconds
            stream_timeout_secs: 180,  // 3 minutes
            context_timeout_hours: 1,  // 1 hour
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        // 首先尝试从环境变量加载
        let mut config = Self::from_env();
        
        // 然后尝试从配置文件加载并合并
        if let Ok(file_config) = Self::from_file("config.json") {
            // 环境变量优先级高于配置文件
            if config.telegram_bot_token.is_empty() {
                config.telegram_bot_token = file_config.telegram_bot_token;
            }
            if config.openai_base_url == "https://api.openai.com/v1" {
                config.openai_base_url = file_config.openai_base_url;
            }
            if config.openai_api_key.is_empty() {
                config.openai_api_key = file_config.openai_api_key;
            }
            if config.available_models.is_empty() {
                config.available_models = file_config.available_models;
            }
            if config.allowed_users.is_empty() {
                config.allowed_users = file_config.allowed_users;
            }
            if config.max_history == 10 {
                config.max_history = file_config.max_history;
            }
            if config.system_prompt == "You are a helpful assistant." {
                config.system_prompt = file_config.system_prompt;
            }
            if config.current_model == "gpt-3.5-turbo" {
                config.current_model = file_config.current_model;
            }
            if config.request_timeout_secs == 300 {
                config.request_timeout_secs = file_config.request_timeout_secs;
            }
            if config.connect_timeout_secs == 30 {
                config.connect_timeout_secs = file_config.connect_timeout_secs;
            }
            if config.stream_timeout_secs == 180 {
                config.stream_timeout_secs = file_config.stream_timeout_secs;
            }
            if config.context_timeout_hours == 1 {
                config.context_timeout_hours = file_config.context_timeout_hours;
            }
        }
        
        Ok(config)
    }
    
    pub fn from_env() -> Self {
        Self {
            telegram_bot_token: std::env::var("TELEGRAM_BOT_TOKEN").unwrap_or_default(),
            openai_base_url: std::env::var("OPENAI_BASE_URL").unwrap_or_else(|_| "https://api.openai.com/v1".to_string()),
            openai_api_key: std::env::var("OPENAI_API_KEY").unwrap_or_default(),
            available_models: std::env::var("AVAILABLE_MODELS")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            allowed_users: std::env::var("ALLOWED_USERS")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            max_history: std::env::var("MAX_HISTORY")
                .unwrap_or_default()
                .parse()
                .unwrap_or(10),
            system_prompt: std::env::var("SYSTEM_PROMPT").unwrap_or_else(|_| "You are a helpful assistant.".to_string()),
            current_model: std::env::var("CURRENT_MODEL").unwrap_or_else(|_| "gpt-3.5-turbo".to_string()),
            request_timeout_secs: std::env::var("REQUEST_TIMEOUT_SECS")
                .unwrap_or_default()
                .parse()
                .unwrap_or(300),
            connect_timeout_secs: std::env::var("CONNECT_TIMEOUT_SECS")
                .unwrap_or_default()
                .parse()
                .unwrap_or(30),
            stream_timeout_secs: std::env::var("STREAM_TIMEOUT_SECS")
                .unwrap_or_default()
                .parse()
                .unwrap_or(180),
            context_timeout_hours: std::env::var("CONTEXT_TIMEOUT_HOURS")
                .unwrap_or_default()
                .parse()
                .unwrap_or(1),
        }
    }
    
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path)
            .context("Failed to read config file")?;
        serde_json::from_str(&content)
            .context("Failed to parse config file")
    }
    
    pub fn save(&self) -> Result<()> {
        let content = serde_json::to_string_pretty(self)
            .context("Failed to serialize config")?;
        fs::write("config.json", content)
            .context("Failed to write config file")
    }
    
    pub fn is_user_allowed(&self, user_id: &str) -> bool {
        self.allowed_users.is_empty() || self.allowed_users.contains(&user_id.to_string())
    }
    
    pub fn set_current_model(&mut self, model: String) {
        if self.available_models.contains(&model) {
            self.current_model = model;
        }
    }
    
    pub fn set_max_history(&mut self, max_history: usize) {
        self.max_history = max_history.min(99);
    }
    
    pub fn set_system_prompt(&mut self, prompt: String) {
        self.system_prompt = prompt;
    }
    
    #[allow(dead_code)]
    pub fn set_request_timeout(&mut self, timeout_secs: u64) {
        self.request_timeout_secs = timeout_secs.max(60).min(600); // Between 1 and 10 minutes
    }
    
    #[allow(dead_code)]
    pub fn set_connect_timeout(&mut self, timeout_secs: u64) {
        self.connect_timeout_secs = timeout_secs.max(10).min(120); // Between 10 and 120 seconds
    }
    
    #[allow(dead_code)]
    pub fn set_stream_timeout(&mut self, timeout_secs: u64) {
        self.stream_timeout_secs = timeout_secs.max(60).min(300); // Between 1 and 5 minutes
    }
    
    pub fn set_context_timeout(&mut self, timeout_hours: u64) {
        self.context_timeout_hours = timeout_hours.max(1).min(24); // Between 1 and 24 hours
    }
}