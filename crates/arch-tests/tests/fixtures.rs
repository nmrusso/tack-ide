//! Each rule has a fixture under `fixtures/<rule>/` (a fake repo with `crates/<name>/src/**`,
//! never built by Cargo) that breaks that rule and only that rule.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use arch_tests::{RULES, Report, Violation, check_tree};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

fn check_fixture(name: &str) -> Report {
    let root = fixture(name);
    assert!(root.is_dir(), "missing fixture {}", root.display());
    check_tree(&root)
}

/// The fixture of `rule` fails exactly on `offenders`, only with `rule`, and every message names
/// the rule and the file.
fn assert_rule_fails_on(rule: &str, offenders: &[&str]) -> Report {
    let report = check_fixture(rule);
    for violation in report.violations() {
        assert_eq!(
            violation.rule(),
            rule,
            "fixture `{rule}` must break only its own rule, got: {violation}"
        );
        let message = violation.to_string();
        assert!(message.contains(rule), "message lacks the rule: {message}");
        assert!(
            message.contains(violation.file()),
            "message lacks the file: {message}"
        );
    }
    let flagged: BTreeSet<&str> = report.violations().iter().map(Violation::file).collect();
    let expected: BTreeSet<&str> = offenders.iter().copied().collect();
    assert_eq!(flagged, expected, "\n{report}");
    report
}

#[test]
fn a_well_formed_tree_has_no_violations() {
    let report = check_fixture("clean");
    assert!(
        report.files_scanned() > 30,
        "scanned {}",
        report.files_scanned()
    );
    assert!(report.is_clean(), "\n{report}");
}

#[test]
fn domain_is_pure_names_the_domain_file_that_imports_sqlx() {
    let report = check_fixture("domain-is-pure");
    let file = "crates/sample/src/domain/model/session.rs";
    let violation = report
        .violations()
        .iter()
        .find(|v| v.file() == file)
        .unwrap_or_else(|| panic!("{file} not flagged:\n{report}"));
    let message = violation.to_string();
    assert!(message.contains("domain-is-pure"), "{message}");
    assert!(message.contains(file), "{message}");
    assert!(message.contains("sqlx::SqlitePool"), "{message}");
    assert!(
        message.contains(":2"),
        "line of the `use` missing: {message}"
    );
}

#[test]
fn domain_is_pure_fails_on_its_fixture() {
    assert_rule_fails_on(
        "domain-is-pure",
        &[
            "crates/sample/src/domain/model/session.rs",
            "crates/sample/src/domain/services/session_namer.rs",
            "crates/sample/src/domain/types/shell.rs",
            "crates/shared/src/lib.rs",
        ],
    );
}

#[test]
fn domain_is_pure_sees_qualified_paths_and_renamed_grouped_imports() {
    let report = check_fixture("domain-is-pure");
    let shell: Vec<String> = report
        .violations()
        .iter()
        .filter(|v| v.file().ends_with("shell.rs"))
        .map(ToString::to_string)
        .collect();
    assert!(
        shell.iter().any(|m| m.contains("tokio::process")),
        "{shell:?}"
    );
    assert!(shell.iter().any(|m| m.contains("std::fs")), "{shell:?}");
}

#[test]
fn domain_is_pure_forbids_the_storage_kernel() {
    let report = check_fixture("domain-is-pure");
    let file = "crates/sample/src/domain/model/session.rs";
    assert!(
        report
            .violations()
            .iter()
            .any(|v| v.file() == file && v.to_string().contains("storage::Database")),
        "the domain using `storage` is not flagged:\n{report}"
    );
}

#[test]
fn the_storage_crate_is_an_infrastructure_kernel_exempt_from_layer_and_purity_rules() {
    // Loose files, its own folders, public items in `lib.rs`, `sqlx`, `std::fs` and
    // `tokio::process`: each would break a rule in a module crate or in the shared kernel.
    let report = check_fixture("storage-kernel");
    assert_eq!(report.files_scanned(), 4, "storage must still be scanned");
    assert!(report.is_clean(), "\n{report}");
}

#[test]
fn domain_is_pure_forbids_the_process_kernel() {
    let report = check_fixture("domain-is-pure");
    let file = "crates/sample/src/domain/model/session.rs";
    assert!(
        report
            .violations()
            .iter()
            .any(|v| v.file() == file && v.to_string().contains("process::BoundedCommand")),
        "the domain using `process` is not flagged:\n{report}"
    );
}

#[test]
fn the_process_crate_is_an_infrastructure_kernel_exempt_from_layer_and_purity_rules() {
    // Loose files, its own folders, public items in `lib.rs`, `std::process`, `nix`, `std::fs`
    // and `tokio::process`: each would break a rule in a module crate or in the shared kernel.
    let report = check_fixture("process-kernel");
    assert_eq!(report.files_scanned(), 4, "process must still be scanned");
    assert!(report.is_clean(), "\n{report}");
}

#[test]
fn the_test_support_crate_is_not_scanned() {
    // Loose files, public items and `std::fs`: dev-only test helpers, never a layered module.
    let report = check_fixture("test-support-crate");
    assert_eq!(report.files_scanned(), 0, "\n{report}");
    assert!(report.is_clean(), "\n{report}");
}

#[test]
fn process_only_in_infrastructure_fails_on_its_fixture() {
    // Infrastructure and wiring use the kernel too and are not flagged.
    let report = assert_rule_fails_on(
        "process-only-in-infrastructure",
        &[
            "crates/sample/src/application/handlers/run_check_handler.rs",
            "crates/sample/src/application/services/program_finder.rs",
            "crates/sample/src/presentation/commands/run_check.rs",
        ],
    );
    let messages: Vec<String> = report
        .violations()
        .iter()
        .map(ToString::to_string)
        .collect();
    for written in [
        "process::BoundedCommand",
        "process::resolve_on_path",
        "process::ProcessGroupChild",
    ] {
        assert!(
            messages.iter().any(|message| message.contains(written)),
            "`{written}` not flagged:\n{report}"
        );
    }
}

#[test]
fn application_not_to_infra_or_presentation_fails_on_its_fixture() {
    assert_rule_fails_on(
        "application-not-to-infra-or-presentation",
        &[
            "crates/sample/src/application/handlers/rename_session_handler.rs",
            "crates/sample/src/application/services/notifier.rs",
        ],
    );
}

#[test]
fn storage_only_in_infrastructure_fails_on_its_fixture() {
    // Infrastructure and wiring use the pool too and are not flagged.
    let report = assert_rule_fails_on(
        "storage-only-in-infrastructure",
        &[
            "crates/sample/src/application/handlers/list_sessions_handler.rs",
            "crates/sample/src/application/services/session_store.rs",
            "crates/sample/src/presentation/commands/list_sessions.rs",
        ],
    );
    let messages: Vec<String> = report
        .violations()
        .iter()
        .map(ToString::to_string)
        .collect();
    for written in [
        "sqlx::SqlitePool",
        "storage::Database",
        "storage::SqlitePool",
        "sqlx::query",
    ] {
        assert!(
            messages.iter().any(|message| message.contains(written)),
            "`{written}` not flagged:\n{report}"
        );
    }
}

#[test]
fn presentation_not_to_infra_fails_on_its_fixture() {
    assert_rule_fails_on(
        "presentation-not-to-infra",
        &["crates/sample/src/presentation/commands/rename_session.rs"],
    );
}

#[test]
fn every_file_in_a_fixed_sublayer_fails_on_its_fixture() {
    assert_rule_fails_on(
        "every-file-in-a-fixed-sublayer",
        &[
            "crates/sample/src/utils.rs",
            "crates/sample/src/presentation.rs",
            "crates/sample/src/domain/loose.rs",
            "crates/sample/src/domain/helpers/mod.rs",
            "crates/sample/src/domain/helpers/format.rs",
            "crates/sample/src/domain/model/nested/deep.rs",
            "crates/sample/src/application/model/session_view.rs",
            "crates/sample/src/application/services/rename_policy/tests.rs",
            "crates/sample/src/domain/model/orphan/tests.rs",
            "crates/sample/src/domain/model/undeclared/tests.rs",
        ],
    );
}

#[test]
fn handlers_do_not_call_handlers_fails_on_its_fixture() {
    assert_rule_fails_on(
        "handlers-do-not-call-handlers",
        &[
            "crates/sample/src/application/handlers/create_session_handler.rs",
            "crates/sample/src/application/handlers/archive_session_handler.rs",
        ],
    );
}

#[test]
fn event_handlers_only_dispatch_fails_on_its_fixture() {
    assert_rule_fails_on(
        "event-handlers-only-dispatch",
        &[
            "crates/sample/src/presentation/event_handlers/on_terminal_exited.rs",
            "crates/sample/src/presentation/event_handlers/on_session_renamed.rs",
        ],
    );
}

#[test]
fn cross_module_only_contract_fails_on_its_fixture() {
    let report = assert_rule_fails_on("cross-module-only-contract", &["crates/sample/src/lib.rs"]);
    // `pub mod domain`, the re-exported handler, the re-exported domain service (not a trait)
    // and `pub struct Leak`; the event and the view are contract.
    assert_eq!(report.violations().len(), 4, "\n{report}");
    assert!(
        report
            .violations()
            .iter()
            .any(|violation| violation.to_string().contains("SessionNamer")),
        "\n{report}"
    );
}

#[test]
fn every_rule_has_a_fixture_that_breaks_it() {
    for rule in RULES {
        let report = check_fixture(rule);
        assert!(
            report.violations().iter().any(|v| v.rule() == rule),
            "fixture `{rule}` does not break `{rule}`:\n{report}"
        );
    }
}

#[test]
fn a_file_that_does_not_parse_is_reported_not_skipped() {
    let report = check_fixture("unparsable-file");
    let violations = report.violations();
    assert_eq!(violations.len(), 1, "\n{report}");
    assert_eq!(violations[0].rule(), "unparsable-file");
    assert_eq!(violations[0].file(), "crates/sample/src/lib.rs");
}

#[test]
fn domain_is_pure_forbids_os_io_crates() {
    let report = check_fixture("domain-is-pure");
    let shell: Vec<String> = report
        .violations()
        .iter()
        .filter(|v| v.file().ends_with("domain/types/shell.rs"))
        .map(ToString::to_string)
        .collect();
    for written in [
        "std::env",
        "std::net::TcpStream",
        "trash::delete",
        "nix::unistd",
    ] {
        assert!(
            shell.iter().any(|m| m.contains(written)),
            "`{written}` not flagged: {shell:?}"
        );
    }
}

#[test]
fn tests_only_in_domain_fails_on_its_fixture() {
    // The domain's inline tests, its sibling `tests.rs` and a `test-support` feature gate are
    // accepted.
    let report = assert_rule_fails_on(
        "tests-only-in-domain",
        &[
            "crates/sample/src/application/handlers/rename_session_handler.rs",
            "crates/sample/src/infrastructure/services/system_clock.rs",
            "crates/sample/src/wiring.rs",
        ],
    );
    assert_eq!(report.violations().len(), 4, "\n{report}");
}

#[test]
fn a_sibling_tests_file_is_accepted_only_in_the_domain() {
    let report = check_fixture("every-file-in-a-fixed-sublayer");
    for file in [
        "crates/sample/src/application/services/rename_policy/tests.rs",
        "crates/sample/src/domain/model/orphan/tests.rs",
        "crates/sample/src/domain/model/undeclared/tests.rs",
    ] {
        assert!(
            report.violations().iter().any(|v| v.file() == file),
            "{file} not flagged:\n{report}"
        );
    }
    assert!(
        !report
            .violations()
            .iter()
            .any(|v| v.file() == "crates/sample/src/domain/model/session/tests.rs"),
        "a declared domain tests.rs must be accepted:\n{report}"
    );
}

#[test]
fn repository_ports_in_domain_fails_on_its_fixture() {
    let report = assert_rule_fails_on(
        "repository-ports-in-domain",
        &[
            "crates/sample/src/application/ports/run_repository.rs",
            "crates/sample/src/infrastructure/repositories/sqlite_run_repository.rs",
            "crates/sample/src/infrastructure/repositories/sqlite_session_repository.rs",
        ],
    );
    assert_eq!(report.violations().len(), 3, "\n{report}");
}

#[test]
fn sublayer_naming_fails_on_its_fixture() {
    let report = assert_rule_fails_on(
        "sublayer-naming",
        &[
            "crates/sample/src/application/commands/close_session_command.rs",
            "crates/sample/src/application/handlers/rename_session_handler.rs",
            "crates/sample/src/application/handlers/session_renamer.rs",
            "crates/sample/src/application/mappers/stop_session_command.rs",
            "crates/sample/src/domain/model/session.rs",
            "crates/sample/src/domain/services/i_session_clock.rs",
            "crates/sample/src/domain/services/session_namer.rs",
            "crates/sample/src/presentation/gateways/session_gateway.rs",
        ],
    );
    let messages: Vec<String> = report
        .violations()
        .iter()
        .map(ToString::to_string)
        .collect();
    for expected in [
        "`RenameSessionHandler`",
        "`ISessionClock`",
        "`SessionNamer`",
        "`SessionGateway`",
        "`StopSessionCommand`",
        "`Session`",
    ] {
        assert!(
            messages.iter().any(|message| message.contains(expected)),
            "{expected} not named:\n{report}"
        );
    }
}

#[test]
fn application_uses_ports_fails_on_its_fixture() {
    let report = assert_rule_fails_on(
        "application-uses-ports",
        &[
            "crates/sample/src/application/handlers/watch_root_handler.rs",
            "crates/sample/src/application/services/config_reader.rs",
        ],
    );
    let messages: Vec<String> = report
        .violations()
        .iter()
        .map(ToString::to_string)
        .collect();
    for written in [
        "std::env",
        "std::fs::read_to_string",
        "notify::recommended_watcher",
        "tokio::net::TcpStream",
        "std::os::unix::net::UnixStream",
        "ignore::WalkBuilder",
        "windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT",
    ] {
        assert!(
            messages.iter().any(|message| message.contains(written)),
            "`{written}` not flagged:\n{report}"
        );
    }
}

#[test]
fn module_wiring_only_in_module_adapters_fails_on_its_fixture() {
    // `wiring.rs` and the `module_*` adapter use the other module's wiring and are not flagged.
    let report = assert_rule_fails_on(
        "module-wiring-only-in-module-adapters",
        &[
            "crates/sample/src/application/services/session_counter.rs",
            "crates/sample/src/infrastructure/services/other_notifier.rs",
            "crates/sample/src/presentation/event_handlers/on_other_changed.rs",
        ],
    );
    let messages: Vec<String> = report
        .violations()
        .iter()
        .map(ToString::to_string)
        .collect();
    for written in ["other::wiring::OtherHandlers", "other::wiring", "other::*"] {
        assert!(
            messages
                .iter()
                .any(|message| message.contains(&format!("`{written}`"))),
            "`{written}` not flagged:\n{report}"
        );
    }
}

#[test]
fn composition_root_only_wires_fails_on_its_fixture() {
    // `main.rs` and `lib.rs` (`ExitCode`, a module's handlers), the listed `instance_lock.rs`
    // (`std::fs`) and the root's own Tauri commands are not flagged.
    let report = assert_rule_fails_on(
        "composition-root-only-wires",
        &[
            "apps/desktop/src-tauri/src/cache.rs",
            "apps/desktop/src-tauri/src/domain/mod.rs",
            "apps/desktop/src-tauri/src/domain/session.rs",
            "apps/desktop/src-tauri/src/refresh_roots_handler.rs",
            "apps/desktop/src-tauri/src/session_store.rs",
        ],
    );
    let messages: Vec<String> = report
        .violations()
        .iter()
        .map(ToString::to_string)
        .collect();
    for expected in [
        "`std::fs::write`",
        "`std::env::temp_dir`",
        "`RefreshRootsHandler`",
        "`RefreshRootsQuery`",
        "`SessionRepository`",
    ] {
        assert!(
            messages.iter().any(|message| message.contains(expected)),
            "{expected} not flagged:\n{report}"
        );
    }
}

#[test]
fn the_composition_root_is_scanned() {
    // 2 module files + the root's 10 files.
    let report = check_fixture("composition-root-only-wires");
    assert_eq!(report.files_scanned(), 12, "\n{report}");
}

/// A scratch copy of a tree whose `crates/sample/src/domain` cannot be listed (Unix modes; on
/// Windows nothing is locked and the test has nothing to observe).
struct UnreadableTree {
    root: PathBuf,
    locked: PathBuf,
}

impl UnreadableTree {
    fn new() -> std::io::Result<Self> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let root = std::env::temp_dir().join(format!(
            "arch-tests-unreadable-{}-{unique}",
            std::process::id()
        ));
        let src = root.join("crates/sample/src");
        // Built first, so a failure below still removes what was created.
        let tree = Self {
            locked: src.join("domain"),
            root,
        };
        std::fs::create_dir_all(&tree.locked)?;
        std::fs::write(src.join("lib.rs"), "mod domain;\n")?;
        std::fs::write(tree.locked.join("mod.rs"), "\n")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tree.locked, std::fs::Permissions::from_mode(0o000))?;
        }
        Ok(tree)
    }
}

impl Drop for UnreadableTree {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.locked, std::fs::Permissions::from_mode(0o755));
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: locks a folder with Unix modes; a Windows access list needs `unsafe` or a new crate"
)]
fn a_folder_that_cannot_be_read_is_reported_not_skipped() {
    let tree = UnreadableTree::new().expect("scratch tree with a locked folder");
    if std::fs::read_dir(&tree.locked).is_ok() {
        // Running with privileges that ignore permissions: nothing to observe.
        return;
    }
    let report = check_tree(&tree.root);
    let violations = report.violations();
    assert_eq!(violations.len(), 1, "\n{report}");
    assert_eq!(violations[0].rule(), "unreadable-folder");
    assert_eq!(violations[0].file(), "crates/sample/src/domain");
    assert_eq!(report.files_scanned(), 1, "\n{report}");
}

#[test]
fn a_missing_crates_folder_is_reported() {
    let report = check_fixture("no-crates-folder");
    let violations = report.violations();
    assert_eq!(violations.len(), 1, "\n{report}");
    assert_eq!(violations[0].rule(), "unreadable-folder");
    assert_eq!(violations[0].file(), "crates");
}
