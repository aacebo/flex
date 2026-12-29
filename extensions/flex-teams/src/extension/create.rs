use flex_core::{Context, CoreError, ResourceRequest, ResourceResponse};

use crate::{TeamsClient, TeamsResource, client, model, package};

use super::TeamsExtension;

impl TeamsExtension {
    pub(super) async fn create_resource(&self, context: &Context, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        let resource: TeamsResource = serde_json::from_value(serde_json::to_value(&req)?)?;
        let id = match resource {
            TeamsResource::Application(input) => {
                if !input.extra.is_empty() {
                    return Err(CoreError::from_message(
                        "Unknown Teams application properties are not supported",
                    ));
                }

                let name = req.properties.contains_key("name").then_some(input.name.as_deref()).flatten();
                let package = package::package(&input.manifest, input.bot.as_deref(), name, input.description.as_deref())?;
                let client = TeamsClient::with_permissions(context, &["AppCatalog.ReadWrite.All"]).await?;
                let result = client.create_application(package).await?;
                result.id
            }
            TeamsResource::Bot(input) => {
                if !input.extra.is_empty() {
                    return Err(CoreError::from_message("Unknown Teams bot properties are not supported"));
                }

                let client = client::TeamsPortalClient::new(context).await?;
                let model = model::BotRegistration {
                    bot_id: input.identity,
                    name: input.name.unwrap_or_else(|| req.name.clone()),
                    messaging_endpoint: input.endpoint.unwrap_or_default(),
                    calling_endpoint: Some(String::new()),
                    description: String::new(),
                    configured_channels: vec!["msteams".into()],
                    is_single_tenant: Some(true),
                    extra: Default::default(),
                };
                let result = client.create_bot(&model).await?;

                if !result.bot_id.eq_ignore_ascii_case(&model.bot_id) {
                    return Err(CoreError::from_message("Teams bot response returned an unexpected bot ID"));
                }

                result.bot_id
            }
        };

        Ok(ResourceResponse {
            id,
            name: req.name,
            kind: req.kind,
            properties: req.properties,
        })
    }
}
