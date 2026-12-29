mod apply;
mod delete;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};
use flex_identity::{Permissions, azure};

use self::apply::apply;

pub struct EntraExtension;

impl Extension for EntraExtension {
    fn name(&self) -> &'static str {
        "entra"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Entra"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s identity and access product family."
    }

    fn permissions(&self) -> Permissions {
        Permissions::new().user(
            azure::GRAPH.uri,
            [
                "Application.ReadWrite.All",
                "AgentIdentityBlueprint.ReadWrite.All",
                "AgentIdentity.ReadWrite.All",
                "AgentIdUser.ReadWrite.All",
            ],
        )
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for EntraExtension {
    async fn create(&self, context: &Context, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        apply(context, None, req).await
    }

    async fn update(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        apply(context, Some(id), req).await
    }

    async fn delete(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<(), CoreError> {
        self.delete_resource(context, id, req).await
    }
}

fn permissions(kind: &str, create: bool) -> Result<&'static [&'static str], CoreError> {
    match (kind, create) {
        ("application", true) => Ok(&["Application.ReadWrite.OwnedBy", "Application.ReadWrite.All"]),
        ("application", false) => Ok(&["Application.ReadWrite.OwnedBy", "Application.ReadWrite.All"]),
        ("agent-identity-blueprint", true) => Ok(&["AgentIdentityBlueprint.Create", "AgentIdentityBlueprint.ReadWrite.All"]),
        ("agent-identity-blueprint", false) => Ok(&["AgentIdentityBlueprint.ReadWrite.All"]),
        ("agent-identity", true) => Ok(&["AgentIdentity.Create.All", "AgentIdentity.ReadWrite.All"]),
        ("agent-identity", false) => Ok(&["AgentIdentity.ReadWrite.All"]),
        ("agent-user", _) => Ok(&[
            "AgentIdUser.ReadWrite.IdentityParentedBy",
            "AgentIdUser.ReadWrite.All",
            "User.ReadWrite.All",
        ]),
        _ => Err(CoreError::from_message(format!("Unknown Entra resource type `{kind}`"))),
    }
}

#[cfg(test)]
mod tests {
    use crate::{EntraResource, GraphApplication};

    #[test]
    fn agent_user_accepts_existing_example_field_names() {
        let resource: EntraResource = serde_json::from_value(serde_json::json!({
            "type": "entra/agent-user",
            "identity": "identity-id",
            "userPrincipalName": "support@example.com",
            "mailNickname": "support"
        }))
        .unwrap();
        let EntraResource::AgentUser(user) = resource else {
            panic!("wrong resource")
        };

        assert_eq!(user.principal, "support@example.com");
        assert_eq!(user.nickname.as_deref(), Some("support"));
    }

    #[test]
    fn graph_models_keep_response_ids_out_of_write_bodies() {
        let model = GraphApplication {
            id: Some("object-id".into()),
            app_id: Some("client-id".into()),
            display_name: Some("Example".into()),
            ..Default::default()
        };
        let body = serde_json::to_value(model).unwrap();

        assert_eq!(body["displayName"], "Example");
        assert!(body.get("id").is_none());
        assert!(body.get("appId").is_none());
    }
}
