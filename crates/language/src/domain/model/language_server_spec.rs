use crate::domain::model::language_id::LanguageId;

/// How to run one language server: the languages it serves, its command line and the command
/// that installs it (offered to the user when it is missing; never run by the app).
///
/// Its name is the program: in a given root, one server runs per program, whatever language of
/// it was opened first (`.ts` and `.tsx` share one `typescript-language-server`).
///
/// A server is taken to run the workspace's code (build scripts, tools or interpreters found in
/// the folder) unless it is known not to (`never_running_workspace_code`): it only starts in a
/// folder the user trusts (TECHNICAL.md §3.5 Folder trust).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageServerSpec {
    languages: Vec<LanguageId>,
    program: String,
    args: Vec<String>,
    install_command: String,
    runs_workspace_code: bool,
}

impl LanguageServerSpec {
    pub fn new(
        languages: Vec<LanguageId>,
        program: impl Into<String>,
        args: Vec<String>,
        install_command: impl Into<String>,
    ) -> Self {
        Self {
            languages,
            program: program.into(),
            args,
            install_command: install_command.into(),
            runs_workspace_code: true,
        }
    }

    /// This server, known to only read the workspace: it starts in any folder.
    #[must_use]
    pub fn never_running_workspace_code(mut self) -> Self {
        self.runs_workspace_code = false;
        self
    }

    /// Whether its default behavior loads or runs code from the workspace (or may: unknown
    /// servers count as if they did).
    pub fn runs_workspace_code(&self) -> bool {
        self.runs_workspace_code
    }

    pub fn serves(&self, language: &LanguageId) -> bool {
        self.languages.contains(language)
    }

    /// The server's name (its program).
    pub fn name(&self) -> &str {
        &self.program
    }

    pub fn languages(&self) -> &[LanguageId] {
        &self.languages
    }

    /// A program name looked up on `PATH`, or an absolute path.
    pub fn program(&self) -> &str {
        &self.program
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    pub fn install_command(&self) -> &str {
        &self.install_command
    }
}
