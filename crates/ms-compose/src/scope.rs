use minijinja::value::ObjectExt;

use crate::ScopeError;

#[derive(Debug)]
pub struct Scope {
    /// the project name
    name: String,

    /// the project version
    version: Option<String>,

    /// the parent scope if one exists
    parent: Option<std::sync::Arc<Self>>,

    /// ex. `resources/0/identity`
    path: Vec<String>,

    /// the locally scoped context state
    value: minijinja::Value,
}

impl Scope {
    pub(crate) fn new(name: String, version: Option<String>, value: minijinja::Value) -> Self {
        Self {
            name,
            version,
            parent: None,
            path: Default::default(),
            value,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub fn value(&self) -> &minijinja::Value {
        &self.value
    }

    /// create a nested child scope
    pub fn child(self: &std::sync::Arc<Self>, key: impl Into<minijinja::Value>) -> Result<std::sync::Arc<Self>, ScopeError> {
        let key = key.into();
        let value = self.value.get_item(&key)?;
        let mut path = self.path.clone();

        path.push(key.to_string());

        Ok(std::sync::Arc::new(Self {
            name: self.name.clone(),
            version: self.version.clone(),
            parent: Some(self.clone()),
            path,
            value,
        }))
    }

    /// compile and evaluate an expression in the current scope
    pub fn evaluate(self: &std::sync::Arc<Self>, expr: &str) -> Result<minijinja::Value, Box<dyn std::error::Error>> {
        let env = minijinja::Environment::new();
        let expr = env.compile_expression(expr)?;
        let object = minijinja::value::DynObject::new(self.clone());
        Ok(expr.eval(object)?)
    }

    /// render a template string in the current scope
    pub fn render(self: &std::sync::Arc<Self>, src: &str) -> Result<String, Box<dyn std::error::Error>> {
        let env = minijinja::Environment::new();
        let object = minijinja::value::DynObject::new(self.clone());
        Ok(env.render_str(src, object)?)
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
