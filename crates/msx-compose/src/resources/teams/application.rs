use crate::{Compile, Merge};

/// ## Teams Application
/// [Documentation](https://learn.microsoft.com/en-us/microsoftteams/platform/resources/schema/manifest-schema)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TeamsApplication {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    pub manifest: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<String>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledTeamsApplication {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    pub manifest: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<uuid::Uuid>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for TeamsApplication {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = other.name.or(self.name.take());
        self.description = other.description.or(self.description.take());
        self.manifest = other.manifest;
        self.bot = other.bot.or(self.bot.take());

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

impl Compile for TeamsApplication {
    type Out = CompiledTeamsApplication;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let name = if let Some(name) = self.name {
            scope.render(&name)?
        } else {
            scope.name().to_string()
        };

        let manifest = scope.render(&self.manifest)?;
        let bot = self
            .bot
            .as_deref()
            .map(|value| -> Result<_, Box<dyn std::error::Error>> { Ok(uuid::Uuid::parse_str(&scope.render(value)?)?) })
            .transpose()?;

        Ok(Self::Out {
            name,
            description: self.description.as_deref().map(|value| scope.render(value)).transpose()?,
            manifest,
            bot,
            extra: self
                .extra
                .into_iter()
                .map(|(key, value)| Ok((scope.render(&key)?, value.compile(scope.clone())?)))
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
        })
    }
}
