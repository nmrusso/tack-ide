use test_support::unix::symlink;

use catalog::{
    CatalogCommandError, CatalogErrorKind, CatalogItemKindView, CatalogItemView, CatalogSourceView,
    ReadCatalogItemQuery,
};

use crate::support::{Fixture, list, module};

fn summary(items: &[CatalogItemView]) -> Vec<(CatalogSourceView, CatalogItemKindView, String)> {
    items
        .iter()
        .map(|item| (item.source.clone(), item.kind, item.qualified_name.clone()))
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_users_skills_commands_and_agents_are_found() {
    let fixture = Fixture::new();
    fixture.write_home(
        ".claude/skills/review/SKILL.md",
        "---\nname: review\ndescription: Reviews\n---\n",
    );
    fixture.write_home(".claude/skills/review/references/notes.md", "not a skill\n");
    // A folder without `SKILL.md` and hidden folders are no skills.
    fixture.write_home(".claude/skills/synced/abc/pdf/SKILL.md", "nested\n");
    fixture.write_home(".claude/skills/.trash/old/SKILL.md", "deleted\n");
    // A skill linked from elsewhere.
    fixture.write_home(
        ".agents/skills/linked/SKILL.md",
        "---\ndescription: Linked\n---\n",
    );
    symlink(
        fixture.home_path(".agents/skills/linked"),
        fixture.home_path(".claude/skills/linked"),
    )
    .expect("symlink");
    fixture.write_home(".claude/commands/deploy.md", "Deploy the app\n");
    fixture.write_home(
        ".claude/commands/frontend/component.md",
        "Make a component\n",
    );
    fixture.write_home(".claude/commands/notes.txt", "not a command\n");
    fixture.write_home(
        ".claude/agents/reviewer.md",
        "---\nname: code-reviewer\ndescription: Reviews code\n---\n",
    );

    let module = module(&fixture);
    let items = list(&module, None);

    assert_eq!(
        summary(&items),
        vec![
            (
                CatalogSourceView::User,
                CatalogItemKindView::Skill,
                "linked".to_owned()
            ),
            (
                CatalogSourceView::User,
                CatalogItemKindView::Skill,
                "review".to_owned()
            ),
            (
                CatalogSourceView::User,
                CatalogItemKindView::Command,
                "component".to_owned()
            ),
            (
                CatalogSourceView::User,
                CatalogItemKindView::Command,
                "deploy".to_owned()
            ),
            (
                CatalogSourceView::User,
                CatalogItemKindView::Agent,
                "code-reviewer".to_owned()
            ),
        ]
    );
    assert_eq!(items[0].description, "Linked");
    assert_eq!(
        items[1].path,
        fixture
            .home_path(".claude/skills/review/SKILL.md")
            .display()
            .to_string()
    );
    assert_eq!(items[3].description, "Deploy the app");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn users_skills_and_projects_commands_and_agents_win() {
    let fixture = Fixture::new();
    fixture.write_home(
        ".claude/skills/review/SKILL.md",
        "---\ndescription: Mine\n---\n",
    );
    fixture.write_home(".claude/agents/helper.md", "---\nname: helper\n---\n");
    fixture.write_project(
        ".claude/skills/review/SKILL.md",
        "---\ndescription: Team's\n---\n",
    );
    fixture.write_project(".claude/commands/ship.md", "Ship it\n");
    fixture.write_home(".claude/commands/ship.md", "My ship\n");
    fixture.write_project(".claude/agents/helper.md", "---\nname: helper\n---\n");
    fixture.write_project("AGENTS.md", "# Rules for Codex\n");

    let module = module(&fixture);
    let root = fixture.project_root();
    let items = list(&module, Some(&root));

    assert_eq!(
        summary(&items),
        vec![
            (
                CatalogSourceView::Project,
                CatalogItemKindView::Skill,
                "review".to_owned()
            ),
            (
                CatalogSourceView::Project,
                CatalogItemKindView::Command,
                "ship".to_owned()
            ),
            (
                CatalogSourceView::Project,
                CatalogItemKindView::Agent,
                "helper".to_owned()
            ),
            (
                CatalogSourceView::User,
                CatalogItemKindView::Skill,
                "review".to_owned()
            ),
            (
                CatalogSourceView::User,
                CatalogItemKindView::Command,
                "ship".to_owned()
            ),
            (
                CatalogSourceView::User,
                CatalogItemKindView::Agent,
                "helper".to_owned()
            ),
            (
                CatalogSourceView::Codex,
                CatalogItemKindView::Instructions,
                "AGENTS.md".to_owned()
            ),
        ]
    );
    let winners: Vec<_> = items
        .iter()
        .map(|item| item.shadowed_by.as_ref().map(|winner| winner.path.clone()))
        .collect();
    assert_eq!(
        winners,
        vec![
            Some(
                fixture
                    .home_path(".claude/skills/review/SKILL.md")
                    .display()
                    .to_string()
            ),
            None,
            None,
            None,
            Some(
                fixture
                    .project()
                    .join(".claude/commands/ship.md")
                    .display()
                    .to_string()
            ),
            Some(
                fixture
                    .project()
                    .join(".claude/agents/helper.md")
                    .display()
                    .to_string()
            ),
            None,
        ]
    );
    assert_eq!(items[6].description, "Rules for Codex");
    assert_eq!(items[6].invocation, None);
}

#[test]
fn codex_prompts_and_skills_are_found() {
    let fixture = Fixture::new();
    fixture.write_home(
        ".codex/prompts/draftpr.md",
        "---\ndescription: Draft a PR\n---\n",
    );
    fixture.write_home(
        ".codex/skills/mine/SKILL.md",
        "---\nname: mine\n---\nMine\n",
    );
    fixture.write_home(
        ".codex/skills/.system/imagegen/SKILL.md",
        "---\nname: imagegen\ndescription: Images\n---\n",
    );

    let module = module(&fixture);
    let items = list(&module, None);

    let found: Vec<_> = items
        .iter()
        .map(|item| {
            (
                item.kind,
                item.qualified_name.as_str(),
                item.invocation.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        found,
        vec![
            (CatalogItemKindView::Skill, "imagegen", Some("$imagegen ")),
            (CatalogItemKindView::Skill, "mine", Some("$mine ")),
            (
                CatalogItemKindView::Prompt,
                "prompts:draftpr",
                Some("/prompts:draftpr ")
            ),
        ]
    );
    assert!(
        items
            .iter()
            .all(|item| item.source == CatalogSourceView::Codex)
    );
}

#[test]
fn nothing_is_found_in_an_empty_home() {
    let fixture = Fixture::new();
    let module = module(&fixture);
    let root = fixture.project_root();
    assert!(list(&module, Some(&root)).is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_definition_is_listed_from_its_header_however_long_its_body() {
    let fixture = Fixture::new();
    let body = "Long reference text.\n".repeat(100_000);
    fixture.write_home(
        ".claude/commands/manual.md",
        &format!("---\nargument-hint: [topic]\n---\n# The manual\n{body}"),
    );
    fixture.write_home(".claude/commands/short.md", "Short one");
    let module = module(&fixture);

    let items = list(&module, None);

    assert_eq!(items[0].name, "manual");
    assert_eq!(items[0].description, "The manual");
    assert_eq!(items[0].frontmatter[0].value, "[topic]");
    assert_eq!(items[1].description, "Short one");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_listed_file_is_read_and_a_huge_one_is_refused() {
    let fixture = Fixture::new();
    fixture.write_home(
        ".claude/commands/fix.md",
        "---\nargument-hint: [issue]\n---\nFix issue $ARGUMENTS\n",
    );
    fixture.write_home(".claude/commands/huge.md", &"x".repeat(2 * 1024 * 1024));
    let module = module(&fixture);
    list(&module, None);

    let read = |path: &str| {
        module
            .handlers
            .read_catalog_item
            .handle(ReadCatalogItemQuery {
                path: path.to_owned(),
            })
    };
    let document = read(
        &fixture
            .home_path(".claude/commands/fix.md")
            .display()
            .to_string(),
    )
    .expect("read");
    assert_eq!(document.frontmatter[0].value, "[issue]");
    assert_eq!(document.body, "Fix issue $ARGUMENTS\n");

    let error = read(
        &fixture
            .home_path(".claude/commands/huge.md")
            .display()
            .to_string(),
    )
    .expect_err("too large");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::TooLarge
    );
    let error = read(
        &fixture
            .home_path(".claude/settings.json")
            .display()
            .to_string(),
    )
    .expect_err("not listed");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::NotListed
    );
}
