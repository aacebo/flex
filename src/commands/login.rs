use azure_core::credentials::TokenCredential;
use flex_core::Context;
use flex_storage::system::SystemStorageContext;

use crate::Error;

pub async fn run(context: &Context) -> Result<(), Error> {
    let system_storage = context.try_system_storage().await.map_err(Error::Context)?;
    let credential = azure_identity::DeveloperToolsCredential::new(None)?;
    let access_token = credential.get_token(&["https://graph.microsoft.com/.default"], None).await?;
    let claims = flex_identity::token::decode(access_token.token.secret()).map_err(Error::Identity)?;
    let id = claims.get("oid").unwrap_or(claims.sub.clone());
    let tenant_id: String = claims.try_get("tid").map_err(Error::Identity)?;
    let app_id: String = claims
        .try_get("azp")
        .or_else(|_| claims.try_get("appid"))
        .map_err(Error::Identity)?;
    let email: Option<String> = claims
        .get("upn")
        .or(claims.get("unique_name"))
        .or(claims.get("preferred_username"));

    let name = claims.get("name").or(email.clone()).unwrap_or(id.clone());
    let mut scopes: Vec<String> = claims
        .get::<String>("scp")
        .map(|v| v.split(" ").map(|v| v.to_string()).collect())
        .unwrap_or_default();

    if let Some(svp) = claims.get::<Vec<String>>("roles") {
        scopes.extend(svp);
    }

    let tenant = if let Some(existing) = system_storage
        .tenants()
        .get_by_external_id(&tenant_id)
        .await
        .map_err(|err| Error::Database(err.into()))?
    {
        existing
    } else {
        system_storage
            .tenants()
            .create(flex_storage::system::TenantCreate {
                external_id: &tenant_id,
                name: &name,
                provider: &flex_storage::system::types::Provider::Azure,
                domain: None,
                properties: None,
            })
            .await
            .map_err(|err| Error::Database(err.into()))?
    };

    let account = if let Some(existing) = system_storage
        .accounts()
        .get_by_external_id(tenant.id, &id)
        .await
        .map_err(|err| Error::Database(err.into()))?
    {
        existing
    } else {
        system_storage
            .accounts()
            .create(flex_storage::system::AccountCreate {
                tenant_id: tenant.id,
                external_id: &id,
                name: &name,
                url: None,
                properties: Some(&claims.properties),
            })
            .await
            .map_err(|err| Error::Database(err.into()))?
    };

    let _ = system_storage
        .tokens()
        .create(flex_storage::system::TokenCreate {
            account_id: account.id,
            client_id: &app_id,
            audience: &claims.aud,
            scopes: &scopes,
            access_token: access_token.token.secret(),
            refresh_token: None,
            expires_at: Some(access_token.expires_on),
        })
        .await
        .map_err(|err| Error::Database(err.into()))?;

    system_storage
        .settings()
        .upsert("settings.account.active_id", account.id.simple().to_string().into())
        .await
        .map_err(|err| Error::Database(err.into()))?;

    Ok(())
}
