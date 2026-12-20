use crate::{Connections, Scope};

#[derive(Debug, Clone)]
pub struct Context {
    project: String,
    version: Option<String>,
    scope: std::sync::Arc<Scope>,
    connections: std::sync::Arc<Connections>,
}

impl Context {
    pub fn new(project: impl std::fmt::Display) -> Self {
        Context {
            project: project.to_string(),
            version: None,
            scope: Default::default(),
            connections: Default::default(),
        }
    }

    pub fn project(&self) -> &str {
        &self.project
    }

    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub fn scope(&self) -> &std::sync::Arc<Scope> {
        &self.scope
    }

    pub fn connections(&self) -> &std::sync::Arc<Connections> {
        &self.connections
    }
}
