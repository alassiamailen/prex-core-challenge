use crate::dto::agent::model_message_dto::ModelMessage;
use crate::dto::agent::model_request_dto::ModelRequest;
use crate::errors::common_error::CommonError;
use async_trait::async_trait;
use mockall::automock;
use std::sync::Arc;

/// Model provider trait
#[async_trait]
#[cfg_attr(test, automock)]
pub trait ModelProviderTrait {
    /// Generate a response from the model
    /// Returns a [CommonError] if the provider request fails
    async fn generate(&self, request: ModelRequest) -> Result<ModelMessage, CommonError>;
}

/// Dynamic model provider type
pub type DynModelProvider = Arc<dyn ModelProviderTrait + Send + Sync>;
