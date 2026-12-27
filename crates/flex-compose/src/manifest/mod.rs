mod env;
mod project;
mod resource;
mod var;

pub use env::*;
pub use project::*;
pub use resource::*;
pub use var::*;

use flex_core::Context;

use crate::{Merge, Render, ScopeContext};

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Manifest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<Env>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexSet::is_empty")]
    pub include: indexmap::IndexSet<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub vars: indexmap::IndexMap<String, Var>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub resources: indexmap::IndexMap<String, ResourceManifest>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_json::Value>,
}

impl Merge for Manifest {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (&mut self.env, other.env) {
            (None, Some(b)) => {
                self.env = Some(b);
            }
            (Some(a), Some(b)) => {
                a.merge(b)?;
            }
            _ => {}
        };

        self.include.extend(other.include);

        for (name, value) in other.vars {
            if let Some(v) = self.vars.get_mut(&name) {
                v.merge(value)?;
            } else {
                self.vars.insert(name, value);
            }
        }

        for (name, resource) in other.resources {
            if let Some(v) = self.resources.get_mut(&name) {
                v.merge(resource)?;
            } else {
                self.resources.insert(name, resource);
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

#[async_trait::async_trait]
impl Render for Manifest {
    async fn render(&mut self, context: &Context) -> Result<(), Box<dyn std::error::Error>> {
        for (key, manifest) in &mut self.resources {
            let scope = context.try_scope().await?.child(key)?;
            let context = context.clone().with_ptr(scope.clone());
            manifest.render(&context).await?;
        }

        Ok(())
    }
}
