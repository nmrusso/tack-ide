//! Profile resolution (repository file > app-stored > detected preset > none) and the project
//! settings use cases (setup, save, off, export, preview).

use workflows::{
    ArtifactDraft, ArtifactKindView, ExportWorkflowToRepoCommand, FeatureDraft,
    GetWorkflowSetupQuery, ListArtifactsQuery, PreviewWorkflowQuery, ResolveSessionWorkflowQuery,
    SaveWorkflowProfileCommand, SetWorkflowOffCommand, TaskMarkersDraft, TicketDraft,
    WorkflowError, WorkflowPresetView, WorkflowProfileDraft, WorkflowProfileFormView,
    WorkflowSourceView,
};

use test_support::{drain, logged};

use crate::fakes::{Fixture, PROFILE, PROJECT, ROOT, fixture};

/// `(source, preset, profile name)` of the workflow at `ROOT` on `branch`.
fn resolved(
    fixture: &Fixture,
    branch: &str,
) -> (
    Option<WorkflowSourceView>,
    Option<WorkflowPresetView>,
    Option<String>,
) {
    let view = fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: ROOT.to_owned(),
            branch: Some(branch.to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    (
        view.source,
        view.preset,
        view.profile.map(|profile| profile.name),
    )
}

fn save_preset(fixture: &Fixture, preset: WorkflowPresetView) {
    fixture
        .handlers
        .save_workflow_profile
        .handle(SaveWorkflowProfileCommand {
            project_id: PROJECT.to_owned(),
            preset: Some(preset),
            profile: None,
        })
        .expect("saved");
}

fn set_off(fixture: &Fixture, off: bool) -> Result<(), WorkflowError> {
    fixture
        .handlers
        .set_workflow_off
        .handle(SetWorkflowOffCommand {
            project_id: PROJECT.to_owned(),
            off,
        })
        .map(|_| ())
}

/// A plan per branch, with a ticket link: what a user types in the form.
fn custom_draft() -> WorkflowProfileDraft {
    WorkflowProfileDraft {
        name: "Mine".to_owned(),
        ticket: Some(TicketDraft {
            from_branch: r"^(?P<id>[A-Z]+-\d+)".to_owned(),
            url: Some("https://tracker.example.com/{id}".to_owned()),
        }),
        feature: None,
        artifacts: vec![
            ArtifactDraft {
                id: String::new(),
                label: "Work plan".to_owned(),
                pattern: "plans/{branch}/PLAN.md".to_owned(),
                is_glob: false,
                kind: ArtifactKindView::Tasks,
                markers: Some(TaskMarkersDraft {
                    pending: "[ ]".to_owned(),
                    in_progress: "[>]".to_owned(),
                    done: "[x]".to_owned(),
                    blocked: "[!]".to_owned(),
                    section: Some("Tasks".to_owned()),
                }),
            },
            ArtifactDraft {
                id: String::new(),
                label: "Notes".to_owned(),
                pattern: "plans/{branch}/*.md".to_owned(),
                is_glob: true,
                kind: ArtifactKindView::Doc,
                markers: None,
            },
        ],
    }
}

/// What the settings form sends back for a profile it was shown, unchanged.
fn draft_of(form: WorkflowProfileFormView) -> WorkflowProfileDraft {
    WorkflowProfileDraft {
        name: form.name,
        ticket: form.ticket.map(|ticket| TicketDraft {
            from_branch: ticket.from_branch,
            url: ticket.url,
        }),
        feature: form.feature.map(|feature| FeatureDraft {
            dir: feature.dir,
            from: feature.from,
        }),
        artifacts: form
            .artifacts
            .into_iter()
            .map(|artifact| ArtifactDraft {
                id: artifact.id,
                label: artifact.label,
                pattern: artifact.pattern,
                is_glob: artifact.is_glob,
                kind: artifact.kind,
                markers: artifact.markers.map(|markers| TaskMarkersDraft {
                    pending: markers.pending,
                    in_progress: markers.in_progress,
                    done: markers.done,
                    blocked: markers.blocked,
                    section: markers.section,
                }),
            })
            .collect(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_anything_there_is_no_workflow() {
    let fixture = fixture();
    assert_eq!(
        resolved(&fixture, "main"),
        (Some(WorkflowSourceView::None), None, None)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_detected_convention_works_without_any_action() {
    let fixture = fixture();
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-1/PLAN.md", "- [x] a\n- [ ] b\n");
    assert_eq!(
        resolved(&fixture, "ABC-1"),
        (
            Some(WorkflowSourceView::Detected),
            Some(WorkflowPresetView::Sdd),
            Some("SDD".to_owned())
        )
    );
    let artifacts = fixture
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: ROOT.to_owned(),
            branch: Some("ABC-1".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    let plan = artifacts.iter().find(|a| a.id == "plan").expect("plan");
    let progress = plan.files[0].progress.as_ref().expect("progress");
    assert_eq!((progress.done, progress.total), (1, 2));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn detection_never_lists_every_ticket_folder_of_a_large_tree() {
    let fixture = fixture();
    for n in 1..=1500 {
        fixture
            .files
            .write(ROOT, &format!(".CHANGELOG/ABC-{n}/PLAN.md"), "- [ ] a\n");
    }
    fixture
        .files
        .write(ROOT, ".CHANGELOG/index.md", "# Index\n");

    assert_eq!(
        resolved(&fixture, "ABC-1234"),
        (
            Some(WorkflowSourceView::Detected),
            Some(WorkflowPresetView::Sdd),
            Some("SDD".to_owned())
        )
    );
    let setup = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: PROJECT.to_owned(),
        })
        .expect("setup");
    assert_eq!(setup.detected, Some(WorkflowPresetView::Sdd));
    assert_eq!(
        fixture.files.listings(),
        Vec::<(String, Option<usize>)>::new()
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_app_setting_wins_over_detection() {
    let fixture = fixture();
    fixture.files.write(ROOT, ".CHANGELOG/ABC-1/PLAN.md", "");
    save_preset(&fixture, WorkflowPresetView::Kiro);
    assert_eq!(
        resolved(&fixture, "ABC-1"),
        (
            Some(WorkflowSourceView::App),
            Some(WorkflowPresetView::Kiro),
            Some("Kiro".to_owned())
        )
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_repository_file_wins_over_the_app_setting() {
    let fixture = fixture();
    save_preset(&fixture, WorkflowPresetView::Kiro);
    fixture.source.set(ROOT, PROFILE);
    assert_eq!(
        resolved(&fixture, "ABC-1"),
        (Some(WorkflowSourceView::Repo), None, Some("SDD".to_owned()))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_legacy_repository_file_alone_is_used_and_shown() {
    let fixture = fixture();
    save_preset(&fixture, WorkflowPresetView::Kiro);
    fixture.source.set_legacy(ROOT, PROFILE);
    assert_eq!(
        resolved(&fixture, "ABC-1"),
        (Some(WorkflowSourceView::Repo), None, Some("SDD".to_owned()))
    );
    let setup = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: PROJECT.to_owned(),
        })
        .expect("setup");
    assert_eq!(setup.repo_file, format!("{ROOT}/.aiside/workflow.toml"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_new_repository_file_wins_over_the_legacy_one() {
    let fixture = fixture();
    fixture
        .source
        .set_legacy(ROOT, &PROFILE.replace("name = \"SDD\"", "name = \"Old\""));
    fixture.source.set(ROOT, PROFILE);
    assert_eq!(
        resolved(&fixture, "ABC-1"),
        (Some(WorkflowSourceView::Repo), None, Some("SDD".to_owned()))
    );
    let setup = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: PROJECT.to_owned(),
        })
        .expect("setup");
    assert_eq!(setup.repo_file, format!("{ROOT}/.tack/workflow.toml"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn off_disables_even_a_detected_convention_until_forgotten() {
    let fixture = fixture();
    fixture.files.write(ROOT, "specs/001-a/spec.md", "# Spec");
    set_off(&fixture, true).expect("off");
    assert_eq!(
        resolved(&fixture, "001-a"),
        (Some(WorkflowSourceView::Off), None, None)
    );
    let listed = fixture.handlers.list_artifacts.handle(ListArtifactsQuery {
        root: ROOT.to_owned(),
        branch: None,
        session_name: None,
        feature: None,
        ticket: None,
    });
    assert!(matches!(listed, Err(WorkflowError::NoProfile)));

    set_off(&fixture, false).expect("forgotten");
    assert_eq!(
        resolved(&fixture, "001-a").0,
        Some(WorkflowSourceView::Detected)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_setup_shows_the_source_the_detected_convention_and_the_presets() {
    let fixture = fixture();
    fixture.files.write(ROOT, ".kiro/specs/login/tasks.md", "");
    let setup = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: PROJECT.to_owned(),
        })
        .expect("setup");
    assert_eq!(setup.source, WorkflowSourceView::Detected);
    assert_eq!(setup.preset, Some(WorkflowPresetView::Kiro));
    assert_eq!(setup.detected, Some(WorkflowPresetView::Kiro));
    assert_eq!(setup.repo_file, format!("{ROOT}/.tack/workflow.toml"));
    assert_eq!(setup.problem, None);
    let profile = setup.profile.expect("profile");
    assert_eq!(profile.name, "Kiro");
    assert_eq!(
        profile.feature.map(|feature| feature.dir),
        Some(".kiro/specs".to_owned())
    );
    let presets: Vec<_> = setup
        .presets
        .iter()
        .map(|option| (option.preset, option.name.as_str()))
        .collect();
    assert_eq!(
        presets,
        vec![
            (WorkflowPresetView::Sdd, "SDD"),
            (WorkflowPresetView::SpecKit, "Spec Kit"),
            (WorkflowPresetView::Kiro, "Kiro"),
        ]
    );
}

#[test]
fn an_invalid_repository_file_is_reported_not_failed_on() {
    let fixture = fixture();
    fixture.source.set(ROOT, "version = 1\n");
    let setup = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: PROJECT.to_owned(),
        })
        .expect("setup");
    assert_eq!(setup.source, WorkflowSourceView::Repo);
    assert_eq!(setup.profile, None);
    assert!(
        setup
            .problem
            .is_some_and(|problem| problem.contains("workflow"))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_custom_profile_is_saved_in_the_app_and_read_back() {
    let fixture = fixture();
    let setup = fixture
        .handlers
        .save_workflow_profile
        .handle(SaveWorkflowProfileCommand {
            project_id: PROJECT.to_owned(),
            preset: None,
            profile: Some(custom_draft()),
        })
        .expect("saved");
    assert_eq!(setup.source, WorkflowSourceView::App);
    assert_eq!(setup.preset, None);
    let mut expected = custom_draft();
    expected.artifacts[0].id = "work-plan".to_owned();
    expected.artifacts[1].id = "notes".to_owned();
    assert_eq!(setup.profile.map(draft_of), Some(expected));
    assert_eq!(fixture.source.text(ROOT), None, "nothing in the repository");

    fixture.files.write(
        ROOT,
        "plans/ABC-1/PLAN.md",
        "## Tasks\n- [x] one\n- [ ] two\n",
    );
    let artifacts = fixture
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: ROOT.to_owned(),
            branch: Some("ABC-1".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    assert_eq!(artifacts[0].label, "Work plan");
    assert_eq!(artifacts[0].files[0].path, "plans/ABC-1/PLAN.md");
}

#[test]
fn every_presets_form_saved_as_is_reads_back_unchanged() {
    let fixture = fixture();
    let setup = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: PROJECT.to_owned(),
        })
        .expect("setup");
    for option in setup.presets {
        let draft = draft_of(option.profile);
        let saved = fixture
            .handlers
            .save_workflow_profile
            .handle(SaveWorkflowProfileCommand {
                project_id: PROJECT.to_owned(),
                preset: None,
                profile: Some(draft.clone()),
            })
            .expect("saved");
        assert_eq!(saved.source, WorkflowSourceView::App);
        assert_eq!(
            saved.profile.map(draft_of),
            Some(draft),
            "{:?}",
            option.preset
        );
    }
}

#[test]
fn a_repository_file_for_a_newer_app_is_reported_as_such() {
    let fixture = fixture();
    fixture
        .source
        .set(ROOT, "version = 3\n[something_new]\nx = 1\n");
    let setup = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: PROJECT.to_owned(),
        })
        .expect("setup");
    assert_eq!(setup.profile, None);
    assert!(
        setup
            .problem
            .as_deref()
            .is_some_and(|problem| problem.contains("version 3")),
        "{:?}",
        setup.problem
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_invalid_custom_profile_is_refused_and_nothing_is_stored() {
    let fixture = fixture();
    let mut draft = custom_draft();
    draft.artifacts[0].pattern = "../outside/{branch}.md".to_owned();
    let error = fixture
        .handlers
        .save_workflow_profile
        .handle(SaveWorkflowProfileCommand {
            project_id: PROJECT.to_owned(),
            preset: None,
            profile: Some(draft),
        })
        .expect_err("invalid");
    assert!(
        matches!(error, WorkflowError::InvalidProfile(_)),
        "{error:?}"
    );
    assert_eq!(resolved(&fixture, "main").0, Some(WorkflowSourceView::None));
}

#[test]
fn saving_needs_exactly_one_of_preset_and_profile() {
    let fixture = fixture();
    for (preset, profile) in [
        (None, None),
        (Some(WorkflowPresetView::Sdd), Some(custom_draft())),
    ] {
        let error = fixture
            .handlers
            .save_workflow_profile
            .handle(SaveWorkflowProfileCommand {
                project_id: PROJECT.to_owned(),
                preset,
                profile,
            })
            .expect_err("refused");
        assert!(matches!(error, WorkflowError::InvalidInput(_)), "{error:?}");
    }
}

#[test]
fn the_app_setting_cannot_change_while_the_repository_has_a_profile() {
    let fixture = fixture();
    fixture.source.set(ROOT, PROFILE);
    let error = fixture
        .handlers
        .save_workflow_profile
        .handle(SaveWorkflowProfileCommand {
            project_id: PROJECT.to_owned(),
            preset: Some(WorkflowPresetView::Kiro),
            profile: None,
        })
        .expect_err("repo wins");
    assert!(
        matches!(error, WorkflowError::RepoProfileWins(_)),
        "{error:?}"
    );
    assert!(matches!(
        set_off(&fixture, true),
        Err(WorkflowError::RepoProfileWins(_))
    ));
}

#[test]
fn a_legacy_repository_file_is_never_exported_over() {
    let fixture = fixture();
    fixture.source.set_legacy(ROOT, PROFILE);
    let error = fixture
        .handlers
        .export_workflow_to_repo
        .handle(ExportWorkflowToRepoCommand {
            project_id: PROJECT.to_owned(),
        })
        .expect_err("the legacy file is the repository's profile");
    assert!(
        matches!(&error, WorkflowError::ProfileAlreadyExists(path) if path.ends_with(".aiside/workflow.toml")),
        "{error:?}"
    );
    assert_eq!(fixture.source.text(ROOT), None);
}

#[test]
fn an_unknown_project_is_refused() {
    let fixture = fixture();
    let error = fixture
        .handlers
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: "nope".to_owned(),
        })
        .expect_err("unknown");
    assert!(
        matches!(&error, WorkflowError::UnknownProject(id) if id == "nope"),
        "{error:?}"
    );
}

#[test]
fn a_setting_change_tells_every_working_tree_of_the_project() {
    let mut fixture = fixture();
    fixture.git.worktree(ROOT, Some("main"));
    fixture.git.worktree("/repo/.worktrees/a", Some("ABC-1"));
    save_preset(&fixture, WorkflowPresetView::Sdd);
    let roots: Vec<_> = drain(&mut fixture.changes)
        .into_iter()
        .map(|change| (change.root.display().to_string(), change.paths))
        .collect();
    assert_eq!(
        roots,
        vec![
            (ROOT.to_owned(), Vec::new()),
            ("/repo/.worktrees/a".to_owned(), Vec::new())
        ]
    );
}

#[test]
fn a_setting_change_tells_the_project_root_when_git_is_not_in_a_worktree_list() {
    let mut fixture = fixture();
    fixture.git.worktree("/elsewhere/main", Some("main"));
    save_preset(&fixture, WorkflowPresetView::Sdd);
    let roots: Vec<_> = drain(&mut fixture.changes)
        .into_iter()
        .map(|change| change.root.display().to_string())
        .collect();
    assert_eq!(roots, vec![ROOT.to_owned(), "/elsewhere/main".to_owned()]);
}

#[test]
fn a_setting_change_with_git_failing_says_why_and_tells_the_project_root() {
    let mut fixture = fixture();
    fixture.git.worktree(ROOT, Some("main"));
    fixture.git.worktree("/repo/.worktrees/a", Some("ABC-1"));
    fixture.git.fail();
    let ((), log) = logged(|| save_preset(&fixture, WorkflowPresetView::Sdd));
    let roots: Vec<_> = drain(&mut fixture.changes)
        .into_iter()
        .map(|change| change.root.display().to_string())
        .collect();
    assert_eq!(roots, vec![ROOT.to_owned()]);
    assert_eq!(log.matches("cannot list the worktrees").count(), 1, "{log}");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn export_writes_the_profile_in_effect_to_the_repository_once() {
    let fixture = fixture();
    let export = || {
        fixture
            .handlers
            .export_workflow_to_repo
            .handle(ExportWorkflowToRepoCommand {
                project_id: PROJECT.to_owned(),
            })
    };
    assert!(matches!(export(), Err(WorkflowError::NoProfile)));

    fixture
        .handlers
        .save_workflow_profile
        .handle(SaveWorkflowProfileCommand {
            project_id: PROJECT.to_owned(),
            preset: None,
            profile: Some(custom_draft()),
        })
        .expect("saved");
    let setup = export().expect("exported");
    assert_eq!(setup.source, WorkflowSourceView::Repo);
    let written = fixture.source.text(ROOT).expect("written");
    assert!(written.contains("name = \"Mine\""), "{written}");
    assert_eq!(fixture.source.legacy_text(ROOT), None);
    assert_eq!(setup.repo_file, format!("{ROOT}/.tack/workflow.toml"));
    assert!(written.starts_with("version = 1"), "{written}");

    assert!(matches!(
        export(),
        Err(WorkflowError::ProfileAlreadyExists(_))
    ));
}

#[test]
fn a_detected_preset_can_be_exported() {
    let fixture = fixture();
    fixture.files.write(ROOT, "specs/001-a/spec.md", "# Spec");
    fixture
        .handlers
        .export_workflow_to_repo
        .handle(ExportWorkflowToRepoCommand {
            project_id: PROJECT.to_owned(),
        })
        .expect("exported");
    assert_eq!(
        fixture.source.text(ROOT).as_deref(),
        Some(workflows::WorkflowPreset::SpecKit.profile_text())
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_preview_lists_the_artifacts_without_saving() {
    let fixture = fixture();
    fixture.git.branch(ROOT, "ABC-7");
    fixture
        .files
        .write(ROOT, "plans/ABC-7/PLAN.md", "## Tasks\n- [x] one\n");
    fixture.files.write(ROOT, "plans/ABC-7/extra.md", "# Extra");
    let preview = fixture
        .handlers
        .preview_workflow
        .handle(PreviewWorkflowQuery {
            project_id: PROJECT.to_owned(),
            profile: custom_draft(),
            root: None,
            branch: None,
            feature: None,
        })
        .expect("preview");
    assert_eq!(preview.root, ROOT);
    assert_eq!(preview.branch.as_deref(), Some("ABC-7"));
    assert_eq!(
        preview.ticket.map(|ticket| ticket.url),
        Some(Some("https://tracker.example.com/ABC-7".to_owned()))
    );
    let files: Vec<_> = preview
        .artifacts
        .iter()
        .flat_map(|artifact| artifact.files.iter().map(|file| file.path.clone()))
        .collect();
    assert_eq!(files, vec!["plans/ABC-7/PLAN.md", "plans/ABC-7/extra.md"]);
    assert_eq!(
        resolved(&fixture, "ABC-7").0,
        Some(WorkflowSourceView::None)
    );
}

#[test]
fn a_preview_of_an_invalid_profile_says_why() {
    let fixture = fixture();
    let mut draft = custom_draft();
    draft.artifacts[0].pattern = "plans/{tiket}/PLAN.md".to_owned();
    let error = fixture
        .handlers
        .preview_workflow
        .handle(PreviewWorkflowQuery {
            project_id: PROJECT.to_owned(),
            profile: draft,
            root: None,
            branch: Some("ABC-1".to_owned()),
            feature: None,
        })
        .expect_err("invalid");
    assert!(
        matches!(&error, WorkflowError::InvalidProfile(message) if message.contains("tiket")),
        "{error:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_app_setting_is_per_project() {
    let fixture = fixture();
    fixture.projects.open("p2", "/other");
    save_preset(&fixture, WorkflowPresetView::Kiro);
    let other = fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: "/other".to_owned(),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    assert_eq!(other.source, Some(WorkflowSourceView::None));
    let worktree = fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: format!("{ROOT}/.claude/worktrees/x"),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    assert_eq!(
        worktree.source,
        Some(WorkflowSourceView::App),
        "a worktree of the project"
    );
}
