use catalog::{CatalogItemKindView, CatalogSourceView};

use crate::support::{Fixture, list, module};

/// Three plugins installed for the user (one enabled, one disabled, one enabled only by the
/// project) and one installed for the project alone.
fn installed(fixture: &Fixture) {
    let cache = fixture.home_path(".claude/plugins/cache");
    let project = fixture.project_root();
    fixture.write_home(
        ".claude/plugins/installed_plugins.json",
        &format!(
            r#"{{
  "version": 2,
  "plugins": {{
    "slack@official": [
      {{ "scope": "user", "installPath": "{cache}/official/slack/1.4.1", "version": "1.4.1" }},
      {{ "scope": "user", "installPath": "{cache}/official/slack/1.9.0", "version": "1.9.0", "unknown": [1] }}
    ],
    "off@official": [ {{ "scope": "user", "installPath": "{cache}/official/off/1.0.0" }} ],
    "team@company": [ {{ "scope": "user", "installPath": "{cache}/company/team/2.0.0" }} ],
    "local@company": [ {{ "scope": "local", "projectPath": "{project}", "installPath": "{cache}/company/local/0.1.0" }} ],
    "broken@x": [ {{ "scope": "user" }} ]
  }}
}}"#,
            cache = cache.display()
        ),
    );
    fixture.write_home(
        ".claude/settings.json",
        r#"{ "model": "opus", "enabledPlugins": { "slack@official": true, "off@official": false, "local@company": true, "broken@x": true } }"#,
    );
    fixture.write_project(
        ".claude/settings.local.json",
        r#"{ "enabledPlugins": { "team@company": true } }"#,
    );
    let plugin = |relative: &str, text: &str| {
        fixture.write_home(&format!(".claude/plugins/cache/{relative}"), text);
    };
    plugin("official/slack/1.4.1/commands/old.md", "Old version\n");
    plugin(
        "official/slack/1.9.0/commands/standup.md",
        "---\ndescription: Standup\n---\n",
    );
    plugin(
        "official/slack/1.9.0/skills/block-kit/SKILL.md",
        "---\nname: block-kit\n---\n",
    );
    plugin("official/slack/1.9.0/.claude-plugin/plugin.json", "{}");
    plugin("official/off/1.0.0/commands/nope.md", "Disabled\n");
    plugin(
        "company/team/2.0.0/agents/analyst.md",
        "---\nname: analyst\n---\n",
    );
    plugin("company/local/0.1.0/commands/here.md", "Only here\n");
}

fn plugin_items(items: &[catalog::CatalogItemView]) -> Vec<(String, CatalogItemKindView, String)> {
    items
        .iter()
        .filter_map(|item| match &item.source {
            CatalogSourceView::Plugin { name } => {
                Some((name.clone(), item.kind, item.qualified_name.clone()))
            }
            _ => None,
        })
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn enabled_plugins_are_listed_namespaced_from_their_latest_install() {
    let fixture = Fixture::new();
    installed(&fixture);
    let module = module(&fixture);

    assert_eq!(
        plugin_items(&list(&module, None)),
        vec![
            (
                "slack".to_owned(),
                CatalogItemKindView::Skill,
                "slack:block-kit".to_owned()
            ),
            (
                "slack".to_owned(),
                CatalogItemKindView::Command,
                "slack:standup".to_owned()
            )
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_project_enables_its_own_plugins_and_sees_its_local_installs() {
    let fixture = Fixture::new();
    installed(&fixture);
    let module = module(&fixture);
    let root = fixture.project_root();

    let items = list(&module, Some(&root));

    assert_eq!(
        plugin_items(&items),
        vec![
            (
                "local".to_owned(),
                CatalogItemKindView::Command,
                "local:here".to_owned()
            ),
            (
                "slack".to_owned(),
                CatalogItemKindView::Skill,
                "slack:block-kit".to_owned()
            ),
            (
                "slack".to_owned(),
                CatalogItemKindView::Command,
                "slack:standup".to_owned()
            ),
            (
                "team".to_owned(),
                CatalogItemKindView::Agent,
                "team:analyst".to_owned()
            ),
        ]
    );
    let standup = items
        .iter()
        .find(|item| item.qualified_name == "slack:standup")
        .expect("standup");
    assert_eq!(standup.invocation.as_deref(), Some("/slack:standup "));
}

#[test]
fn unreadable_plugin_metadata_lists_no_plugin_and_everything_else() {
    let fixture = Fixture::new();
    installed(&fixture);
    fixture.write_home(".claude/plugins/installed_plugins.json", "{ not json");
    fixture.write_home(".claude/commands/mine.md", "Mine\n");
    let module = module(&fixture);

    let items = list(&module, None);

    assert!(plugin_items(&items).is_empty());
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "mine");
}
