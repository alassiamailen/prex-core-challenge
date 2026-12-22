use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Tool definition struct
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct ToolDefinition {
    // tool name
    pub name: String,
    // tool description
    pub description: String,
    // JSON schema describing the tool parameters
    pub parameters: Value,
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Scenario:
    /// Creates a [ToolDefinition] struct with valid values
    /// Expectation:
    /// A [ToolDefinition] with proper values should be created
    #[test]
    fn when_create_tool_definition_with_proper_values_should_retrieve_set_values() {
        let target = ToolDefinition {
            name: "get_current_balance".to_string(),
            description: "Gets the current user's balance".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
        };

        assert_eq!("get_current_balance", target.name);
        assert_eq!("Gets the current user's balance", target.description);
        assert_eq!(
            json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
            target.parameters
        );
    }
}
