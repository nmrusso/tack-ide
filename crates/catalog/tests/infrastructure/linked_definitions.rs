//! Links under `.claude`: linked folders and files are found like any other, and however the
//! links lead back to the same place, each real folder is listed once and each real file
//! appears once, up to a cap.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use test_support::unix::symlink;

use catalog::{CatalogItemKindView, CatalogItemView};

use crate::support::{Fixture, list, module};

fn project_items(fixture: &Fixture) -> Vec<CatalogItemView> {
    let root = fixture.project_root();
    list(&module(fixture), Some(&root))
}

/// `(kind, path under the project's .claude)` of every item.
fn located(fixture: &Fixture, items: &[CatalogItemView]) -> Vec<(CatalogItemKindView, String)> {
    let folder = fixture.project().join(".claude");
    items
        .iter()
        .map(|item| {
            let path = PathBuf::from(&item.path);
            let relative = path.strip_prefix(&folder).expect("in the project");
            (item.kind, relative.display().to_string())
        })
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn link_loops_list_each_real_file_once() {
    for links in [1, 4, 16] {
        let fixture = Fixture::new();
        fixture.write_project(".claude/commands/deploy.md", "Deploy\n");
        fixture.write_project(".claude/commands/web/page.md", "Page\n");
        fixture.write_project(".claude/agents/reviewer.md", "Reviews\n");
        fixture.write_project(".claude/skills/SKILL.md", "Not in a skill's folder\n");
        fixture.write_project(".claude/skills/pdf/SKILL.md", "PDFs\n");
        for n in 0..links {
            for folder in ["commands", "commands/web", "agents", "skills"] {
                let folder = fixture.project().join(".claude").join(folder);
                symlink(".", folder.join(format!("a-loop-{n}"))).expect("link");
                symlink("..", folder.join(format!("up-{n}"))).expect("link");
            }
        }

        let items = project_items(&fixture);

        let real: BTreeSet<PathBuf> = items
            .iter()
            .map(|item| fs::canonicalize(&item.path).expect("real file"))
            .collect();
        assert_eq!(real.len(), items.len(), "{links} links: {items:#?}");
        let located = located(&fixture, &items);
        // By its own path and as what it is there, never as what a link makes of it.
        for (kind, path) in [
            (CatalogItemKindView::Command, "commands/deploy.md"),
            (CatalogItemKindView::Command, "commands/web/page.md"),
            (CatalogItemKindView::Agent, "agents/reviewer.md"),
            (CatalogItemKindView::Skill, "skills/pdf/SKILL.md"),
        ] {
            assert!(
                located.contains(&(kind, path.to_owned())),
                "{path} with {links} links: {located:#?}"
            );
        }
        // The only other file there is: `skills/SKILL.md`, through a link.
        assert_eq!(items.len(), 5, "{located:#?}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn linked_folders_and_files_are_found() {
    let fixture = Fixture::new();
    let shared = |relative: &str, text: &str| fixture.scratch.write(relative, text);
    shared("shared/skills/pdf/SKILL.md", "PDFs\n");
    shared("shared/commands/git/commit.md", "Commit\n");
    shared("shared/agents/reviewer.md", "Reviews\n");
    shared("shared/one.md", "One\n");
    let shared = fixture.scratch.path().join("shared");
    let claude = fixture.project().join(".claude");
    fs::create_dir_all(claude.join("commands")).expect("commands");
    fs::create_dir_all(claude.join("agents")).expect("agents");
    // A whole folder, a folder inside one, and a file.
    symlink(shared.join("skills"), claude.join("skills")).expect("link");
    symlink(shared.join("commands"), claude.join("commands/team")).expect("link");
    symlink(shared.join("agents"), claude.join("agents/team")).expect("link");
    symlink(shared.join("one.md"), claude.join("commands/one.md")).expect("link");

    let items = project_items(&fixture);

    assert_eq!(
        located(&fixture, &items),
        [
            (CatalogItemKindView::Skill, "skills/pdf/SKILL.md".to_owned()),
            (
                CatalogItemKindView::Command,
                "commands/team/git/commit.md".to_owned()
            ),
            (CatalogItemKindView::Command, "commands/one.md".to_owned()),
            (
                CatalogItemKindView::Agent,
                "agents/team/reviewer.md".to_owned()
            ),
        ]
    );
}

#[test]
fn the_same_file_linked_from_two_sources_is_in_both() {
    let fixture = Fixture::new();
    fixture.write_home(".claude/skills/pdf/SKILL.md", "PDFs\n");
    fs::create_dir_all(fixture.project().join(".claude")).expect("folder");
    symlink(
        fixture.home_path(".claude/skills"),
        fixture.project().join(".claude/skills"),
    )
    .expect("link");

    assert_eq!(project_items(&fixture).len(), 2);
}

#[test]
fn a_source_lists_a_bounded_number_of_definitions() {
    let fixture = Fixture::new();
    for n in 0..2_100 {
        fixture.write_project(&format!(".claude/commands/c{n}.md"), "");
    }
    fixture.write_home(".claude/commands/mine.md", "Mine\n");

    let items = project_items(&fixture);

    // The project's cap leaves the user's alone.
    assert_eq!(items.len(), 2_001);
    assert!(items.iter().any(|item| item.name == "mine"));
}

#[test]
fn a_link_to_a_large_tree_is_followed_through_a_bounded_number_of_folders() {
    let fixture = Fixture::new();
    for n in 0..2_100 {
        fixture.scratch.write(&format!("large/d{n}/{n}.md"), "");
    }
    fixture.write_project(".claude/commands/mine.md", "Mine\n");
    symlink(
        fixture.scratch.path().join("large"),
        fixture.project().join(".claude/commands/all"),
    )
    .expect("link");

    let items = project_items(&fixture);

    // 2,000 folders: the source's own, the link's and those under it, one definition in each.
    assert_eq!(items.len(), 1_999);
    assert!(items.iter().any(|item| item.name == "mine"));
}
