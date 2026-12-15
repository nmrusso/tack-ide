import type { ProviderView } from "@/bindings";
import { alpha } from "@/features/projects/testing";
import type { LaunchOptions, SessionView } from "./types";

export const CLAUDE: ProviderView = {
  kind: "claude",
  status: { state: "available", binaryPath: "/usr/bin/claude", version: "2.1.346 (Claude Code)" },
  cliCompatibility: { state: "tested", testedRange: "2.1.x" },
};

export const CODEX: ProviderView = {
  kind: "codex",
  status: { state: "available", binaryPath: "/usr/bin/codex", version: "codex-cli 0.169.0" },
  cliCompatibility: { state: "tested", testedRange: "0.169.x" },
};

export const CODEX_MISSING: ProviderView = {
  kind: "codex",
  status: { state: "notInstalled" },
  cliCompatibility: { state: "unknown", testedRange: "0.169.x" },
};

/** The options a new Claude session starts from when the project has none saved. */
export const CLAUDE_DEFAULTS: Extract<LaunchOptions, { provider: "claude" }> = {
  provider: "claude",
  permissionMode: "default",
  model: null,
  effort: null,
  extraArgs: [],
};

/** The options a new Codex session starts from when the project has none saved. */
export const CODEX_DEFAULTS: Extract<LaunchOptions, { provider: "codex" }> = {
  provider: "codex",
  sandbox: null,
  approval: null,
  model: null,
  bypassApprovalsAndSandbox: false,
  extraArgs: [],
};

/** The provider's default name for its first session ("Claude 1", "Codex 1"). */
function firstName(provider: SessionView["provider"] | undefined): string {
  return `${provider === "codex" ? "Codex" : "Claude"} 1`;
}

/**
 * A session as the backend reports it: running in alpha, in the terminal `t-<id>`, named after its
 * provider ("Claude 1" unless `overrides` names it; the backend always names a session).
 */
export function session(id: string, overrides: Partial<SessionView> = {}): SessionView {
  return {
    id,
    projectId: alpha.id,
    provider: "claude",
    name: firstName(overrides.provider),
    cwd: alpha.root,
    providerSessionId: null,
    status: { state: "running" },
    tabOrder: 0,
    terminalId: `t-${id}`,
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
    ...overrides,
  };
}

/** Claude 1 (s-a), review (s-b), Codex 1 (s-c), all in alpha. */
export function three(): SessionView[] {
  return [
    session("s-a", { tabOrder: 0 }),
    session("s-b", { tabOrder: 1, name: "review" }),
    session("s-c", { tabOrder: 2, provider: "codex" }),
  ];
}
