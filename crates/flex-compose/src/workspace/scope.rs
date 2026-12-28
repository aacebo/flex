use flex_core::CoreError;

use crate::{ComposeError, Env, Scope, Workspace};

impl Workspace {
    pub fn scope(&self) -> Result<std::sync::Arc<Scope>, Box<dyn std::error::Error>> {
        let directory = self.path.parent().map(|v| v.to_path_buf()).unwrap_or_default();
        let scope = Scope::from_map([
            ("name".into(), self.manifest.name.clone().into()),
            ("version".into(), self.manifest.version.clone().into()),
            (
                "resources".into(),
                serde_json::to_value(self.manifest.properties.resources.clone())?,
            ),
        ]);

        let mut vars = serde_json::Map::new();

        for (key, value) in std::env::vars() {
            vars.insert(key, value.into());
        }

        if let Some(env) = &self.manifest.properties.env {
            let local = match env {
                Env::One(env) => {
                    let path = directory.join(env.path());

                    match dotenvy::from_path_iter(&path) {
                        Ok(iter) => {
                            if env.required() {
                                iter.map(|res| res.map_err(CoreError::from_error)).collect::<Result<_, _>>()
                            } else {
                                Ok(iter
                                    .map(|res| res.map_err(CoreError::from_error))
                                    .collect::<Result<_, _>>()
                                    .unwrap_or_default())
                            }
                        }
                        Err(err) => {
                            if env.required() {
                                Err(CoreError::from_message(format!("[env @ `{}`]: {err}", path.display())))
                            } else {
                                Ok(Default::default())
                            }
                        }
                    }
                }
                Env::Many(envs) => {
                    let mut env = std::collections::BTreeMap::new();

                    for (path, required) in envs.iter().map(|v| (directory.join(v.path()), v.required())) {
                        let local = match dotenvy::from_path_iter(&path) {
                            Ok(iter) => {
                                let iter = iter.map(|res| res.map_err(CoreError::from_error));

                                if required {
                                    Ok(iter.collect::<Result<_, _>>()?)
                                } else {
                                    match iter.collect() {
                                        Err(_) => Ok(std::collections::BTreeMap::new()),
                                        Ok(v) => Ok(v),
                                    }
                                }
                            }
                            Err(err) => {
                                if required {
                                    Err(CoreError::from_error(ComposeError::NotFound(err.to_string())))
                                } else {
                                    Ok(std::collections::BTreeMap::new())
                                }
                            }
                        }?;

                        env.extend(local);
                    }

                    Ok(env)
                }
            }?;

            vars.extend(local.into_iter().map(|(key, value)| (key, value.into())));
        }

        scope.set("env", vars);
        Ok(scope.into())
    }
}
