import type { ProviderKindView } from "@/bindings";

/** A worktree name has at most this many characters, as the backend enforces. */
const WORKTREE_NAME_MAX = 64;

/** Lower case, runs of anything but letters, digits, `.`, `_` and `-` as one `-`, no `-` at the ends. */
function slug(text: string): string {
  return text
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9._-]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

/**
 * The worktree name the New session dialog proposes: the project's template with `{session}` (the
 * session's name, branch-safe) and `{provider}` filled in. Empty while the template needs a session
 * name and none was typed: the backend names it then (from the session's default name).
 */
export function worktreeNameFrom(template: string, sessionName: string, provider: ProviderKindView): string {
  const session = slug(sessionName);
  if (template.includes("{session}") && session === "") return "";
  return template
    .replaceAll("{session}", session)
    .replaceAll("{provider}", provider)
    .slice(0, WORKTREE_NAME_MAX);
}
