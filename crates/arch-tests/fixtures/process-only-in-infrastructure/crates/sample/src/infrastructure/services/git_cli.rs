// Allowed: infrastructure is where child processes are started.
use std::time::Duration;

use process::{BoundedCommand, BoundedCommandError, ProcessGroupChild};

pub(crate) struct GitCli;

impl GitCli {
    pub(crate) fn run(&self) -> Result<Vec<u8>, BoundedCommandError> {
        let mut git = BoundedCommand::new("git", Duration::from_secs(5));
        git.without_git_repository_overrides();
        git.run().map(|output| output.stdout)
    }

    pub(crate) fn server(&self, child: ProcessGroupChild) -> u32 {
        child.id()
    }
}
