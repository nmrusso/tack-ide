use shared::{Id, Timestamp};

use crate::domain::model::project_root::ProjectRoot;
use crate::domain::types::worktree_settings::WorktreeSettings;

pub type ProjectId = Id<Project>;

/// A folder the user opened. Sessions belong to a project and start at its root.
///
/// Closing keeps the project (and its id): opening the same root again reopens it. Closed
/// projects are the recent ones. Its worktree settings say whether new sessions get their own
/// worktree (`Off` by default) and how it is named. It is untrusted until the user trusts it:
/// nothing that runs its folder's code by itself starts there meanwhile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    root: ProjectRoot,
    name: String,
    created_at: Timestamp,
    last_opened_at: Timestamp,
    open: bool,
    worktree_settings: WorktreeSettings,
    trusted: bool,
}

impl Project {
    /// A new, open project named after its folder, untrusted.
    pub(crate) fn opened(root: ProjectRoot, at: Timestamp) -> Self {
        Self {
            id: ProjectId::new(),
            name: root.folder_name(),
            root,
            created_at: at,
            last_opened_at: at,
            open: true,
            worktree_settings: WorktreeSettings::default(),
            trusted: false,
        }
    }

    /// A project as it was saved (by this run or a previous one), unchanged: a project that was
    /// open when the app quit is still open.
    #[expect(
        clippy::too_many_arguments,
        reason = "every saved field, read from one row"
    )]
    pub(crate) fn rehydrate(
        id: ProjectId,
        root: ProjectRoot,
        name: String,
        created_at: Timestamp,
        last_opened_at: Timestamp,
        open: bool,
        worktree_settings: WorktreeSettings,
        trusted: bool,
    ) -> Self {
        Self {
            id,
            root,
            name,
            created_at,
            last_opened_at,
            open,
            worktree_settings,
            trusted,
        }
    }

    pub fn id(&self) -> ProjectId {
        self.id
    }

    pub fn root(&self) -> &ProjectRoot {
        &self.root
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// When it was first opened.
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// When it was last opened.
    pub fn last_opened_at(&self) -> Timestamp {
        self.last_opened_at
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn worktree_settings(&self) -> &WorktreeSettings {
        &self.worktree_settings
    }

    /// The folder its worktrees are created in: `<root>/.claude/worktrees`.
    pub fn worktrees_folder(&self) -> std::path::PathBuf {
        self.root.as_path().join(".claude").join("worktrees")
    }

    /// The folders inside the root a new worktree is created through, outermost first: the
    /// repository decides what is there, so a link in one would put the worktree elsewhere.
    pub(crate) fn worktree_parent_folders(&self) -> [std::path::PathBuf; 2] {
        [self.root.as_path().join(".claude"), self.worktrees_folder()]
    }

    /// Changes its worktree settings; returns `false` (and changes nothing) when they are the
    /// same.
    pub(crate) fn change_worktree_settings(&mut self, settings: WorktreeSettings) -> bool {
        if self.worktree_settings == settings {
            return false;
        }
        self.worktree_settings = settings;
        true
    }

    /// Whether the user trusts its folder (and its worktrees).
    pub fn is_trusted(&self) -> bool {
        self.trusted
    }

    /// Trusts it, or takes the trust back; returns `false` (and changes nothing) when it was
    /// already so.
    pub(crate) fn change_trust(&mut self, trusted: bool) -> bool {
        if self.trusted == trusted {
            return false;
        }
        self.trusted = trusted;
        true
    }

    pub fn is_rooted_at(&self, root: &ProjectRoot) -> bool {
        &self.root == root
    }

    /// Opens a closed project again; returns `false` (and changes nothing) if it was open.
    pub(crate) fn reopen(&mut self, at: Timestamp) -> bool {
        if self.open {
            return false;
        }
        self.open = true;
        self.last_opened_at = at;
        true
    }

    /// Closes it; returns `false` (and changes nothing) if it was already closed.
    pub(crate) fn close(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.open = false;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::worktree_name_template::WorktreeNameTemplate;
    use crate::domain::types::worktree_mode::WorktreeMode;

    fn project() -> Project {
        Project::opened(
            ProjectRoot::new("/work/my-app").expect("absolute"),
            Timestamp::from_millis(10),
        )
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_new_project_is_open_and_named_after_its_folder() {
        let project = project();
        assert!(project.is_open());
        assert_eq!(project.name(), "my-app");
        assert_eq!(project.created_at(), Timestamp::from_millis(10));
        assert_eq!(project.last_opened_at(), Timestamp::from_millis(10));
        assert!(project.is_rooted_at(&ProjectRoot::new("/work/my-app").expect("absolute")));
        assert!(!project.is_rooted_at(&ProjectRoot::new("/work/other").expect("absolute")));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn closing_twice_changes_nothing_the_second_time() {
        let mut project = project();
        assert!(project.close());
        assert!(!project.is_open());
        assert!(!project.close());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn reopening_keeps_the_id_and_updates_the_open_time() {
        let mut project = project();
        let id = project.id();
        assert!(!project.reopen(Timestamp::from_millis(20)), "already open");
        project.close();

        assert!(project.reopen(Timestamp::from_millis(30)));

        assert!(project.is_open());
        assert_eq!(project.id(), id);
        assert_eq!(project.last_opened_at(), Timestamp::from_millis(30));
        assert_eq!(
            project.created_at(),
            Timestamp::from_millis(10),
            "first opened"
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn rehydrating_keeps_every_saved_field() {
        let id = ProjectId::new();
        let root = ProjectRoot::new("/work/my-app").expect("absolute");

        let project = Project::rehydrate(
            id,
            root.clone(),
            "my-app".to_owned(),
            Timestamp::from_millis(5),
            Timestamp::from_millis(50),
            false,
            WorktreeSettings {
                mode: WorktreeMode::Ask,
                name_template: WorktreeNameTemplate::new("wt-{session}").expect("valid"),
            },
            true,
        );

        assert_eq!(project.id(), id);
        assert!(project.is_rooted_at(&root));
        assert_eq!(project.name(), "my-app");
        assert_eq!(project.created_at(), Timestamp::from_millis(5));
        assert_eq!(project.last_opened_at(), Timestamp::from_millis(50));
        assert!(!project.is_open());
        assert_eq!(project.worktree_settings().mode, WorktreeMode::Ask);
        assert_eq!(
            project.worktree_settings().name_template.as_str(),
            "wt-{session}"
        );
        assert!(project.is_trusted());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_new_project_is_untrusted_until_the_user_trusts_it_and_reopening_keeps_the_decision() {
        let mut project = project();
        assert!(!project.is_trusted());

        assert!(project.change_trust(true));
        assert!(!project.change_trust(true), "already trusted");
        project.close();
        project.reopen(Timestamp::from_millis(20));
        assert!(project.is_trusted());

        assert!(project.change_trust(false));
        assert!(!project.is_trusted());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_new_project_creates_no_worktrees_and_names_them_after_the_session() {
        let project = project();
        assert_eq!(project.worktree_settings(), &WorktreeSettings::default());
        assert_eq!(project.worktree_settings().mode, WorktreeMode::Off);
        assert_eq!(
            project.worktree_settings().name_template.as_str(),
            "{session}"
        );
        assert_eq!(
            project.worktrees_folder(),
            std::path::PathBuf::from("/work/my-app/.claude/worktrees")
        );
        assert_eq!(
            project.worktree_parent_folders(),
            ["/work/my-app/.claude", "/work/my-app/.claude/worktrees"]
                .map(std::path::PathBuf::from)
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn changing_the_worktree_settings_to_the_same_ones_changes_nothing() {
        let mut project = project();
        let settings = WorktreeSettings {
            mode: WorktreeMode::Create,
            name_template: WorktreeNameTemplate::default(),
        };
        assert!(project.change_worktree_settings(settings.clone()));
        assert_eq!(project.worktree_settings(), &settings);
        assert!(!project.change_worktree_settings(settings));
    }
}
