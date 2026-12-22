use crate::dto::agent::model_message_dto::ModelMessage;
use crate::dto::agent::tool_definition_dto::ToolDefinition;
use serde::{Deserialize, Serialize};

/// Model request struct
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct ModelRequest {
    // conversation messages
    pub messages: Vec<ModelMessage>,
    // tools available to the model
    pub tools: Vec<ToolDefinition>,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::agent::model_message_dto::ModelRole;
    use serde_json::json;

    /// Scenario:
    /// Creates a [ModelRequest] struct with valid values
    /// Expectation:
    /// A [ModelRequest] with proper values should be created
    #[test]
    fn when_create_model_request_with_proper_values_should_retrieve_set_values() {
        let target = ModelRequest {
            messages: vec![ModelMessage {
                role: ModelRole::User,
                content: Some("What is my balance?".to_string()),
                tool_calls: vec![],
                tool_call_id: None,
            }],
            tools: vec![ToolDefinition {
                name: "get_current_balance".to_string(),
                description: "Gets the current user's balance".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {},
                    "required": []
                }),
            }],
        };

        assert_eq!(1, target.messages.len());
        assert_eq!(ModelRole::User, target.messages[0].role);
        assert_eq!(
            "What is my balance?",
            target.messages[0].content.as_ref().unwrap()
        );

        assert_eq!(1, target.tools.len());
        assert_eq!("get_current_balance", target.tools[0].name);
    }
}
