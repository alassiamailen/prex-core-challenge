pub mod stub {
    use crate::dto::agent::model_message_dto::{ModelMessage, ModelRole};
    use crate::dto::agent::tool_call_dto::ToolCall;

    /// Create an assistant [ModelMessage] containing tool calls
    pub fn create_tool_calls_response_stub(tool_calls: Vec<ToolCall>) -> ModelMessage {
        ModelMessage {
            // message role
            role: ModelRole::Assistant,
            // message content
            content: None,
            // requested tools
            tool_calls,
            // tool call id
            tool_call_id: None,
        }
    }

    /// Create an assistant [ModelMessage] with a final response
    pub fn create_final_response_stub(content: &str) -> ModelMessage {
        ModelMessage {
            // message role
            role: ModelRole::Assistant,
            // final response content
            content: Some(content.to_string()),
            // requested tools
            tool_calls: vec![],
            // tool call id
            tool_call_id: None,
        }
    }
}
