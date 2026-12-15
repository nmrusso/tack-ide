use crate::domain::model::language_server_spec::LanguageServerSpec;
use crate::domain::model::server_root::ServerRoot;

/// What makes a language server unique: one per (root, server).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ServerKey {
    root: ServerRoot,
    server: String,
}

impl ServerKey {
    pub fn new(root: ServerRoot, spec: &LanguageServerSpec) -> Self {
        Self {
            root,
            server: spec.name().to_owned(),
        }
    }

    pub fn root(&self) -> &ServerRoot {
        &self.root
    }

    pub fn server(&self) -> &str {
        &self.server
    }
}
