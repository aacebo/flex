#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub delegated: Vec<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub application: Vec<String>,
}
