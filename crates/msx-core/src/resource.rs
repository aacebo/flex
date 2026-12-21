use crate::{Context, CoreError};

#[async_trait::async_trait]
pub trait ResourceExtension {
    async fn up(&self, context: &Context, manifest: ResourceManifest) -> Result<Resource, CoreError>;
    async fn down(&self, context: &Context, resource: Resource) -> Result<(), CoreError>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceManifest<T = serde_json::Map<String, serde_json::Value>> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(rename = "type")]
    pub kind: ResourceType,

    #[serde(flatten)]
    pub properties: T,
}

impl<T> ResourceManifest<T> {
    pub fn with_properties<V>(self, properties: V) -> ResourceManifest<V> {
        ResourceManifest {
            id: self.id,
            name: self.name,
            kind: self.kind,
            properties,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Resource<T = serde_json::Map<String, serde_json::Value>> {
    pub id: String,
    pub tenant: Tenant,

    pub name: String,

    #[serde(rename = "type")]
    pub kind: ResourceType,

    #[serde(flatten)]
    pub properties: T,
}

impl<T> Resource<T> {
    pub fn with_properties<V>(self, properties: V) -> Resource<V> {
        Resource {
            id: self.id,
            tenant: self.tenant,
            name: self.name,
            kind: self.kind,
            properties,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResourceType {
    pub extension: String,
    pub name: String,
}

impl std::hash::Hash for ResourceType {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.to_string().hash(state);
    }
}

impl std::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.extension, self.name)
    }
}

impl std::str::FromStr for ResourceType {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (extension, name) = s.split_once("/").ok_or_else(|| {
            CoreError::from_message(format!(
                "invalid resource type `{s}`, format must be `extension/name`, ex `a365/agent-registration`"
            ))
        })?;

        Ok(Self {
            extension: extension.to_string(),
            name: name.to_string(),
        })
    }
}

impl serde::Serialize for ResourceType {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> serde::Deserialize<'de> for ResourceType {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        String::deserialize(d)?.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Tenant<T = serde_json::Map<String, serde_json::Value>> {
    pub id: String,

    #[serde(rename = "type")]
    pub kind: TenantType,

    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,

    #[serde(flatten)]
    pub properties: T,
}

#[derive(Debug, Copy, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TenantType {
    Azure,
    GCloud,
    Aws,
}

impl std::fmt::Display for TenantType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Azure => write!(f, "azure"),
            Self::GCloud => write!(f, "gcloud"),
            Self::Aws => write!(f, "aws"),
        }
    }
}

impl std::str::FromStr for TenantType {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "azure" => Ok(Self::Azure),
            "gcloud" => Ok(Self::GCloud),
            "aws" => Ok(Self::Aws),
            v => Err(CoreError::from_message(format!("invalid tenant type `{v}`"))),
        }
    }
}
