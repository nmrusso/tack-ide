import { vi } from "vitest";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import type { CatalogCommandError } from "@/bindings";
import type * as CatalogApi from "./catalogApi";
import type { CatalogChange, CatalogDocument, CatalogItem } from "../domain/types";

/** A working tree; the user's folders live under a fake home (tests never read the real `~/.claude`). */
export const ROOT = "/work/alpha";
const HOME = "/home/tester";

export function item(overrides: Partial<CatalogItem> & Pick<CatalogItem, "name" | "path">): CatalogItem {
  return {
    kind: "skill",
    qualifiedName: overrides.name,
    description: `About ${overrides.name}`,
    source: { kind: "project" },
    frontmatter: [],
    invocation: `/${overrides.qualifiedName ?? overrides.name} `,
    shadowedBy: null,
    ...overrides,
  };
}

export const PROJECT_REVIEW = `${ROOT}/.claude/skills/review/SKILL.md`;
export const PROJECT_DEPLOY = `${ROOT}/.claude/commands/deploy.md`;
export const PROJECT_AGENT = `${ROOT}/.claude/agents/code-reviewer.md`;
export const USER_REVIEW = `${HOME}/.claude/skills/review/SKILL.md`;
const USER_AGENT = `${HOME}/.claude/agents/code-reviewer.md`;
export const USER_HIDDEN = `${HOME}/.claude/skills/house-style/SKILL.md`;
export const PLUGIN_STANDUP = `${HOME}/.claude/plugins/cache/tools/slack/skills/standup/SKILL.md`;
export const CODEX_DRAFT = `${HOME}/.codex/prompts/draft.md`;
export const CODEX_AGENTS = `${ROOT}/AGENTS.md`;

/**
 * A catalog in display order: project, user, a plugin and Codex. The user's `review` skill wins over
 * the project's (skills: user over project); the project's `code-reviewer` agent wins over the user's.
 */
export function sampleCatalog(): CatalogItem[] {
  return [
    item({
      name: "review",
      path: PROJECT_REVIEW,
      description: "Review the current diff",
      shadowedBy: { source: { kind: "user" }, kind: "skill", path: USER_REVIEW },
    }),
    item({ name: "deploy", kind: "command", path: PROJECT_DEPLOY, description: "Deploy to staging" }),
    item({
      name: "code-reviewer",
      kind: "agent",
      path: PROJECT_AGENT,
      description: "Reviews code for bugs",
      invocation: null,
    }),
    item({
      name: "review",
      path: USER_REVIEW,
      source: { kind: "user" },
      description: "My own review checklist",
      frontmatter: [
        { key: "name", value: "review" },
        { key: "description", value: "My own review checklist" },
        { key: "allowed-tools", value: "Read, Grep" },
      ],
    }),
    item({
      name: "code-reviewer",
      kind: "agent",
      path: USER_AGENT,
      source: { kind: "user" },
      invocation: null,
      shadowedBy: { source: { kind: "project" }, kind: "agent", path: PROJECT_AGENT },
    }),
    item({ name: "house-style", path: USER_HIDDEN, source: { kind: "user" }, description: "Writing rules", invocation: null }),
    item({
      name: "standup",
      qualifiedName: "slack:standup",
      path: PLUGIN_STANDUP,
      source: { kind: "plugin", name: "slack" },
      description: "Write a standup update",
    }),
    item({
      name: "draft",
      qualifiedName: "prompts:draft",
      kind: "prompt",
      path: CODEX_DRAFT,
      source: { kind: "codex" },
      description: "Draft a reply",
    }),
    item({
      name: "AGENTS.md",
      kind: "instructions",
      path: CODEX_AGENTS,
      source: { kind: "codex" },
      description: "Project instructions",
      invocation: null,
    }),
  ];
}

/** In-memory backend for the catalog api in tests. Mutate it, then `emitChanged` like a file change. */
export interface FakeCatalogBackend {
  /** What `listCatalog` answers per root (`""` = `null`), or the error it rejects with. */
  catalogs: Record<string, CatalogItem[] | CatalogCommandError>;
  /** File bodies by path (frontmatter comes from the listed item). */
  bodies: Record<string, string>;
  /** Watched roots (`null` = only the user's), in call order; unwatch removes one. */
  watched: (string | null)[];
  emitChanged: (change: CatalogChange) => void;
  /** How many `listen` registrations are alive. */
  readonly listeners: number;
}

/** Rejects like the backend: an `Error` carrying `{ kind, message }`. */
function rejection(error: CatalogCommandError): Promise<never> {
  return Promise.reject(Object.assign(new Error(error.message), error));
}

function isError(value: object): value is CatalogCommandError {
  return "kind" in value && "message" in value && !Array.isArray(value);
}

export function catalogBackend(): FakeCatalogBackend {
  return {
    catalogs: { [ROOT]: sampleCatalog(), "": sampleCatalog().filter((i) => i.source.kind !== "project") },
    bodies: {
      [USER_REVIEW]: "# Review\n\nCheck **every** changed file.\n",
      [PROJECT_REVIEW]: "# Project review\n\nRun the gate first.\n",
      [PROJECT_DEPLOY]: "Deploy `$ARGUMENTS` to staging.\n",
    },
    watched: [],
    emitChanged: () => undefined,
    listeners: 0,
  };
}

/** Points the mocked api module at `backend`. */
export function installFakeCatalog(api: typeof CatalogApi, backend: FakeCatalogBackend): void {
  const changed = fakeEvent<CatalogChange>();
  backend.emitChanged = changed.emit;
  Object.defineProperty(backend, "listeners", { configurable: true, get: () => changed.listeners() });

  vi.mocked(api.listCatalog).mockImplementation((root) => {
    const answer = backend.catalogs[root ?? ""] ?? [];
    if (isError(answer)) return rejection(answer);
    return Promise.resolve(structuredClone(answer));
  });
  vi.mocked(api.readCatalogItem).mockImplementation((path) => {
    const listed = Object.values(backend.catalogs)
      .flatMap((answer) => (isError(answer) ? [] : answer))
      .find((i) => i.path === path);
    if (!listed) return rejection({ kind: "notListed", message: path });
    const document: CatalogDocument = {
      path,
      frontmatter: listed.frontmatter,
      body: backend.bodies[path] ?? `Body of ${listed.name}\n`,
    };
    return Promise.resolve(structuredClone(document));
  });
  vi.mocked(api.watchCatalog).mockImplementation((root) => {
    backend.watched.push(root);
    return Promise.resolve();
  });
  vi.mocked(api.unwatchCatalog).mockImplementation((root) => {
    const index = backend.watched.indexOf(root);
    if (index >= 0) backend.watched.splice(index, 1);
    return Promise.resolve();
  });
  vi.mocked(api.onCatalogChanged).mockImplementation(changed.listen);
}

/** The mock factory for `vi.mock("@/features/catalog/adapters/catalogApi", …)`: real guard, mocked calls (empty catalog). */
export async function mockCatalogApi(importOriginal: <T>() => Promise<T>): Promise<typeof CatalogApi> {
  const actual = await importOriginal<typeof CatalogApi>();
  return {
    isCatalogCommandError: actual.isCatalogCommandError,
    listCatalog: vi.fn(() => Promise.resolve([])),
    readCatalogItem: vi.fn(() => Promise.reject(new Error("not listed"))),
    watchCatalog: vi.fn(() => Promise.resolve()),
    unwatchCatalog: vi.fn(() => Promise.resolve()),
    onCatalogChanged: vi.fn(() => Promise.resolve(() => undefined)),
  };
}
