use crate::{Compile, Merge, Permissions};

/// ## Entra Agent Identity
/// [Documentation](https://learn.microsoft.com/en-us/graph/api/resources/agentidentity?view=graph-rest-1.0)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentIdentity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub blueprint: String,

    #[serde(default = "defaults::enabled")]
    pub enabled: bool,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,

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
    pub metadata: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledEntraAgentIdentity {
    pub name: String,
    pub blueprint: uuid::Uuid,

    #[serde(default = "defaults::enabled")]
    pub enabled: bool,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,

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
    pub metadata: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for EntraAgentIdentity {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = self.name.clone().and(other.name);
        self.enabled = self.enabled || other.enabled;
        self.tags.extend(other.tags);
        self.owners.extend(other.owners);
        self.sponsors.extend(other.sponsors);
        self.permissions.extend(other.permissions);
        self.metadata.extend(other.metadata);
        Ok(())
    }
}

impl Compile for EntraAgentIdentity {
    type Out = CompiledEntraAgentIdentity;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let name = if let Some(name) = self.name {
            scope.render(&name)?
        } else {
            scope.name().to_string()
        };

        let blueprint = serde_yaml::from_str(&scope.render(&self.blueprint)?)?;

        Ok(Self::Out {
            name,
            blueprint,
            enabled: self.enabled,
            tags: self.tags,
            owners: self.owners,
            sponsors: self.sponsors,
            permissions: self.permissions,
            metadata: self.metadata,
        })
    }
}

mod defaults {
    pub fn enabled() -> bool {
        true
    }
}
