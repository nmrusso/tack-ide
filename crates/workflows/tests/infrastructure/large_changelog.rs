//! A monorepo-sized SDD tree (about 1500 ticket folders) seen from a linked worktree: the
//! convention is detected, the ticket comes from the worktree's branch and the panel's reads stay
//! fast (detection looks at a few paths, never at every ticket folder); the plans index of the
//! repository and its worktrees too (each ignore file is read once per working tree, not once per
//! ticket folder).
//!
//! "Fast" is relative, never a fixed budget: each read is timed against the same read on a
//! baseline measured in the same test (a tree with a few ticket folders, or the same tree with a
//! trivial ignore file), interleaved and keeping the fastest of a few runs, so a loaded machine
//! slows both alike. The regressions these guard against cost seconds against tens of
//! milliseconds.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use workflows::wiring::WorkflowHandlers;
use workflows::{
    ListArtifactsQuery, ListPlansAcrossWorktreesQuery, ListWorkflowFeaturesQuery,
    ReadTaskListsQuery, ResolveSessionWorkflowQuery, TaskListFile, UnwatchAllArtifactsCommand,
    WatchArtifactsCommand, WorkflowPresetView, WorkflowSourceView,
};

use crate::support::{add_worktree, module, repo, root_of, write};

const TICKET_FOLDERS: usize = 1500;
const TICKET: &str = "ABC-1234";

/// The baseline tree's ticket folders: few enough that listing them all costs nothing.
const FEW_TICKET_FOLDERS: usize = 10;
/// The baseline worktree's ticket.
const SMALL_TICKET: &str = "ABC-99999";

/// How many times slower than the small tree's the large tree's panel reads may be: healthy, about
/// twice (listing one big folder, watching more); listing every ticket folder took seconds, a
/// hundred times more.
const SLOWER_THAN_A_SMALL_TREE_AT_MOST: u32 = 10;

/// How many times slower than with a one-rule ignore file the plans index may be with the
/// monorepo's: healthy, about 1.3 (rules compiled once per working tree, matched per path);
/// compiling them once per ticket folder cost milliseconds per folder, more than ten times more.
const SLOWER_THAN_A_TRIVIAL_IGNORE_AT_MOST: u32 = 4;

/// Scheduling noise on top of the allowed ratio: a baseline of a few milliseconds cannot absorb
/// one preemption on a loaded machine. Far below the regressions' seconds.
const JITTER: Duration = Duration::from_millis(100);

/// Timed runs of each side; the fastest one counts (it is the one least disturbed by load).
const RUNS: usize = 3;

/// `.CHANGELOG` with `folders` ticket folders (each with its plan and documents), an
/// `architecture/` folder and an `index.md`, like a long-lived monorepo.
fn fill_changelog(root: &Path, folders: usize) {
    for n in 1..=folders {
        let folder = format!(".CHANGELOG/ABC-{n}");
        write(
            root,
            &format!("{folder}/PLAN.md"),
            "- [x] T1 Done\n- [ ] T2 Next\n",
        );
        write(root, &format!("{folder}/feature.md"), "# Feature\n");
        write(root, &format!("{folder}/tests.md"), "# Tests\n");
    }
    for n in 1..=40 {
        write(
            root,
            &format!(".CHANGELOG/architecture/diagram-{n}.html"),
            "<html></html>\n",
        );
    }
    write(root, ".CHANGELOG/index.md", "# Index\n");
}

/// The fastest of `RUNS` timings of `subject` and of `baseline`, run alternately.
fn fastest_against_baseline<T, U>(
    mut subject: impl FnMut() -> T,
    mut baseline: impl FnMut() -> U,
) -> (Duration, Duration) {
    let (mut fastest, mut fastest_baseline) = (Duration::MAX, Duration::MAX);
    for _ in 0..RUNS {
        fastest = fastest.min(timed(&mut subject));
        fastest_baseline = fastest_baseline.min(timed(&mut baseline));
    }
    (fastest, fastest_baseline)
}

/// How long `run` took (what it returns is dropped after the clock stops).
fn timed<T>(run: impl FnOnce() -> T) -> Duration {
    let started = Instant::now();
    let _result = run();
    started.elapsed()
}

fn assert_not_much_slower(what: &str, (took, baseline): (Duration, Duration), at_most: u32) {
    assert!(
        took <= baseline * at_most + JITTER,
        "{what} took {took:?}, more than {at_most} times its baseline {baseline:?} (+ {JITTER:?})"
    );
}

/// What resolving the workflow at `root` found: its source, preset, branch, ticket and whether
/// other ticket candidates were left.
struct Resolved {
    source: Option<WorkflowSourceView>,
    preset: Option<WorkflowPresetView>,
    branch: Option<String>,
    ticket: Option<String>,
    has_candidates: bool,
}

fn resolve(handlers: &WorkflowHandlers, root: &str) -> Resolved {
    let workflow = handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: root.to_owned(),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    Resolved {
        source: workflow.source,
        preset: workflow.preset,
        branch: workflow.branch,
        ticket: workflow.ticket.map(|ticket| ticket.id),
        has_candidates: !workflow.ticket_candidates.is_empty(),
    }
}

/// What the panel reads when it opens on the worktree at `root` (branch `ticket`): the workflow,
/// the artifacts, the features, the plan; then it starts watching.
struct PanelReads {
    workflow: Resolved,
    documents: Vec<(String, bool)>,
    has_features_dir: bool,
    /// The plan's (done, total) tasks.
    plan_progress: (u32, u32),
}

fn open_panel(root: &str, ticket: &str) -> PanelReads {
    let module = module();
    let handlers = &module.handlers;
    let workflow = resolve(handlers, root);
    let artifacts = handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: root.to_owned(),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    let features = handlers
        .list_workflow_features
        .handle(ListWorkflowFeaturesQuery {
            root: root.to_owned(),
            branch: None,
            feature: None,
        })
        .expect("features");
    let plans = handlers
        .read_task_lists
        .handle(ReadTaskListsQuery {
            root: root.to_owned(),
            branch: None,
            session_name: None,
            files: vec![TaskListFile {
                artifact_id: "plan".to_owned(),
                path: format!(".CHANGELOG/{ticket}/PLAN.md"),
            }],
            feature: None,
            ticket: None,
        })
        .expect("plan read")
        .lists;
    handlers
        .watch_artifacts
        .handle(WatchArtifactsCommand {
            root: root.to_owned(),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("watched");
    handlers
        .unwatch_all_artifacts
        .handle(UnwatchAllArtifactsCommand);
    PanelReads {
        workflow,
        documents: artifacts
            .iter()
            .flat_map(|artifact| {
                artifact
                    .files
                    .iter()
                    .map(|file| (file.path.clone(), file.exists))
            })
            .collect(),
        has_features_dir: features.dir.is_some(),
        plan_progress: (plans[0].progress.done, plans[0].progress.total),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_worktree_of_a_large_sdd_repository_shows_its_ticket_quickly() {
    let repo = repo(&[(".gitignore", "node_modules/\ntarget/\n*.log\n.env\n")]);
    let worktree = add_worktree(&repo, TICKET);
    fill_changelog(&worktree, TICKET_FOLDERS);
    write(
        &worktree,
        &format!(".CHANGELOG/{TICKET}/PLAN.md"),
        "- [x] T1 Backend\n- [>] T2 Panel\n- [ ] T3 Docs\n",
    );
    let small = add_worktree(&repo, SMALL_TICKET);
    fill_changelog(&small, FEW_TICKET_FOLDERS);
    write(
        &small,
        &format!(".CHANGELOG/{SMALL_TICKET}/PLAN.md"),
        "- [ ] T1\n",
    );
    let (root, small_root) = (worktree.display().to_string(), small.display().to_string());

    let panel = open_panel(&root, TICKET);
    let timings = fastest_against_baseline(
        || open_panel(&root, TICKET),
        || open_panel(&small_root, SMALL_TICKET),
    );

    assert_eq!(panel.workflow.source, Some(WorkflowSourceView::Detected));
    assert_eq!(panel.workflow.preset, Some(WorkflowPresetView::Sdd));
    assert_eq!(panel.workflow.branch.as_deref(), Some(TICKET));
    assert_eq!(panel.workflow.ticket.as_deref(), Some(TICKET));
    assert_eq!(
        panel.documents,
        vec![
            (".CHANGELOG/ABC-1234/PLAN.md".to_owned(), true),
            (".CHANGELOG/ABC-1234/feature.md".to_owned(), true),
            (".CHANGELOG/ABC-1234/tests.md".to_owned(), true),
        ]
    );
    assert!(!panel.has_features_dir);
    assert_eq!(panel.plan_progress, (1, 3));
    assert_not_much_slower(
        "the panel's reads",
        timings,
        SLOWER_THAN_A_SMALL_TREE_AT_MOST,
    );
}

/// A monorepo's `.gitignore`: compiling its rules once per listed folder made each folder cost
/// milliseconds.
const MONOREPO_GITIGNORE: &str = "node_modules/\n.pnpm-store/\ndist/\nbuild/\nout/\ncoverage/\n\
.next/\n.turbo/\n.cache/\n*.log\nnpm-debug.log*\nyarn-error.log*\n*.tsbuildinfo\n.env\n.env.*\n\
!.env.example\n.DS_Store\n*.swp\n*.swo\n.idea/\n.vscode/*\n!.vscode/extensions.json\n*.pem\n\
*.key\ntmp/\ntemp/\n**/generated/**\n**/*.gen.ts\nstorybook-static/\n.terraform/\n*.tfstate\n\
*.tfstate.*\n__pycache__/\n*.py[cod]\n.venv/\ntarget/\n";

/// Puts `gitignore` in every working tree of `trees` (uncommitted, as a user edit would).
fn use_gitignore(trees: &[PathBuf], gitignore: &str) {
    for tree in trees {
        fs::write(tree.join(".gitignore"), gitignore).expect("gitignore written");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_plans_index_of_a_large_sdd_repository_and_its_worktrees_is_quick() {
    let repo = repo(&[
        (".gitignore", MONOREPO_GITIGNORE),
        (".tack/workflow.toml", crate::support::SDD_PROFILE),
    ]);
    fill_changelog(repo.path(), TICKET_FOLDERS);
    let worktrees: Vec<_> = ["ABC-2001", "ABC-2002"]
        .into_iter()
        .map(|ticket| {
            let worktree = add_worktree(&repo, ticket);
            fill_changelog(&worktree, TICKET_FOLDERS);
            write(
                &worktree,
                &format!(".CHANGELOG/{ticket}/PLAN.md"),
                "- [x] T1\n- [ ] T2\n",
            );
            worktree
        })
        .collect();
    let trees: Vec<PathBuf> = [repo.path().to_path_buf()]
        .into_iter()
        .chain(worktrees.iter().cloned())
        .collect();
    let index = || {
        module()
            .handlers
            .list_plans_across_worktrees
            .handle(ListPlansAcrossWorktreesQuery {
                root: root_of(&repo),
            })
            .expect("plans")
            .plans
    };

    let plans = index();
    // The same trees with a one-rule ignore file: what listing every plan costs anyway.
    let timings = fastest_against_baseline(
        || {
            use_gitignore(&trees, MONOREPO_GITIGNORE);
            index()
        },
        || {
            use_gitignore(&trees, "target/\n");
            index()
        },
    );

    for (worktree, ticket) in worktrees.iter().zip(["ABC-2001", "ABC-2002"]) {
        let plan = plans
            .iter()
            .find(|plan| plan.ticket.as_deref() == Some(ticket))
            .expect("the worktree's plan");
        assert_eq!(plan.worktree_path, worktree.display().to_string());
        assert!(plan.owned);
    }
    assert!(plans.len() >= TICKET_FOLDERS, "{} plans", plans.len());
    assert_not_much_slower(
        "the plans index",
        timings,
        SLOWER_THAN_A_TRIVIAL_IGNORE_AT_MOST,
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_suffixed_branch_finds_its_ticket_folder_without_listing_the_others() {
    let repo = repo(&[(".gitignore", "node_modules/\n")]);
    let worktree = add_worktree(&repo, &format!("someone/{TICKET}-2"));
    fill_changelog(&worktree, TICKET_FOLDERS);
    let small = add_worktree(&repo, &format!("someone/{SMALL_TICKET}-2"));
    fill_changelog(&small, FEW_TICKET_FOLDERS);
    write(
        &small,
        &format!(".CHANGELOG/{SMALL_TICKET}/PLAN.md"),
        "- [ ] T1\n",
    );
    let (root, small_root) = (worktree.display().to_string(), small.display().to_string());

    let workflow = resolve(&module().handlers, &root);
    let timings = fastest_against_baseline(
        || resolve(&module().handlers, &root),
        || resolve(&module().handlers, &small_root),
    );

    assert_eq!(workflow.ticket.as_deref(), Some(TICKET));
    assert!(!workflow.has_candidates);
    assert_not_much_slower(
        "resolving the ticket",
        timings,
        SLOWER_THAN_A_SMALL_TREE_AT_MOST,
    );
}
