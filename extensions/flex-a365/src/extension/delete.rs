use flex_core::{Context, CoreError, ResourceRequest};

use crate::{A365Client, MessagingEndpointId};

use super::A365Extension;

impl A365Extension {
    pub(super) async fn delete_resource(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<(), CoreError> {
        if req.kind.namespace != "a365" {
            return Err(CoreError::from_message(format!("Unknown a365 resource type `{}`", req.kind)));
        }

        let client = A365Client::new(context).await?;

        match req.kind.name.as_str() {
            "agent-registration" => client.delete_registration(id).await,
            "messaging-endpoint" => {
                let account = flex_core::AccountContext::try_account(context).await?;
                let input = MessagingEndpointId {
                    agent_identity_blueprint_id: id.to_string(),
                    tenant_id: account.tenant_id.clone(),
                };
                client.delete_messaging_endpoint(&input).await
            }
            _ => Err(CoreError::from_message(format!(
                "Unknown Agent 365 resource type `{}`",
                req.kind
            ))),
        }
    }
}
