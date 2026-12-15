/// Port: the shell the user chose for plain terminals (Settings → General), read at every
/// spawn; `None`: the user's `$SHELL`.
pub trait ShellPreference: Send + Sync {
    fn shell(&self) -> Option<String>;
}
