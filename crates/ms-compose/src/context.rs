use crate::{Project, Resource, Var};

#[derive(Debug)]
pub struct Context<'a> {
    vars: &'a indexmap::IndexMap<String, Var>,
    resources: &'a indexmap::IndexMap<String, Resource>,
}

impl<'a> Context<'a> {
    pub fn from_project(project: &'a Project) -> Self {
        let mut env = minijinja::Environment::new();

        for resource in &project.manifest.resources {}

        Self {
            vars: &project.manifest.vars,
            resources: &project.manifest.resources,
        }
    }

    pub fn vars(&self) -> &indexmap::IndexMap<String, Var> {
        self.vars
    }

    pub fn resources(&self) -> &indexmap::IndexMap<String, Resource> {
        self.resources
    }

    // pub fn eval(&self, expr: &str) -> Result<minijinja::Value, Box<dyn std::error::Error>> {
    //     let mut env = minijinja::Environment::new()
    // }
}
