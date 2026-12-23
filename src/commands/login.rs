use azure_core::credentials::TokenCredential;

use crate::error;

pub async fn run() -> Result<(), clap::Error> {
    let homedir = dirs::home_dir().ok_or_else(|| error(clap::error::ErrorKind::Io, "Home directory could not be found."))?;
    let storage = flex_system::connect(homedir.join(".flex"))
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;

    let credential = azure_identity::DeveloperToolsCredential::new(None).map_err(|err| error(clap::error::ErrorKind::Io, err))?;
    let access_token = credential
        .get_token(&["https://graph.microsoft.com/.default"], None)
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;

    let claims =
        flex_identity::token::decode(access_token.token.secret()).map_err(|err| error(clap::error::ErrorKind::Io, err))?;
    let id = claims.get("oid").unwrap_or(claims.sub.clone());
    let tenant_id: String = claims.try_get("tid").map_err(|err| error(clap::error::ErrorKind::Io, err))?;
    let app_id: String = claims
        .try_get("azp")
        .or_else(|_| claims.try_get("appid"))
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;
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

    let tenant = if let Some(existing) = storage
        .tenants()
        .get_by_external_id(&tenant_id)
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?
    {
        existing
    } else {
        storage
            .tenants()
            .create(flex_system::TenantCreate {
                external_id: &tenant_id,
                name: &name,
                provider: &flex_system::types::Provider::Azure,
                domain: None,
                properties: None,
            })
            .await
            .map_err(|err| error(clap::error::ErrorKind::Io, err))?
    };

    let account = if let Some(existing) = storage
        .accounts()
        .get_by_external_id(tenant.id, &id)
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?
    {
        existing
    } else {
        storage
            .accounts()
            .create(flex_system::AccountCreate {
                tenant_id: tenant.id,
                external_id: &id,
                name: &name,
                url: None,
                properties: Some(&claims.properties),
            })
            .await
            .map_err(|err| error(clap::error::ErrorKind::Io, err))?
    };

    let _ = storage
        .tokens()
        .create(flex_system::TokenCreate {
            account_id: account.id,
            client_id: &app_id,
            audience: &claims.aud,
            scopes: &scopes,
            access_token: access_token.token.secret(),
            refresh_token: None,
            expires_at: Some(access_token.expires_on),
        })
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;

    storage
        .settings()
        .upsert(
            "active_account_id",
            serde_json::to_value(account.id).map_err(|err| error(clap::error::ErrorKind::Io, err))?,
        )
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;

    Ok(())
}
