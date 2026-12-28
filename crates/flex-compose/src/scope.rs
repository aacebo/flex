use flex_core::Context;

#[async_trait::async_trait]
pub trait ScopeContext {
    async fn scope(&self) -> Option<std::sync::Arc<Scope>>;
    async fn try_scope(&self) -> Result<std::sync::Arc<Scope>, Box<dyn std::error::Error>>;
    fn with_scope(&self, scope: std::sync::Arc<Scope>) -> Context;
}

#[async_trait::async_trait]
impl ScopeContext for Context {
    async fn scope(&self) -> Option<std::sync::Arc<Scope>> {
        self.get().await
    }

    async fn try_scope(&self) -> Result<std::sync::Arc<Scope>, Box<dyn std::error::Error>> {
        self.try_get().await
    }

    fn with_scope(&self, scope: std::sync::Arc<Scope>) -> Context {
        self.clone().with_ptr(scope)
    }
}

#[derive(Debug, Default, Clone)]
pub struct Scope {
    /// the parent scope if one exists
    parent: Option<std::sync::Arc<Self>>,

    /// the locally scoped context state
    entries: std::sync::Arc<std::sync::RwLock<std::collections::BTreeMap<String, serde_json::Value>>>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            parent: None,
            entries: Default::default(),
        }
    }

    pub fn from_map(iter: impl IntoIterator<Item = (String, serde_json::Value)>) -> Self {
        Self {
            parent: None,
            entries: std::sync::Arc::new(std::sync::RwLock::new(iter.into_iter().collect())),
        }
    }

    pub fn from_list(iter: impl IntoIterator<Item = (usize, serde_json::Value)>) -> Self {
        Self {
            parent: None,
            entries: std::sync::Arc::new(std::sync::RwLock::new(
                iter.into_iter().map(|(i, value)| (i.to_string(), value)).collect(),
            )),
        }
    }

    pub fn with_parent(mut self, parent: impl Into<std::sync::Arc<Self>>) -> Self {
        self.parent = Some(parent.into());
        self
    }

    pub fn contains(&self, key: impl AsRef<str>) -> bool {
        let entries = self.entries.read().unwrap();
        entries.contains_key(key.as_ref())
    }

    pub fn get(&self, key: impl AsRef<str>) -> Option<serde_json::Value> {
        let entries = self.entries.read().unwrap();

        match entries.get(key.as_ref()) {
            None => {
                if let Some(parent) = &self.parent {
                    parent.get(key)
                } else {
                    None
                }
            }
            Some(value) => serde_json::from_value(value.clone()).ok(),
        }
    }

    pub fn set(&self, key: impl Into<String>, value: impl Into<serde_json::Value>) {
        let mut entries = self.entries.write().unwrap();
        entries.insert(key.into(), value.into());
    }

    /// render a template string in the current scope
    pub fn render(&self, src: &str) -> Result<String, minijinja::Error> {
        let mut env = minijinja::Environment::new();

        env.set_auto_escape_callback(|_| minijinja::AutoEscape::None);
        env.set_syntax(
            minijinja::syntax::SyntaxConfig::builder()
                .variable_delimiters("${{", "}}")
                .build()?,
        );

        let object = minijinja::value::DynObject::new(self.clone().into());
        env.render_str(src, object)
    }

    /// create a nested child scope
    pub fn child(self: &std::sync::Arc<Self>, key: impl AsRef<str>) -> Result<std::sync::Arc<Self>, minijinja::Error> {
        let entries = self.entries.read().unwrap();
        let value = entries.get(key.as_ref()).ok_or(minijinja::Error::new(
            minijinja::ErrorKind::InvalidOperation,
            format!("Scope key `{}` not found", key.as_ref()),
        ))?;

        match value.clone() {
            serde_json::Value::Object(map) => Ok(std::sync::Arc::new(Self {
                parent: Some(self.clone()),
                entries: std::sync::Arc::new(std::sync::RwLock::new(
                    map.clone()
                        .into_iter()
                        .chain([("this".into(), serde_json::Value::Object(map))])
                        .collect(),
                )),
            })),
            serde_json::Value::Array(array) => Ok(std::sync::Arc::new(Self {
                parent: Some(self.clone()),
                entries: std::sync::Arc::new(std::sync::RwLock::new(
                    array
                        .clone()
                        .into_iter()
                        .enumerate()
                        .map(|(i, value)| (i.to_string(), value))
                        .chain([("this".into(), serde_json::Value::Array(array))])
                        .collect(),
                )),
            })),
            scalar => Ok(std::sync::Arc::new(Self {
                parent: Some(self.clone()),
                entries: std::sync::Arc::new(std::sync::RwLock::new([("this".into(), scalar)].into_iter().collect())),
            })),
        }
    }
}

impl From<Scope> for serde_json::Value {
    fn from(value: Scope) -> Self {
        let entries = value.entries.read().unwrap();
        Self::Object(entries.iter().map(|(key, value)| (key.clone(), value.clone())).collect())
    }
}

impl FromIterator<(String, serde_json::Value)> for Scope {
    fn from_iter<T: IntoIterator<Item = (String, serde_json::Value)>>(iter: T) -> Self {
        Self {
            parent: None,
            entries: std::sync::Arc::new(std::sync::RwLock::new(iter.into_iter().collect())),
        }
    }
}

impl Extend<(String, serde_json::Value)> for Scope {
    fn extend<T: IntoIterator<Item = (String, serde_json::Value)>>(&mut self, iter: T) {
        let mut entries = self.entries.write().unwrap();
        entries.extend(iter);
    }
}

impl minijinja::value::Object for Scope {
    fn repr(self: &std::sync::Arc<Self>) -> minijinja::value::ObjectRepr {
        minijinja::value::ObjectRepr::Map
    }

    fn get_value(self: &std::sync::Arc<Self>, key: &minijinja::Value) -> Option<minijinja::Value> {
        let value = self.get(key.as_str()?)?;
        serde_json::from_value(value).ok()
    }

    fn enumerate(self: &std::sync::Arc<Self>) -> minijinja::value::Enumerator {
        minijinja::value::Enumerator::NonEnumerable
    }
}
