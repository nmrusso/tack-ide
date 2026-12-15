/// The Node package manager a worktree uses, told by its lockfile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageManager {
    Npm,
    Pnpm,
    Yarn,
    Bun,
}

impl PackageManager {
    /// By the first lockfile of `LOCKFILES` that exists; npm without one.
    pub fn from_lockfiles(exists: impl Fn(&str) -> bool) -> Self {
        if exists("pnpm-lock.yaml") {
            Self::Pnpm
        } else if exists("yarn.lock") {
            Self::Yarn
        } else if exists("bun.lock") || exists("bun.lockb") {
            Self::Bun
        } else {
            Self::Npm
        }
    }

    /// The command that runs package script `script`.
    pub fn run_script(self, script: &str) -> String {
        let quoted = shell_word(script);
        match self {
            Self::Npm => format!("npm run {quoted}"),
            Self::Pnpm => format!("pnpm run {quoted}"),
            Self::Yarn => format!("yarn run {quoted}"),
            Self::Bun => format!("bun run {quoted}"),
        }
    }
}

/// `word` as one shell word: as it is when it is plain, else single-quoted.
pub fn shell_word(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:/@=+,".contains(c));
    if plain {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lockfile_tells_the_manager() {
        assert_eq!(
            PackageManager::from_lockfiles(|f| f == "pnpm-lock.yaml"),
            PackageManager::Pnpm
        );
        assert_eq!(
            PackageManager::from_lockfiles(|f| f == "yarn.lock"),
            PackageManager::Yarn
        );
        assert_eq!(
            PackageManager::from_lockfiles(|f| f == "bun.lockb"),
            PackageManager::Bun
        );
        assert_eq!(
            PackageManager::from_lockfiles(|_| false),
            PackageManager::Npm
        );
    }

    #[test]
    fn scripts_are_one_shell_word() {
        assert_eq!(
            PackageManager::Pnpm.run_script("dev:web"),
            "pnpm run dev:web"
        );
        assert_eq!(
            PackageManager::Npm.run_script("it's on"),
            r"npm run 'it'\''s on'"
        );
    }
}
