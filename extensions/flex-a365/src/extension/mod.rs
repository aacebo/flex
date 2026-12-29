mod create;
mod delete;
mod update;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};
use flex_identity::{Permissions, azure};

use crate::{A365AgentRegistration, AgentRegistration};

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

    fn permissions(&self) -> Permissions {
        Permissions::new()
            .user(azure::A365_TOOLING_GATEWAY.id, Vec::<String>::new())
            .user(azure::TEAMS_DEVELOPER_PORTAL.uri, ["AppDefinitions.ReadWrite"])
            .user(
                azure::GRAPH.uri,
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
        self.create_resource(context, req).await
    }

    async fn update(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        self.update_resource(context, id, req).await
    }

    async fn delete(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<(), CoreError> {
        self.delete_resource(context, id, req).await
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
