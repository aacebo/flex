use crate::Merge;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum EnvFile {
    String(String),
    Object {
        path: String,

        #[serde(skip_serializing_if = "Option::is_none")]
        required: Option<bool>,
    },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Env {
    One(EnvFile),
    Many(#[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")] std::collections::BTreeSet<EnvFile>),
}

impl Merge for Env {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self.clone(), other) {
            (Self::One(a), Self::One(b)) => {
                let mut v = std::collections::BTreeSet::new();
                v.insert(a);
                v.insert(b);
                *self = Self::Many(v);
                Ok(())
            }
            (Self::One(a), Self::Many(b)) => {
                let mut v = std::collections::BTreeSet::new();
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
