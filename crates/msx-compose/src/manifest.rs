use crate::{Compile, CompiledResource, Env, Merge, Resource, Var};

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

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledManifest {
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
    pub resources: indexmap::IndexMap<String, CompiledResource>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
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

impl Compile for Manifest {
    type Out = CompiledManifest;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        let mut resources = indexmap::IndexMap::with_capacity(self.resources.len());

        for (key, resource) in self.resources.into_iter() {
            // let scope = scope.child(&key)?;
            resources.insert(key, resource.compile(scope.clone())?);
        }

        let mut extra = indexmap::IndexMap::with_capacity(self.extra.len());

        for (key, value) in self.extra.into_iter() {
            let scope = scope.child(&key)?;
            extra.insert(key, value.compile(scope)?);
        }

        Ok(Self::Out {
            env: self.env,
            include: self.include,
            vars: self.vars,
            resources,
            extra,
        })
    }
}
