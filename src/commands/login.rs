use azure_core::credentials::TokenCredential;
use flex_core::Context;
use flex_storage::system::SystemStorageContext;

use crate::Error;

pub async fn run(context: &Context) -> Result<(), Error> {
    // Authenticate
    let system_storage = context.try_system_storage().await.map_err(Error::Context)?;
    let credential = azure_identity::DeveloperToolsCredential::new(None)?;
    let mut tokens = Vec::new();

    tokens.push((
        flex_storage::system::types::Provider::Azure,
        credential
            .get_token(&[&format!("{}/.default", flex_identity::azure::GRAPH.uri)], None)
            .await?,
    ));

    tokens.push((
        flex_storage::system::types::Provider::Other("teams".into()),
        credential
            .get_token(
                &[&format!("{}/.default", flex_identity::azure::TEAMS_DEVELOPER_PORTAL.id)],
                None,
            )
            .await?,
    ));

    for (provider, access_token) in tokens {
        let claims = flex_identity::token::decode(access_token.token.secret()).map_err(Error::Identity)?;
        let object_id: Option<String> = claims.get("oid");
        let tenant_id: String = claims.try_get("tid").map_err(Error::Identity)?;
        let app_id: String = claims
            .try_get("azp")
            .or_else(|_| claims.try_get("appid"))
            .map_err(Error::Identity)?;

        let email = claims
            .get("upn")
            .or(claims.get("unique_name"))
            .or(claims.get("preferred_username"));

        let name = claims
            .get("name")
            .or(email.clone())
            .unwrap_or(names::Generator::default().next().unwrap());

        let mut scopes: Vec<String> = claims
            .get::<String>("scp")
            .map(|v| v.split(" ").map(|v| v.to_string()).collect())
            .unwrap_or_default();

        if let Some(svp) = claims.get::<Vec<String>>("roles") {
            scopes.extend(svp);
        }

        // Persist
        let tenant = if let Some(existing) = system_storage
            .tenants()
            .get_by_external_id(provider.clone(), &tenant_id)
            .await
            .map_err(|err| Error::Database(err.into()))?
        {
            existing
        } else {
            system_storage
                .tenants()
                .create(flex_storage::system::TenantCreate {
                    external_id: &tenant_id,
                    provider: &provider,
                    name: &name,
                    domain: None,
                    properties: None,
                })
                .await
                .map_err(|err| Error::Database(err.into()))?
        };

        let account = if let Some(existing) = system_storage
            .accounts()
            .get_by_external_id(provider.clone(), &claims.sub)
            .await
            .map_err(|err| Error::Database(err.into()))?
        {
            existing
        } else {
            system_storage
                .accounts()
                .create(flex_storage::system::AccountCreate {
                    external_id: &claims.sub,
                    provider: &provider,
                    name: &name,
                    url: None,
                    properties: Some(&claims.properties),
                })
                .await
                .map_err(|err| Error::Database(err.into()))?
        };

        let _ = system_storage
            .accounts()
            .link_tenant(flex_storage::system::TenantAccountLink {
                tenant_id: tenant.id,
                account_id: account.id,
                external_id: object_id.as_deref(),
                properties: Some(&claims.properties),
            })
            .await
            .map_err(|err| Error::Database(err.into()))?;

        let tokens = system_storage
            .tokens()
            .get_by_tenant_account_id(tenant.id, account.id)
            .await
            .map_err(|err| Error::Database(err.into()))?;

        let tokens = tokens
            .iter()
            .filter(|t| {
                t.client_id == app_id.as_str() && t.audience == claims.aud.as_str() && t.scopes.iter().all(|s| scopes.contains(s))
            })
            .collect::<Vec<_>>();

        let _ = if let Some(existing) = tokens.first() {
            system_storage
                .tokens()
                .update(
                    existing.id,
                    flex_storage::system::TokenUpdate {
                        access_token: Some(access_token.token.secret()),
                        expires_at: Some(access_token.expires_on),
                        ..Default::default()
                    },
                )
                .await
                .map_err(|err| Error::Database(err.into()))?
        } else {
            system_storage
                .tokens()
                .create(flex_storage::system::TokenCreate {
                    tenant_id: tenant.id,
                    account_id: account.id,
                    client_id: &app_id,
                    audience: &claims.aud,
                    scopes: &scopes,
                    access_token: access_token.token.secret(),
                    refresh_token: None,
                    expires_at: Some(access_token.expires_on),
                })
                .await
                .map_err(|err| Error::Database(err.into()))?
        };

        system_storage
            .settings()
            .upsert("settings.tenants.active_id", tenant.id.simple().to_string().into())
            .await
            .map_err(|err| Error::Database(err.into()))?;

        system_storage
            .settings()
            .upsert("settings.accounts.active_id", account.id.simple().to_string().into())
            .await
            .map_err(|err| Error::Database(err.into()))?;
    }

    Ok(())
}
