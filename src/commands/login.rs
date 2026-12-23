use azure_core::credentials::TokenCredential;

use crate::error;

pub async fn run() -> Result<(), clap::Error> {
    let homedir = dirs::home_dir().ok_or_else(|| error(clap::error::ErrorKind::Io, "Home directory could not be found."))?;
    let storage = flex_system::connect(homedir.join(".flex")).await?;
    let credential = azure_identity::DeveloperToolsCredential::new(None)?;
    let access_token = credential.get_token(&["api://AzureADTokenExchange/.default"], None).await?;
    let claims = flex_identity::token::decode(access_token.token.secret())?;
    let id = claims.get("oid").unwrap_or(claims.sub);
    let tenant_id: String = claims.try_get("tid")?;
    let app_id: Option<String> = claims.get("azp").or(claims.get("appid"));
    let email: Option<String> = claims
        .get("upn")
        .or(claims.get("unique_name"))
        .or(claims.get("preferred_username"));
    let name: String = claims
        .get("name")
        .or(email.clone())
        .ok_or_else(|| error(clap::error::ErrorKind::Io, "Account name could not be found."))?;

    let mut roles: Vec<String> = claims
        .get::<String>("svp")
        .map(|v| v.split(" ").collect::<Vec<String>>())
        .unwrap_or_default();

    if let Some(svp) = claims.get::<Vec<String>>("roles") {
        roles.extend(svp);
    }

    let tenant = if let Some(existing) = storage.tenants().get_by_external_id(&tenant_id).await? {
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
            .await?
    };

    let account = if let Some(existing) = storage.accounts().get_by_external_id(tenant.id, &id).await? {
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
            .await?
    };

    storage.settings().upsert("active_account_id", account.id.into()).await?;
    Ok(())
}
