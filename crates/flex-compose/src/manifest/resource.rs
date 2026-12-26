use flex_core::{CoreError, ResourceType};

use crate::Merge;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceManifest {
    pub name: Option<String>,

    #[serde(rename = "type")]
    pub kind: ResourceType,

    #[serde(flatten)]
    pub properties: serde_json::Map<String, serde_json::Value>,
}

impl Merge for ResourceManifest {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        if self.kind != other.kind {
            return Err(CoreError::from_message("invalid resource type").into());
        }

        self.name = other.name;
        self.properties.merge(other.properties)?;
        Ok(())
    }
}
