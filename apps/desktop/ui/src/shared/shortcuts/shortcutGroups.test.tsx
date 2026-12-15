import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { i18n } from "@/shared/i18n";
import {
  SHORTCUTS,
  SHORTCUT_SCOPES,
  groupShortcutsByScope,
  resetShortcutOverrides,
  setShortcutOverrides,
  shortcutLabel,
  useShortcutGroups,
  type Shortcut,
} from "./index";

afterEach(() => {
  resetShortcutOverrides();
});

const label = (shortcut: Shortcut) => shortcutLabel(i18n.t, shortcut);
const ids = (groups: ReturnType<typeof groupShortcutsByScope>) => groups.flatMap((g) => g.shortcuts.map((s) => s.id));

describe("shortcuts grouped by scope (the F1 sheet and Settings → Keyboard)", () => {
  it("lists every shortcut once, scopes in their order, the registry's order inside each", () => {
    const groups = groupShortcutsByScope("", label);

    const scopes = groups.map((group) => group.scope);
    expect(scopes).toEqual(SHORTCUT_SCOPES.filter((scope) => SHORTCUTS.some((s) => s.scope === scope)));
    expect(ids(groups)).toEqual(scopedOrder());
    for (const group of groups) expect(group.shortcuts.every((s) => s.scope === group.scope)).toBe(true);
  });

  it("keeps the shortcuts whose name contains the query, ignoring case and spaces around it", () => {
    const groups = groupShortcutsByScope("  PALETTE / find ", label);

    expect(ids(groups)).toEqual(["palette.open"]);
    expect(groups.map((group) => group.scope)).toEqual(["global"]);
  });

  it("matches the keys an action answers to now, user changes included", () => {
    expect(ids(groupShortcutsByScope("ctrl+shift+k", label))).toContain("palette.open");

    setShortcutOverrides({ "palette.open": ["F9"] });

    expect(ids(groupShortcutsByScope("ctrl+shift+k", label))).not.toContain("palette.open");
    expect(ids(groupShortcutsByScope("f9", label))).toEqual(["palette.open"]);
  });

  it("leaves out every scope when nothing matches", () => {
    expect(groupShortcutsByScope("no such action", label)).toEqual([]);
  });

  it("as a hook: translated names, and it follows binding changes", () => {
    const { result } = renderHook(() => useShortcutGroups("f9"));
    expect(result.current).toEqual([]);

    act(() => {
      setShortcutOverrides({ "palette.open": ["F9"] });
    });

    expect(ids(result.current)).toEqual(["palette.open"]);
  });
});

/** Every shortcut id, scope by scope. */
function scopedOrder(): string[] {
  return SHORTCUT_SCOPES.flatMap((scope) => SHORTCUTS.filter((s) => s.scope === scope).map((s) => s.id));
}
