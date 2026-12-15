import type { RunConfiguration, RunView } from "@/features/runs/domain/types";

/** A live run of `dev` in `/work/alpha` for session `s-a`, on port 5173; override what the test needs. */
export function runView(overrides: Partial<RunView> & { id: string }): RunView {
  return {
    projectId: "p-alpha",
    configurationKey: "package:dev",
    name: "dev",
    worktree: "/work/alpha",
    sessionId: "s-a",
    subagentId: null,
    terminalId: `t-${overrides.id}`,
    port: 5173,
    url: "http://localhost:5173/",
    status: "running",
    exitCode: null,
    failure: null,
    startedAt: 0,
    endedAt: null,
    ...overrides,
  };
}

/** A detected `package.json` script of project `p-alpha`; override what the test needs. */
export function runConfiguration(overrides: Partial<RunConfiguration> & { key: string; name: string }): RunConfiguration {
  return {
    projectId: "p-alpha",
    command: `pnpm ${overrides.name}`,
    cwd: "",
    env: [],
    port: null,
    urlPattern: null,
    origin: "packageScript",
    saved: false,
    ...overrides,
  };
}
