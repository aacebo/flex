use crate::{Env, Merge, Resource, Var};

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
    pub resources: indexmap::IndexMap<String, Resource>,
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

        Ok(())
    }
}
