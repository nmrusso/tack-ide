import { describe, expect, it } from "vitest";
import { PLAN, README } from "@/shared/testing/realisticMarkdown";
import {
  isInlineMarkdownWithinLimits,
  isMarkdownWithinLimits,
  MAX_INLINE_MARKDOWN_LENGTH,
  MAX_INLINE_MARKDOWN_MARKS,
  MAX_MARKDOWN_LENGTH,
  MAX_MARKDOWN_NESTING,
  measureMarkdown,
} from "./markdownLimits";

/** `piece` over and over, `length` characters in all. */
const filled = (piece: string, length: number) => piece.repeat(Math.ceil(length / piece.length)).slice(0, length);

/** Every construct whose cost nests or grows faster than its length, at a size that held the window. */
const COSTLY: Record<string, string> = {
  quotes: `${">".repeat(6_000)}x`,
  "quotes with spaces": `${"> ".repeat(6_000)}x`,
  bullets: `${"- ".repeat(6_000)}x`,
  "ordered items": `${"1. ".repeat(6_000)}x`,
  "quotes and bullets": `${"> - ".repeat(3_000)}x`,
  "items nested by indentation": Array.from({ length: 200 }, (_, level) => `${"  ".repeat(level)}- x`).join("\n"),
  "nested emphasis": "*a ".repeat(4_000) + "b* ".repeat(4_000),
  "emphasis that never closes": filled("*a ", 30_000),
  stars: filled("**a", 30_000),
  underscores: filled("_a ", 30_000),
  "underscores in one address": `https://example.com/${"a_".repeat(6_000)}`,
  strikethrough: filled("~~a ", 30_000),
  brackets: `${"[".repeat(8_000)}x${"]".repeat(8_000)}`,
  "links that never close": filled("[a](", 40_000),
  "nested images": `${"![".repeat(4_000)}x${"](y)".repeat(4_000)}`,
  "rows shorter than the header": `|${"a|".repeat(2_000)}\n|${"-|".repeat(2_000)}\n${"|a\n".repeat(2_000)}`,
  "a table of many cells": `|a|b|c|\n|-|-|-|\n${"|a|b|c|\n".repeat(20_000)}`,
  "headings by underline": "a\n-\n".repeat(20_000),
  "separate quotes": "> a\n\n".repeat(20_000),
  "comments that never close": `a ${filled("<!--", 30_000)}`,
  footnotes: "[^a]: x\n\n".repeat(10_000),
  "repeated long addresses": `[a]: https://example.com/${"x".repeat(60_000)}\n\n${"[a] ".repeat(4_000)}`,
  escapes: filled("\\", 200_000),
  entities: filled("&", 200_000),
  "one endless paragraph": filled("a ", 200_000),
  "a long list of lists": "- a\n  - b\n    - c\n".repeat(6_000),
};

describe("Markdown limits", () => {
  it.each(Object.entries(COSTLY))("refuses %s", (_name, text) => {
    expect(text.length).toBeLessThanOrEqual(MAX_MARKDOWN_LENGTH);
    expect(isMarkdownWithinLimits(text)).toBe(false);
  });

  it("refuses a text for its length alone", () => {
    const paragraphs = filled(`${"word ".repeat(60)}\n\n`, MAX_MARKDOWN_LENGTH);
    expect(isMarkdownWithinLimits(paragraphs)).toBe(true);
    expect(isMarkdownWithinLimits(`${paragraphs}\n`)).toBe(false);
  });

  it("allows the nesting up to its limit, whatever the line ending", () => {
    const deepest = `${"> ".repeat(MAX_MARKDOWN_NESTING / 2)}x`;
    expect(measureMarkdown(deepest).nesting).toBeLessThanOrEqual(MAX_MARKDOWN_NESTING);
    expect(isMarkdownWithinLimits(deepest)).toBe(true);
    for (const end of ["\n", "\r\n", "\r"]) {
      expect(isMarkdownWithinLimits(`# Title${end}${end}${">".repeat(MAX_MARKDOWN_NESTING + 1)}x${end}`)).toBe(false);
    }
  });

  it("is far from what real documents reach", () => {
    for (const text of [README, PLAN, README.repeat(20), PLAN.repeat(20)]) expect(isMarkdownWithinLimits(text)).toBe(true);
    const long = measureMarkdown(README.repeat(20));
    expect(long.nesting).toBeLessThan(MAX_MARKDOWN_NESTING / 4);
  });

  it("allows the long lines and tables documents really have", () => {
    expect(isMarkdownWithinLimits("word ".repeat(2_000))).toBe(true);
    expect(isMarkdownWithinLimits(`|a|b|c|d|\n|-|-|-|-|\n${"| one | `two` | **three** | four |\n".repeat(500)}`)).toBe(true);
    expect(isMarkdownWithinLimits(`\`\`\`json\n${'  "key": ["value", "_other_"],\n'.repeat(300)}\`\`\``)).toBe(true);
    expect(isMarkdownWithinLimits("")).toBe(true);
  });

  it("limits a one-line text by its length and its marks", () => {
    expect(isInlineMarkdownWithinLimits("**T17** Read `task lists` a few at a time, see [the plan](https://example.com/a_b)")).toBe(true);
    expect(isInlineMarkdownWithinLimits("x".repeat(MAX_INLINE_MARKDOWN_LENGTH))).toBe(true);
    expect(isInlineMarkdownWithinLimits("x".repeat(MAX_INLINE_MARKDOWN_LENGTH + 1))).toBe(false);
    expect(isInlineMarkdownWithinLimits("*".repeat(MAX_INLINE_MARKDOWN_MARKS))).toBe(true);
    for (const mark of ["*", "_", "~", "`", "[", "]"]) {
      expect(isInlineMarkdownWithinLimits(mark.repeat(MAX_INLINE_MARKDOWN_MARKS + 1))).toBe(false);
    }
  });
});
