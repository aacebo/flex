mod client;
mod package;
mod resource;
mod token;

pub use client::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};
use flex_identity::PermissionSet;

pub struct TeamsExtension;

impl Extension for TeamsExtension {
    fn name(&self) -> &'static str {
        "teams"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Teams"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s collaboration platform."
    }

    fn permissions(&self) -> PermissionSet {
        PermissionSet::new()
            .user(token::GRAPH, ["AppCatalog.ReadWrite.All"])
            .user("https://dev.teams.microsoft.com", ["AppDefinitions.ReadWrite"])
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for TeamsExtension {
    async fn create(&self, context: &Context, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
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
                let model = client::BotRegistration {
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

    async fn update(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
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

    async fn delete(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<(), CoreError> {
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
