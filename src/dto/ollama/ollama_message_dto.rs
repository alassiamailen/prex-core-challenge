use crate::dto::agent::model_message_dto::ModelRole;
use crate::dto::ollama::ollama_tool_call_dto::OllamaToolCall;
use serde::{Deserialize, Serialize};

/// Ollama message struct
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct OllamaMessage {
    // message role
    pub role: ModelRole,
    // message content, empty when the model requests tools
    pub content: String,
    // tool calls requested by the model
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<OllamaToolCall>,
    // tool call id this message responds to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Scenario: Deserialize an Ollama message that requests a tool
    /// Expectation: The tool call id, name and arguments should be retrieved
    #[tokio::test]
    async fn when_message_has_tool_calls_should_deserialize_tool_call() {
        // Arrange
        let response = json!({
            "role": "assistant",
            "content": "",
            "tool_calls": [{
                "id": "call_5p7wd040",
                "function": {
                    "index": 0,
                    "name": "get_current_balance",
                    "arguments": {}
                }
            }]
        });

        // Act
        let target: OllamaMessage = serde_json::from_value(response).unwrap();

        // Assert
        assert_eq!(ModelRole::Assistant, target.role);
        assert_eq!("", target.content);
        assert_eq!(1, target.tool_calls.len());
        assert_eq!(Some("call_5p7wd040"), target.tool_calls[0].id.as_deref());
        assert_eq!("get_current_balance", target.tool_calls[0].function.name);
        assert_eq!(json!({}), target.tool_calls[0].function.arguments);
    }

    /// Scenario: Deserialize an Ollama message with a final response
    /// Expectation: The content should be retrieved without tool calls
    #[tokio::test]
    async fn when_message_has_no_tool_calls_should_deserialize_content() {
        // Arrange
        let response = json!({
            "role": "assistant",
            "content": "Tu saldo es 1500.00"
        });

        // Act
        let target: OllamaMessage = serde_json::from_value(response).unwrap();

        // Assert
        assert_eq!("Tu saldo es 1500.00", target.content);
        assert!(target.tool_calls.is_empty());
        assert_eq!(None, target.tool_call_id);
    }

    /// Scenario: Serialize an Ollama message without tool data
    /// Expectation: Only the role and content should be sent
    #[tokio::test]
    async fn when_message_has_no_tool_data_should_serialize_only_role_and_content() {
        // Arrange
        let message = OllamaMessage {
            role: ModelRole::User,
            content: "Cual es mi saldo?".to_string(),
            tool_calls: vec![],
            tool_call_id: None,
        };

        // Act
        let target = serde_json::to_value(&message).unwrap();

        // Assert
        assert_eq!(
            json!({ "role": "user", "content": "Cual es mi saldo?" }),
            target
        );
    }
}
