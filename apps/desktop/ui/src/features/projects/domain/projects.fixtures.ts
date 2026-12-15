import type { ProjectView } from "@/bindings";

/** A project as the backend reports it: `p-<name>` at `/work/<name>`, worktrees off. */
export function project(name: string, overrides: Partial<ProjectView> = {}): ProjectView {
  return { id: `p-${name}`, name, root: `/work/${name}`, worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true, ...overrides };
}

export const alpha: ProjectView = project("alpha");
export const beta: ProjectView = project("beta");
