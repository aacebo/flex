use crate::{Compile, Merge};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexSet::is_empty")]
    pub delegated: indexmap::IndexSet<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexSet::is_empty")]
    pub application: indexmap::IndexSet<String>,
}

impl Merge for Permissions {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.delegated.extend(other.delegated);
        self.application.extend(other.application);
        Ok(())
    }
}

impl Compile for Permissions {
    type Out = Self;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        Ok(Self {
            delegated: self
                .delegated
                .into_iter()
                .map(|value| scope.render(&value))
                .collect::<Result<_, _>>()?,
            application: self
                .application
                .into_iter()
                .map(|value| scope.render(&value))
                .collect::<Result<_, _>>()?,
        })
    }
}
