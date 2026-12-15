import { describe, expect, it } from "vitest";
import type { TranscriptEntry } from "./types";
import { appendToTimeline, buildTimeline, diffLines, EMPTY_TIMELINE, outputLineCount, toolKind } from "./transcriptTimeline";

describe("subagent timeline", () => {
  it("pairs each tool call with its result by tool use id, keeping the order of the calls", () => {
    const entries: TranscriptEntry[] = [
      { kind: "userText", line: 0, text: "Find the listener" },
      { kind: "assistantText", line: 1, text: "Looking." },
      { kind: "toolUse", line: 1, toolUseId: "t1", name: "Grep", summary: "HookListener in crates" },
      { kind: "toolUse", line: 1, toolUseId: "t2", name: "Read", summary: "/work/a.rs" },
      { kind: "toolResult", line: 2, toolUseId: "t2", text: "fn a() {}", isError: false, truncated: false },
      { kind: "toolResult", line: 2, toolUseId: "t1", text: "crates/x.rs:4", isError: false, truncated: true },
      { kind: "raw", line: 3, text: "{}", truncated: false },
    ];

    const items = buildTimeline(entries);

    expect(items.map((item) => item.kind)).toEqual(["prompt", "message", "tool", "tool", "raw"]);
    expect(items[2]).toMatchObject({
      name: "Grep",
      summary: "HookListener in crates",
      result: { text: "crates/x.rs:4", isError: false, truncated: true },
    });
    expect(items[3]).toMatchObject({ name: "Read", result: { text: "fn a() {}" } });
    // Keys are unique even when one line holds several entries.
    expect(new Set(items.map((item) => item.key)).size).toBe(items.length);
  });

  it("keeps a call without its result yet, and a result whose call came before the page", () => {
    const items = buildTimeline([
      { kind: "toolResult", line: 5, toolUseId: "old", text: "done", isError: true, truncated: false },
      { kind: "toolUse", line: 6, toolUseId: "t9", name: "Bash", summary: "pnpm test" },
    ]);

    expect(items).toMatchObject([
      { kind: "result", result: { text: "done", isError: true } },
      { kind: "tool", name: "Bash", result: null },
    ]);
  });

  it("never pairs results without an id", () => {
    const items = buildTimeline([
      { kind: "toolUse", line: 0, toolUseId: null, name: "Bash", summary: "ls" },
      { kind: "toolResult", line: 1, toolUseId: null, text: "a", isError: false, truncated: false },
    ]);

    expect(items.map((item) => item.kind)).toEqual(["tool", "result"]);
  });

  it("appends entries to a timeline without rebuilding it: the items already there stay the same objects", () => {
    const earlier: TranscriptEntry[] = [
      { kind: "userText", line: 0, text: "Find the listener" },
      { kind: "toolUse", line: 1, toolUseId: "t1", name: "Grep", summary: "HookListener" },
      { kind: "toolUse", line: 1, toolUseId: "t2", name: "Read", summary: "/work/a.rs" },
    ];
    const first = appendToTimeline(EMPTY_TIMELINE, earlier);
    const later: TranscriptEntry[] = [
      { kind: "toolResult", line: 2, toolUseId: "t2", text: "fn a() {}", isError: false, truncated: false },
      { kind: "assistantText", line: 2, text: "Found it." },
    ];

    const next = appendToTimeline(first, later);

    // The prompt and the call still waiting are untouched; the call whose result came is replaced.
    expect(next.items[0]).toBe(first.items[0]);
    expect(next.items[1]).toBe(first.items[1]);
    expect(next.items[2]).not.toBe(first.items[2]);
    expect(next.items[2]).toMatchObject({ name: "Read", result: { text: "fn a() {}" } });
    // The earlier timeline is left as it was.
    expect(first.items).toHaveLength(3);
    expect(first.items[2]).toMatchObject({ result: null });
    // Same items, same keys as building it all at once; every entry counted.
    expect(next.items).toEqual(buildTimeline([...earlier, ...later]));
    expect(next.entryCount).toBe(5);
  });

  it("knows the families of tools it shows in their own way", () => {
    expect(toolKind("Bash")).toBe("shell");
    expect(toolKind("Edit")).toBe("edit");
    expect(toolKind("MultiEdit")).toBe("edit");
    expect(toolKind("Write")).toBe("edit");
    expect(toolKind("Read")).toBe("read");
    expect(toolKind("Grep")).toBe("search");
    expect(toolKind("Glob")).toBe("search");
    expect(toolKind("WebFetch")).toBe("web");
    expect(toolKind("Agent")).toBe("agent");
    expect(toolKind("mcp__linear__get_issue")).toBe("other");
  });

  it("reads a unified diff line by line, and nothing else as one", () => {
    expect(diffLines("diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n")).toEqual([
      { kind: "meta", text: "diff --git a/x b/x" },
      { kind: "meta", text: "--- a/x" },
      { kind: "meta", text: "+++ b/x" },
      { kind: "hunk", text: "@@ -1,2 +1,2 @@" },
      { kind: "context", text: " keep" },
      { kind: "removed", text: "-old" },
      { kind: "added", text: "+new" },
    ]);
    expect(diffLines("- a list item\n+ not a diff")).toBeNull();
    expect(diffLines("")).toBeNull();
  });

  it("counts the lines of an output, a trailing newline aside", () => {
    expect(outputLineCount("a\nb\n")).toBe(2);
    expect(outputLineCount("a")).toBe(1);
    expect(outputLineCount("")).toBe(0);
  });
});
