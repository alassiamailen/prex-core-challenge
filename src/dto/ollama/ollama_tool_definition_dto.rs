use crate::dto::agent::tool_definition_dto::ToolDefinition;
use serde::Serialize;

/// Ollama tool definition struct
#[derive(Serialize, PartialEq, Debug, Clone)]
pub struct OllamaToolDefinition {
    // tool type, Ollama expects "function"
    #[serde(rename = "type")]
    pub tool_type: String,
    // function available to the model
    pub function: ToolDefinition,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Scenario: Serialize an Ollama tool definition
    /// Expectation: The tool type should be sent as "type" and the tool nested inside function
    #[tokio::test]
    async fn when_serialize_tool_definition_should_use_ollama_format() {
        // Arrange
        let tool_definition = OllamaToolDefinition {
            tool_type: "function".to_string(),
            function: ToolDefinition {
                name: "get_current_balance".to_string(),
                description: "Gets the current user's balance".to_string(),
                parameters: json!({ "type": "object", "properties": {} }),
            },
        };

        // Act
        let target = serde_json::to_value(&tool_definition).unwrap();

        // Assert
        assert_eq!(
            json!({
                "type": "function",
                "function": {
                    "name": "get_current_balance",
                    "description": "Gets the current user's balance",
                    "parameters": { "type": "object", "properties": {} }
                }
            }),
            target
        );
    }
}
