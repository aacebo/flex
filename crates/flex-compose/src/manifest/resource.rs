use flex_core::{Context, CoreError, ResourceType};

use crate::{Merge, Render, ScopeContext};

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

#[async_trait::async_trait]
impl Render for ResourceManifest {
    async fn render(&mut self, context: &Context) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(name) = &self.name {
            self.name = Some(context.try_scope().await?.render(name)?);
        }

        for (key, value) in &mut self.properties {
            let scope = context.try_scope().await?.child(key)?;
            let context = context.clone().with_ptr(scope.clone());
            value.render(&context).await?;
        }

        Ok(())
    }
}
