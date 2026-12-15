import { describe, expect, it } from "vitest";
import {
  baseLaunchOptions,
  codexDanger,
  dangerousExtraArgs,
  isDangerousPermissionMode,
  isDangerousSandbox,
  reservedLaunchArgument,
  type ClaudeLaunchOptions,
  type CodexLaunchOptions,
} from "./launchOptions";

const claude = (extraArgs: string[], overrides: Partial<ClaudeLaunchOptions> = {}): ClaudeLaunchOptions => ({
  ...(baseLaunchOptions("claude") as ClaudeLaunchOptions),
  extraArgs,
  ...overrides,
});
const codex = (extraArgs: string[], overrides: Partial<CodexLaunchOptions> = {}): CodexLaunchOptions => ({
  ...(baseLaunchOptions("codex") as CodexLaunchOptions),
  extraArgs,
  ...overrides,
});

describe("the danger rules mirror the backend (the backend flags such a session `dangerous`)", () => {
  it("the defaults are not dangerous", () => {
    expect(isDangerousPermissionMode(claude([]).permissionMode) || dangerousExtraArgs(claude([]))).toBe(false);
    expect(codexDanger(codex([]))).toBeNull();
  });

  it("the dangerous options are", () => {
    expect(isDangerousPermissionMode("bypassPermissions")).toBe(true);
    expect(isDangerousSandbox("danger-full-access")).toBe(true);
    expect(codexDanger(codex([], { sandbox: "danger-full-access" }))).not.toBeNull();
    expect(codexDanger(codex([], { bypassApprovalsAndSandbox: true }))).not.toBeNull();
  });

  it.each([
    [["--dangerously-skip-permissions"]],
    [["--dangerously-skip-permissions=true"]],
    [["--permission-mode", "bypassPermissions"]],
    [["--permission-mode=bypassPermissions"]],
    [["--verbose", "--permission-mode", "bypassPermissions"]],
  ])("Claude extras %j are dangerous", (args) => {
    expect(dangerousExtraArgs(claude(args))).toBe(true);
  });

  it.each([
    [["--permission-mode", "plan"]],
    [["--permission-mode"]],
    [["--dangerously-skip-permissions-not"]],
    [["--dangerously-bypass-approvals-and-sandbox"]],
    [["bypassPermissions"]],
  ])("Claude extras %j are not", (args) => {
    expect(dangerousExtraArgs(claude(args))).toBe(false);
  });

  it.each([
    [["--dangerously-bypass-approvals-and-sandbox"]],
    [["--dangerously-bypass-approvals-and-sandbox=1"]],
    [["-s", "danger-full-access"]],
    [["--sandbox", "danger-full-access"]],
    [["--sandbox=danger-full-access"]],
    [["-s=danger-full-access"]],
    [["-sdanger-full-access"]],
    [["-c", "sandbox_mode=danger-full-access"]],
    [["--config", "sandbox_mode=danger-full-access"]],
    [["--config=sandbox_mode=danger-full-access"]],
    [["-c=sandbox_mode=danger-full-access"]],
    [["-csandbox_mode=danger-full-access"]],
    [["-c", 'sandbox_mode="danger-full-access"']],
    [["-c", "sandbox_mode='danger-full-access'"]],
    [["-c", ' sandbox_mode = "danger-full-access" ']],
  ])("Codex extras %j are dangerous", (args) => {
    expect(dangerousExtraArgs(codex(args))).toBe(true);
    expect(codexDanger(codex(args))).not.toBeNull();
  });

  it.each([
    [["-s", "workspace-write"]],
    [["-s"]],
    [["--dangerously-skip-permissions"]],
    [["-c", "sandbox_mode=workspace-write"]],
    [["-c", "model=danger-full-access"]],
    [["-c"]],
    [["--search", "sandbox_mode=danger-full-access"]],
  ])("Codex extras %j are not", (args) => {
    expect(dangerousExtraArgs(codex(args))).toBe(false);
    expect(codexDanger(codex(args))).toBeNull();
  });

  it("Codex says whether everything is bypassed or only the sandbox", () => {
    expect(codexDanger(codex([]))).toBeNull();
    expect(codexDanger(codex([], { bypassApprovalsAndSandbox: true }))).toBe("bypass");
    expect(codexDanger(codex(["--dangerously-bypass-approvals-and-sandbox"]))).toBe("bypass");
    expect(codexDanger(codex([], { sandbox: "danger-full-access" }))).toBe("noSandbox");
    expect(codexDanger(codex(["-s", "danger-full-access"]))).toBe("noSandbox");
  });
});

describe("reservedLaunchArgument mirrors the backend", () => {
  it.each([
    [["--session-id", "0f0e"], "--session-id"],
    [["--session-id=0f0e"], "--session-id"],
    [["--resume", "abc"], "--resume"],
    [["--resume=abc"], "--resume"],
    [["-r"], "-r"],
    [["-rabc"], "-r"],
    [["--continue"], "--continue"],
    [["-c"], "-c"],
    [["--fork-session"], "--fork-session"],
    [["--settings", "{}"], "--settings"],
    [["--settings={}"], "--settings"],
    [["--name", "x"], "--name"],
    [["-n", "x"], "-n"],
    [["--verbose", "--settings", "/tmp/s.json"], "--settings"],
  ])("Claude refuses %j naming %s", (args, flag) => {
    expect(reservedLaunchArgument(claude(args))).toBe(flag);
  });

  it.each([
    [["-c", 'notify=["x"]'], "-c notify"],
    [["-c", " notify = []"], "-c notify"],
    [["--config", "notify=[]"], "-c notify"],
    [["--config=notify=[]"], "-c notify"],
    [["-cnotify=[]"], "-c notify"],
    [["-c=notify=[]"], "-c notify"],
    [["-c", "notify.x=1"], "-c notify"],
    [["resume"], "resume"],
    [["--last"], "--last"],
  ])("Codex refuses %j naming %s", (args, flag) => {
    expect(reservedLaunchArgument(codex(args))).toBe(flag);
  });

  it("accepts extras that do not touch the app's flags", () => {
    expect(
      reservedLaunchArgument(claude(["--verbose", "--add-dir", "/x", "--settings-file-like", "-p", "-xr"])),
    ).toBeNull();
    expect(reservedLaunchArgument(codex(["-c", "model_reasoning_effort=high", "--search", "notify"]))).toBeNull();
    expect(reservedLaunchArgument(codex(["-c", "notifyer=1"]))).toBeNull();
    expect(reservedLaunchArgument(codex(["--resume"]))).toBeNull();
  });
});
