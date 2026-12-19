use std::path::PathBuf;
use std::sync::Arc;

use catalog::{
    CatalogCommandError, CatalogErrorKind, CatalogItemKind, CatalogItemKindView, CatalogSource,
    CatalogSourceView, FrontmatterEntryView, ListCatalogQuery, ShadowingView,
};

use crate::fakes::{FixedRoots, module};

const ROOT: &str = "/code/app";

fn list(root: Option<&str>) -> ListCatalogQuery {
    ListCatalogQuery {
        root: root.map(str::to_owned),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_every_source_in_order_with_names_descriptions_and_invocations() {
    let module = module();
    let sources = &module.sources;
    sources.add(
        None,
        CatalogItemKind::Prompt,
        CatalogSource::Codex,
        "/home/u/.codex/prompts/draft.md",
        "draft",
        "Draft a PR description\n",
    );
    sources.add(
        None,
        CatalogItemKind::Command,
        CatalogSource::Plugin("slack".to_owned()),
        "/plugins/slack/commands/standup.md",
        "standup",
        "---\ndescription: Standup update\nargument-hint: [channel]\n---\nBody\n",
    );
    sources.add(
        None,
        CatalogItemKind::Agent,
        CatalogSource::User,
        "/home/u/.claude/agents/reviewer.md",
        "reviewer",
        "---\nname: code-reviewer\ndescription: Reviews diffs\ntools: [Read, Grep]\n---\n",
    );
    sources.add(
        Some(ROOT),
        CatalogItemKind::Skill,
        CatalogSource::Project,
        "/code/app/.claude/skills/arch-check/SKILL.md",
        "arch-check",
        "---\nname: arch-check\ndescription: Runs the gate\n---\n# Arch check\n",
    );

    let items = module
        .handlers
        .list_catalog
        .handle(list(Some(ROOT)))
        .expect("listed");

    let summary: Vec<_> = items
        .iter()
        .map(|item| {
            (
                item.qualified_name.as_str(),
                item.description.as_str(),
                item.invocation.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            ("arch-check", "Runs the gate", Some("/arch-check ")),
            ("code-reviewer", "Reviews diffs", None),
            ("slack:standup", "Standup update", Some("/slack:standup ")),
            (
                "prompts:draft",
                "Draft a PR description",
                Some("/prompts:draft ")
            ),
        ]
    );
    assert_eq!(items[0].source, CatalogSourceView::Project);
    assert_eq!(items[0].kind, CatalogItemKindView::Skill);
    assert_eq!(
        items[0].path,
        "/code/app/.claude/skills/arch-check/SKILL.md"
    );
    assert_eq!(
        items[2].source,
        CatalogSourceView::Plugin {
            name: "slack".to_owned()
        }
    );
    assert_eq!(items[2].name, "standup");
    assert_eq!(
        items[2].frontmatter,
        vec![
            FrontmatterEntryView {
                key: "description".to_owned(),
                value: "Standup update".to_owned()
            },
            FrontmatterEntryView {
                key: "argument-hint".to_owned(),
                value: "[channel]".to_owned()
            },
        ]
    );
    assert_eq!(items[3].source, CatalogSourceView::Codex);
}

#[test]
fn without_a_root_only_the_users_plugins_and_codex_are_listed() {
    let module = module();
    module.sources.add(
        Some(ROOT),
        CatalogItemKind::Skill,
        CatalogSource::Project,
        "/code/app/.claude/skills/a/SKILL.md",
        "a",
        "",
    );
    module.sources.add(
        None,
        CatalogItemKind::Skill,
        CatalogSource::User,
        "/home/u/.claude/skills/b/SKILL.md",
        "b",
        "",
    );
    let items = module
        .handlers
        .list_catalog
        .handle(list(None))
        .expect("listed");
    let names: Vec<_> = items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, vec!["b"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_skill_in_both_project_and_user_is_listed_twice_with_the_users_winning() {
    let module = module();
    module.sources.add(
        None,
        CatalogItemKind::Skill,
        CatalogSource::User,
        "/home/u/.claude/skills/review/SKILL.md",
        "review",
        "---\ndescription: User review\n---\n",
    );
    module.sources.add(
        Some(ROOT),
        CatalogItemKind::Skill,
        CatalogSource::Project,
        "/code/app/.claude/skills/review/SKILL.md",
        "review",
        "---\ndescription: Project review\n---\n",
    );
    let items = module
        .handlers
        .list_catalog
        .handle(list(Some(ROOT)))
        .expect("listed");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].description, "Project review");
    assert_eq!(
        items[0].shadowed_by,
        Some(ShadowingView {
            source: CatalogSourceView::User,
            kind: CatalogItemKindView::Skill,
            path: "/home/u/.claude/skills/review/SKILL.md".to_owned(),
        })
    );
    assert_eq!(items[1].description, "User review");
    assert_eq!(items[1].shadowed_by, None);
}

#[test]
fn an_unreadable_file_is_still_listed_by_its_location() {
    let module = module();
    module.sources.add(
        None,
        CatalogItemKind::Command,
        CatalogSource::User,
        "/home/u/.claude/commands/gone.md",
        "gone",
        "",
    );
    module
        .sources
        .remove_text("/home/u/.claude/commands/gone.md");
    let items = module
        .handlers
        .list_catalog
        .handle(list(None))
        .expect("listed");
    assert_eq!(items[0].name, "gone");
    assert_eq!(items[0].description, "");
}

#[test]
fn a_listing_reads_only_each_definition_s_header() {
    let module = module();
    let skill = "/home/u/.claude/skills/review/SKILL.md";
    module.sources.add(
        None,
        CatalogItemKind::Skill,
        CatalogSource::User,
        skill,
        "review",
        "---\ndescription: Reviews a PR\n---\nBody\n",
    );

    let items = module
        .handlers
        .list_catalog
        .handle(list(None))
        .expect("listed");

    assert_eq!(items[0].description, "Reviews a PR");
    assert_eq!(
        *module.sources.header_reads.lock().expect("lock"),
        [PathBuf::from(skill)]
    );
    assert!(module.sources.whole_reads.lock().expect("lock").is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_relative_or_unknown_root_is_refused() {
    let module = module();
    let error = module
        .handlers
        .list_catalog
        .handle(list(Some("code/app")))
        .expect_err("relative");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::InvalidInput
    );

    module
        .handlers
        .restrict_roots_to(Arc::new(FixedRoots(vec![ROOT.into()])));
    let error = module
        .handlers
        .list_catalog
        .handle(list(Some("/elsewhere")))
        .expect_err("unknown");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::UnknownRoot
    );
    module
        .handlers
        .list_catalog
        .handle(list(Some(ROOT)))
        .expect("known root");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_root_is_normalized_and_never_climbs() {
    let module = module();
    module
        .handlers
        .restrict_roots_to(Arc::new(FixedRoots(vec![ROOT.into()])));
    module
        .handlers
        .list_catalog
        .handle(list(Some(&format!("{ROOT}/./"))))
        .expect("the known root, spelled differently");

    for (root, reason) in [
        (format!("{ROOT}/.."), "must not contain `..`"),
        (format!("{ROOT}\0"), "must not contain control characters"),
    ] {
        let error = CatalogCommandError::from(
            module
                .handlers
                .list_catalog
                .handle(list(Some(&root)))
                .expect_err("refused"),
        );
        assert_eq!(error.kind, CatalogErrorKind::InvalidInput, "{root:?}");
        assert!(
            error.message.contains(reason),
            "{root:?}: {}",
            error.message
        );
    }
}
