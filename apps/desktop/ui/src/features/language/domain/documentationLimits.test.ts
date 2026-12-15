import { describe, expect, it } from "vitest";
import { isMarkdownWithinLimits } from "@/shared/lib/markdownLimits";
import { README } from "@/shared/testing/realisticMarkdown";
import { DOCUMENTATION_LIMITS } from "./documentationLimits";

const isShown = (text: string) => isMarkdownWithinLimits(text, DOCUMENTATION_LIMITS);

describe("documentation limits", () => {
  it.each([
    ["links that never close", "[a](".repeat(1_000)],
    ["links with an open address", "[a](<".repeat(1_000)],
    ["one endless list item", `- ${"a\n  ".repeat(1_500)}`],
    ["one long word before an at sign", `${"a".repeat(6_000)}@`],
    ["exclamation marks after an address", `http://a.b/${"!".repeat(6_000)}`],
    ["nested quotes", `${">".repeat(2_000)}x`],
    ["more text than a hover holds", "Some words.\n\n".repeat(2_000)],
  ])("refuses %s", (_name, text) => {
    expect(isShown(text)).toBe(false);
  });

  it("allows documentation as projects write it", () => {
    expect(isShown(README)).toBe(true);
    expect(isShown(`# Vec\n\n${"A contiguous growable array, see [`push`](https://example.com/push).\n\n".repeat(150)}`)).toBe(true);
  });
});
