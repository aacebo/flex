mod env;
mod error;
mod manifest;
mod permissions;
mod project;
mod resources;
mod scope;
mod var;

pub use env::*;
pub use error::*;
pub use manifest::*;
pub use permissions::*;
pub use project::*;
pub use resources::*;
pub use scope::*;
pub use var::*;

pub trait Merge {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>>;
}

pub trait Compile {
    type Out;

    fn compile(self, scope: std::sync::Arc<Scope>) -> Result<Self::Out, Box<dyn std::error::Error>>;
}

pub async fn load(path: std::path::PathBuf) -> Result<Project, Box<dyn std::error::Error>> {
    let data = tokio::fs::read_to_string(path).await?;
    let mut project: Project = serde_yaml::from_str(&data)?;

    for pattern in project.manifest.include.clone() {
        for path in glob::glob(&pattern)? {
            let path = path?;
            let data = tokio::fs::read(&path).await?;
            let manifest: Manifest = serde_yaml::from_slice(&data)?;
            project.manifest.merge(manifest)?;
        }
    }

    Ok(project)
}

impl Merge for serde_yaml::Value {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::Mapping(a), Self::Mapping(b)) => {
                for (key, value) in b {
                    if let Some(current) = a.get_mut(&key) {
                        current.merge(value)?;
                    } else {
                        a.insert(key, value);
                    }
                }
            }
            (Self::Sequence(a), Self::Sequence(b)) => a.extend(b),
            (Self::Tagged(a), Self::Tagged(b)) if a.tag == b.tag => a.value.merge(b.value)?,
            (a, b) => *a = b,
        }

        Ok(())
    }
}

impl Compile for serde_yaml::Value {
    type Out = Self;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        match self {
            Self::String(value) => Ok(Self::String(scope.render(&value)?)),
            Self::Sequence(values) => Ok(Self::Sequence(
                values
                    .into_iter()
                    .map(|value| value.compile(scope.clone()))
                    .collect::<Result<_, _>>()?,
            )),
            Self::Mapping(values) => Ok(Self::Mapping(
                values
                    .into_iter()
                    .map(|(key, value)| Ok((key.compile(scope.clone())?, value.compile(scope.clone())?)))
                    .collect::<Result<_, Box<dyn std::error::Error>>>()?,
            )),
            Self::Tagged(mut value) => {
                value.value = value.value.compile(scope)?;
                Ok(Self::Tagged(value))
            }
            value => Ok(value),
        }
    }
}
