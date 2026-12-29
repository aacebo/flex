use flex_core::{Context, CoreError, ResourceRequest};

use crate::{TeamsClient, client};

use super::TeamsExtension;

impl TeamsExtension {
    pub(super) async fn delete_resource(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<(), CoreError> {
        if req.kind.namespace != "teams" {
            return Err(CoreError::from_message(format!("Unknown teams resource type `{}`", req.kind)));
        }

        match req.kind.name.as_str() {
            "application" => {
                let client = TeamsClient::with_permissions(context, &["AppCatalog.ReadWrite.All"]).await?;
                client.delete_application(id).await
            }
            "bot" => {
                let client = client::TeamsPortalClient::new(context).await?;
                client.delete_bot(id).await
            }
            _ => Err(CoreError::from_message(format!("Unknown Teams resource type `{}`", req.kind))),
        }
    }
}
