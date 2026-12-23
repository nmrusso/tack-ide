//! Use cases of the Session module against in-memory fakes of its ports (`ProjectRoots`,
//! `SessionTerminals`, `ProviderSessionDiscovery`, `SessionOutput`, `AttentionNotifier`,
//! `ProjectWorktrees`).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod attach_session_output;
mod bind_provider_session;
mod change_session_status;
mod close_session;
mod create_session;
mod create_session_in_worktree;
mod errors;
mod fakes;
mod find_session_project;
mod find_session_provider;
mod interrupt_sessions;
mod is_session_gone;
mod list_open_sessions;
mod list_session_folders;
mod list_session_processes;
mod next_waiting_session;
mod notify_session_attention;
mod poll_session_locations;
mod release_session_outputs;
mod rename_session;
mod reorder_sessions;
mod report_session_activity;
mod restart_session;
mod restore_sessions;
mod resync_session_activity;
mod send_to_session;
mod session_location;
mod session_sets;
mod suggest_session_name;
mod suspend_project_sessions;
mod track_session_output;
mod type_into_session;
mod work_attribution;
