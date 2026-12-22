use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Tool call struct
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct ToolCall {
    // unique tool call identifier
    pub id: String,
    // requested tool name
    pub name: String,
    // arguments provided by the model
    pub arguments: Value,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Scenario:
    /// Creates a [ToolCall] struct with valid values
    /// Expectation:
    /// A [ToolCall] with proper values should be created
    #[test]
    fn when_create_tool_call_with_proper_values_should_retrieve_set_values() {
        let target = ToolCall {
            id: "call_123".to_string(),
            name: "get_current_balance".to_string(),
            arguments: json!({}),
        };

        assert_eq!("call_123", target.id);
        assert_eq!("get_current_balance", target.name);
        assert_eq!(json!({}), target.arguments);
    }
}
