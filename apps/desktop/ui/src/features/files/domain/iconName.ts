import type { EntryKindView } from "@/bindings";
import { MATERIAL_ICONS } from "./materialIcons";

const lookup = (table: Readonly<Record<string, string>>, key: string): string | undefined =>
  Object.hasOwn(table, key) ? table[key] : undefined;

/** Longest known extension first: `a.test.tsx` → `test.tsx` before `tsx`. */
function byExtension(name: string): string | undefined {
  let dot = name.indexOf(".", 1);
  while (dot >= 0) {
    const icon = lookup(MATERIAL_ICONS.fileExtensions, name.slice(dot + 1));
    if (icon) return icon;
    dot = name.indexOf(".", dot + 1);
  }
  return undefined;
}

/**
 * The Material Icon Theme icon of an entry: exact name → extension → generic (TECHNICAL.md §5,
 * Icons). Fixed: it never depends on a theme.
 */
export function iconName(name: string, kind: EntryKindView, expanded = false): string {
  const lower = name.toLowerCase();
  if (kind === "directory") {
    if (expanded) return lookup(MATERIAL_ICONS.folderNamesExpanded, lower) ?? MATERIAL_ICONS.folderExpanded;
    return lookup(MATERIAL_ICONS.folderNames, lower) ?? MATERIAL_ICONS.folder;
  }
  return lookup(MATERIAL_ICONS.fileNames, lower) ?? byExtension(lower) ?? MATERIAL_ICONS.file;
}
