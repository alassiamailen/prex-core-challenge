use crate::dto::ollama::ollama_message_dto::OllamaMessage;
use crate::dto::ollama::ollama_tool_definition_dto::OllamaToolDefinition;
use serde::Serialize;

/// Ollama request struct
#[derive(Serialize, PartialEq, Debug, Clone)]
pub struct OllamaRequest {
    // model name
    pub model: String,
    // conversation messages
    pub messages: Vec<OllamaMessage>,
    // tools available to the model
    pub tools: Vec<OllamaToolDefinition>,
    // whether the response is sent in parts
    pub stream: bool,
    // whether the model reasons before answering
    pub think: bool,
    // generation options
    pub options: OllamaOptions,
}

/// Ollama generation options struct
#[derive(Serialize, PartialEq, Debug, Clone)]
pub struct OllamaOptions {
    // maximum number of tokens to generate
    pub num_predict: u32,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::agent::model_message_dto::ModelRole;
    use serde_json::json;

    /// Scenario: Serialize an Ollama request with valid values
    /// Expectation: The JSON should match the format expected by Ollama
    #[tokio::test]
    async fn when_serialize_request_should_use_ollama_format() {
        // Arrange
        let request = OllamaRequest {
            model: "qwen3.5:4b".to_string(),
            messages: vec![OllamaMessage {
                role: ModelRole::User,
                content: "Cual es mi saldo?".to_string(),
                tool_calls: vec![],
                tool_call_id: None,
            }],
            tools: vec![],
            stream: false,
            think: false,
            options: OllamaOptions { num_predict: 300 },
        };

        // Act
        let target = serde_json::to_value(&request).unwrap();

        // Assert
        assert_eq!(
            json!({
                "model": "qwen3.5:4b",
                "messages": [{ "role": "user", "content": "Cual es mi saldo?" }],
                "tools": [],
                "stream": false,
                "think": false,
                "options": { "num_predict": 300 }
            }),
            target
        );
    }
}
