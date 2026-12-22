use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Ollama tool call struct
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct OllamaToolCall {
    // tool call identifier, Ollama may omit it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    // function requested by the model
    pub function: OllamaFunctionCall,
}

/// Ollama function call struct
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct OllamaFunctionCall {
    // requested function name
    pub name: String,
    // arguments provided by the model
    pub arguments: Value,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Scenario: Create an [OllamaToolCall] struct with valid values
    /// Expectation: An [OllamaToolCall] with proper values should be created
    #[tokio::test]
    async fn when_create_ollama_tool_call_with_proper_values_should_retrieve_set_values() {
        // Arrange
        let function = OllamaFunctionCall {
            name: "get_current_balance".to_string(),
            arguments: json!({}),
        };

        // Act
        let target = OllamaToolCall {
            id: Some("call_123".to_string()),
            function,
        };

        // Assert
        assert_eq!(Some("call_123"), target.id.as_deref());
        assert_eq!("get_current_balance", target.function.name);
        assert_eq!(json!({}), target.function.arguments);
    }

    /// Scenario: Deserialize an Ollama tool call without an id
    /// Expectation: The id should be None and the function should be retrieved
    #[tokio::test]
    async fn when_tool_call_has_no_id_should_deserialize_with_none_id() {
        // Arrange
        let tool_call = json!({
            "function": {
                "name": "get_current_balance",
                "arguments": {}
            }
        });

        // Act
        let target: OllamaToolCall = serde_json::from_value(tool_call).unwrap();

        // Assert
        assert_eq!(None, target.id);
        assert_eq!("get_current_balance", target.function.name);
    }

    /// Scenario: Serialize an Ollama tool call with an id
    /// Expectation: The name and arguments should be nested inside function
    #[tokio::test]
    async fn when_serialize_tool_call_should_nest_name_and_arguments_in_function() {
        // Arrange
        let tool_call = OllamaToolCall {
            id: Some("call_123".to_string()),
            function: OllamaFunctionCall {
                name: "get_current_balance".to_string(),
                arguments: json!({}),
            },
        };

        // Act
        let target = serde_json::to_value(&tool_call).unwrap();

        // Assert
        assert_eq!(
            json!({
                "id": "call_123",
                "function": {
                    "name": "get_current_balance",
                    "arguments": {}
                }
            }),
            target
        );
    }
}
