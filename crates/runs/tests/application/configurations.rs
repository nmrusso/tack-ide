use runs::{
    DeleteRunConfigurationCommand, ListRunConfigurationsQuery, RunConfigurationView, RunEnvVarView,
    RunError, RunOriginView, RunPortView, SaveRunConfigurationCommand,
};

use crate::fakes::{Fixture, WORKTREE, fixture};

pub fn list(fixture: &Fixture, worktree: Option<&str>) -> Vec<RunConfigurationView> {
    fixture
        .handlers
        .list_run_configurations
        .handle(ListRunConfigurationsQuery {
            project_id: fixture.project.to_string(),
            worktree: worktree.map(str::to_owned),
        })
        .expect("listed")
}

pub fn keys(configurations: &[RunConfigurationView]) -> Vec<&str> {
    configurations.iter().map(|c| c.key.as_str()).collect()
}

fn save(
    fixture: &Fixture,
    key: Option<&str>,
    name: &str,
) -> Result<RunConfigurationView, RunError> {
    fixture
        .handlers
        .save_run_configuration
        .handle(SaveRunConfigurationCommand {
            project_id: fixture.project.to_string(),
            key: key.map(str::to_owned),
            name: name.to_owned(),
            command: "pnpm dev --port $PORT".to_owned(),
            cwd: "apps/web".to_owned(),
            env: vec![RunEnvVarView {
                name: "NODE_ENV".to_owned(),
                value: "development".to_owned(),
            }],
            port: Some(RunPortView {
                var: "PORT".to_owned(),
                default_port: 5173,
            }),
            url_pattern: None,
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn configurations_are_detected_in_the_worktree_s_files() {
    let fixture = fixture();
    fixture.sources.put(
        "package.json",
        r#"{"scripts": {"dev": "vite", "build": "vite build", "postinstall": "x"}}"#,
    );
    fixture.sources.put("pnpm-lock.yaml", "");
    fixture
        .sources
        .put("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    fixture
        .sources
        .put("crates/server/Cargo.toml", "[package]\nname = \"server\"\n");
    fixture
        .sources
        .put("crates/server/src/main.rs", "fn main() {}");
    fixture
        .sources
        .put("crates/lib/Cargo.toml", "[package]\nname = \"lib\"\n");
    fixture.sources.put("crates/lib/src/lib.rs", "");
    fixture
        .sources
        .put("Makefile", "serve:\n\tpython -m http.server\n");
    fixture.sources.put("compose.yaml", "services: {}\n");

    let configurations = list(&fixture, Some(WORKTREE));

    assert_eq!(
        keys(&configurations),
        [
            "package:dev",
            "package:build",
            "cargo:server/server",
            "make:serve",
            "compose:compose.yaml"
        ]
    );
    let dev = &configurations[0];
    assert_eq!(dev.command, "pnpm run dev");
    assert_eq!(dev.origin, RunOriginView::PackageScript);
    assert!(!dev.saved);
    assert_eq!(
        configurations[2].command,
        "cargo run -p server --bin server"
    );
    assert_eq!(configurations[4].origin, RunOriginView::DockerCompose);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_user_configuration_is_saved_and_listed_after_the_detected_ones() {
    let fixture = fixture();
    fixture
        .sources
        .put("package.json", r#"{"scripts": {"dev": "vite"}}"#);

    let saved = save(&fixture, None, " web ").expect("saved");

    assert!(saved.key.starts_with("user:"));
    assert_eq!(saved.name, "web");
    assert_eq!(saved.origin, RunOriginView::UserDefined);
    assert!(saved.saved);
    let configurations = list(&fixture, Some(WORKTREE));
    assert_eq!(keys(&configurations), ["package:dev", saved.key.as_str()]);
    assert_eq!(configurations[1], saved);
    assert_eq!(
        keys(&list(&fixture, None)),
        [saved.key.as_str()],
        "without a worktree, only the saved ones"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_saved_change_of_a_detected_configuration_stands_in_its_place_until_deleted() {
    let fixture = fixture();
    fixture.sources.put(
        "package.json",
        r#"{"scripts": {"dev": "vite", "lint": "eslint"}}"#,
    );

    let changed = save(&fixture, Some("package:dev"), "dev server").expect("saved");

    assert_eq!(changed.origin, RunOriginView::PackageScript);
    let configurations = list(&fixture, Some(WORKTREE));
    assert_eq!(keys(&configurations), ["package:dev", "package:lint"]);
    assert_eq!(configurations[0].name, "dev server");
    assert!(configurations[0].saved);

    fixture
        .handlers
        .delete_run_configuration
        .handle(DeleteRunConfigurationCommand {
            project_id: fixture.project.to_string(),
            key: "package:dev".to_owned(),
        })
        .expect("deleted");

    let configurations = list(&fixture, Some(WORKTREE));
    assert_eq!(configurations[0].name, "dev");
    assert!(!configurations[0].saved);
}

#[test]
fn a_detected_configuration_without_a_saved_change_cannot_be_deleted() {
    let fixture = fixture();
    let delete = |key: &str| {
        fixture
            .handlers
            .delete_run_configuration
            .handle(DeleteRunConfigurationCommand {
                project_id: fixture.project.to_string(),
                key: key.to_owned(),
            })
    };

    assert!(matches!(
        delete("package:dev"),
        Err(RunError::DetectedConfiguration(_))
    ));
    assert!(matches!(
        delete("user:nope"),
        Err(RunError::ConfigurationNotFound(_))
    ));
}

#[test]
fn a_configuration_breaking_a_rule_is_not_saved() {
    let fixture = fixture();

    let error = save(&fixture, None, "  ").expect_err("refused");

    assert!(matches!(error, RunError::InvalidConfiguration(_)));
    assert!(list(&fixture, None).is_empty());
    assert!(matches!(
        save(&fixture, Some("weird:x"), "x"),
        Err(RunError::InvalidId(_))
    ));
}

/// A pnpm monorepo: root scripts, two apps and a package, a dependency's own `package.json`.
fn with_monorepo(fixture: &Fixture) {
    fixture.sources.put(
        "package.json",
        r#"{"name": "mono", "scripts": {"dev": "turbo dev", "lint": "turbo lint"}}"#,
    );
    fixture.sources.put("pnpm-lock.yaml", "");
    fixture.sources.put(
        "pnpm-workspace.yaml",
        "# the workspace\npackages:\n  - 'apps/*'\n  - \"packages/*\"\n  - '!packages/legacy'\n",
    );
    fixture.sources.put("turbo.json", "{}");
    fixture.sources.put(
        "apps/web/package.json",
        r#"{"name": "@mono/web", "scripts": {"build": "next build", "dev": "next dev"}}"#,
    );
    fixture.sources.put(
        "apps/api/package.json",
        r#"{"scripts": {"start": "node server.js"}}"#,
    );
    fixture
        .sources
        .put("apps/docs/README.md", "no package here");
    fixture.sources.put(
        "packages/ui/package.json",
        r#"{"name": "@mono/ui", "scripts": {"storybook": "storybook dev"}}"#,
    );
    fixture.sources.put(
        "packages/legacy/package.json",
        r#"{"name": "legacy", "scripts": {"dev": "x"}}"#,
    );
    fixture.sources.put(
        "apps/web/node_modules/dep/package.json",
        r#"{"name": "dep", "scripts": {"dev": "x"}}"#,
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_monorepo_s_workspace_packages_are_listed_after_its_root_scripts() {
    let fixture = fixture();
    with_monorepo(&fixture);

    let configurations = list(&fixture, Some(WORKTREE));

    assert_eq!(
        keys(&configurations),
        [
            "package:dev",
            "package:lint",
            "package@apps/api:start",
            "package@apps/web:dev",
            "package@apps/web:build",
            "package@packages/ui:storybook",
        ]
    );
    let web_dev = &configurations[3];
    assert_eq!(web_dev.name, "@mono/web: dev");
    assert_eq!(web_dev.cwd, "apps/web");
    assert_eq!(web_dev.command, "pnpm run dev");
    assert_eq!(web_dev.origin, RunOriginView::PackageScript);
    assert_eq!(
        web_dev.port,
        Some(RunPortView {
            var: "PORT".to_owned(),
            default_port: 3000
        })
    );
    assert_eq!(
        configurations[2].name, "api: start",
        "no name: its folder's"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn package_json_workspaces_are_read_too() {
    let fixture = fixture();
    fixture.sources.put(
        "package.json",
        r#"{"workspaces": {"packages": ["services/**"]}, "scripts": {}}"#,
    );
    fixture.sources.put("yarn.lock", "");
    fixture.sources.put(
        "services/billing/worker/package.json",
        r#"{"name": "worker", "scripts": {"start": "node ."}}"#,
    );

    let configurations = list(&fixture, Some(WORKTREE));

    assert_eq!(
        keys(&configurations),
        ["package@services/billing/worker:start"]
    );
    assert_eq!(configurations[0].command, "yarn run start");
    assert_eq!(configurations[0].cwd, "services/billing/worker");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_turbo_repo_without_declared_workspaces_reads_apps_and_packages() {
    let fixture = fixture();
    fixture
        .sources
        .put("package.json", r#"{"scripts": {"dev": "turbo dev"}}"#);
    fixture.sources.put("turbo.json", "{}");
    fixture.sources.put(
        "apps/site/package.json",
        r#"{"scripts": {"dev": "astro dev"}}"#,
    );

    let configurations = list(&fixture, Some(WORKTREE));

    assert_eq!(
        keys(&configurations),
        ["package:dev", "package@apps/site:dev"]
    );
}
