import type {
  ClaudeEffortView,
  ClaudePermissionModeView,
  CodexApprovalView,
  CodexSandboxView,
  ProviderKindView,
} from "@/bindings";
import type { LaunchOptions } from "./types";

/** The choices of the new-session dialog, in the order it lists them. */
export const CLAUDE_PERMISSION_MODES = [
  "default",
  "acceptEdits",
  "plan",
  "auto",
  "dontAsk",
  "bypassPermissions",
] as const satisfies readonly ClaudePermissionModeView[];
export const CLAUDE_EFFORTS = ["low", "medium", "high", "xhigh", "max"] as const satisfies readonly ClaudeEffortView[];
export const CODEX_SANDBOXES = [
  "read-only",
  "workspace-write",
  "danger-full-access",
] as const satisfies readonly CodexSandboxView[];
export const CODEX_APPROVALS = ["on-request", "never"] as const satisfies readonly CodexApprovalView[];

export type ClaudeLaunchOptions = Extract<LaunchOptions, { provider: "claude" }>;
export type CodexLaunchOptions = Extract<LaunchOptions, { provider: "codex" }>;

/** A provider's options with nothing chosen (what the dialog shows if the remembered ones cannot be read). */
export function baseLaunchOptions(provider: ProviderKindView): LaunchOptions {
  return provider === "claude"
    ? { provider, permissionMode: "default", model: null, effort: null, extraArgs: [] }
    : { provider, sandbox: null, approval: null, model: null, bypassApprovalsAndSandbox: false, extraArgs: [] };
}

/** Claude's permission mode that skips every permission prompt. */
export function isDangerousPermissionMode(mode: ClaudePermissionModeView): boolean {
  return mode === "bypassPermissions";
}

/** Codex's sandbox that is no sandbox. */
export function isDangerousSandbox(sandbox: CodexSandboxView | null | undefined): boolean {
  return sandbox === "danger-full-access";
}

/**
 * Whether the extra arguments alone make the launch dangerous:
 *
 * - Claude: `--dangerously-skip-permissions` (or `=…`), or `--permission-mode` with the value
 *   `bypassPermissions` (the next argument, or `--permission-mode=bypassPermissions`);
 * - Codex: `--dangerously-bypass-approvals-and-sandbox` (or `=…`); `-s`/`--sandbox` with the value
 *   `danger-full-access` (the next argument, `--sandbox=…`, `-s=…` or `-sdanger-full-access`); or a
 *   `-c`/`--config` override `sandbox_mode=danger-full-access` (the value optionally quoted).
 */
export function dangerousExtraArgs(options: LaunchOptions): boolean {
  const args = options.extraArgs;
  if (options.provider === "claude") {
    return hasSwitch(args, "--dangerously-skip-permissions") || hasValue(args, "--permission-mode", null, "bypassPermissions");
  }
  return hasSwitch(args, CODEX_BYPASS) || codexNoSandboxArgs(args);
}

/**
 * Why a Codex launch is dangerous: `bypass` (no approvals and no sandbox), `noSandbox`, or `null`
 * when it is not.
 */
export function codexDanger(options: CodexLaunchOptions): "bypass" | "noSandbox" | null {
  if (options.bypassApprovalsAndSandbox || hasSwitch(options.extraArgs, CODEX_BYPASS)) return "bypass";
  if (isDangerousSandbox(options.sandbox) || codexNoSandboxArgs(options.extraArgs)) return "noSandbox";
  return null;
}

/**
 * The first extra argument that repeats what the app passes itself, named as the backend names it
 * when it refuses with `reservedLaunchArgument`; `null` when there is none.
 *
 * - Claude: `--session-id`, `--resume`/`-r`, `--continue`/`-c`, `--fork-session`, `--settings`,
 *   `--name`/`-n`;
 * - Codex: `resume`, `--last`, and a `-c`/`--config` override of `notify` (the key before `=`,
 *   trimmed, is `notify` or starts with `notify.`), named `-c notify`.
 *
 * A long flag matches written exactly or as `<flag>=<value>`; a short one matches any argument that
 * starts with it (`-r`, `-rVALUE`), not one that only contains it in a cluster (`-xr`).
 */
export function reservedLaunchArgument(options: LaunchOptions): string | null {
  const args = options.extraArgs;
  const flags = options.provider === "claude" ? CLAUDE_RESERVED : CODEX_RESERVED;
  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index] ?? "";
    const flag = flags.find((candidate) => isFlag(arg, candidate));
    if (flag !== undefined) return flag;
    if (options.provider === "codex") {
      const key = configOverride(args, index)?.key;
      if (key === "notify" || key?.startsWith("notify.")) return "-c notify";
    }
  }
  return null;
}

const CLAUDE_RESERVED = ["--session-id", "--resume", "-r", "--continue", "-c", "--fork-session", "--settings", "--name", "-n"];
const CODEX_RESERVED = ["resume", "--last"];
const CODEX_BYPASS = "--dangerously-bypass-approvals-and-sandbox";
const FULL_ACCESS: CodexSandboxView = "danger-full-access";

/** Codex's sandbox turned off by the extra arguments (`-s`/`--sandbox`, or a `sandbox_mode` override). */
function codexNoSandboxArgs(args: readonly string[]): boolean {
  return (
    hasValue(args, "--sandbox", "-s", FULL_ACCESS) ||
    args.some((_, index) => {
      const override = configOverride(args, index);
      return override?.key === "sandbox_mode" && unquote(override.value) === FULL_ACCESS;
    })
  );
}

/**
 * Whether `arg` is `flag`: a long flag (or a word) written exactly or as `<flag>=<value>` (only for
 * `--` flags); a short one (`-x`) also with its value attached (`-xVALUE`).
 */
function isFlag(arg: string, flag: string): boolean {
  const isShort = flag.length === 2 && flag.startsWith("-") && !flag.startsWith("--");
  if (isShort) return arg.startsWith(flag);
  return arg === flag || (flag.startsWith("--") && arg.startsWith(`${flag}=`));
}

/** Whether the boolean `flag` is among `args` (as `flag` or `flag=…`). */
function hasSwitch(args: readonly string[], flag: string): boolean {
  return args.some((arg) => isFlag(arg, flag));
}

/**
 * Whether `long` (or `short`) is among `args` with `value`: the next argument, `long=value`,
 * `short=value` or `short` + `value`.
 */
function hasValue(args: readonly string[], long: string, short: string | null, value: string): boolean {
  return args.some((arg, index) => {
    if (arg === long || arg === short) return args[index + 1] === value;
    if (arg.startsWith(`${long}=`) && arg.slice(long.length + 1) === value) return true;
    if (short === null || !arg.startsWith(short)) return false;
    const rest = arg.slice(short.length);
    return (rest.startsWith("=") ? rest.slice(1) : rest) === value;
  });
}

/**
 * The Codex config override that `args[index]` starts (`-c X`, `--config X`, `--config=X`, `-c=X`,
 * `-cX`): its key (before the first `=`, trimmed) and value (after it, trimmed); `null` when that
 * argument is no override.
 */
function configOverride(args: readonly string[], index: number): { key: string; value: string } | null {
  const arg = args[index] ?? "";
  let override: string | undefined;
  if (arg === "-c" || arg === "--config") override = args[index + 1];
  else if (arg.startsWith("--config=")) override = arg.slice("--config=".length);
  else if (arg.startsWith("-c") && !arg.startsWith("--")) {
    const rest = arg.slice(2);
    override = rest.startsWith("=") ? rest.slice(1) : rest;
  }
  if (override === undefined || override === "") return null;
  const equals = override.indexOf("=");
  if (equals < 0) return { key: override.trim(), value: "" };
  return { key: override.slice(0, equals).trim(), value: override.slice(equals + 1).trim() };
}

/** `value` without one pair of surrounding `"` or `'`. */
function unquote(value: string): string {
  const quote = value[0];
  if (value.length >= 2 && (quote === '"' || quote === "'") && value.endsWith(quote)) return value.slice(1, -1);
  return value;
}

/** Extra CLI arguments from the dialog's text: one per line, trimmed; blank lines are skipped. */
export function parseExtraArgs(text: string): string[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
}

/** The options as sent: the model trimmed (blank means "not passed"). */
export function launchOptionsToSend(options: LaunchOptions): LaunchOptions {
  const model = options.model?.trim() ?? "";
  return { ...options, model: model === "" ? null : model };
}
