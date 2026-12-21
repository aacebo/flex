use crate::{Context, CoreError, Extension};

#[async_trait::async_trait]
pub trait ResourceExtension: Extension {
    async fn up(
        &self,
        context: &Context,
        manifest: ResourceManifest<serde_json::Value>,
    ) -> Result<Resource<serde_json::Value>, CoreError>;

    async fn down(&self, context: &Context, resource: Resource<serde_json::Value>) -> Result<(), CoreError>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceManifest<T = serde_json::Value> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(rename = "type")]
    pub kind: String,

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
