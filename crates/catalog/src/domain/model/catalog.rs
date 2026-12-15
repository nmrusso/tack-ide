use std::collections::HashMap;

use crate::domain::model::catalog_item::CatalogItem;

/// Everything available to a session, in display order (by source: project, user, plugins,
/// Codex; then kind and name), with every definition another one overrides marked.
///
/// Precedence (`CatalogItem::precedence`), as Claude Code's docs resolve a name: skills and
/// commands share one namespace (both are `/<name>`), agents have their own. A skill wins over
/// a command; between skills the user's wins over the project's; between commands the
/// project's wins (Claude reports that clash as a conflict; unverified); between agents the
/// project's wins over the user's. Plugin items are namespaced (`plugin:name`) and Codex has
/// its own namespaces, so they never shadow Claude's. Both definitions are kept: the losing one
/// is marked with the winner.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalog {
    items: Vec<CatalogItem>,
}

impl Catalog {
    pub fn new(mut items: Vec<CatalogItem>) -> Self {
        items.sort_by(|a, b| {
            (
                a.source().display_order(),
                a.source(),
                a.kind().rank(),
                a.name(),
                a.path(),
            )
                .cmp(&(
                    b.source().display_order(),
                    b.source(),
                    b.kind().rank(),
                    b.name(),
                    b.path(),
                ))
        });
        let mut winners: HashMap<(bool, u8, String), usize> = HashMap::new();
        for (index, item) in items.iter().enumerate() {
            let Some((codex, namespace, name)) = item.namespace_key() else {
                continue;
            };
            winners
                .entry((codex, namespace, name.to_owned()))
                .and_modify(|winner| {
                    if item.precedence() < items[*winner].precedence() {
                        *winner = index;
                    }
                })
                .or_insert(index);
        }
        let shadowings: Vec<_> = items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let (codex, namespace, name) = item.namespace_key()?;
                let winner = winners[&(codex, namespace, name.to_owned())];
                (winner != index).then(|| (index, items[winner].as_shadowing()))
            })
            .collect();
        for (index, shadowing) in shadowings {
            items[index].shadow(shadowing);
        }
        Self { items }
    }

    pub fn items(&self) -> &[CatalogItem] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::types::catalog_file::CatalogFile;
    use crate::domain::types::catalog_item_kind::CatalogItemKind;
    use crate::domain::types::catalog_source::CatalogSource;

    fn item(kind: CatalogItemKind, source: CatalogSource, name: &str, path: &str) -> CatalogItem {
        CatalogItem::from_file(
            CatalogFile {
                kind,
                source,
                path: PathBuf::from(path),
                default_name: name.to_owned(),
            },
            "",
        )
    }

    fn summary(catalog: &Catalog) -> Vec<(String, String, Option<String>)> {
        catalog
            .items()
            .iter()
            .map(|item| {
                (
                    item.source().to_string(),
                    item.qualified_name().to_owned(),
                    item.shadowed_by()
                        .map(|winner| winner.path.display().to_string()),
                )
            })
            .collect()
    }

    fn shadowed(catalog: &Catalog) -> Vec<(String, String)> {
        catalog
            .items()
            .iter()
            .filter_map(|item| {
                Some((
                    item.path().display().to_string(),
                    item.shadowed_by()?.path.display().to_string(),
                ))
            })
            .collect()
    }

    #[test]
    fn a_users_skill_wins_over_the_projects_and_both_are_kept() {
        let catalog = Catalog::new(vec![
            item(
                CatalogItemKind::Skill,
                CatalogSource::Project,
                "review",
                "/p/skills/review/SKILL.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::User,
                "review",
                "/u/skills/review/SKILL.md",
            ),
        ]);
        assert_eq!(
            summary(&catalog),
            vec![
                (
                    "project".to_owned(),
                    "review".to_owned(),
                    Some("/u/skills/review/SKILL.md".to_owned())
                ),
                ("user".to_owned(), "review".to_owned(), None),
            ]
        );
    }

    #[test]
    fn a_projects_command_wins_over_the_users() {
        let catalog = Catalog::new(vec![
            item(
                CatalogItemKind::Command,
                CatalogSource::User,
                "ship",
                "/u/commands/ship.md",
            ),
            item(
                CatalogItemKind::Command,
                CatalogSource::Project,
                "ship",
                "/p/commands/ship.md",
            ),
        ]);
        assert_eq!(
            shadowed(&catalog),
            vec![(
                "/u/commands/ship.md".to_owned(),
                "/p/commands/ship.md".to_owned()
            )]
        );
    }

    #[test]
    fn a_skill_wins_over_a_command_of_the_same_name_from_any_source() {
        let catalog = Catalog::new(vec![
            item(
                CatalogItemKind::Command,
                CatalogSource::User,
                "deploy",
                "/u/commands/deploy.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::User,
                "deploy",
                "/u/skills/deploy/SKILL.md",
            ),
            item(
                CatalogItemKind::Command,
                CatalogSource::Project,
                "ship",
                "/p/commands/ship.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::User,
                "ship",
                "/u/skills/ship/SKILL.md",
            ),
        ]);
        assert_eq!(
            shadowed(&catalog),
            vec![
                (
                    "/p/commands/ship.md".to_owned(),
                    "/u/skills/ship/SKILL.md".to_owned()
                ),
                (
                    "/u/commands/deploy.md".to_owned(),
                    "/u/skills/deploy/SKILL.md".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_projects_agent_wins_over_the_users_and_agents_do_not_compete_with_skills() {
        let catalog = Catalog::new(vec![
            item(
                CatalogItemKind::Agent,
                CatalogSource::User,
                "review",
                "/u/agents/review.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::Project,
                "review",
                "/p/skills/review/SKILL.md",
            ),
            item(
                CatalogItemKind::Agent,
                CatalogSource::Project,
                "review",
                "/p/agents/review.md",
            ),
        ]);
        assert_eq!(
            shadowed(&catalog),
            vec![(
                "/u/agents/review.md".to_owned(),
                "/p/agents/review.md".to_owned()
            )]
        );
    }

    #[test]
    fn plugins_and_codex_never_shadow_claude_definitions() {
        let catalog = Catalog::new(vec![
            item(
                CatalogItemKind::Skill,
                CatalogSource::Plugin("p".to_owned()),
                "review",
                "/c/p/skills/review/SKILL.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::Codex,
                "review",
                "/x/skills/review/SKILL.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::User,
                "review",
                "/u/skills/review/SKILL.md",
            ),
            item(
                CatalogItemKind::Instructions,
                CatalogSource::Codex,
                "AGENTS.md",
                "/p/AGENTS.md",
            ),
        ]);
        assert!(catalog.items().iter().all(|item| !item.is_shadowed()));
    }

    #[test]
    fn items_are_ordered_by_source_then_kind_then_name() {
        let catalog = Catalog::new(vec![
            item(
                CatalogItemKind::Prompt,
                CatalogSource::Codex,
                "z",
                "/x/prompts/z.md",
            ),
            item(
                CatalogItemKind::Agent,
                CatalogSource::User,
                "a",
                "/u/agents/a.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::Plugin("b".to_owned()),
                "s",
                "/c/b/s/SKILL.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::Plugin("a".to_owned()),
                "s",
                "/c/a/s/SKILL.md",
            ),
            item(
                CatalogItemKind::Command,
                CatalogSource::User,
                "b",
                "/u/commands/b.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::User,
                "c",
                "/u/skills/c/SKILL.md",
            ),
            item(
                CatalogItemKind::Skill,
                CatalogSource::Project,
                "y",
                "/p/skills/y/SKILL.md",
            ),
        ]);
        let names: Vec<_> = catalog
            .items()
            .iter()
            .map(CatalogItem::qualified_name)
            .collect();
        assert_eq!(names, vec!["y", "c", "b", "a", "a:s", "b:s", "prompts:z"]);
    }
}
