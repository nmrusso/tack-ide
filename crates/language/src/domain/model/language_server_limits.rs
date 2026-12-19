use std::time::Duration;

use crate::domain::model::language_server::{LanguageServer, LanguageServerId};

/// How long a server without open documents lives (its grace period) and how many servers may
/// run at once (servers such as rust-analyzer or tsserver use a lot of memory; TECHNICAL.md §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageServerLimits {
    stop_grace: Duration,
    max_live: usize,
}

impl LanguageServerLimits {
    pub const DEFAULT_STOP_GRACE: Duration = Duration::from_secs(30);
    pub const DEFAULT_MAX_LIVE: usize = 6;

    /// `max_live` is at least 1.
    pub fn new(stop_grace: Duration, max_live: usize) -> Self {
        Self {
            stop_grace,
            max_live: max_live.max(1),
        }
    }

    /// How long a server lives after its last document closes (and how long a reloaded editor
    /// has to open its documents again).
    pub fn stop_grace(&self) -> Duration {
        self.stop_grace
    }

    pub fn max_live(&self) -> usize {
        self.max_live
    }

    /// The servers to stop so one more fits: the least recently used first.
    pub fn to_evict_for_one_more(&self, servers: &[LanguageServer]) -> Vec<LanguageServerId> {
        let excess = (servers.len() + 1).saturating_sub(self.max_live);
        let mut by_use: Vec<&LanguageServer> = servers.iter().collect();
        // Ties (same last use) go to the older server: ids sort by creation time.
        by_use.sort_by_key(|server| (server.last_used(), server.id()));
        by_use
            .into_iter()
            .take(excess)
            .map(LanguageServer::id)
            .collect()
    }
}

impl Default for LanguageServerLimits {
    fn default() -> Self {
        Self::new(Self::DEFAULT_STOP_GRACE, Self::DEFAULT_MAX_LIVE)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use shared::Timestamp;

    use super::*;
    use crate::domain::model::language_id::LanguageId;
    use crate::domain::model::language_server_spec::LanguageServerSpec;
    use crate::domain::model::server_root::ServerRoot;

    fn server(root: &str, last_used: i64) -> LanguageServer {
        LanguageServer::started(
            LanguageServerId::new(),
            ServerRoot::new(root).expect("root"),
            LanguageServerSpec::new(
                vec![LanguageId::new("rust").expect("id")],
                "rust-analyzer",
                Vec::new(),
                "",
            ),
            PathBuf::from("/bin/rust-analyzer"),
            Timestamp::from_millis(last_used),
        )
    }

    #[test]
    fn defaults_are_thirty_seconds_and_six_servers() {
        let limits = LanguageServerLimits::default();
        assert_eq!(limits.stop_grace(), Duration::from_secs(30));
        assert_eq!(limits.max_live(), 6);
    }

    #[test]
    fn at_least_one_server_may_run() {
        assert_eq!(LanguageServerLimits::new(Duration::ZERO, 0).max_live(), 1);
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn evicts_nothing_while_one_more_fits() {
        let limits = LanguageServerLimits::new(Duration::from_secs(10), 3);
        let servers = [server("/a", 1), server("/b", 2)];
        assert!(limits.to_evict_for_one_more(&servers).is_empty());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn evicts_the_least_recently_used_to_make_room() {
        let limits = LanguageServerLimits::new(Duration::from_secs(10), 2);
        let recent = server("/a", 300);
        let oldest = server("/b", 100);
        let middle = server("/c", 200);

        let evicted = limits.to_evict_for_one_more(&[recent, oldest.clone(), middle.clone()]);

        assert_eq!(evicted, vec![oldest.id(), middle.id()]);
    }
}
