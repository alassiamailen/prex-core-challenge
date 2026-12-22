use crate::dto::agent::tool_call_dto::ToolCall;
use serde::{Deserialize, Serialize};

/// Model message role
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum ModelRole {
    /// System instructions
    System,
    /// User message
    User,
    /// Assistant response
    Assistant,
    /// Tool execution result
    Tool,
}

/// Model message struct
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct ModelMessage {
    // message role
    pub role: ModelRole,
    // message content
    pub content: Option<String>,
    // tool calls requested by the model
    pub tool_calls: Vec<ToolCall>,
    // tool call id this message responds to
    pub tool_call_id: Option<String>,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario:
    /// Creates a [ModelMessage] struct with valid values
    /// Expectation:
    /// A [ModelMessage] with proper values should be created
    #[test]
    fn when_create_model_message_with_proper_values_should_retrieve_set_values() {
        let target = ModelMessage {
            role: ModelRole::Assistant,
            content: Some("Your balance is 1500".to_string()),
            tool_calls: vec![],
            tool_call_id: None,
        };

        assert_eq!(ModelRole::Assistant, target.role);
        assert_eq!("Your balance is 1500", target.content.unwrap());
        assert!(target.tool_calls.is_empty());
        assert_eq!(None, target.tool_call_id);
    }

    /// Scenario:
    /// Creates a [ModelRole] with a valid value
    /// Expectation:
    /// The role should be created correctly
    #[test]
    fn when_create_model_role_should_retrieve_set_value() {
        let target = ModelRole::Tool;

        assert_eq!(ModelRole::Tool, target);
    }
}
