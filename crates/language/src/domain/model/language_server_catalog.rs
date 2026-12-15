use std::collections::BTreeMap;

use crate::domain::model::language_id::LanguageId;
use crate::domain::model::language_server_spec::LanguageServerSpec;

/// The language → server map. Starts from the defaults of TECHNICAL.md §3.5; servers added with
/// `with_server` take over the languages they list (the last one added wins).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageServerCatalog {
    specs: Vec<LanguageServerSpec>,
}

impl LanguageServerCatalog {
    /// No server for any language.
    pub fn empty() -> Self {
        Self { specs: Vec::new() }
    }

    /// The open-source servers of TECHNICAL.md §3.5. Each says why it may, or may not, start in a
    /// folder the user does not trust: only a server known to read the workspace without running
    /// any of it is marked `never_running_workspace_code`.
    pub fn defaults() -> Self {
        let npm = |package: &str| format!("npm install -g {package}");
        let langserver_extracted = npm("vscode-langservers-extracted");
        [
            // Runs workspace code: it starts the `tsserver` of the workspace's own
            // `node_modules/typescript` (or yarn/pnpm SDK) when there is one.
            server(
                &[
                    "typescript",
                    "typescriptreact",
                    "javascript",
                    "javascriptreact",
                ],
                "typescript-language-server",
                &["--stdio"],
                npm("typescript-language-server typescript"),
            ),
            // Runs workspace code: cargo builds and runs `build.rs` and procedural macros as soon
            // as it starts, and obeys `.cargo/config.toml` and `rust-toolchain.toml`.
            server(
                &["rust"],
                "rust-analyzer",
                &[],
                "rustup component add rust-analyzer".to_owned(),
            ),
            // Reads only: its own PHP parser in JavaScript; it runs neither PHP nor Composer.
            server(&["php"], "intelephense", &["--stdio"], npm("intelephense"))
                .never_running_workspace_code(),
            // Runs workspace code: it runs the Python interpreter from the workspace to find the
            // import paths, and that interpreter may be a virtual environment of the workspace.
            server(
                &["python"],
                "pyright-langserver",
                &["--stdio"],
                npm("pyright"),
            ),
            // Reads only: its configuration (the database connections) is the user's
            // `~/.config/sqls`, never a file of the workspace; it starts no program.
            server(
                &["sql"],
                "sqls",
                &[],
                "go install github.com/sqls-server/sqls@latest".to_owned(),
            )
            .never_running_workspace_code(),
            // Reads only: validates against JSON schemas, which are data.
            server(
                &["json", "jsonc"],
                "vscode-json-language-server",
                &["--stdio"],
                langserver_extracted.clone(),
            )
            .never_running_workspace_code(),
            // Reads only: its own CSS parser; custom data is JSON.
            server(
                &["css", "scss", "less"],
                "vscode-css-language-server",
                &["--stdio"],
                langserver_extracted.clone(),
            )
            .never_running_workspace_code(),
            // Reads only: embedded scripts are analyzed by the TypeScript it ships with, never
            // the workspace's, and no project configuration is loaded.
            server(
                &["html"],
                "vscode-html-language-server",
                &["--stdio"],
                langserver_extracted,
            )
            .never_running_workspace_code(),
            // Reads only: schemas are data, and it formats with the prettier it ships with,
            // without looking for the workspace's plugins.
            server(
                &["yaml"],
                "yaml-language-server",
                &["--stdio"],
                npm("yaml-language-server"),
            )
            .never_running_workspace_code(),
            // Reads only: its own parser. It runs `shellcheck`, `shfmt`, `help` and `man` from the
            // user's PATH, on the text; the scripts themselves never run.
            server(
                &["shellscript"],
                "bash-language-server",
                &["start"],
                npm("bash-language-server"),
            )
            .never_running_workspace_code(),
        ]
        .into_iter()
        .fold(Self::empty(), Self::with_server)
    }

    /// This catalog with `spec` serving its languages (replacing whoever served them before).
    #[must_use]
    pub fn with_server(mut self, spec: LanguageServerSpec) -> Self {
        self.specs.push(spec);
        self
    }

    /// Every language served, with its server (the last one added for it), by language id.
    pub fn by_language(&self) -> BTreeMap<LanguageId, &LanguageServerSpec> {
        self.specs
            .iter()
            .flat_map(|spec| {
                spec.languages()
                    .iter()
                    .map(move |language| (language.clone(), spec))
            })
            .collect()
    }

    /// The server for `language`, if any.
    pub fn spec_for(&self, language: &LanguageId) -> Option<&LanguageServerSpec> {
        self.specs.iter().rev().find(|spec| spec.serves(language))
    }
}

/// A built-in server, taken to run workspace code until said otherwise.
fn server(languages: &[&str], program: &str, args: &[&str], install: String) -> LanguageServerSpec {
    LanguageServerSpec::new(
        languages
            .iter()
            .filter_map(|language| LanguageId::new(language).ok())
            .collect(),
        program,
        args.iter().map(|arg| (*arg).to_owned()).collect(),
        install,
    )
}

impl Default for LanguageServerCatalog {
    fn default() -> Self {
        Self::defaults()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn language(id: &str) -> LanguageId {
        LanguageId::new(id).expect("valid id")
    }

    #[test]
    fn defaults_cover_the_documented_languages() {
        let catalog = LanguageServerCatalog::defaults();
        let program = |id: &str| {
            catalog
                .spec_for(&language(id))
                .map(LanguageServerSpec::program)
        };

        assert_eq!(program("typescript"), Some("typescript-language-server"));
        assert_eq!(
            program("javascriptreact"),
            Some("typescript-language-server")
        );
        assert_eq!(program("rust"), Some("rust-analyzer"));
        assert_eq!(program("php"), Some("intelephense"));
        assert_eq!(program("python"), Some("pyright-langserver"));
        assert_eq!(program("sql"), Some("sqls"));
        assert_eq!(program("json"), Some("vscode-json-language-server"));
        assert_eq!(program("css"), Some("vscode-css-language-server"));
        assert_eq!(program("html"), Some("vscode-html-language-server"));
        assert_eq!(program("yaml"), Some("yaml-language-server"));
        assert_eq!(program("shellscript"), Some("bash-language-server"));
        assert_eq!(program("cobol"), None);
    }

    #[test]
    fn only_the_servers_known_to_just_read_start_without_trust() {
        let catalog = LanguageServerCatalog::defaults();
        let running: Vec<String> = catalog
            .by_language()
            .into_iter()
            .filter(|(_, spec)| spec.runs_workspace_code())
            .map(|(language, _)| language.as_str().to_owned())
            .collect();

        assert_eq!(
            running,
            [
                "javascript",
                "javascriptreact",
                "python",
                "rust",
                "typescript",
                "typescriptreact"
            ]
        );
    }

    #[test]
    fn a_server_nothing_is_known_about_counts_as_running_workspace_code() {
        let custom = LanguageServerSpec::new(vec![language("yaml")], "my-yaml-lsp", Vec::new(), "");

        assert!(custom.runs_workspace_code());
        assert!(!custom.never_running_workspace_code().runs_workspace_code());
    }

    #[test]
    fn every_default_says_how_to_install_it() {
        let catalog = LanguageServerCatalog::defaults();
        let spec = catalog.spec_for(&language("rust")).expect("rust");
        assert_eq!(spec.install_command(), "rustup component add rust-analyzer");
        let typescript = catalog.spec_for(&language("typescript")).expect("ts");
        assert_eq!(typescript.args(), ["--stdio"]);
        assert_eq!(
            typescript.install_command(),
            "npm install -g typescript-language-server typescript"
        );
    }

    #[test]
    fn by_language_lists_each_language_once_with_its_last_server() {
        let catalog = LanguageServerCatalog::defaults().with_server(LanguageServerSpec::new(
            vec![language("python")],
            "basedpyright-langserver",
            Vec::new(),
            "",
        ));

        let servers = catalog.by_language();

        assert_eq!(
            servers.get(&language("python")).map(|spec| spec.program()),
            Some("basedpyright-langserver")
        );
        assert_eq!(
            servers.get(&language("tsx")).map(|spec| spec.program()),
            None
        );
        assert_eq!(
            servers
                .get(&language("javascriptreact"))
                .map(|spec| spec.program()),
            Some("typescript-language-server")
        );
        assert_eq!(servers.len(), 16);
    }

    #[test]
    fn an_added_server_takes_over_its_languages_only() {
        let catalog = LanguageServerCatalog::defaults().with_server(LanguageServerSpec::new(
            vec![language("python")],
            "basedpyright-langserver",
            vec!["--stdio".to_owned()],
            "pip install basedpyright",
        ));

        let python = catalog.spec_for(&language("python")).expect("python");
        assert_eq!(python.program(), "basedpyright-langserver");
        assert_eq!(python.name(), "basedpyright-langserver");
        assert_eq!(
            catalog
                .spec_for(&language("rust"))
                .map(LanguageServerSpec::program),
            Some("rust-analyzer")
        );
    }
}
