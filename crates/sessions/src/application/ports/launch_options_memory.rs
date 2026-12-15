use projects::ProjectId;
use providers::{LaunchOptions, ProviderKind};

/// Port: the launch options each project last created a session of a provider with.
pub trait LaunchOptionsMemory: Send + Sync {
    /// The options a new session of `provider` in `project_id` starts from when none are
    /// given: the last ones used there, else the provider's defaults.
    fn last_used(&self, project_id: ProjectId, provider: ProviderKind) -> LaunchOptions;

    /// Remembers `options` as the last ones used in `project_id` (for their provider). A
    /// failure is logged, never an error: the session was created anyway.
    fn remember(&self, project_id: ProjectId, options: &LaunchOptions);
}
