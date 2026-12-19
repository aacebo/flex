mod permissions;

pub use permissions::*;

use crate::{Extension, Page, PageErased};

#[async_trait::async_trait]
pub trait ResourceExtension: Extension {
    type Err: std::error::Error + Send + Sync + 'static;
    type In: serde::Serialize + serde::de::DeserializeOwned + Send;
    type Out: serde::Serialize + serde::de::DeserializeOwned + Send;

    async fn find(&self) -> Result<Box<dyn Page<Err = Self::Err, Item = Self::Out>>, Self::Err>;
    async fn find_by_id(&self, id: &str) -> Result<ResourceResponse<Self::Out>, Self::Err>;
    async fn create(&self, resource: ResourceRequest<Self::In>) -> Result<ResourceResponse<Self::Out>, Self::Err>;
    async fn update(&self, id: &str, resource: ResourceRequest<Self::In>) -> Result<ResourceResponse<Self::Out>, Self::Err>;
    async fn delete(&self, id: &str) -> Result<(), Self::Err>;
}

#[doc(hidden)]
#[async_trait::async_trait]
pub trait ResourceExtensionErased: Extension {
    async fn find(&self) -> Result<Box<dyn PageErased>, Box<dyn std::error::Error>>;
    async fn find_by_id(&self, id: &str) -> Result<ResourceResponse, Box<dyn std::error::Error>>;
    async fn create(&self, resource: ResourceRequest) -> Result<ResourceResponse, Box<dyn std::error::Error>>;
    async fn update(&self, id: &str, resource: ResourceRequest) -> Result<ResourceResponse, Box<dyn std::error::Error>>;
    async fn delete(&self, id: &str) -> Result<(), Box<dyn std::error::Error>>;
}

#[async_trait::async_trait]
impl<T: ResourceExtension> ResourceExtensionErased for T {
    async fn find(&self) -> Result<Box<dyn PageErased>, Box<dyn std::error::Error>> {
        Ok(ResourceExtensionErased::find(self).await?)
    }

    async fn find_by_id(&self, id: &str) -> Result<ResourceResponse, Box<dyn std::error::Error>> {
        let out = ResourceExtension::find_by_id(self, id).await?;
        let properties: serde_json::Value = serde_json::to_value(&out.properties)?;
        Ok(out.with_properties(properties))
    }

    async fn create(&self, resource: ResourceRequest) -> Result<ResourceResponse, Box<dyn std::error::Error>> {
        let properties = resource.properties.clone();
        let properties: T::In = serde_json::from_value(properties)?;
        let out = ResourceExtension::create(self, resource.with_properties(properties)).await?;
        let properties: serde_json::Value = serde_json::to_value(&out.properties)?;
        Ok(out.with_properties(properties))
    }

    async fn update(&self, id: &str, resource: ResourceRequest) -> Result<ResourceResponse, Box<dyn std::error::Error>> {
        let properties = resource.properties.clone();
        let properties: T::In = serde_json::from_value(properties)?;
        let out = ResourceExtension::update(self, id, resource.with_properties(properties)).await?;
        let properties: serde_json::Value = serde_json::to_value(&out.properties)?;
        Ok(out.with_properties(properties))
    }

    async fn delete(&self, id: &str) -> Result<(), Box<dyn std::error::Error>> {
        ResourceExtension::delete(self, id).await?;
        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceRequest<T = serde_json::Value> {
    pub name: String,

    #[serde(rename = "type")]
    pub kind: String,

    #[serde(flatten)]
    pub properties: T,
}

impl<T> ResourceRequest<T> {
    pub fn with_properties<V>(self, properties: V) -> ResourceRequest<V> {
        ResourceRequest {
            name: self.name,
            kind: self.kind,
            properties,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceResponse<T = serde_json::Value> {
    pub id: String,
    pub name: String,

    #[serde(rename = "type")]
    pub kind: String,

    #[serde(flatten)]
    pub properties: T,
}

impl<T> ResourceResponse<T> {
    pub fn with_properties<V>(self, properties: V) -> ResourceResponse<V> {
        ResourceResponse {
            id: self.id,
            name: self.name,
            kind: self.kind,
            properties,
        }
    }
}
