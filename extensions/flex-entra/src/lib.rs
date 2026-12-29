mod client;
mod resource;
mod token;

pub use client::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};
use flex_identity::PermissionSet;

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

    fn permissions(&self) -> PermissionSet {
        PermissionSet::new().user(
            token::GRAPH,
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

fn bind_users(ids: &[String]) -> Vec<String> {
    ids.iter()
        .map(|id| {
            if id.starts_with("https://graph.microsoft.com/") {
                id.clone()
            } else {
                format!("https://graph.microsoft.com/v1.0/users/{id}")
            }
        })
        .collect()
}

async fn sponsors(context: &Context, values: &[String]) -> Result<Vec<String>, CoreError> {
    if !values.is_empty() {
        return Ok(bind_users(values));
    }

    let account = flex_core::AccountContext::try_account(context).await?;
    let id = account
        .properties
        .get("oid")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| CoreError::from_message("A sponsor is required; set `sponsors` to directory object IDs"))?;

    Ok(bind_users(&[id.to_string()]))
}

fn unsupported_config(permissions: &std::collections::BTreeMap<String, PermissionSet>, tags: bool) -> Result<(), CoreError> {
    if !permissions.is_empty() || tags {
        return Err(CoreError::from_message(
            "Entra resource permissions and tags are not yet supported",
        ));
    }

    Ok(())
}

async fn apply(context: &Context, id: Option<&str>, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
    let resource: EntraResource = serde_json::from_value(serde_json::to_value(&req)?)?;
    let mut properties = req.properties.clone();
    let required = permissions(&req.kind.name, id.is_none())?;
    let additional = if req.kind.name == "agent-user" && id.is_some() && req.properties.contains_key("enabled") {
        &["User.EnableDisableAccount.All", "User.Read.All"][..]
    } else {
        &[][..]
    };
    let client = EntraClient::with_required_permissions(context, required, additional).await?;

    macro_rules! write_resource {
        ($collection:expr, $model:expr) => {{
            let collection = $collection;
            let input = $model;

            if let Some(id) = id {
                collection.update(id, &input).await?;
                collection.get(id).await?
            } else {
                collection.create(&input).await?
            }
        }};
    }

    let (result_id, client_id) = match resource {
        EntraResource::Application(input) => {
            unsupported_config(&input.permissions, !input.tags.is_empty())?;
            let mut extra = input.extra;

            if !input.owners.is_empty() {
                if id.is_some() {
                    return Err(CoreError::from_message("Updating application `owners` is not yet supported"));
                }

                extra.insert("owners@odata.bind".into(), serde_json::to_value(bind_users(&input.owners))?);
            }

            let result = write_resource!(
                client.applications(),
                GraphApplication {
                    display_name: Some(input.name.unwrap_or_else(|| req.name.clone())),
                    description: input.description,
                    sign_in_audience: input.audience,
                    extra,
                    ..Default::default()
                }
            );
            (result.id, result.app_id)
        }
        EntraResource::AgentIdentityBlueprint(input) => {
            unsupported_config(&input.permissions, !input.tags.is_empty())?;

            if input.single_instance {
                return Err(CoreError::from_message(
                    "Blueprint `single_instance` requires the Graph beta API",
                ));
            }

            if id.is_some() && (!input.owners.is_empty() || !input.sponsors.is_empty()) {
                return Err(CoreError::from_message(
                    "Updating blueprint owners or sponsors is not yet supported",
                ));
            }

            let sponsors = if id.is_none() {
                Some(sponsors(context, &input.sponsors).await?)
            } else {
                None
            };
            let mut extra = input.extra;

            if let Some(audience) = input.audience {
                extra.insert("signInAudience".into(), audience.into());
            }

            let result = write_resource!(
                client.agent_identity_blueprints(),
                GraphAgentIdentityBlueprint {
                    display_name: Some(input.name.unwrap_or_else(|| req.name.clone())),
                    description: input.description,
                    owners: (!input.owners.is_empty()).then(|| bind_users(&input.owners)),
                    sponsors,
                    extra,
                    ..Default::default()
                }
            );
            (result.id, result.app_id)
        }
        EntraResource::AgentIdentity(input) => {
            unsupported_config(&input.permissions, !input.tags.is_empty())?;

            if !input.owners.is_empty() {
                return Err(CoreError::from_message("Agent identity `owners` are not yet supported"));
            }

            if id.is_some() && !input.sponsors.is_empty() {
                return Err(CoreError::from_message(
                    "Updating agent identity sponsors is not yet supported",
                ));
            }

            let sponsors = if id.is_none() {
                Some(sponsors(context, &input.sponsors).await?)
            } else {
                None
            };
            let result = write_resource!(
                client.agent_identities(),
                GraphAgentIdentity {
                    display_name: Some(input.name.unwrap_or_else(|| req.name.clone())),
                    agent_identity_blueprint_id: if id.is_none() { Some(input.blueprint) } else { None },
                    account_enabled: Some(input.enabled),
                    sponsors,
                    extra: input.extra,
                    ..Default::default()
                }
            );
            (result.id, result.app_id)
        }
        EntraResource::AgentUser(input) => {
            unsupported_config(&input.permissions, false)?;
            let nickname = input
                .nickname
                .unwrap_or_else(|| input.principal.split('@').next().unwrap_or_default().to_string());
            let mut extra = input.extra;

            for (key, value) in [
                ("jobTitle", input.title),
                ("department", input.department),
                ("officeLocation", input.location),
                ("givenName", input.first_name),
                ("surname", input.last_name),
            ] {
                if let Some(value) = value {
                    extra.insert(key.into(), value.into());
                }
            }

            if id.is_some() {
                extra.insert("@odata.type".into(), "#microsoft.graph.agentUser".into());
            }

            if input.manager.is_some() {
                return Err(CoreError::from_message("Agent user `manager` is not yet supported"));
            }

            let result = write_resource!(
                client.agent_users(),
                GraphAgentUser {
                    display_name: Some(input.name.unwrap_or_else(|| req.name.clone())),
                    identity_parent_id: if id.is_none() { Some(input.identity) } else { None },
                    user_principal_name: Some(input.principal),
                    mail_nickname: Some(nickname),
                    account_enabled: (id.is_none() || req.properties.contains_key("enabled")).then_some(input.enabled),
                    extra,
                    ..Default::default()
                }
            );
            (result.id, None)
        }
    };
    let id = result_id
        .or_else(|| id.map(str::to_string))
        .ok_or_else(|| CoreError::from_message("Graph response is missing the resource ID"))?;

    if let Some(client_id) = client_id {
        properties.insert("clientId".into(), client_id.into());
    }

    Ok(ResourceResponse {
        id,
        name: req.name,
        kind: req.kind,
        properties,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
