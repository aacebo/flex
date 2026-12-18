use crate::{Compile, Merge, Permissions};

/// ## Entra Agent Identity Blueprint
/// [Documentation](https://learn.microsoft.com/en-us/graph/api/resources/agentidentityblueprint?view=graph-rest-1.0)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentIdentityBlueprint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,

    #[serde(default)]
    pub single_instance: bool,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sponsors: Vec<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub tags: indexmap::IndexMap<String, String>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledEntraAgentIdentityBlueprint {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,

    #[serde(default)]
    pub single_instance: bool,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sponsors: Vec<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub tags: indexmap::IndexMap<String, String>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for EntraAgentIdentityBlueprint {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = other.name.or(self.name.take());
        self.description = other.description.or(self.description.take());
        self.audience = other.audience.or(self.audience.take());
        self.single_instance = self.single_instance || other.single_instance;
        self.tags.extend(other.tags);
        self.owners.extend(other.owners);
        self.sponsors.extend(other.sponsors);
        self.permissions.extend(other.permissions);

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

impl Compile for EntraAgentIdentityBlueprint {
    type Out = CompiledEntraAgentIdentityBlueprint;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let name = if let Some(name) = self.name {
            scope.render(&name)?
        } else {
            scope.name().to_string()
        };

        Ok(Self::Out {
            name,
            description: self.description.as_deref().map(|value| scope.render(value)).transpose()?,
            audience: self.audience.as_deref().map(|value| scope.render(value)).transpose()?,
            single_instance: self.single_instance,
            tags: self
                .tags
                .into_iter()
                .map(|(key, value)| Ok((scope.render(&key)?, scope.render(&value)?)))
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
            owners: self
                .owners
                .into_iter()
                .map(|value| scope.render(&value))
                .collect::<Result<_, _>>()?,
            sponsors: self
                .sponsors
                .into_iter()
                .map(|value| scope.render(&value))
                .collect::<Result<_, _>>()?,
            permissions: self
                .permissions
                .into_iter()
                .map(|(key, value)| Ok((scope.render(&key)?, value.compile(scope.clone())?)))
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
            extra: self
                .extra
                .into_iter()
                .map(|(key, value)| Ok((scope.render(&key)?, value.compile(scope.clone())?)))
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
        })
    }
}
