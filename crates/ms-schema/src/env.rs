#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Env {
    One(EnvFile),
    Many(Vec<EnvFile>),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum EnvFile {
    String(String),
    Object {
        #[serde(skip_serializing_if = "Option::is_none")]
        path: Option<String>,

        #[serde(skip_serializing_if = "Option::is_none")]
        required: Option<bool>,
    },
}
