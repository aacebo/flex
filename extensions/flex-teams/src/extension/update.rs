use flex_core::{Context, CoreError, ResourceRequest, ResourceResponse};

use crate::{TeamsClient, TeamsResource, client, package};

use super::TeamsExtension;

impl TeamsExtension {
    pub(super) async fn update_resource(
        &self,
        context: &Context,
        id: &str,
        req: ResourceRequest,
    ) -> Result<ResourceResponse, CoreError> {
        let resource: TeamsResource = serde_json::from_value(serde_json::to_value(&req)?)?;

        match resource {
            TeamsResource::Application(input) => {
                if !input.extra.is_empty() {
                    return Err(CoreError::from_message(
                        "Unknown Teams application properties are not supported",
                    ));
                }

                let name = req.properties.contains_key("name").then_some(input.name.as_deref()).flatten();
                let package = package::package(&input.manifest, input.bot.as_deref(), name, input.description.as_deref())?;
                let client = TeamsClient::with_permissions(context, &["AppCatalog.ReadWrite.All"]).await?;
                client.update_application(id, package).await?;
            }
            TeamsResource::Bot(input) => {
                if !input.extra.is_empty() {
                    return Err(CoreError::from_message("Unknown Teams bot properties are not supported"));
                }

                if !input.identity.eq_ignore_ascii_case(id) {
                    return Err(CoreError::from_message("Teams bot identity cannot be changed"));
                }

                let client = client::TeamsPortalClient::new(context).await?;
                let mut model = client.get_bot(id).await?;

                if !model.bot_id.eq_ignore_ascii_case(id) {
                    return Err(CoreError::from_message("Teams bot response returned an unexpected bot ID"));
                }

                if let Some(endpoint) = input.endpoint {
                    model.messaging_endpoint = endpoint;
                }

                if req.properties.contains_key("name") {
                    model.name = input.name.unwrap_or_else(|| req.name.clone());
                }

                let result = client.update_bot(id, &model).await?;

                if !result.bot_id.eq_ignore_ascii_case(id) {
                    return Err(CoreError::from_message("Teams bot response returned an unexpected bot ID"));
                }
            }
        }

        Ok(ResourceResponse {
            id: id.into(),
            name: req.name,
            kind: req.kind,
            properties: req.properties,
        })
    }
}
