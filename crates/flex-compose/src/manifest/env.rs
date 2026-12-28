use crate::Merge;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum EnvFile {
    String(std::path::PathBuf),
    Object {
        path: std::path::PathBuf,

        #[serde(skip_serializing_if = "Option::is_none")]
        required: Option<bool>,
    },
}

impl EnvFile {
    pub fn path(&self) -> &std::path::PathBuf {
        match self {
            Self::String(path) => path,
            Self::Object { path, required: _ } => path,
        }
    }

    pub fn required(&self) -> bool {
        match self {
            Self::String(_) => false,
            Self::Object { path: _, required } => required.unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Env {
    One(EnvFile),
    Many(#[serde(skip_serializing_if = "indexmap::IndexSet::is_empty")] indexmap::IndexSet<EnvFile>),
}

impl Merge for Env {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self.clone(), other) {
            (Self::One(a), Self::One(b)) => {
                let mut v = indexmap::IndexSet::new();
                v.insert(a);
                v.insert(b);
                *self = Self::Many(v);
                Ok(())
            }
            (Self::One(a), Self::Many(b)) => {
                let mut v = indexmap::IndexSet::new();
                v.insert(a);
                v.extend(b);
                *self = Self::Many(v);
                Ok(())
            }
            (Self::Many(mut a), Self::One(b)) => {
                a.insert(b);
                *self = Self::Many(a);
                Ok(())
            }
            (Self::Many(mut a), Self::Many(b)) => {
                a.extend(b);
                *self = Self::Many(a);
                Ok(())
            }
        }
    }
}
