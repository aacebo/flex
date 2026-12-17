#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexSet::is_empty")]
    pub delegated: indexmap::IndexSet<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexSet::is_empty")]
    pub application: indexmap::IndexSet<String>,
}
