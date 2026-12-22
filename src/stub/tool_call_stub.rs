pub mod stub {
    use crate::dto::agent::tool_call_dto::ToolCall;

    /// Create a [ToolCall] populated with basic stub data
    pub fn create_tool_call_stub(id: &str) -> ToolCall {
        ToolCall {
            // unique tool call id
            id: id.to_string(),
            // requested tool name
            name: "get_current_balance".to_string(),
            // tool arguments
            arguments: serde_json::json!({}),
        }
    }

    /// Create a tool call requesting an unknown tool
    pub fn create_unknown_tool_call_stub() -> ToolCall {
        ToolCall {
            // unique tool call id
            id: "call_unknown".to_string(),
            // requested tool name
            name: "unknown_tool".to_string(),
            // tool arguments
            arguments: serde_json::json!({}),
        }
    }
}
