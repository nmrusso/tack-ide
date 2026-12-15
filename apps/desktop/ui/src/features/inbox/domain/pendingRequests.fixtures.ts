import type { PendingRequest } from "./types";

/**
 * A main-agent permission request of session `s-1` to run `pnpm test`, received at t=0; override
 * what the test needs.
 */
export function pendingRequest(overrides: Partial<PendingRequest> & { id: string }): PendingRequest {
  return {
    sessionId: "s-1",
    kind: "permission",
    agentId: null,
    agentType: null,
    agentDescription: null,
    toolName: "Bash",
    summary: "pnpm test",
    detail: { kind: "command", command: "pnpm test", description: null, sandboxDisabled: false, runInBackground: false },
    unshownFields: [],
    toolInputJson: '{\n  "command": "pnpm test"\n}',
    suggestions: [],
    cwd: "/work/alpha",
    receivedAt: 0,
    ...overrides,
  };
}
