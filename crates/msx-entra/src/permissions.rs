#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub delegated: std::collections::BTreeSet<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub application: std::collections::BTreeSet<String>,
}
