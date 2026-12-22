use crate::Merge;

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
