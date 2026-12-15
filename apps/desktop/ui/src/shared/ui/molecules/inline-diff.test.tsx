import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { InlineDiff, type InlineDiffLine } from "./inline-diff";

const LINES: InlineDiffLine[] = [
  { kind: "context", text: "a" },
  { kind: "removed", text: "b" },
  { kind: "added", text: "B" },
];

const LABELS = { added: "added", removed: "removed" };

describe("InlineDiff", () => {
  it("tells screen readers which lines were added and removed", async () => {
    await renderApp(() => <InlineDiff role="figure" aria-label="Diff of a.ts" lines={LINES} labels={LABELS} signs />);
    const diff = screen.getByRole("figure", { name: "Diff of a.ts" });
    const line = (text: string) => screen.getByText(text).closest("[data-diff]");

    expect(line("b")).toHaveAttribute("data-diff", "removed");
    expect(line("b")).toHaveTextContent(/^removed/);
    expect(line("B")).toHaveAttribute("data-diff", "added");
    expect(line("B")).toHaveTextContent(/^added/);
    expect(line("a")).toHaveAttribute("data-diff", "context");
    expect(line("a")?.querySelector(".sr-only")).toBeNull();
    // The visible +/- signs are decoration only.
    expect(diff.querySelectorAll("[aria-hidden]")).toHaveLength(3);
  });

  it("colors lines with the theme's git tokens, never raw palette classes", async () => {
    await renderApp(() => (
      <InlineDiff
        aria-label="Output"
        lines={[...LINES, { kind: "hunk", text: "@@ -1 +1 @@" }, { kind: "meta", text: "diff --git a/x b/x" }]}
        labels={LABELS}
      />
    ));
    const classOf = (text: string) => screen.getByText(text).closest("[data-diff]")?.className ?? "";
    expect(classOf("B")).toMatch(/\btext-git-added\b/);
    expect(classOf("b")).toMatch(/\btext-git-deleted\b/);
    expect(classOf("@@ -1 +1 @@")).toMatch(/\btext-section-blue\b/);
    for (const text of ["a", "b", "B", "@@ -1 +1 @@", "diff --git a/x b/x"]) {
      expect(classOf(text)).not.toMatch(/\b(red|emerald|sky)-\d/);
    }
  });
});
