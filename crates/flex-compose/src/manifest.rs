use flex_core::{ResourceManifest, Scope};

use crate::{Env, Merge, Var};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProjectManifest {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    #[serde(flatten)]
    pub properties: Manifest,
}

impl ProjectManifest {
    pub fn scope(&self) -> std::sync::Arc<Scope> {
        let value = minijinja::context! {
            name => &self.name,
            version => &self.version,
            resources => minijinja::Value::from(minijinja::value::Serde(&self.properties.resources))
        };

        Scope::new(value).into()
    }
}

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
