import { describe, expect, it } from "vitest";
import {
  CODEX_AGENTS,
  CODEX_DRAFT,
  item,
  PLUGIN_STANDUP,
  PROJECT_AGENT,
  PROJECT_DEPLOY,
  sampleCatalog,
  USER_HIDDEN,
  USER_REVIEW,
} from "@/features/catalog/adapters/catalogApi.fake";
import { inputBlocker, type InputTarget } from "@/features/sessions";
import { filterCatalog, groupBySource, paletteItems, blockerOf, type SessionInput } from "./catalogItems";

const byPath = (path: string) => {
  const found = sampleCatalog().find((i) => i.path === path);
  if (!found) throw new Error(path);
  return found;
};

const claude: InputTarget = { provider: "claude", status: { state: "idle" }, terminalId: "t-1" };
/** The session as `blockerOf` takes it: its CLI and what keeps it from taking text now. */
const input = (target: InputTarget): SessionInput => ({ provider: target.provider, blocker: inputBlocker(target) });

describe("groupBySource", () => {
  it("keeps the backend's order and groups by source, one group per plugin", () => {
    const groups = groupBySource([
      ...sampleCatalog(),
      item({ name: "x", path: "/p/other/x.md", source: { kind: "plugin", name: "other" } }),
    ]);
    expect(groups.map((g) => g.key)).toEqual(["project", "user", "plugin:slack", "codex", "plugin:other"]);
    expect(groups[0]?.items.map((i) => i.name)).toEqual(["review", "deploy", "code-reviewer"]);
  });
});

describe("filterCatalog", () => {
  it("matches the name, the qualified name or the description, ignoring case", () => {
    const items = sampleCatalog();
    expect(filterCatalog(items, "STANDUP").map((i) => i.path)).toEqual([PLUGIN_STANDUP]);
    expect(filterCatalog(items, "slack:").map((i) => i.path)).toEqual([PLUGIN_STANDUP]);
    expect(filterCatalog(items, "staging").map((i) => i.path)).toEqual([PROJECT_DEPLOY]);
    expect(filterCatalog(items, "  ")).toHaveLength(items.length);
  });
});

describe("paletteItems", () => {
  it("lists what can be typed, without the overridden definitions", () => {
    expect(paletteItems(sampleCatalog()).map((i) => i.qualifiedName)).toEqual([
      "deploy",
      "review",
      "slack:standup",
      "prompts:draft",
    ]);
    expect(paletteItems(sampleCatalog()).map((i) => i.path)).toContain(USER_REVIEW);
  });
});

describe("blockerOf", () => {
  it("lets a running Claude session take a skill, a command or an agent template", () => {
    expect(blockerOf(byPath(USER_REVIEW), input(claude))).toBeNull();
    expect(blockerOf(byPath(PROJECT_AGENT), input(claude))).toBeNull();
    expect(blockerOf(byPath(PROJECT_DEPLOY), input({ ...claude, status: { state: "working" } }))).toBeNull();
  });

  it("says why an item cannot be typed", () => {
    expect(blockerOf(byPath(USER_REVIEW), null)).toEqual({ reason: "noSession" });
    expect(blockerOf(byPath(USER_HIDDEN), input(claude))).toEqual({ reason: "notInvocable" });
    expect(blockerOf(byPath(CODEX_AGENTS), input(claude))).toEqual({ reason: "instructions" });
    expect(blockerOf(byPath(CODEX_DRAFT), input(claude))).toEqual({ reason: "otherProvider", provider: "codex" });
    expect(blockerOf(byPath(USER_REVIEW), input({ ...claude, provider: "codex" }))).toEqual({
      reason: "otherProvider",
      provider: "claude",
    });
  });

  it("mirrors the backend's refusal while the session's CLI cannot take text", () => {
    const review = byPath(USER_REVIEW);
    expect(blockerOf(review, input({ ...claude, status: { state: "starting" } }))).toEqual({ reason: "starting" });
    expect(blockerOf(review, input({ ...claude, status: { state: "waiting", reason: "permission" } }))).toEqual({
      reason: "awaitingAnswer",
    });
    expect(blockerOf(review, input({ ...claude, status: { state: "exited", code: 0 } }))).toEqual({ reason: "notRunning" });
    expect(blockerOf(review, input({ ...claude, status: { state: "interrupted" } }))).toEqual({ reason: "notRunning" });
    expect(blockerOf(review, input({ ...claude, terminalId: null }))).toEqual({ reason: "notRunning" });
  });
});
