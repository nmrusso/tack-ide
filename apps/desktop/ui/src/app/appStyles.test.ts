import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { PAGE_BACKGROUND } from "@/shared/lib/colorScheme";
import { contrast, srgbOf, tint } from "@/shared/testing/contrast";

// The app's stylesheet as written (the tests run without CSS processing).
const css = readFileSync(resolve(import.meta.dirname, "../index.css"), "utf8");
const tokensCss = readFileSync(resolve(import.meta.dirname, "../shared/lib/codemirror/tokens.css"), "utf8");
const markdownCss = readFileSync(resolve(import.meta.dirname, "../shared/ui/organisms/markdown.css"), "utf8");
const sourceRoot = resolve(import.meta.dirname, "..");

/** The declarations of the first rule whose selector list is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&").replace(/\s+/g, "\\s+");
  const match = new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(css);
  if (!match?.[1]) throw new Error(`no rule for ${selector}`);
  return match[1];
}

/** A custom property's value in a block of declarations. */
const token = (block: string, name: string) => new RegExp(`--${name}:\\s*([^;]+);`).exec(block)?.[1];

/** An opaque color token of a block, as sRGB. */
function color(block: string, name: string): number[] {
  const value = token(block, name);
  if (value === undefined) throw new Error(`no --${name}`);
  return srgbOf(value);
}

/** Every source file under `dir` (tests excluded), relative to the UI source root. */
function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sources(path);
    return /\.(tsx?|css)$/.test(entry.name) && !/\.test\.tsx?$/.test(entry.name) ? [relative(sourceRoot, path)] : [];
  });
}

/** Tailwind palette steps of any hue; colours come from the theme tokens instead, which each theme sets. */
const RAW_COLOUR =
  /\b(?:red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose|slate|gray|zinc|neutral|stone)-(?:50|[1-9]00|950)\b/;

describe("app styles", () => {
  it("never scrolls the document: only the panes inside do", () => {
    const root = rule("html,\n  body,\n  #root");
    expect(root).toMatch(/overflow:\s*hidden/);
    expect(root).toMatch(/overscroll-behavior:\s*none/);
  });

  it("lets a pane's header shrink to the pane, so its actions never leave it", () => {
    const header = rule(
      ".dockview-theme-app .dv-tabs-and-actions-container.dv-single-tab.dv-full-width-single-tab .dv-scrollable,\n" +
        ".dockview-theme-app .dv-tabs-and-actions-container.dv-single-tab.dv-full-width-single-tab .dv-tabs-container,\n" +
        ".dockview-theme-app .dv-tabs-and-actions-container.dv-single-tab.dv-full-width-single-tab .dv-tab",
    );
    expect(header).toMatch(/min-width:\s*0/);
    expect(header).toMatch(/flex-shrink:\s*1/);
  });

  it("defines the panel colors (tab indicator, section tints, row stripes) for light and dark", () => {
    const names = [
      "tab-indicator",
      "tab-active",
      "row-alt",
      ...["amber", "blue", "violet", "green", "teal", "rose", "slate"].map((tone) => `section-${tone}`),
    ];
    for (const block of [rule(":root"), rule(".dark")]) {
      for (const name of names) expect(token(block, name), name).toBeDefined();
    }
    expect(rule("[data-zebra] > li:nth-child(even)")).toMatch(/background-color:\s*var\(--row-alt\)/);
  });

  it("defines the warning and success colors for light and dark, readable (WCAG AA) on every surface", () => {
    expect(css).toMatch(/--color-warning:\s*var\(--warning\);/);
    expect(css).toMatch(/--color-success:\s*var\(--success\);/);
    for (const block of [rule(":root"), rule(".dark")]) {
      for (const status of ["warning", "success"]) {
        const text = color(block, status);
        for (const surface of ["background", "card", "popover", "sidebar"]) {
          const ground = color(block, surface);
          // Text on the surface, and on a chip tinted with the color itself (up to a hover's 25 %).
          expect(contrast(text, ground), `${status} on ${surface}`).toBeGreaterThanOrEqual(4.5);
          expect(contrast(text, tint(text, 0.25, ground)), `${status} on its tint over ${surface}`).toBeGreaterThanOrEqual(4.5);
        }
      }
    }
  });

  it("takes colors from the theme tokens, never from the raw palette", () => {
    const raw = sources(sourceRoot).filter((file) => RAW_COLOUR.test(readFileSync(join(sourceRoot, file), "utf8")));
    expect(raw).toEqual([]);
  });

  it("gives the window and the terminals the page's background", () => {
    for (const [scheme, block] of [["light", rule(":root")], ["dark", rule(".dark")]] as const) {
      const page = color(block, "background");
      srgbOf(PAGE_BACKGROUND[scheme]).forEach((channel, index) => {
        expect(Math.abs(channel - (page[index] ?? 0)), scheme).toBeLessThan(1 / 255);
      });
    }
  });

  it("tells the webview each theme's scheme, for scroll bars and native controls (S19)", () => {
    expect(rule(":root")).toMatch(/color-scheme:\s*light;/);
    expect(rule(".dark")).toMatch(/color-scheme:\s*dark;/);
    expect(rule(".dockview-theme-app")).not.toMatch(/color-scheme/);
  });
});

describe("the light theme (S21)", () => {
  const light = rule(":root");
  const get = (name: string) => color(light, name);
  /** Everything text sits on: the surfaces, a hovered or chosen row, a tab in front, a striped row. */
  const surfaces: Record<string, number[]> = {
    ...Object.fromEntries(["background", "card", "popover", "sidebar", "muted", "secondary", "accent"].map((name) => [name, get(name)])),
    "tab-active": tint([0, 0, 0], 0.07, get("sidebar")),
    "row-alt": tint([0, 0, 0], 0.035, get("sidebar")),
  };

  it("takes the tab and row tints the surfaces above assume", () => {
    expect(token(light, "tab-active")).toBe("oklch(0 0 0 / 7%)");
    expect(token(light, "row-alt")).toBe("oklch(0 0 0 / 3.5%)");
  });

  it.each([
    "foreground",
    "muted-foreground",
    "destructive",
    "warning",
    "success",
    "info",
    "merged",
    "git-added",
    "git-modified",
    "git-conflicted",
    "git-deleted",
    "usage-high",
    "usage-critical",
    "section-blue",
  ])("%s reads on every surface (4.5:1)", (name) => {
    for (const [surface, ground] of Object.entries(surfaces)) {
      expect(contrast(get(name), ground), `${name} on ${surface}`).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each(["destructive", "info", "git-added", "git-deleted"])("%s reads on a chip tinted with it (15 %%)", (name) => {
    for (const surface of ["background", "card", "popover", "sidebar", "muted"]) {
      expect(contrast(get(name), tint(get(name), 0.15, get(surface))), `${name} over ${surface}`).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each([
    ["primary-foreground", "primary"],
    ["secondary-foreground", "secondary"],
    ["accent-foreground", "accent"],
    ["card-foreground", "card"],
    ["popover-foreground", "popover"],
    ["sidebar-foreground", "sidebar"],
    ["background", "destructive"],
  ])("%s reads on %s (4.5:1)", (text, ground) => {
    expect(contrast(get(text), get(ground))).toBeGreaterThanOrEqual(4.5);
  });

  it("keeps icons and marks visible (3:1)", () => {
    const marks = ["ring", "tab-indicator", "provider-claude", "provider-codex"];
    for (const name of [...marks, ...["amber", "blue", "violet", "green", "teal", "rose", "slate"].map((tone) => `section-${tone}`)]) {
      for (const surface of ["background", "sidebar"]) {
        expect(contrast(get(name), get(surface)), `${name} on ${surface}`).toBeGreaterThanOrEqual(3);
      }
    }
  });

  it("gives code its own colors, readable where code shows (4.5:1)", () => {
    const names = [...tokensCss.matchAll(/var\(--(code-[a-z]+)\)/g)].map((match) => match[1] ?? "");
    expect(new Set(names).size).toBeGreaterThan(8);
    const line = tint(get("accent"), 0.45, get("background"));
    const marked = Object.fromEntries(
      ["code-selection", "code-match"].flatMap((name) => [
        [name, get(name)],
        [`${name} on the active line`, tint(get("accent"), 0.45, get(name))],
      ]),
    );
    for (const name of new Set(names)) {
      expect(token(rule(".dark"), name), name).toBeDefined();
      for (const [where, ground] of Object.entries({ ...surfaces, ...marked, "active line": line })) {
        if (["accent", "secondary", "tab-active"].includes(where)) continue;
        expect(contrast(get(name), ground), `${name} on ${where}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("fixes no color in the syntax and Markdown styles", () => {
    for (const sheet of [tokensCss, markdownCss]) expect(sheet).not.toMatch(/#[0-9a-f]{3,8}\b/i);
  });
});
