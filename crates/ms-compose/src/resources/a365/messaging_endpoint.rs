use crate::{Compile, Merge};

/// ## A365 Messaging Endpoint
/// [Documentation](https://learn.microsoft.com/en-us/microsoft-agent-365/developer/agent-messaging-endpoint)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct A365MessagingEndpoint {
    pub blueprint: String,
    pub url: String,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledA365MessagingEndpoint {
    pub blueprint: uuid::Uuid,
    pub url: String,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for A365MessagingEndpoint {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.blueprint = other.blueprint;
        self.url = other.url;

        for (key, value) in other.extra {
            if let Some(current) = self.extra.get_mut(&key) {
                current.merge(value)?;
            } else {
                self.extra.insert(key, value);
            }
        }

        Ok(())
    }
}

impl Compile for A365MessagingEndpoint {
    type Out = CompiledA365MessagingEndpoint;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let blueprint = uuid::Uuid::parse_str(&scope.render(&self.blueprint)?)?;
        let url = scope.render(&self.url)?;

        Ok(Self::Out {
            blueprint,
            url,
            extra: self
                .extra
                .into_iter()
                .map(|(key, value)| Ok((scope.render(&key)?, value.compile(scope.clone())?)))
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
        })
    }
}
