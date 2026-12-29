mod client;
mod resource;
mod token;

pub use client::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};
use flex_identity::PermissionSet;

pub struct A365Extension;

impl Extension for A365Extension {
    fn name(&self) -> &'static str {
        "a365"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Agent 365"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s platform for managing and governing AI agents."
    }

    fn permissions(&self) -> PermissionSet {
        PermissionSet::new()
            .user("ea9ffc3e-8a23-4a7d-836d-234d7c7565c1", Vec::<String>::new())
            .user("https://dev.teams.microsoft.com", ["AppDefinitions.ReadWrite"])
            .user(
                "https://graph.microsoft.com",
                ["AgentRegistration.Read.All", "AgentRegistration.ReadWrite.All"],
            )
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for A365Extension {
    async fn create(&self, context: &Context, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        let resource: A365Resource = serde_json::from_value(serde_json::to_value(&req)?)?;
        let client = A365Client::new(context).await?;
        let id = match resource {
            A365Resource::AgentRegistration(input) => {
                let model = registration(context, &req.name, input, true).await?;
                let result = client.create_registration(&model).await?;

                result
                    .id
                    .ok_or_else(|| CoreError::from_message("Agent registration response is missing `id`"))?
            }
            A365Resource::MessagingEndpoint(input) => {
                let account = flex_core::AccountContext::try_account(context).await?;
                let model = MessagingEndpoint {
                    agent_identity_blueprint_id: input.blueprint.clone(),
                    callback_uri: input.url,
                    tenant_id: account.tenant_id.clone(),
                };
                client.create_messaging_endpoint(&model).await?;
                input.blueprint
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
        let resource: A365Resource = serde_json::from_value(serde_json::to_value(&req)?)?;
        let client = A365Client::new(context).await?;

        match resource {
            A365Resource::AgentRegistration(input) => {
                let model = registration(context, &req.name, input, false).await?;
                client.update_registration(id, &model).await?;
            }
            A365Resource::MessagingEndpoint(input) => {
                if !input.blueprint.eq_ignore_ascii_case(id) {
                    return Err(CoreError::from_message(
                        "Agent 365 messaging endpoint blueprint cannot be changed",
                    ));
                }

                client.update_messaging_endpoint(id, &input.url).await?;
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

async fn registration(
    context: &Context,
    name: &str,
    input: A365AgentRegistration,
    create: bool,
) -> Result<AgentRegistration, CoreError> {
    let account = flex_core::AccountContext::try_account(context).await?;
    let created_by = input.created_by.or_else(|| {
        account
            .properties
            .get("oid")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    });

    if create {
        for (field, value) in [
            ("created_by", &created_by),
            ("source_created_date_time", &input.source_created_date_time),
            ("source_last_modified_date_time", &input.source_last_modified_date_time),
            ("source_id", &input.source_id),
            ("source", &input.source),
        ] {
            if value.as_deref().is_none_or(|value| value.trim().is_empty()) {
                return Err(CoreError::from_message(format!("Agent registration requires `{field}`")));
            }
        }
    }

    Ok(AgentRegistration {
        display_name: Some(input.name.unwrap_or_else(|| name.to_string())),
        description: input.description,
        created_by: if create { created_by } else { None },
        source_created_date_time: if create { input.source_created_date_time } else { None },
        source_last_modified_date_time: input.source_last_modified_date_time,
        agent_identity_id: input.identity,
        agent_identity_blueprint_id: input.blueprint,
        owner_ids: (!input.owners.is_empty()).then_some(input.owners),
        managed_by_app_id: input.managed_by,
        source_agent_id: input.source_id,
        originating_store: input.source,
        agent_card: input.card,
        a2a_authorization: input.authorization,
        extra: input.extra,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_payload_uses_graph_property_names() {
        let input = AgentRegistration {
            display_name: Some("Agent".into()),
            agent_identity_blueprint_id: Some("blueprint-id".into()),
            source_agent_id: Some("source-id".into()),
            originating_store: Some("Flex".into()),
            ..Default::default()
        };
        let body = serde_json::to_value(input).unwrap();

        assert_eq!(body["agentIdentityBlueprintId"], "blueprint-id");
        assert_eq!(body["sourceAgentId"], "source-id");
        assert_eq!(body["originatingStore"], "Flex");
    }

    #[test]
    fn registration_requires_source_metadata() {
        use flex_core::Account;

        let context = Context::new().with(Account {
            id: "account".into(),
            tenant_id: "tenant".into(),
            name: "Account".into(),
            tokens: Vec::new().into_iter().collect(),
            properties: serde_json::Map::from_iter([("oid".into(), "creator-id".into())]),
        });
        let input: A365AgentRegistration = serde_json::from_value(serde_json::json!({})).unwrap();
        let future = registration(&context, "Agent", input, true);
        let mut future = std::pin::pin!(future);
        let mut task = std::task::Context::from_waker(std::task::Waker::noop());
        let std::task::Poll::Ready(result) = future.as_mut().poll(&mut task) else {
            panic!("account lookup did not finish")
        };

        assert!(result.unwrap_err().to_string().contains("source_created_date_time"));
    }
}
