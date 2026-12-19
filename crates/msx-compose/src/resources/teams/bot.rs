use crate::{Compile, Merge};

/// ## Teams Bot
/// [Documentation](https://learn.microsoft.com/en-us/microsoftteams/platform/agents-in-teams/configure-delivery-methods-for-agents)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TeamsBot {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub identity: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledTeamsBot {
    pub name: String,
    pub identity: uuid::Uuid,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for TeamsBot {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = other.name.or(self.name.take());
        self.identity = other.identity;
        self.endpoint = other.endpoint.or(self.endpoint.take());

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

impl Compile for TeamsBot {
    type Out = CompiledTeamsBot;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let name = if let Some(name) = self.name {
            scope.render(&name)?
        } else {
            scope.name().to_string()
        };

        let identity = uuid::Uuid::parse_str(&scope.render(&self.identity)?)?;
        let endpoint = self.endpoint.as_deref().map(|value| scope.render(value)).transpose()?;

        Ok(Self::Out {
            name,
            identity,
            endpoint,
            extra: self
                .extra
                .into_iter()
                .map(|(key, value)| Ok((scope.render(&key)?, value.compile(scope.clone())?)))
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
        })
    }
}
