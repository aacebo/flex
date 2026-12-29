use flex_core::{AccountContext, Context, CoreError};
use flex_identity::azure::GRAPH;

pub(crate) async fn credential(
    context: &Context,
    resource: &str,
    request_scope: &str,
    permissions: &[&str],
    required: &[&str],
) -> Result<std::sync::Arc<flex_identity::azure::AzureStaticTokenCredential>, CoreError> {
    let account = context.try_account().await?;
    let token = account
        .tokens
        .clone()
        .into_iter()
        .filter(|token| {
            let audience = token.audience.trim_end_matches('/');
            let matches_resource = audience == resource.trim_end_matches('/') || (resource == GRAPH.uri && audience == GRAPH.id);
            let has_permission = |permission: &&str| {
                token.scopes.iter().any(|scope| {
                    scope == *permission
                        || scope.strip_prefix(resource).and_then(|value| value.strip_prefix('/')) == Some(*permission)
                })
            };
            let matches_permissions =
                (permissions.is_empty() || permissions.iter().any(has_permission)) && required.iter().all(has_permission);

            matches_resource && matches_permissions
        })
        .max_by_key(|token| token.expires_at)
        .ok_or_else(|| CoreError::from_message(format!("No suitable access token for `{resource}`")))?;
    let mut credential = flex_identity::azure::AzureStaticTokenCredential::new(&[request_scope.to_string()], &token.access_token);

    if let Some(expires_at) = token.expires_at {
        credential = credential.expires(expires_at);
    }

    Ok(std::sync::Arc::new(credential))
}

#[cfg(test)]
mod tests {
    use flex_core::{Account, Context};
    use flex_identity::{ApiCredential, token::AccessToken};

    use super::*;

    fn token(audience: &str, scopes: &[&str], value: &str, expires_at: Option<time::OffsetDateTime>) -> AccessToken {
        AccessToken {
            audience: audience.into(),
            scopes: scopes.iter().map(|value| (*value).to_string()).collect(),
            access_token: value.into(),
            expires_at,
            properties: Default::default(),
        }
    }

    fn context(tokens: Vec<AccessToken>) -> Context {
        Context::new().with(Account {
            id: "user".into(),
            tenant_id: "tenant".into(),
            name: "User".into(),
            tokens: tokens.into_iter().collect(),
            properties: Default::default(),
        })
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        struct ThreadWake(std::thread::Thread);

        impl std::task::Wake for ThreadWake {
            fn wake(self: std::sync::Arc<Self>) {
                self.0.unpark();
            }
        }

        let waker = std::task::Waker::from(std::sync::Arc::new(ThreadWake(std::thread::current())));
        let mut context = std::task::Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);

        loop {
            match future.as_mut().poll(&mut context) {
                std::task::Poll::Ready(value) => return value,
                std::task::Poll::Pending => std::thread::park(),
            }
        }
    }

    #[test]
    fn selects_matching_audience_and_permission() {
        block_on(async {
            let expires = time::OffsetDateTime::now_utc() + time::Duration::hours(1);
            let context = context(vec![
                token(GRAPH.id, &["AgentRegistration.ReadWrite.All"], "graph", Some(expires)),
                token("gateway", &[], "gateway", Some(expires)),
            ]);
            let graph = credential(
                &context,
                GRAPH.uri,
                "graph/.default",
                &["AgentRegistration.ReadWrite.All"],
                &[],
            )
            .await
            .unwrap();
            let gateway = credential(&context, "gateway", "gateway/.default", &[], &[]).await.unwrap();

            assert_eq!(graph.token(&["graph/.default"]).await.unwrap(), "graph");
            assert_eq!(gateway.token(&["gateway/.default"]).await.unwrap(), "gateway");
            assert!(
                credential(&context, GRAPH.uri, "graph/.default", &["Other.Permission"], &[])
                    .await
                    .is_err()
            );
        });
    }

    #[test]
    fn selects_the_developer_portal_scope() {
        block_on(async {
            let resource = "https://dev.teams.microsoft.com";
            let scope = "https://dev.teams.microsoft.com/AppDefinitions.ReadWrite";
            let context = context(vec![token(resource, &["AppDefinitions.ReadWrite"], "portal", None)]);
            let credential = credential(&context, resource, scope, &["AppDefinitions.ReadWrite"], &[])
                .await
                .unwrap();

            assert_eq!(credential.token(&[scope]).await.unwrap(), "portal");
        });
    }

    #[test]
    fn requires_every_additional_permission() {
        block_on(async {
            let expires = time::OffsetDateTime::now_utc() + time::Duration::hours(1);
            let account = context(vec![token(
                GRAPH.uri,
                &["Write", "Read", "Enable"],
                "complete",
                Some(expires),
            )]);

            assert!(
                credential(&account, GRAPH.uri, "graph/.default", &["Write"], &["Read", "Enable"])
                    .await
                    .is_ok()
            );
            assert!(
                credential(&account, GRAPH.uri, "graph/.default", &["Write"], &["Read", "Missing"])
                    .await
                    .is_err()
            );

            let context = context(vec![token(GRAPH.uri, &["Write"], "no-expiry", None)]);
            assert!(
                credential(&context, GRAPH.uri, "graph/.default", &["Write"], &[])
                    .await
                    .is_ok()
            );
        });
    }

    #[test]
    fn rejects_wrong_audiences() {
        block_on(async {
            let context = context(vec![token(GRAPH.uri, &["Read"], "graph", None)]);

            assert!(credential(&context, "gateway", "gateway/.default", &[], &[]).await.is_err());
        });
    }
}
