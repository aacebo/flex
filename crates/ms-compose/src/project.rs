use crate::{Compile, CompiledManifest, Manifest, Scope};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Project {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    #[serde(flatten)]
    pub manifest: Manifest,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledProject {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    #[serde(flatten)]
    pub manifest: CompiledManifest,
}

impl Project {
    pub fn scope(&self) -> std::sync::Arc<Scope> {
        let value = minijinja::context! {
            name => &self.name,
            version => &self.version,
            resources => minijinja::Value::from(minijinja::value::Serde(&self.manifest.resources))
        };

        Scope::new(self.name.clone(), self.version.clone(), value).into()
    }

    pub fn compile(self) -> Result<CompiledProject, Box<dyn std::error::Error>> {
        let scope = self.scope();

        Ok(CompiledProject {
            name: self.name,
            version: self.version,
            manifest: self.manifest.compile(scope)?,
        })
    }
}
