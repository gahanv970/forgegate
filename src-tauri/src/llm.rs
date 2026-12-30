use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env;

/// Request body for Ollama chat completion.
#[derive(Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
}

/// Request body for OpenAI-compatible chat completion.
#[derive(Serialize)]
struct OpenAIChatRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    temperature: Option<f32>,
}

/// Message for Ollama.
#[derive(Serialize, Clone)]
struct OllamaMessage {
    role: String,
    content: String,
}

/// Message for OpenAI-compatible.
#[derive(Serialize, Clone)]
struct OpenAIMessage {
    role: String,
    content: String,
}

/// Response choice for Ollama.
#[derive(Deserialize)]
struct OllamaResponseChoice {
    message: OllamaMessage,
}

/// Response choice for OpenAI.
#[derive(Deserialize)]
struct OpenAIResponseChoice {
    message: OpenAIMessage,
}/// Full Ollama response.
#[derive(Deserialize)]
struct OllamaResponse {
    #[allow(dead_code)]
    model: String,
    #[allow(dead_code)]
    created: u64,
    choices: Vec<OllamaResponseChoice>,
}

/// Full OpenAI-compatible response.
#[derive(Deserialize)]
struct OpenAIResponse {
    #[allow(dead_code)]
    id: String,
    #[allow(dead_code)]
    object: String,
    #[allow(dead_code)]
    created: u64,
    choices: Vec<OpenAIResponseChoice>,
}

/// Complete a chat request using the given model configuration.
///
/// Supports:
/// - **Ollama**: `POST {base_url}/api/chat`
/// - **OpenAI-compatible**: `POST {base_url}/chat/completions`
pub async fn complete(
    config: &crate::models::ModelConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("Client build error: {}", e))?;

    let base_url = config.base_url.trim_end_matches('/');

    // Determine provider and make the appropriate request
    let provider = &config.provider;

    match provider {
        crate::models::ModelProvider::Ollama => {
            ollama_complete(&client, base_url, config, system_prompt, user_prompt).await
        }
        crate::models::ModelProvider::OpenAICompatible | crate::models::ModelProvider::OpenAI => {
            openai_complete(&client, base_url, config, system_prompt, user_prompt).await
        }
        _ => Err(format!(
            "Unsupported provider: {:?}",
            config.provider
        )),
    }
}

async fn ollama_complete(
    client: &Client,
    base_url: &str,
    config: &crate::models::ModelConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let model_name = &config.model_name;

    let request = OllamaChatRequest {
        model: model_name.clone(),
        messages: vec![
            OllamaMessage {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            OllamaMessage {
                role: "user".to_string(),
                content: user_prompt.to_string(),
            },
        ],
        stream: false,
    };

    let url = format!("{}/api/chat", base_url);
    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Ollama request error: {}", e))?;

    if response.status().is_client_error() || response.status().is_server_error() {
        let body = response
            .text()
            .await
            .unwrap_or_default();
        return Err(format!(
            "Ollama API error {}: {}",
            response.status(),
            body
        ));
    }

    let ollama_resp: OllamaResponse = response
        .json()
        .await
        .map_err(|e| format!("Ollama JSON parse error: {}", e))?;

    let choice = ollama_resp
        .choices
        .first()
        .ok_or_else(|| "Ollama response had no choices".to_string())?;

    Ok(choice.message.content.clone())
}

async fn openai_complete(
    client: &Client,
    base_url: &str,
    config: &crate::models::ModelConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let model_name = &config.model_name;

    // Read API key from environment if env_var is set
    let api_key = if !config.api_key_env_var.is_empty() {
        env::var(&config.api_key_env_var)
            .unwrap_or_default()
            .trim()
            .to_string()
    } else {
        String::new()
    };

    let request = OpenAIChatRequest {
        model: model_name.clone(),
        messages: vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: user_prompt.to_string(),
            },
        ],
        temperature: Some(0.7),
    };

    let url = format!("{}/chat/completions", base_url);
    let mut req = client.post(&url).json(&request);

    // Add Authorization header if we have an API key
    if !api_key.is_empty() {
        req = req.header("Authorization", format!("Bearer {}", api_key));
    }

    let response = req.send().await.map_err(|e| format!("OpenAI request error: {}", e))?;

    if response.status().is_client_error() || response.status().is_server_error() {
        let body = response
            .text()
            .await
            .unwrap_or_default();
        return Err(format!(
            "OpenAI API error {}: {}",
            response.status(),
            body
        ));
    }

    let openai_resp: OpenAIResponse = response
        .json()
        .await
        .map_err(|e| format!("OpenAI JSON parse error: {}", e))?;

    let choice = openai_resp
        .choices
        .first()
        .ok_or_else(|| "OpenAI response had no choices".to_string())?;

    Ok(choice.message.content.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn test_ollama_request_builds_client() {
        let config = crate::models::ModelConfig {
            provider: crate::models::ModelProvider::Ollama,
            base_url: "http://localhost:11434".to_string(),
            model_name: "llama2".to_string(),
            api_key_env_var: String::new(),
        };

        // Just test that the complete function can be called and builds a client
        // We don't actually connect to Ollama, just verify no panic on client build
        let _result = crate::llm::complete(&config, "system", "user").await;
        // If we get here, the client was built successfully
    }

    #[tokio::test]
    async fn test_openai_request_builds_client() {
        let config = crate::models::ModelConfig {
            provider: crate::models::ModelProvider::OpenAICompatible,
            base_url: "https://api.openai.com/v1".to_string(),
            model_name: "gpt-4o".to_string(),
            api_key_env_var: "OPENAI_API_KEY".to_string(),
        };

        let _result = crate::llm::complete(&config, "system", "user").await;
    }
}