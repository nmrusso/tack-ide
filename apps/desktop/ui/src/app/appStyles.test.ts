import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";

// The app's stylesheet as written (the tests run without CSS processing).
const css = readFileSync(resolve(import.meta.dirname, "../index.css"), "utf8");
const sourceRoot = resolve(import.meta.dirname, "..");

/** The declarations of the first rule whose selector list is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&").replace(/\s+/g, "\\s+");
  const match = new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(css);
  if (!match?.[1]) throw new Error(`no rule for ${selector}`);
  return match[1];
}

/** A custom property's value in a block of declarations. */
const token = (block: string, name: string) => new RegExp(`--${name}:\\s*[^;]+;`).exec(block)?.[0];

/** An opaque `oklch(L C H)` custom property of a block, as numbers. */
function oklch(block: string, name: string): [number, number, number] {
  const match = new RegExp(`--${name}:\\s*oklch\\(([\\d.]+)\\s+([\\d.]+)\\s+([\\d.]+)\\)`).exec(block);
  if (!match) throw new Error(`--${name} is not an opaque oklch() color`);
  return [Number(match[1]), Number(match[2]), Number(match[3])];
}

/** Gamma-encoded sRGB (0..1, clipped to the gamut) of an oklch color. */
function srgb([lightness, chroma, hue]: [number, number, number]): number[] {
  const a = chroma * Math.cos((hue * Math.PI) / 180);
  const b = chroma * Math.sin((hue * Math.PI) / 180);
  const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ].map((v) => {
    const c = Math.min(1, Math.max(0, v));
    return c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055;
  });
}

/** WCAG 2 contrast ratio of two sRGB colors. */
function contrast(x: number[], y: number[]): number {
  const luminance = (rgb: number[]) => {
    const [r = 0, g = 0, b = 0] = rgb.map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const [high, low] = [luminance(x), luminance(y)].sort((p, q) => q - p);
  return ((high ?? 0) + 0.05) / ((low ?? 0) + 0.05);
}

/** `color` at `alpha` over `surface` (a tinted chip such as `bg-warning/15`). */
const tint = (color: number[], alpha: number, surface: number[]) =>
  color.map((c, i) => c * alpha + (surface[i] ?? 0) * (1 - alpha));

/** Every source file under `dir` (tests excluded), relative to the UI source root. */
function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sources(path);
    return /\.(tsx?|css)$/.test(entry.name) && !/\.test\.tsx?$/.test(entry.name) ? [relative(sourceRoot, path)] : [];
  });
}

/** Tailwind palette steps of the status hues; status colours come from the theme tokens instead. */
const RAW_STATUS_COLOUR = /\b(?:red|amber|yellow|lime|green|emerald)-(?:50|[1-9]00|950)\b/;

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
        const color = srgb(oklch(block, status));
        for (const surface of ["background", "card", "popover", "sidebar"]) {
          const ground = srgb(oklch(block, surface));
          // Text on the surface, and on a chip tinted with the color itself (up to a hover's 25 %).
          expect(contrast(color, ground), `${status} on ${surface}`).toBeGreaterThanOrEqual(4.5);
          expect(contrast(color, tint(color, 0.25, ground)), `${status} on its tint over ${surface}`).toBeGreaterThanOrEqual(4.5);
        }
      }
    }
  });

  it("takes status colors from the theme tokens, never from the raw palette", () => {
    const raw = sources(sourceRoot).filter((file) => RAW_STATUS_COLOUR.test(readFileSync(join(sourceRoot, file), "utf8")));
    expect(raw).toEqual([]);
  });
});
