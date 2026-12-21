use crate::Merge;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub delegated: std::collections::BTreeSet<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub application: std::collections::BTreeSet<String>,
}

impl Merge for Permissions {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.delegated.extend(other.delegated);
        self.application.extend(other.application);
        Ok(())
    }
}
