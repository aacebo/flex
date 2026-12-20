use crate::{CoreError, Extension, Scope};

#[async_trait::async_trait]
pub trait ResourceExtension: Extension {
    async fn up(
        &self,
        scope: std::sync::Arc<Scope>,
        manifest: ResourceManifest<Box<serde_json::value::RawValue>>,
    ) -> Result<Resource<Box<serde_json::value::RawValue>>, CoreError>;

    async fn down(
        &self,
        scope: std::sync::Arc<Scope>,
        resource: Resource<Box<serde_json::value::RawValue>>,
    ) -> Result<(), CoreError>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceManifest<T = serde_json::Value> {
    pub name: String,

    #[serde(rename = "type")]
    pub kind: String,

    #[serde(flatten)]
    pub properties: T,
}

impl<T> ResourceManifest<T> {
    pub fn with_properties<V>(self, properties: V) -> ResourceManifest<V> {
        ResourceManifest {
            name: self.name,
            kind: self.kind,
            properties,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Resource<T = serde_json::Value> {
    pub id: String,
    pub name: String,

    #[serde(rename = "type")]
    pub kind: String,

    #[serde(flatten)]
    pub properties: T,
}

impl<T> Resource<T> {
    pub fn with_properties<V>(self, properties: V) -> Resource<V> {
        Resource {
            id: self.id,
            name: self.name,
            kind: self.kind,
            properties,
        }
    }
}
