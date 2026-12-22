use crate::dto::client_info_dto::ClientInfo;
use crate::errors::common_error::CommonError;
use crate::model::user_model::User;
use crate::service::client_service::DynClientService;
use async_trait::async_trait;
use mockall::automock;
use std::sync::Arc;

/// Client tools
#[async_trait]
#[cfg_attr(test, automock)]
pub trait ClientToolsTrait {
    /// Get current user's client balance
    /// Returns a [CommonError] if the user is not authorized
    /// or the client does not exist
    async fn get_current_balance(&self, user: &User) -> Result<ClientInfo, CommonError>;
}

/// Client tools for the agent
pub struct ClientTools {
    /// Client service used to execute client operations
    pub client_service: DynClientService,
}

/// Initialization
impl ClientTools {
    /// Create a new ClientTools instance
    pub fn new(client_service: DynClientService) -> Self {
        ClientTools { client_service }
    }
}

/// Client tools implement logic
#[async_trait]
impl ClientToolsTrait for ClientTools {
    /// Get current user's client balance
    async fn get_current_balance(&self, user: &User) -> Result<ClientInfo, CommonError> {
        self.client_service
            .get_client_balance(user, user.client_id)
            .await
    }
}

/// Dynamic client tools type
pub type DynClientTools = Arc<dyn ClientToolsTrait + Send + Sync>;
