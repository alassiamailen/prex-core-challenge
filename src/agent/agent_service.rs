use crate::agent::prompt::system_prompt::SYSTEM_PROMPT;
use crate::agent::provider::model_provider::DynModelProvider;
use crate::agent::tools::client_tools::DynClientTools;
use crate::constants::constants::MAX_TOOL_ITERATIONS;
use crate::dto::agent::model_message_dto::{ModelMessage, ModelRole};
use crate::dto::agent::model_request_dto::ModelRequest;
use crate::dto::agent::tool_call_dto::ToolCall;
use crate::dto::agent::tool_definition_dto::ToolDefinition;
use crate::errors::common_error::CommonError;
use crate::model::user_model::User;
use async_trait::async_trait;
use log::debug;
use mockall::automock;
use serde_json::json;
use std::sync::Arc;

/// Agent service trait
#[async_trait]
#[cfg_attr(test, automock)]
pub trait AgentServiceTrait {
    /// Process a user message
    /// Returns a [CommonError] if the agent cannot process the request
    async fn process_message(&self, user: &User, message: String) -> Result<String, CommonError>;
}

/// Agent service
pub struct AgentService {
    /// Model provider used to generate responses
    pub model_provider: DynModelProvider,
    /// Client tools available to the agent
    pub client_tools: DynClientTools,
}

/// Initialization
impl AgentService {
    /// Create a new AgentService instance
    pub fn new(model_provider: DynModelProvider, client_tools: DynClientTools) -> Self {
        AgentService {
            model_provider,
            client_tools,
        }
    }
}

/// Agent service implement logic
#[async_trait]
impl AgentServiceTrait for AgentService {
    /// Process a user message
    async fn process_message(&self, user: &User, message: String) -> Result<String, CommonError> {
        debug!("process_message - start");

        // Create system message with the agent instructions
        let system_message = ModelMessage {
            // message role
            role: ModelRole::System,
            // system prompt content
            content: Some(SYSTEM_PROMPT.to_string()),
            // tool calls requested by the model
            tool_calls: vec![],
            // tool call id this message responds to
            tool_call_id: None,
        };
        let user_message = ModelMessage {
            // message role
            role: ModelRole::User,
            // message content
            content: Some(message),
            // tool calls requested by the model
            tool_calls: vec![],
            // tool call id this message responds to
            tool_call_id: None,
        };

        // package's model
        let mut request = ModelRequest {
            // conversation messages
            messages: vec![system_message, user_message],
            // available tools
            tools: Self::get_available_tools(),
        };
        // Process model responses and execute requested tools
        for iteration in 0..=MAX_TOOL_ITERATIONS {
            // Send conversation to model
            let response = self.model_provider.generate(request.clone()).await?;

            // Return final response if no tools are requested
            if response.tool_calls.is_empty() {
                return response.content.ok_or(CommonError::ModelProviderError);
            }

            // Check maximum tool execution rounds
            if iteration == MAX_TOOL_ITERATIONS {
                return Err(CommonError::MaxToolIterationsReached);
            }

            // Add assistant response containing tool calls
            request.messages.push(response.clone());

            // Execute requested tools
            for tool_call in &response.tool_calls {
                // Execute tool and get its result
                let tool_message = self.execute_tool(user, tool_call).await?;

                // Add tool result to conversation
                request.messages.push(tool_message);
            }
        }

        // Return error if maximum iterations are exceeded
        Err(CommonError::MaxToolIterationsReached)
    }
}

/// Agent service "private" implement logic
impl AgentService {
    /// Get available tools
    fn get_available_tools() -> Vec<ToolDefinition> {
        vec![ToolDefinition {
            // tool name
            name: "get_current_balance".to_string(),
            // tool description
            description: "Gets the current authenticated user's client balance".to_string(),
            // tool parameters
            parameters: json!({
                "type": "object",
                "properties": {},
                "required": [],
                "additionalProperties": false
            }),
        }]
    }
    /// Execute a requested tool
    async fn execute_tool(
        &self,
        user: &User,
        tool_call: &ToolCall,
    ) -> Result<ModelMessage, CommonError> {
        // Identify and execute requested tool
        let tool_result = match tool_call.name.as_str() {
            "get_current_balance" => {
                // Get current user's balance
                let balance = self.client_tools.get_current_balance(user).await?;

                // Serialize tool result
                serde_json::to_string(&balance).map_err(|_| CommonError::SerializationError)?
            }
            _ => return Err(CommonError::NotFound),
        };

        // Create tool response message
        Ok(ModelMessage {
            // message role
            role: ModelRole::Tool,
            // tool execution result
            content: Some(tool_result),
            // tool calls requested by the model
            tool_calls: vec![],
            // tool call id this message responds to
            tool_call_id: Some(tool_call.id.clone()),
        })
    }
}

/// Dynamic agent service type
pub type DynAgentService = Arc<dyn AgentServiceTrait + Send + Sync>;

/// Unit tests cases
#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::provider::model_provider::MockModelProviderTrait;
    use crate::agent::tools::client_tools::MockClientToolsTrait;
    use crate::dto::agent::model_message_dto::{ModelMessage, ModelRole};
    use serial_test::serial;

    use crate::model::user_model::{Role, User};
    use crate::stub::client_info_stub::stub::create_client_info_stub;
    use crate::stub::model_message_stub::stub::{
        create_final_response_stub, create_tool_calls_response_stub,
    };
    use crate::stub::tool_call_stub::stub::{create_tool_call_stub, create_unknown_tool_call_stub};
    use std::collections::VecDeque;
    use std::sync::Arc;

    const MOCK_CLIENT_ID: i32 = 1;
    const MOCK_USER_ID: i32 = 1;

    /// Scenario:
    /// Execute multiple tools requested by the model in the same round
    /// Expectation:
    /// All requested tools should be executed and a final response should be returned
    #[tokio::test]
    #[serial]
    async fn when_model_requests_multiple_tools_in_same_round_should_return_final_response() {
        // Create model provider mock
        let mut model_provider = MockModelProviderTrait::new();

        // Prepare model responses
        let mut responses = VecDeque::from([
            create_tool_calls_response_stub(vec![
                create_tool_call_stub("call_1"),
                create_tool_call_stub("call_2"),
            ]),
            create_final_response_stub("Your balance is 1.00"),
        ]);

        // Configure model provider responses
        model_provider
            .expect_generate()
            .times(2)
            .returning(move |request| {
                // Validate messages sent in each round
                match request.messages.len() {
                    // First model request
                    2 => {
                        // System prompt must be the first message
                        assert_eq!(request.messages[0].role, ModelRole::System);
                        assert_eq!(request.messages[0].content.as_deref(), Some(SYSTEM_PROMPT));

                        // User message
                        assert_eq!(request.messages[1].role, ModelRole::User);
                    }
                    // Second model request
                    5 => {
                        // System prompt must remain first
                        assert_eq!(request.messages[0].role, ModelRole::System);

                        // Assistant response containing both tool calls
                        assert_eq!(request.messages[2].role, ModelRole::Assistant);
                        assert_eq!(request.messages[2].tool_calls.len(), 2);

                        // First tool result
                        assert_eq!(request.messages[3].role, ModelRole::Tool);
                        assert_eq!(request.messages[3].tool_call_id.as_deref(), Some("call_1"));

                        // Second tool result
                        assert_eq!(request.messages[4].role, ModelRole::Tool);
                        assert_eq!(request.messages[4].tool_call_id.as_deref(), Some("call_2"));
                    }
                    // Any other amount of messages is an error
                    length => panic!("unexpected number of messages: {length}"),
                }

                // Get next model response
                let response = responses.pop_front().unwrap();

                // Return asynchronous response
                Box::pin(async move { Ok(response) })
            });

        // Create client tools mock
        let mut client_tools = MockClientToolsTrait::new();

        // Configure current balance response
        client_tools
            .expect_get_current_balance()
            .times(2)
            .returning(|_| {
                // Return asynchronous client info
                Box::pin(async { Ok(create_client_info_stub()) })
            });

        // Create agent service
        let agent_service = AgentService::new(Arc::new(model_provider), Arc::new(client_tools));

        // Create authenticated user
        let user = User {
            user_id: 1,
            client_id: 1,
            role: Role::User,
        };

        // Process user message
        let result = agent_service
            .process_message(&user, "Check my balance".to_string())
            .await;

        // Verify final response
        assert_eq!("Your balance is 1.00", result.unwrap());
    }

    /// Scenario:
    /// Execute tools requested by the model in different rounds
    /// Expectation:
    /// All requested tools should be executed and a final response should be returned
    #[tokio::test]
    #[serial]
    async fn when_model_requests_tools_in_different_rounds_should_return_final_response() {
        // Create model responses
        let mut responses = VecDeque::from([
            create_tool_calls_response_stub(vec![create_tool_call_stub("call_1")]),
            create_tool_calls_response_stub(vec![create_tool_call_stub("call_2")]),
            create_final_response_stub("Your current balance is $1.00"),
        ]);

        // Create model provider mock
        let mut model_provider = MockModelProviderTrait::new();

        // Configure model provider responses
        model_provider
            .expect_generate()
            .times(3)
            .returning(move |request| {
                // Validate messages sent in each round
                match request.messages.len() {
                    // First model request
                    2 => {
                        // System prompt must be the first message
                        assert_eq!(request.messages[0].role, ModelRole::System);
                        assert_eq!(request.messages[0].content.as_deref(), Some(SYSTEM_PROMPT));

                        // User message
                        assert_eq!(request.messages[1].role, ModelRole::User);
                    }
                    // Second model request
                    4 => {
                        // Assistant response containing the first tool call
                        assert_eq!(request.messages[2].role, ModelRole::Assistant);
                        assert_eq!(request.messages[2].tool_calls.len(), 1);

                        // First tool result
                        assert_eq!(request.messages[3].role, ModelRole::Tool);
                        assert_eq!(request.messages[3].tool_call_id.as_deref(), Some("call_1"));
                    }
                    // Third model request
                    6 => {
                        // System prompt must remain first
                        assert_eq!(request.messages[0].role, ModelRole::System);

                        // Assistant response containing the second tool call
                        assert_eq!(request.messages[4].role, ModelRole::Assistant);
                        assert_eq!(request.messages[4].tool_calls.len(), 1);

                        // Second tool result
                        assert_eq!(request.messages[5].role, ModelRole::Tool);
                        assert_eq!(request.messages[5].tool_call_id.as_deref(), Some("call_2"));
                    }
                    // Any other amount of messages is an error
                    length => panic!("unexpected number of messages: {length}"),
                }

                // Get next model response
                let response = responses.pop_front().unwrap();

                // Return asynchronous response
                Box::pin(async move { Ok(response) })
            });

        // Create client tools mock
        let mut client_tools = MockClientToolsTrait::new();

        // Configure current balance response
        client_tools
            .expect_get_current_balance()
            .times(2)
            .returning(|_| {
                // Return asynchronous client info
                Box::pin(async { Ok(create_client_info_stub()) })
            });

        // Create agent service
        let agent_service = AgentService::new(Arc::new(model_provider), Arc::new(client_tools));

        // Create authenticated user
        let user = User {
            user_id: MOCK_USER_ID,
            client_id: MOCK_CLIENT_ID,
            role: Role::User,
        };

        // Execute agent request
        let result = agent_service
            .process_message(&user, "Check my balance".to_string())
            .await;

        // Validate final response
        assert_eq!("Your current balance is $1.00", result.unwrap());
    }

    /// Scenario:
    /// Execute tools requested by the model until the maximum number of iterations is reached
    /// Expectation:
    /// A [CommonError::MaxToolIterationsReached] should be returned
    #[tokio::test]
    #[serial]
    async fn when_model_exceeds_max_tool_iterations_should_return_error() {
        // Create model provider mock
        let mut model_provider = MockModelProviderTrait::new();

        // Configure model provider to always request a tool
        model_provider.expect_generate().times(6).returning(|_| {
            // Return a tool call in every model response
            Box::pin(async {
                Ok(create_tool_calls_response_stub(vec![
                    create_tool_call_stub("call_1"),
                ]))
            })
        });

        // Create client tools mock
        let mut client_tools = MockClientToolsTrait::new();

        // Configure current balance response
        client_tools
            .expect_get_current_balance()
            .times(5)
            .returning(|_| {
                // Return asynchronous client info
                Box::pin(async { Ok(create_client_info_stub()) })
            });

        // Create agent service
        let agent_service = AgentService::new(Arc::new(model_provider), Arc::new(client_tools));

        // Create authenticated user
        let user = User {
            user_id: MOCK_USER_ID,
            client_id: MOCK_CLIENT_ID,
            role: Role::User,
        };

        // Execute agent request
        let result = agent_service
            .process_message(&user, "Check my balance".to_string())
            .await;

        // Validate maximum iterations error
        assert_eq!(CommonError::MaxToolIterationsReached, result.unwrap_err());
    }
    /// Scenario:
    /// Execute a tool requested by the model that does not exist
    /// Expectation:
    /// A [CommonError::NotFound] should be returned
    #[tokio::test]
    #[serial]
    async fn when_model_requests_unknown_tool_should_return_not_found() {
        // Create model provider mock
        let mut model_provider = MockModelProviderTrait::new();

        // Configure model provider response
        model_provider.expect_generate().times(1).returning(|_| {
            // Return an unknown tool call
            Box::pin(async {
                Ok(create_tool_calls_response_stub(vec![
                    create_unknown_tool_call_stub(),
                ]))
            })
        });

        // Create client tools mock
        let mut client_tools = MockClientToolsTrait::new();

        // Ensure no client tool is executed
        client_tools.expect_get_current_balance().times(0);

        // Create agent service
        let agent_service = AgentService::new(Arc::new(model_provider), Arc::new(client_tools));

        // Create authenticated user
        let user = User {
            user_id: MOCK_USER_ID,
            client_id: MOCK_CLIENT_ID,
            role: Role::User,
        };

        // Execute agent request
        let result = agent_service
            .process_message(&user, "Check my balance".to_string())
            .await;

        // Validate unknown tool error
        assert_eq!(CommonError::NotFound, result.unwrap_err());
    }
}
