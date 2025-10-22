use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub messages: Vec<Message>,
    pub max_history: usize,
    pub last_activity: u64, // Unix timestamp in seconds
}

impl Conversation {
    pub fn new(max_history: usize) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        Self {
            id: Uuid::new_v4().to_string(),
            messages: Vec::new(),
            max_history,
            last_activity: now,
        }
    }
    
    pub fn add_message(&mut self, role: &str, content: String) {
        // Update last activity timestamp
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.last_activity = now;
        
        self.messages.push(Message {
            role: role.to_string(),
            content,
        });
        
        // 保持历史记录在限制范围内
        if self.messages.len() > self.max_history * 2 {
            // 保留系统消息（如果有）和最近的消息
            let system_messages: Vec<Message> = self.messages
                .iter()
                .filter(|m| m.role == "system")
                .cloned()
                .collect();
            
            let recent_messages: Vec<Message> = self.messages
                .iter()
                .rev()
                .take(self.max_history * 2 - system_messages.len())
                .cloned()
                .rev()
                .collect();
            
            self.messages = system_messages.into_iter().chain(recent_messages).collect();
        }
    }
    
    pub fn clear(&mut self) {
        self.messages.clear();
        // Update last activity timestamp
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.last_activity = now;
    }
    
    pub fn set_max_history(&mut self, max_history: usize) {
        self.max_history = max_history;
        // 如果当前消息数量超过新的限制，截断
        if self.messages.len() > max_history * 2 {
            let system_messages: Vec<Message> = self.messages
                .iter()
                .filter(|m| m.role == "system")
                .cloned()
                .collect();
            
            let recent_messages: Vec<Message> = self.messages
                .iter()
                .rev()
                .take(max_history * 2 - system_messages.len())
                .cloned()
                .rev()
                .collect();
            
            self.messages = system_messages.into_iter().chain(recent_messages).collect();
        }
    }
    
    pub fn get_messages(&self) -> &[Message] {
        &self.messages
    }
    
    pub fn is_context_expired(&self, timeout_hours: u64) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let timeout_seconds = timeout_hours * 3600;
        now.saturating_sub(self.last_activity) > timeout_seconds
    }
    
    pub fn reset_context(&mut self) {
        self.messages.clear();
        // Update last activity timestamp
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.last_activity = now;
    }
}

#[derive(Debug, Clone)]
pub struct ConversationManager {
    conversations: HashMap<String, Conversation>,
    default_max_history: usize,
}

impl ConversationManager {
    pub fn new(default_max_history: usize) -> Self {
        Self {
            conversations: HashMap::new(),
            default_max_history,
        }
    }
    
    #[allow(dead_code)]
    pub fn get_or_create_conversation(&mut self, user_id: &str) -> &mut Conversation {
        if !self.conversations.contains_key(user_id) {
            self.conversations.insert(
                user_id.to_string(),
                Conversation::new(self.default_max_history),
            );
        }
        self.conversations.get_mut(user_id).unwrap()
    }
    
    pub fn get_or_create_conversation_with_timeout(&mut self, user_id: &str, timeout_hours: u64) -> &mut Conversation {
        if !self.conversations.contains_key(user_id) {
            self.conversations.insert(
                user_id.to_string(),
                Conversation::new(self.default_max_history),
            );
        }
        
        let conversation = self.conversations.get_mut(user_id).unwrap();
        
        // Check if context is expired and reset if needed
        if conversation.is_context_expired(timeout_hours) {
            conversation.reset_context();
        }
        
        conversation
    }
    
    pub fn clear_conversation(&mut self, user_id: &str) {
        if let Some(conv) = self.conversations.get_mut(user_id) {
            conv.clear();
        }
    }
    
    pub fn set_max_history_for_user(&mut self, user_id: &str, max_history: usize) {
        if let Some(conv) = self.conversations.get_mut(user_id) {
            conv.set_max_history(max_history);
        }
    }
    
    #[allow(dead_code)]
    pub fn set_default_max_history(&mut self, max_history: usize) {
        self.default_max_history = max_history;
    }
    
    pub fn get_conversation(&self, user_id: &str) -> Option<&Conversation> {
        self.conversations.get(user_id)
    }
}