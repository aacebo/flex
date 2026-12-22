use crate::Merge;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Var {
    String(StringVariable),
}

impl Merge for Var {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::String(a), Self::String(b)) => a.merge(b),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StringVariable {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl Merge for StringVariable {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.format = other.format;
        self.pattern = other.pattern;
        self.min_length = other.min_length;
        self.max_length = other.max_length;
        self.required = other.required;
        Ok(())
    }
}
