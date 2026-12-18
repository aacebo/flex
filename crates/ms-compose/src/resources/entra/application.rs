use crate::{Merge, Permissions};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraApplication {
    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,
}

impl Merge for EntraApplication {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.permissions.extend(other.permissions);
        Ok(())
    }
}
