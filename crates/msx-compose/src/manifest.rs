use msx_core::ResourceManifest;

use crate::{Env, Merge, Var};

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Manifest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<Env>,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub include: std::collections::BTreeSet<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub vars: std::collections::BTreeMap<String, Var>,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub resources: std::collections::BTreeMap<String, ResourceManifest>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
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
