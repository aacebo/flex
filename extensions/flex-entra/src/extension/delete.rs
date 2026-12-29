use flex_core::{Context, CoreError, ResourceRequest};

use crate::EntraClient;

use super::{EntraExtension, permissions};

impl EntraExtension {
    pub(super) async fn delete_resource(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<(), CoreError> {
        if req.kind.namespace != "entra" {
            return Err(CoreError::from_message(format!("Unknown entra resource type `{}`", req.kind)));
        }

        let permissions = permissions(&req.kind.name, false)?;
        let client = EntraClient::with_permissions(context, permissions).await?;

        match req.kind.name.as_str() {
            "application" => client.applications().delete(id).await,
            "agent-identity-blueprint" => client.agent_identity_blueprints().delete(id).await,
            "agent-identity" => client.agent_identities().delete(id).await,
            "agent-user" => client.agent_users().delete(id).await,
            _ => Err(CoreError::from_message(format!("Unknown Entra resource type `{}`", req.kind))),
        }
    }
}
