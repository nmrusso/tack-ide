/**
 * Public API of the catalog module, for other modules.
 *
 * - `usePaletteCatalog(context)`: the skills and commands the palette lists (in the work context given).
 * - `SkillsPanel`: the right panel's Skills tab, for the work context it is given.
 * - `typeItemIntoSession(item, sessionId)`: types an item's invocation into a session (`false` when
 *   refused; a toast says why).
 * - `CatalogKindIcon`, `sourceLabel(t, source)`: an item's kind icon and where it comes from.
 */
export type { CatalogItem } from "./domain/types";
export { CatalogKindIcon } from "./ui/components/CatalogKindIcon";
export { sourceLabel } from "./ui/components/describeCatalog";
export { typeItemIntoSession } from "./ui/actions/inSession";
export { usePaletteCatalog } from "./ui/hooks/usePaletteCatalog";
export { SkillsPanel } from "./ui/components/SkillsPanel";
