use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use anyhow::{Result, anyhow};
use futures::stream::Stream;
use futures::StreamExt;
use std::pin::Pin;
use log::{info, error, debug};
use std::str;

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct ChatCompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ChatCompletionChoice {
    #[allow(dead_code)]
    pub index: i32,
    #[allow(dead_code)]
    pub message: Option<ChatMessage>,
    pub delta: Option<ChatMessageDelta>,
    #[allow(dead_code)]
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChatMessageDelta {
    #[allow(dead_code)]
    pub role: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChatCompletionResponse {
    #[allow(dead_code)]
    pub id: String,
    #[allow(dead_code)]
    pub created: u64,
    #[allow(dead_code)]
    pub model: String,
    pub choices: Vec<ChatCompletionChoice>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct ChatCompletionResponseFull {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<ChatCompletionChoice>,
    pub usage: Option<Usage>,
}

pub struct LLMClient {
    client: Client,
    base_url: String,
    api_key: String,
}

impl LLMClient {
    #[allow(dead_code)]
    pub fn new(base_url: String, api_key: String) -> Self {
        Self::new_with_timeouts(base_url, api_key, 300, 30, 180)
    }
    
    pub fn new_with_timeouts(
        base_url: String,
        api_key: String,
        request_timeout_secs: u64,
        connect_timeout_secs: u64,
        _stream_timeout_secs: u64
    ) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(request_timeout_secs))
            .connect_timeout(Duration::from_secs(connect_timeout_secs))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .expect("Failed to create HTTP client");
        
        Self {
            client,
            base_url,
            api_key,
        }
    }
    
    #[allow(dead_code)]
    pub async fn chat_completion(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<ChatCompletionResponseFull> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        
        // Implement retry logic for better reliability
        let mut retries = 3;
        let mut last_error = None;
        
        while retries > 0 {
            let response = self.client
                .post(&url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&request)
                .send()
                .await;
                
            match response {
                Ok(resp) => {
                    let status = resp.status();
                    if !status.is_success() {
                        let error_text = resp.text().await.unwrap_or_default();
                        last_error = Some(anyhow!("API request failed with status {}: {}", status, error_text));
                        retries -= 1;
                        if retries > 0 {
                            info!("Retrying request... {} attempts left", retries);
                            tokio::time::sleep(Duration::from_secs(2)).await;
                        }
                        continue;
                    }
                    
                    match resp.json().await {
                        Ok(response_json) => return Ok(response_json),
                        Err(e) => {
                            last_error = Some(anyhow!("Failed to parse response JSON: {}", e));
                            retries -= 1;
                            if retries > 0 {
                                info!("Retrying request... {} attempts left", retries);
                                tokio::time::sleep(Duration::from_secs(2)).await;
                            }
                        }
                    }
                }
                Err(e) => {
                    last_error = Some(anyhow!("Request failed: {}", e));
                    retries -= 1;
                    if retries > 0 {
                        info!("Retrying request... {} attempts left", retries);
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    }
                }
            }
        }
        
        Err(last_error.unwrap_or_else(|| anyhow!("All retry attempts failed")))
    }
    
    #[allow(dead_code)]
    pub async fn chat_completion_stream(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<String>> + Send>>> {
        self.chat_completion_stream_with_timeout(request, 180).await
    }
    
    pub async fn chat_completion_stream_with_timeout(
        &self,
        request: ChatCompletionRequest,
        timeout_secs: u64,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<String>> + Send>>> {
        info!("Starting chat completion stream request");
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        info!("Sending request to API endpoint: {}", &url);
        
        let stream_request = ChatCompletionRequest {
            stream: true,
            ..request
        };
        
        info!("Sending request to model: {}", stream_request.model);
        debug!("Request contains {} messages", stream_request.messages.len());
        
        // Implement retry logic for streaming requests
        let mut retries = 2;
        let mut last_error = None;
        
        while retries > 0 {
            let response = self.client
                .post(&url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .timeout(Duration::from_secs(timeout_secs))
                .json(&stream_request)
                .send()
                .await;
                
            match response {
                Ok(resp) => {
                    info!("Received response with status: {}", resp.status());
                    
                    let status = resp.status();
                    if !status.is_success() {
                        let error_text = resp.text().await.unwrap_or_default();
                        error!("API request failed with status: {}", status);
                        error!("Error response: {}", error_text);
                        last_error = Some(anyhow!("API request failed: {}", error_text));
                        retries -= 1;
                        if retries > 0 {
                            info!("Retrying stream request... {} attempts left", retries);
                            tokio::time::sleep(Duration::from_secs(2)).await;
                        }
                        continue;
                    }

                    info!("Starting to process byte stream...");
                    let byte_stream = resp.bytes_stream();
                    
                    // Process the stream
                    let stream = byte_stream
                        .map(|chunk_result| {
                            match chunk_result {
                                Ok(bytes) => {
                                    let chunk_str = match str::from_utf8(&bytes) {
                                        Ok(s) => s,
                                        Err(e) => {
                                            error!("Failed to convert bytes to UTF-8: {}", e);
                                            return vec![];
                                        }
                                    };
                                    
                                    let mut results = Vec::new();
                                    let mut buffer = String::new();
                                    
                                    // Process the chunk, handling partial SSE data
                                    for line in chunk_str.lines() {
                                        // If we have a buffer, prepend it to the current line
                                        let full_line = if !buffer.is_empty() {
                                            let combined = format!("{}{}", buffer, line);
                                            buffer.clear();
                                            combined
                                        } else {
                                            line.to_string()
                                        };
                                        
                                        // Check if this is a complete SSE line
                                        if full_line.starts_with("data: ") {
                                            let data = &full_line[6..];
                                            if data.trim() == "[DONE]" {
                                                info!("Received [DONE] signal, ending stream");
                                                continue;
                                            }
                                            
                                            debug!("Received raw data: {}", data);
                                            
                                            if let Ok(response) = serde_json::from_str::<ChatCompletionResponse>(data) {
                                                if let Some(choice) = response.choices.first() {
                                                    if let Some(delta) = &choice.delta {
                                                        if let Some(content) = &delta.content {
                                                            results.push(Ok(content.clone()));
                                                            debug!("Received content chunk");
                                                        }
                                                    }
                                                }
                                            } else {
                                                debug!("Failed to parse line as JSON: {}", &full_line[..std::cmp::min(50, full_line.len())]);
                                            }
                                        } else if !full_line.is_empty() {
                                            // Incomplete line, save it for the next chunk
                                            buffer = full_line;
                                        }
                                    }
                                    
                                    results
                                }
                                Err(e) => {
                                    error!("Error receiving chunk: {}", e);
                                    vec![Err(anyhow!("Stream error: {}", e))]
                                }
                            }
                        })
                        .flat_map(futures::stream::iter);
                    
                    info!("Stream processing setup complete");
                    return Ok(Box::pin(stream));
                }
                Err(e) => {
                    error!("Stream request failed: {}", e);
                    last_error = Some(anyhow!("Stream request failed: {}", e));
                    retries -= 1;
                    if retries > 0 {
                        info!("Retrying stream request... {} attempts left", retries);
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    }
                }
            }
        }
        
        Err(last_error.unwrap_or_else(|| anyhow!("All stream retry attempts failed")))
    }
    
    pub fn create_request(
        &self,
        model: String,
        messages: Vec<ChatMessage>,
        temperature: Option<f32>,
        max_tokens: Option<u32>,
    ) -> ChatCompletionRequest {
        ChatCompletionRequest {
            model,
            messages,
            stream: false,
            temperature,
            max_tokens,
        }
    }
}