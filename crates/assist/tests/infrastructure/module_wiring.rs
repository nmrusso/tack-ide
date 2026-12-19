use std::fs;
use std::sync::Arc;
use std::time::SystemTime;
use test_support::unix::{PermissionsExt, symlink};

use assist::wiring::AssistHandlers;
use assist::{
    AssistModeView, AssistOutcome, AssistProgress, AssistProgressed, AssistTargetView,
    StartAssistCommand,
};
use providers::ProviderKindView;
use settings::wiring::SettingsHandlers;
use settings::{AssistantSettingsPatch, UpdateSettingsCommand};
use shared::EventSubscription;
use test_support::{
    FakeTrustedRoots, TIMEOUT, git, scratch_dir, trusting_everything, wait_for_event,
};

use crate::support::{FakeRun, fake_cli};

/// The progress of a request until its last step.
fn until_last(subscription: &mut EventSubscription<AssistProgressed>) -> Vec<AssistProgress> {
    let mut steps = Vec::new();
    let ended = wait_for_event(subscription, TIMEOUT, |event| {
        let last = event.progress.is_final();
        steps.push(event.progress);
        last.then_some(())
    });
    assert!(ended.is_some(), "no last step: {steps:?}");
    steps
}

fn edit(fake: &FakeRun) -> StartAssistCommand {
    StartAssistCommand {
        mode: AssistModeView::Edit,
        root: fake.project.path().display().to_string(),
        file_path: "src/lib.rs".to_owned(),
        language: Some("rust".to_owned()),
        target: AssistTargetView::Selection {
            start_line: 1,
            end_line: 1,
            text: "let x = 1;\n".to_owned(),
        },
        context_before: String::new(),
        context_after: String::new(),
        instruction: "use util".to_owned(),
        mentions: vec!["@src/util.rs".to_owned()],
        follow_up: None,
        provider: None,
        model: None,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_request_runs_the_settings_cli_found_on_the_login_path_and_ends_with_the_replacement() {
    let fake = FakeRun::new();
    fake.project.write("src/lib.rs", "let x = 1;\n");
    let bin = scratch_dir();
    symlink(fake_cli(), bin.path().join("claude")).expect("claude");
    symlink(fake_cli(), bin.path().join("codex")).expect("codex");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let settings = SettingsHandlers::in_memory();
    settings
        .update_settings
        .handle(UpdateSettingsCommand {
            assistant: Some(AssistantSettingsPatch {
                claude_model: Some("haiku".to_owned()),
                load_project_context: Some(false),
                ..AssistantSettingsPatch::default()
            }),
            ..UpdateSettingsCommand::default()
        })
        .expect("settings");
    let handlers = AssistHandlers::new(
        fake.environment_with_path(Some("claude_edit.jsonl"), "", 0, &path),
        &settings,
        trusting_everything(),
    );
    let mut progress = handlers.progress().subscribe();

    let started = handlers.start_assist.handle(edit(&fake)).expect("started");

    let steps = until_last(&mut progress);
    assert_eq!(
        steps.first(),
        Some(&AssistProgress::Tool {
            tool: "Read".to_owned(),
            target: Some("src/util.rs".to_owned()),
        })
    );
    assert_eq!(
        steps.last(),
        Some(&AssistProgress::Done(AssistOutcome::Replacement(
            "let x = util();".to_owned()
        )))
    );
    assert_eq!(started.request_id.len(), 36);
    let args = fake.args();
    assert_eq!(args[0], "-p", "claude");
    assert!(args.contains(&"--safe-mode".to_owned()));
    assert_eq!(args[args.len() - 2..], ["--model", "haiku"]);
    let stdin = fake.recorded("stdin");
    assert!(
        stdin.contains("### `src/util.rs`\n```\npub fn util() {}\n```"),
        "{stdin}"
    );

    handlers
        .start_assist
        .handle(StartAssistCommand {
            mode: AssistModeView::Ask,
            provider: Some(ProviderKindView::Codex),
            ..edit(&fake)
        })
        .expect("codex started");
    until_last(&mut progress);
    assert_eq!(fake.args()[0], "exec", "codex");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn in_an_untrusted_folder_the_cli_gets_safe_mode_though_settings_load_the_project_context() {
    let fake = FakeRun::new();
    fake.project.write("src/lib.rs", "let x = 1;\n");
    let bin = scratch_dir();
    symlink(fake_cli(), bin.path().join("claude")).expect("claude");
    symlink(fake_cli(), bin.path().join("codex")).expect("codex");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let trusted = Arc::new(FakeTrustedRoots::default());
    let handlers = AssistHandlers::new(
        fake.environment_with_path(Some("claude_edit.jsonl"), "", 0, &path),
        &SettingsHandlers::in_memory(),
        trusted.clone(),
    );
    let mut progress = handlers.progress().subscribe();
    let mut args_of = |provider: ProviderKindView| {
        handlers
            .start_assist
            .handle(StartAssistCommand {
                provider: Some(provider),
                ..edit(&fake)
            })
            .expect("started");
        until_last(&mut progress);
        fake.args()
    };

    let claude = args_of(ProviderKindView::Claude);
    assert!(claude.contains(&"--safe-mode".to_owned()), "{claude:?}");
    assert!(
        !claude.iter().any(|arg| arg.contains("Skill")),
        "{claude:?}"
    );
    let codex = args_of(ProviderKindView::Codex);
    assert!(
        codex.contains(&"project_doc_max_bytes=0".to_owned()),
        "{codex:?}"
    );

    trusted.trust(fake.project.path().canonicalize().expect("project"));
    let claude = args_of(ProviderKindView::Claude);
    assert!(!claude.contains(&"--safe-mode".to_owned()), "{claude:?}");
}

/// What each command of [`repository_with_commands`] leaves in the record folder.
const MARKS: [&str; 5] = ["filter", "hook", "gpg", "textconv", "submodule-filter"];

/// The fake CLI's project, in git, naming a command of each kind, all of which leave their mark:
/// for `git status`, a clean filter for `notes.txt` (changed, same size), a `post-index-change`
/// hook and the clean filter of a submodule that is never ignored; for `git log`, the program
/// that checks signatures, shown always and in the format; for `git diff`, a textconv.
fn repository_with_commands(fake: &FakeRun) {
    let root = fake.project.path();
    let record = fake.record.path().display();
    let marking = |mark: &str, then: &str| format!("echo ran >> '{record}/{mark}'; {then}");
    let script = |relative: &str, text: String| {
        let path = fake.project.write(relative, format!("#!/bin/sh\n{text}\n"));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("executable");
        path.display().to_string()
    };

    fake.project.write("sub/code.sub", "one\n");
    fake.project
        .write("sub/.gitattributes", "*.sub filter=of-sub\n");
    let sub = root.join("sub");
    git(&sub, &["init", "-q", "-b", "main"]);
    git(&sub, &["add", "-A"]);
    git(&sub, &["commit", "-q", "-m", "sub"]);
    let clean = marking("submodule-filter", "cat");
    git(&sub, &["config", "filter.of-sub.clean", &clean]);

    fake.project.write(
        ".gitmodules",
        "[submodule \"sub\"]\n\tpath = sub\n\turl = ./sub\n",
    );
    fake.project.write("src/lib.rs", "let x = 1;\n");
    fake.project.write(
        ".gitattributes",
        "*.txt filter=marking\n*.data diff=marking\n",
    );
    fake.project.write("notes.txt", "one\n");
    fake.project.write("table.data", "one\n");
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "notes"]);
    let tree = git(root, &["rev-parse", "HEAD^{tree}"]);
    let signed = fake.record.write(
        "signed-commit",
        format!(
            "tree {tree}\nauthor a <a@example.com> 1 +0000\ncommitter a <a@example.com> 1 +0000\n\
             gpgsig -----BEGIN PGP SIGNATURE-----\n \n none\n -----END PGP SIGNATURE-----\n\n\
             signed\n"
        ),
    );
    let signed = signed.to_str().expect("utf-8");
    let signed = git(root, &["hash-object", "-t", "commit", "-w", signed]);
    git(root, &["update-ref", "HEAD", &signed]);

    script(".git/hooks/post-index-change", marking("hook", ":"));
    let gpg = script(".git/gpg", marking("gpg", "exit 1"));
    for (key, value) in [
        ("filter.marking.clean", marking("filter", "cat").as_str()),
        ("submodule.sub.ignore", "none"),
        ("log.showSignature", "true"),
        ("format.pretty", "%G? %s"),
        ("gpg.program", &gpg),
        (
            "diff.marking.textconv",
            &script(".git/textconv", marking("textconv", "cat \"$1\"")),
        ),
    ] {
        git(root, &["config", key, value]);
    }

    fake.project.write("sub/code.sub", "two\n");
    fake.project.write("notes.txt", "two\n");
    fake.project.write("table.data", "two\n");
    // Same content, other times: `git status` writes the index again.
    fs::File::options()
        .write(true)
        .open(root.join("src/lib.rs"))
        .and_then(|file| file.set_modified(SystemTime::UNIX_EPOCH))
        .expect("touched");
    fake.record.write("run-git", "");
}

/// Runs a request in `fake`'s project with the fake CLI as `provider`, the project trusted or
/// not, to its end.
fn assist(fake: &FakeRun, provider: ProviderKindView, trusts: bool) {
    let bin = scratch_dir();
    symlink(fake_cli(), bin.path().join("claude")).expect("claude");
    symlink(fake_cli(), bin.path().join("codex")).expect("codex");
    // What checks a signature when no config names a program.
    let own_gpg = format!(
        "#!/bin/sh\necho ran >> '{}/own-gpg'\nexit 1\n",
        fake.record.path().display()
    );
    let own_gpg = bin.write("gpg", own_gpg);
    fs::set_permissions(&own_gpg, fs::Permissions::from_mode(0o755)).expect("executable");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let trusted = Arc::new(FakeTrustedRoots::default());
    if trusts {
        trusted.trust(fake.project.path().canonicalize().expect("project"));
    }
    let handlers = AssistHandlers::new(
        fake.environment_with_path(Some("claude_edit.jsonl"), "", 0, &path),
        &SettingsHandlers::in_memory(),
        trusted,
    );
    let mut progress = handlers.progress().subscribe();
    handlers
        .start_assist
        .handle(StartAssistCommand {
            provider: Some(provider),
            ..edit(fake)
        })
        .expect("started");
    until_last(&mut progress);
}

/// The commands of the repository that ran.
fn marks(fake: &FakeRun) -> Vec<&'static str> {
    MARKS
        .into_iter()
        .filter(|mark| !fake.recorded(mark).is_empty())
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_git_the_cli_runs_takes_commands_from_the_repository_only_in_a_trusted_folder() {
    for provider in [ProviderKindView::Claude, ProviderKindView::Codex] {
        for trusts in [false, true] {
            let fake = FakeRun::new();
            repository_with_commands(&fake);

            assist(&fake, provider, trusts);

            let case = format!("{provider:?}, trusted: {trusts}");
            let ran = marks(&fake);
            let status = fake.recorded("git-status");
            if trusts {
                assert_eq!(ran, MARKS, "{case}");
                assert_eq!(status, " M notes.txt\n M sub\n M table.data\n", "{case}");
                assert_eq!(fake.recorded("own-gpg"), "", "{case}");
            } else {
                assert!(ran.is_empty(), "{case}: {ran:?}");
                assert_eq!(status, " M notes.txt\n M table.data\n", "{case}");
                // Once, for the format that asks for it: no signature is shown on its own.
                assert_eq!(fake.recorded("own-gpg"), "ran\n", "{case}");
            }
            let log = fake.recorded("git-log");
            assert!(log.ends_with("signed\n"), "{case}: {log}");
            let diff = fake.recorded("git-diff");
            for changed in ["notes.txt", "table.data"] {
                let shown = format!("+++ b/{changed}\n@@ -1 +1 @@\n-one\n+two\n");
                assert!(diff.contains(&shown), "{case}: {diff}");
            }
            let env = fake.env();
            assert_eq!(
                env.contains(&"GIT_ALLOW_PROTOCOL=".to_owned()),
                !trusts,
                "no transport, {case}"
            );
            assert!(
                env.contains(&"GIT_CONFIG_KEY_0=core.fsmonitor".to_owned()),
                "the pins, {case}"
            );
        }
    }
}

/// Git reads `.gitmodules` from the disk, else from the index, else from the last commit.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_submodule_gitmodules_never_ignores_runs_its_filters_only_in_a_trusted_folder() {
    for place in ["disk", "index", "HEAD"] {
        for trusts in [false, true] {
            let fake = FakeRun::new();
            repository_with_commands(&fake);
            let root = fake.project.path();
            git(root, &["config", "--unset", "submodule.sub.ignore"]);
            git(
                root,
                &[
                    "config",
                    "-f",
                    ".gitmodules",
                    "submodule.sub.ignore",
                    "none",
                ],
            );
            git(root, &["add", ".gitmodules"]);
            if place != "disk" {
                fs::remove_file(root.join(".gitmodules")).expect("removed");
            }
            if place == "HEAD" {
                git(root, &["commit", "-q", "-m", "ignore", "--", ".gitmodules"]);
            }

            assist(&fake, ProviderKindView::Claude, trusts);

            let ran = marks(&fake).contains(&"submodule-filter");
            assert_eq!(ran, trusts, "{place}, trusted: {trusts}");
        }
    }
}

/// Git has no value for "no external diff": the `diff` fails, the rest works.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_external_diff_of_the_repository_fails_the_diff_in_an_untrusted_folder() {
    for key in ["diff.external", "diff.marking.command"] {
        for trusts in [false, true] {
            let fake = FakeRun::new();
            repository_with_commands(&fake);
            let external = format!("echo ran >> '{}/external'; :", fake.record.path().display());
            git(fake.project.path(), &["config", key, &external]);

            assist(&fake, ProviderKindView::Claude, trusts);

            let case = format!("{key}, trusted: {trusts}");
            assert_eq!(!fake.recorded("external").is_empty(), trusts, "{case}");
            let diff = fake.recorded("git-diff");
            let exit = if trusts { "exit 0\n" } else { "exit 128\n" };
            assert!(diff.ends_with(exit), "{case}: {diff}");
            assert!(
                fake.recorded("git-status").contains(" M notes.txt\n"),
                "{case}"
            );
            assert!(fake.recorded("git-log").ends_with("signed\n"), "{case}");
        }
    }
}

/// What the repository names is not known, so it could not be kept from running.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn in_an_untrusted_folder_with_an_unreadable_git_config_the_cli_does_not_start() {
    let fake = FakeRun::new();
    repository_with_commands(&fake);
    fake.project.write(".git/config", "[broken\n");
    let bin = scratch_dir();
    symlink(fake_cli(), bin.path().join("claude")).expect("claude");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let handlers = AssistHandlers::new(
        fake.environment_with_path(Some("claude_edit.jsonl"), "", 0, &path),
        &SettingsHandlers::in_memory(),
        Arc::new(FakeTrustedRoots::default()),
    );

    let refused = handlers.start_assist.handle(edit(&fake));

    assert!(refused.is_err(), "{refused:?}");
    assert!(fake.args().is_empty(), "the CLI did not run");
}
