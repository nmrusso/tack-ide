import type { ComponentType } from "react";

/**
 * Shows the request a waiting subagent has for the user, and opens it. Handed in by the workbench: the
 * inbox, which knows the requests, is built on this feature.
 */
export type RequestNotice = ComponentType<{ sessionId: string; agentId: string; className?: string }>;
