use crate::{Compile, Merge};

/// ## A365 Agent Registration
/// [Documentation](https://learn.microsoft.com/en-us/microsoft-365/copilot/extensibility/api/admin-settings/agent-registration/resources/agentregistration)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct A365AgentRegistration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub blueprint: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<serde_yaml::Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization: Option<serde_yaml::Value>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledA365AgentRegistration {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub blueprint: Option<uuid::Uuid>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<uuid::Uuid>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<uuid::Uuid>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<serde_yaml::Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization: Option<serde_yaml::Value>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for A365AgentRegistration {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = other.name.or(self.name.take());
        self.description = other.description.or(self.description.take());
        self.blueprint = other.blueprint.or(self.blueprint.take());
        self.identity = other.identity.or(self.identity.take());
        self.owners.extend(other.owners);
        self.managed_by = other.managed_by.or(self.managed_by.take());
        self.created_by = other.created_by.or(self.created_by.take());
        self.source_id = other.source_id.or(self.source_id.take());
        self.source = other.source.or(self.source.take());

        if let Some(value) = other.card {
            if let Some(current) = &mut self.card {
                current.merge(value)?;
            } else {
                self.card = Some(value);
            }
        }

        if let Some(value) = other.authorization {
            if let Some(current) = &mut self.authorization {
                current.merge(value)?;
            } else {
                self.authorization = Some(value);
            }
        }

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

impl Compile for A365AgentRegistration {
    type Out = CompiledA365AgentRegistration;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let name = if let Some(name) = self.name {
            scope.render(&name)?
        } else {
            scope.name().to_string()
        };

        let blueprint = self
            .blueprint
            .as_deref()
            .map(|value| -> Result<_, Box<dyn std::error::Error>> { Ok(uuid::Uuid::parse_str(&scope.render(value)?)?) })
            .transpose()?;
        let identity = self
            .identity
            .as_deref()
            .map(|value| -> Result<_, Box<dyn std::error::Error>> { Ok(uuid::Uuid::parse_str(&scope.render(value)?)?) })
            .transpose()?;
        let managed_by = self
            .managed_by
            .as_deref()
            .map(|value| -> Result<_, Box<dyn std::error::Error>> { Ok(uuid::Uuid::parse_str(&scope.render(value)?)?) })
            .transpose()?;

        Ok(Self::Out {
            name,
            description: self.description.as_deref().map(|value| scope.render(value)).transpose()?,
            blueprint,
            identity,
            owners: self
                .owners
                .into_iter()
                .map(|value| scope.render(&value))
                .collect::<Result<_, _>>()?,
            managed_by,
            created_by: self.created_by.as_deref().map(|value| scope.render(value)).transpose()?,
            source_id: self.source_id.as_deref().map(|value| scope.render(value)).transpose()?,
            source: self.source.as_deref().map(|value| scope.render(value)).transpose()?,
            card: self.card.map(|value| value.compile(scope.clone())).transpose()?,
            authorization: self.authorization.map(|value| value.compile(scope.clone())).transpose()?,
            extra: self
                .extra
                .into_iter()
                .map(|(key, value)| Ok((scope.render(&key)?, value.compile(scope.clone())?)))
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
        })
    }
}
