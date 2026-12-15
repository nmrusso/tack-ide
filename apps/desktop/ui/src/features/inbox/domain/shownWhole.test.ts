import { describe, expect, it } from "vitest";
import { pendingRequest } from "./pendingRequests.fixtures";
import { shownWhole } from "./shownWhole";
import type { PendingRequest, RequestDetail } from "./types";

const COMMAND = { kind: "command", command: "pnpm test", description: null, sandboxDisabled: false, runInBackground: false } as const;

const whole = (detail: RequestDetail, overrides: Partial<PendingRequest> = {}) =>
  shownWhole(pendingRequest({ id: "r", detail, ...overrides }));

describe("a request a glance can show whole", () => {
  it.each<[string, RequestDetail, string, string | null]>([
    ["a command", { ...COMMAND, description: "Run the tests" }, "pnpm test", "Run the tests"],
    ["a file", { kind: "file", filePath: "/work/a.ts" }, "/work/a.ts", null],
    ["a page", { kind: "webFetch", url: "https://example.com", prompt: "The price" }, "https://example.com", "The price"],
    ["a search", { kind: "webSearch", query: "tauri drag and drop" }, "tauri drag and drop", null],
  ])("%s", (_, detail, text, note) => {
    expect(whole(detail)).toEqual({ text, note });
  });

  it("a field shown beside it (its time limit) does not count", () => {
    const toolInputJson = JSON.stringify({ command: "pnpm test", timeout: 1000 });
    expect(whole(COMMAND, { unshownFields: ["timeout"], toolInputJson })).not.toBeNull();
  });
});

describe("a request it cannot", () => {
  it.each<[string, RequestDetail, Partial<PendingRequest>?]>([
    ["more than one line", { ...COMMAND, command: "pnpm test\nrm -rf dist" }],
    ["a long command", { ...COMMAND, command: "x".repeat(161) }],
    ["hidden characters that are long once shown", { ...COMMAND, command: "\u202e".repeat(60) }],
    ["a description of many lines", { ...COMMAND, description: "one\ntwo" }],
    ["a command outside the sandbox", { ...COMMAND, sandboxDisabled: true }],
    ["a command left in the background", { ...COMMAND, runInBackground: true }],
    ["a field nobody shows", COMMAND, { unshownFields: ["newField"], toolInputJson: '{"command":"pnpm test","newField":1}' }],
    ["a tool without a detail", { kind: "none" }],
    ["a question", { kind: "questions", questions: [] }, { kind: "question" }],
    ["one only the terminal takes", COMMAND, { kind: "openSession" }],
  ])("%s", (_, detail, overrides) => {
    expect(whole(detail, overrides)).toBeNull();
  });
});
