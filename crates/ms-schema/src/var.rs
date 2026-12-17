#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Var {
    String {
        #[serde(skip_serializing_if = "Option::is_none")]
        format: Option<String>,

        #[serde(skip_serializing_if = "Option::is_none")]
        pattern: Option<String>,

        #[serde(skip_serializing_if = "Option::is_none")]
        min_length: Option<usize>,

        #[serde(skip_serializing_if = "Option::is_none")]
        max_length: Option<usize>,

        #[serde(skip_serializing_if = "Option::is_none")]
        required: Option<bool>,
    },
}
