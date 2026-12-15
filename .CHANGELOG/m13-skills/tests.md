# m13-skills — tests

| Scenario | Test file |
|---|---|
| Frontmatter parsed tolerantly (quoted, lists, blocks, nested, bad lines) | `crates/catalog/src/domain/model/frontmatter.rs` (unit) |
| Name, qualified name, description, invocation per kind and source | `crates/catalog/src/domain/model/catalog_item.rs` (unit) |
| Precedence: project over user, skill over command, both listed, plugins/Codex never collide | `crates/catalog/src/domain/model/catalog.rs` (unit), `crates/catalog/tests/application/list_catalog.rs` |
| List by source with search fields; roots allow-listed | `crates/catalog/tests/application/list_catalog.rs` |
| Read only listed items, as frontmatter + body | `crates/catalog/tests/application/read_catalog_item.rs`, `crates/catalog/tests/infrastructure/catalog_files.rs` |
| User / project / Codex layouts on a fake HOME | `crates/catalog/tests/infrastructure/catalog_files.rs` |
| Enabled plugins (installed_plugins.json + enabledPlugins layering), namespaced | `crates/catalog/tests/infrastructure/plugins.rs` |
| Live updates (`CatalogChanged`), a `.claude/` created later, unrelated files ignored | `crates/catalog/tests/application/watch_catalog.rs`, `crates/catalog/tests/infrastructure/watching.rs` |
| Watchers stopped on exit / page reload | `apps/desktop/src-tauri/tests/watchers_shutdown.rs` |
| Type into a session: bracketed paste, no submit, control chars dropped | `crates/sessions/src/domain/types/pasted_text.rs` (unit), `crates/sessions/tests/application/type_into_session.rs` |
| Only a running session takes input | `crates/sessions/src/domain/model/session.rs` (unit), `crates/sessions/tests/application/type_into_session.rs` |
| UI: Skills tab is the fourth right-panel tab and lists the active session's folder | `apps/desktop/ui/src/App.test.tsx` |
| UI: grouped by source with kind icons, search by name/description, overridden items marked | `apps/desktop/ui/src/catalog/components/SkillsPanel.test.tsx`, `apps/desktop/ui/src/catalog/store/catalogItems.test.ts` |
| UI: list follows the context (a worktree's own copies), live on `catalog-changed`, unwatched on unmount (StrictMode) | `apps/desktop/ui/src/catalog/components/SkillsPanel.test.tsx`, `apps/desktop/ui/src/catalog/store/catalogStore.test.ts` |
| UI: detail renders Markdown + frontmatter table; Open in editor only for project files; jump to the winner | `apps/desktop/ui/src/catalog/components/SkillsPanel.test.tsx` |
| UI: Use in session types `/name ` or the agent template (en/es), terminal takes the keyboard | `apps/desktop/ui/src/catalog/components/SkillsPanel.test.tsx` |
| UI: Use disabled with the reason (starting, not running, waiting, other CLI, not invocable); `inputRefused` worded | `apps/desktop/ui/src/catalog/store/catalogItems.test.ts`, `apps/desktop/ui/src/catalog/components/SkillsPanel.test.tsx`, `apps/desktop/ui/src/errorKinds.test.ts` |
| UI: palette "Skills & commands" group, Enter types into the active session, refusal says why | `apps/desktop/ui/src/sessions/components/CommandPalette.test.tsx` |
