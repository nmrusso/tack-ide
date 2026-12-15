import type { ProjectView } from "@/bindings";

/** The project that takes over when `closing` goes: the next one, or the previous one if it was last. */
export function successorOf(projects: readonly ProjectView[], closing: string): string | null {
  const index = projects.findIndex((p) => p.id === closing);
  return (projects[index + 1] ?? projects[index - 1])?.id ?? null;
}
