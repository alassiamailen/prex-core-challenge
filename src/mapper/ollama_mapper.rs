use crate::constants::constants::OLLAMA_MAX_TOKENS;
use crate::dto::agent::model_message_dto::ModelMessage;
use crate::dto::agent::model_request_dto::ModelRequest;
use crate::dto::agent::tool_call_dto::ToolCall;
use crate::dto::agent::tool_definition_dto::ToolDefinition;
use crate::dto::ollama::ollama_message_dto::OllamaMessage;
use crate::dto::ollama::ollama_request_dto::{OllamaOptions, OllamaRequest};
use crate::dto::ollama::ollama_tool_call_dto::{OllamaFunctionCall, OllamaToolCall};
use crate::dto::ollama::ollama_tool_definition_dto::OllamaToolDefinition;
use crate::errors::common_error::CommonError;

/// Map [ModelRequest] to [OllamaRequest] using the given model name
pub fn map_ollama_request(request: ModelRequest, model: String) -> OllamaRequest {
    OllamaRequest {
        model,
        messages: request
            .messages
            .into_iter()
            .map(map_ollama_message)
            .collect(),
        tools: request
            .tools
            .into_iter()
            .map(map_ollama_tool_definition)
            .collect(),
        stream: false,
        // disable reasoning to reduce the response time
        think: false,
        options: OllamaOptions {
            num_predict: OLLAMA_MAX_TOKENS,
        },
    }
}

/// Map [OllamaMessage] to [ModelMessage]
/// Returns a [CommonError] if a tool call does not have an id
pub fn map_model_message(message: OllamaMessage) -> Result<ModelMessage, CommonError> {
    // convert every tool call, stop at the first error
    let tool_calls = message
        .tool_calls
        .into_iter()
        .map(map_tool_call)
        .collect::<Result<Vec<ToolCall>, CommonError>>()?;

    Ok(ModelMessage {
        role: message.role,
        // an empty content means there is no response text
        content: Some(message.content).filter(|content| !content.trim().is_empty()),
        tool_calls,
        tool_call_id: message.tool_call_id,
    })
}

/// Map [ModelMessage] to [OllamaMessage]
fn map_ollama_message(message: ModelMessage) -> OllamaMessage {
    OllamaMessage {
        role: message.role,
        // Ollama requires a content, even when it is empty
        content: message.content.unwrap_or_default(),
        tool_calls: message
            .tool_calls
            .into_iter()
            .map(map_ollama_tool_call)
            .collect(),
        tool_call_id: message.tool_call_id,
    }
}

/// Map [ToolCall] to [OllamaToolCall]
fn map_ollama_tool_call(tool_call: ToolCall) -> OllamaToolCall {
    OllamaToolCall {
        id: Some(tool_call.id),
        function: OllamaFunctionCall {
            name: tool_call.name,
            arguments: tool_call.arguments,
        },
    }
}

/// Map [ToolDefinition] to [OllamaToolDefinition]
fn map_ollama_tool_definition(tool: ToolDefinition) -> OllamaToolDefinition {
    OllamaToolDefinition {
        tool_type: "function".to_string(),
        function: tool,
    }
}

/// Map [OllamaToolCall] to [ToolCall]
/// Returns a [CommonError] if the tool call does not have an id
fn map_tool_call(tool_call: OllamaToolCall) -> Result<ToolCall, CommonError> {
    Ok(ToolCall {
        id: tool_call.id.ok_or(CommonError::ModelProviderError)?,
        name: tool_call.function.name,
        arguments: tool_call.function.arguments,
    })
}

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::agent::model_message_dto::ModelRole;
    use crate::stub::model_message_stub::stub::create_tool_calls_response_stub;
    use crate::stub::tool_call_stub::stub::create_tool_call_stub;
    use serde_json::json;

    const MODEL: &str = "some-model";

    /// Create an assistant [OllamaMessage] that requests a tool with the given id
    fn create_ollama_tool_message(id: Option<String>) -> OllamaMessage {
        OllamaMessage {
            role: ModelRole::Assistant,
            content: "".to_string(),
            tool_calls: vec![OllamaToolCall {
                id,
                function: OllamaFunctionCall {
                    name: "get_current_balance".to_string(),
                    arguments: json!({}),
                },
            }],
            tool_call_id: None,
        }
    }

    /// Scenario: Map a model request with a tool call and a tool definition
    /// Expectation: An Ollama request with the same data should be returned
    #[tokio::test]
    async fn when_map_ollama_request_should_return_ollama_request() {
        // Arrange
        let tool = ToolDefinition {
            name: "get_current_balance".to_string(),
            description: "some-description".to_string(),
            parameters: json!({}),
        };
        let request = ModelRequest {
            messages: vec![create_tool_calls_response_stub(vec![
                create_tool_call_stub("call_1"),
            ])],
            tools: vec![tool.clone()],
        };

        // Act
        let target = map_ollama_request(request, MODEL.to_string());

        // Assert
        assert_eq!(MODEL, target.model);
        assert!(!target.stream);
        assert!(!target.think);
        assert_eq!(OLLAMA_MAX_TOKENS, target.options.num_predict);

        assert_eq!(1, target.messages.len());
        assert_eq!(
            create_ollama_tool_message(Some("call_1".to_string())),
            target.messages[0]
        );

        assert_eq!(1, target.tools.len());
        assert_eq!("function", target.tools[0].tool_type);
        assert_eq!(tool, target.tools[0].function);
    }

    /// Scenario: Map an Ollama message that requests a tool
    /// Expectation: A model message with the tool call and without content should be returned
    #[tokio::test]
    async fn when_map_model_message_with_tool_call_should_return_model_message() {
        // Arrange
        let message = create_ollama_tool_message(Some("call_1".to_string()));

        // Act
        let target = map_model_message(message).unwrap();

        // Assert
        assert_eq!(
            create_tool_calls_response_stub(vec![create_tool_call_stub("call_1")]),
            target
        );
    }

    /// Scenario: Map an Ollama message with a final response
    /// Expectation: A model message with the content should be returned
    #[tokio::test]
    async fn when_map_model_message_with_content_should_return_content() {
        // Arrange
        let message = OllamaMessage {
            role: ModelRole::Assistant,
            content: "Your balance is 1500.00".to_string(),
            tool_calls: vec![],
            tool_call_id: None,
        };

        // Act
        let target = map_model_message(message).unwrap();

        // Assert
        assert_eq!(Some("Your balance is 1500.00"), target.content.as_deref());
        assert!(target.tool_calls.is_empty());
    }

    /// Scenario: Map an Ollama message whose tool call does not have an id
    /// Expectation: A [CommonError::ModelProviderError] should be returned
    #[tokio::test]
    async fn when_map_model_message_without_tool_call_id_should_return_error() {
        // Arrange
        let message = create_ollama_tool_message(None);

        // Act
        let target = map_model_message(message);

        // Assert
        assert_eq!(CommonError::ModelProviderError, target.unwrap_err());
    }
}
