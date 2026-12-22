use flex_core::{CoreError, ResourceManifest};

pub trait Merge {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>>;
}

impl Merge for serde_yaml::Value {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::Mapping(a), Self::Mapping(b)) => {
                for (key, value) in b {
                    if let Some(current) = a.get_mut(&key) {
                        current.merge(value)?;
                    } else {
                        a.insert(key, value);
                    }
                }
            }
            (Self::Sequence(a), Self::Sequence(b)) => a.extend(b),
            (Self::Tagged(a), Self::Tagged(b)) if a.tag == b.tag => a.value.merge(b.value)?,
            (a, b) => *a = b,
        }

        Ok(())
    }
}

impl Merge for serde_json::Value {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::Object(a), Self::Object(b)) => a.merge(b)?,
            (Self::Array(a), Self::Array(b)) => a.extend(b),
            (a, b) => *a = b,
        }

        Ok(())
    }
}

impl Merge for serde_json::Map<String, serde_json::Value> {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        for (key, value) in other {
            if let Some(current) = self.get_mut(&key) {
                current.merge(value)?;
            } else {
                self.insert(key, value);
            }
        }

        Ok(())
    }
}

impl Merge for ResourceManifest {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        if self.kind != other.kind {
            return Err(CoreError::from_message("invalid resource type").into());
        }

        self.id = other.id.or(self.id.clone());
        self.name = other.name;
        self.properties.merge(other.properties)?;
        Ok(())
    }
}
