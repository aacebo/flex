use minijinja::value::ObjectExt;

#[derive(Debug, Clone)]
pub struct Scope {
    /// the parent scope if one exists
    parent: Option<std::sync::Arc<Self>>,

    /// the locally scoped context state
    value: minijinja::Value,
}

impl Scope {
    pub fn new(value: impl Into<minijinja::Value>) -> Self {
        Self {
            parent: None,
            value: value.into(),
        }
    }

    pub fn get(&self, key: impl AsRef<str>) -> Result<minijinja::Value, minijinja::Error> {
        let key: minijinja::Value = key.as_ref().into();
        Ok(self.value.get_item(&key)?)
    }

    /// create a nested child scope
    pub fn child(
        self: &std::sync::Arc<Self>,
        key: impl Into<minijinja::Value>,
    ) -> Result<std::sync::Arc<Self>, minijinja::Error> {
        let key = key.into();
        let value = self.value.get_item(&key)?;

        Ok(std::sync::Arc::new(Self {
            parent: Some(self.clone()),
            value,
        }))
    }

    /// render a template string in the current scope
    pub fn render(self: &std::sync::Arc<Self>, src: &str) -> Result<String, minijinja::Error> {
        let mut env = minijinja::Environment::new();

        env.set_auto_escape_callback(|_| minijinja::AutoEscape::Json);
        env.set_syntax(
            minijinja::syntax::SyntaxConfig::builder()
                .variable_delimiters("${{", "}}")
                .build()?,
        );

        let object = minijinja::value::DynObject::new(self.clone());
        Ok(env.render_str(src, object)?)
    }
}

impl Default for Scope {
    fn default() -> Self {
        Self {
            parent: None,
            value: minijinja::context! {},
        }
    }
}

impl minijinja::value::Object for Scope {
    fn repr(self: &std::sync::Arc<Self>) -> minijinja::value::ObjectRepr {
        if let Some(object) = self.value.as_object() {
            return object.repr();
        }

        if let Some(parent) = &self.parent {
            return parent.repr();
        }

        minijinja::value::ObjectRepr::Plain
    }

    fn get_value(self: &std::sync::Arc<Self>, key: &minijinja::Value) -> Option<minijinja::Value> {
        self.value.get_item(key).ok()
    }

    fn enumerate(self: &std::sync::Arc<Self>) -> minijinja::value::Enumerator {
        if let Some(object) = self.value.as_object()
            && let Some(parent) = &self.parent
        {
            return {
                let mut seen = std::collections::HashSet::new();

                minijinja::value::Enumerator::Iter(Box::new(
                    object
                        .try_iter()
                        .into_iter()
                        .flatten()
                        .chain(parent.try_iter().into_iter().flatten())
                        .filter(move |key| seen.insert(key.clone())),
                ))
            };
        }

        if let Some(object) = self.value.as_object() {
            return object.enumerate();
        }

        if let Some(parent) = &self.parent {
            return parent.enumerate();
        }

        minijinja::value::Enumerator::NonEnumerable
    }

    fn is_true(self: &std::sync::Arc<Self>) -> bool {
        self.value.is_true()
    }

    fn call(
        self: &std::sync::Arc<Self>,
        state: &mut minijinja::State<'_, '_>,
        args: &[minijinja::Value],
    ) -> Result<minijinja::Value, minijinja::Error> {
        self.value.call(state, args)
    }

    fn call_method(
        self: &std::sync::Arc<Self>,
        state: &mut minijinja::State<'_, '_>,
        method: &str,
        args: &[minijinja::Value],
    ) -> Result<minijinja::Value, minijinja::Error> {
        self.value.call_method(state, method, args)
    }

    fn custom_cmp(self: &std::sync::Arc<Self>, other: &minijinja::value::DynObject) -> Option<std::cmp::Ordering> {
        if let Some(object) = self.value.as_object() {
            object.custom_cmp(other)
        } else {
            None
        }
    }
}
