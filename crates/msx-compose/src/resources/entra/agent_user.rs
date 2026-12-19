use crate::{Compile, Merge, Permissions};

/// ## Entra Agent User
/// [Documentation](https://learn.microsoft.com/en-us/graph/api/resources/agentuser?view=graph-rest-1.0)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub identity: String,
    pub principal: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,

    #[serde(default = "defaults::enabled")]
    pub enabled: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledEntraAgentUser {
    pub name: String,
    pub identity: uuid::Uuid,
    pub principal: String,
    pub nickname: String,

    #[serde(default = "defaults::enabled")]
    pub enabled: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for EntraAgentUser {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = other.name.or(self.name.take());
        self.identity = other.identity;
        self.principal = other.principal;
        self.nickname = other.nickname.or(self.nickname.take());
        self.enabled = self.enabled || other.enabled;
        self.title = other.title.or(self.title.take());
        self.department = other.department.or(self.department.take());
        self.manager = other.manager.or(self.manager.take());
        self.location = other.location.or(self.location.take());
        self.first_name = other.first_name.or(self.first_name.take());
        self.last_name = other.last_name.or(self.last_name.take());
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

impl Compile for EntraAgentUser {
    type Out = CompiledEntraAgentUser;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let name = if let Some(name) = self.name {
            scope.render(&name)?
        } else {
            scope.name().to_string()
        };

        let identity = uuid::Uuid::parse_str(&scope.render(&self.identity)?)?;
        let principal = scope.render(&self.principal)?;
        let nickname = if let Some(nickname) = self.nickname {
            scope.render(&nickname)?
        } else {
            principal.split('@').next().unwrap_or_default().to_string()
        };

        Ok(Self::Out {
            name,
            identity,
            principal,
            nickname,
            enabled: self.enabled,
            title: self.title.as_deref().map(|value| scope.render(value)).transpose()?,
            department: self.department.as_deref().map(|value| scope.render(value)).transpose()?,
            manager: self.manager.as_deref().map(|value| scope.render(value)).transpose()?,
            location: self.location.as_deref().map(|value| scope.render(value)).transpose()?,
            first_name: self.first_name.as_deref().map(|value| scope.render(value)).transpose()?,
            last_name: self.last_name.as_deref().map(|value| scope.render(value)).transpose()?,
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

mod defaults {
    pub fn enabled() -> bool {
        true
    }
}
