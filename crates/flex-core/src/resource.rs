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
    pub account_id: String,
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
            account_id: self.account_id,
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
