import { describe, expect, it } from "vitest";
import { i18n } from "@/shared/i18n";
import { composeRunMessage, OUTPUT_CAP, stripAnsi, tailOf, type RunMessageInput } from "./runOutputMessage";

const failedRun: RunMessageInput = {
  name: "dev",
  status: "Exited with code 1",
  exitCode: 1,
  subagent: null,
  command: "pnpm dev",
  folder: "/work/alpha/apps/web",
  source: { kind: "output", lines: ["> astro dev", "\x1b[31mError: Cannot find module 'x'\x1b[0m", "ELIFECYCLE Command failed with exit code 1."] },
};

describe("the message a run sends to its session", () => {
  it("a failure: run, exit code, command, folder, then its output in a fenced block, colors gone", () => {
    expect(composeRunMessage(i18n.t, failedRun)).toBe(
      [
        'The run "dev" failed: it exited with code 1. Find the cause and fix it.',
        "- Command: `pnpm dev`",
        "- Folder: /work/alpha/apps/web",
        "",
        "Output:",
        "```",
        "> astro dev",
        "Error: Cannot find module 'x'",
        "ELIFECYCLE Command failed with exit code 1.",
        "```",
      ].join("\n"),
    );
  });

  it("names the subagent whose worktree it ran in; a selection says it is one; no command when unknown", () => {
    const message = composeRunMessage(i18n.t, {
      ...failedRun,
      exitCode: null,
      status: "Running",
      subagent: "Fix the cart",
      command: null,
      source: { kind: "selection", text: "line a\nline b\n" },
    });
    expect(message).toBe(
      [
        'From the output of the run "dev" in Fix the cart\'s worktree (Running):',
        "- Folder: /work/alpha/apps/web",
        "",
        "Selected text:",
        "```",
        "line a",
        "line b",
        "```",
      ].join("\n"),
    );
  });

  it("keeps the last 200 lines and at most 16 KB, and says so", () => {
    const lines = Array.from({ length: 500 }, (_, i) => `line ${i}`);
    const tail = tailOf(lines, OUTPUT_CAP);
    expect(tail.cut).toBe(true);
    expect(tail.lines).toHaveLength(200);
    expect(tail.lines[0]).toBe("line 300");

    const wide = Array.from({ length: 50 }, () => "x".repeat(1000));
    const bytes = tailOf(wide, OUTPUT_CAP);
    expect(bytes.lines.join("\n").length).toBeLessThanOrEqual(OUTPUT_CAP.bytes);
    expect(bytes.lines.length).toBe(16);

    const message = composeRunMessage(i18n.t, { ...failedRun, source: { kind: "output", lines } }) ?? "";
    expect(message).toContain("Output (last 200 lines):");
    expect(message).not.toContain("line 299\n");
  });

  it("a fence longer than any backtick run inside; nothing to send when the output is empty", () => {
    const message = composeRunMessage(i18n.t, { ...failedRun, source: { kind: "output", lines: ["see ```code```"] } }) ?? "";
    expect(message).toContain("````\nsee ```code```\n````");
    expect(composeRunMessage(i18n.t, { ...failedRun, source: { kind: "output", lines: ["", "  "] } })).toBeNull();
    expect(composeRunMessage(i18n.t, { ...failedRun, source: { kind: "selection", text: "\n" } })).toBeNull();
  });

  it("in Spanish when the app is", async () => {
    await i18n.changeLanguage("es");
    expect(composeRunMessage(i18n.t, failedRun)).toMatch(/^La ejecución "dev" falló: terminó con el código 1\./);
  });

  it("strips colors, cursor moves and window titles", () => {
    expect(stripAnsi("\x1b[1;31mred\x1b[0m \x1b]0;title\x07ok\x1b[2K\r")).toBe("red ok");
  });
});
