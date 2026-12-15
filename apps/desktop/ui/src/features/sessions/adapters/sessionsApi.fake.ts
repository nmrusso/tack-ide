import { act } from "@testing-library/react";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake, rejectWith } from "@/shared/testing/mockApi";
import { CLAUDE_DEFAULTS, CODEX_DEFAULTS, session } from "../domain/sessions.fixtures";
import type { SessionChange, SessionView } from "../domain/types";
import type * as SessionsApi from "./sessionsApi";

/** The fake backend's state; `resetSessionsApiFake()` starts it over. */
interface FakeSessions {
  /** What `listOpenSessions` answers. */
  open: SessionView[];
  /** How many sessions `createSession` made. */
  created: number;
  /** The output listener of each session the app started (created, restarted or attached to), by id. */
  readonly outputs: Map<string, SessionsApi.SessionOutputListener>;
}

const backend: FakeSessions = { open: [], created: 0, outputs: new Map() };
const sessionChanged = fakeEvent<SessionChange>();

/** The sessions the backend has open when the app starts (call before rendering). */
export function seedOpenSessions(sessions: readonly SessionView[]): void {
  backend.open = [...sessions];
}

/** The backend reports `change` (`session-changed`), inside `act`. */
export function emitSessionChange(change: SessionChange): void {
  act(() => {
    sessionChanged.emit(change);
  });
}

/** The CLI of a session the app started writes `text` to its terminal. */
export function sessionOutput(sessionId: string, text: string): void {
  const output = backend.outputs.get(sessionId);
  if (!output) throw new Error(`no output stream for ${sessionId}`);
  output(new TextEncoder().encode(text), () => undefined);
}

/** The name the backend gives the `number`th session made, when it gets none. */
const defaultName = (provider: string, number: number) => `${provider === "codex" ? "Codex" : "Claude"} ${String(number)}`;

/**
 * The mock factory for `vi.mock("@/features/sessions/adapters/sessionsApi", …)`, a backend that:
 * - opens the seeded sessions; creates `s-new<n>` (named after its provider unless asked, `tabOrder`
 *   100 + n), restarts a session in the terminal `t-<id>-2` and attaches to a running one, keeping each
 *   one's output stream;
 * - renames, closes and types into a session; every session's location is unknown (`notFound`);
 * - starts new sessions from each provider's defaults, suggesting the name the next one would get; reports changes fired by `emitSessionChange`.
 * Reordering is a bare mock. Call `resetSessionsApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof SessionsApi>(
  {
    listOpenSessions: () => Promise.resolve(structuredClone(backend.open)),
    createSession: (request, onOutput) => {
      backend.created += 1;
      const id = `s-new${String(backend.created)}`;
      backend.outputs.set(id, onOutput);
      return Promise.resolve(
        session(id, {
          projectId: request.projectId,
          provider: request.provider,
          name: request.name ?? defaultName(request.provider, backend.created),
          tabOrder: 100 + backend.created,
        }),
      );
    },
    restartSession: (request, onOutput) => {
      backend.outputs.set(request.sessionId, onOutput);
      return Promise.resolve(session(request.sessionId, { terminalId: `t-${request.sessionId}-2` }));
    },
    attachSessionOutput: (sessionId, onOutput) => {
      backend.outputs.set(sessionId, onOutput);
      return Promise.resolve();
    },
    renameSession: (sessionId, name) => Promise.resolve(session(sessionId, { name })),
    closeSession: () => Promise.resolve(),
    typeIntoSession: () => Promise.resolve(),
    sessionLocation: (sessionId) => rejectWith("notFound", { sessionId }),
    defaultLaunchOptions: (_projectId, provider) =>
      Promise.resolve(provider === "claude" ? CLAUDE_DEFAULTS : CODEX_DEFAULTS),
    suggestSessionName: (_projectId, provider) => Promise.resolve(defaultName(provider, backend.created + 1)),
    onSessionChanged: sessionChanged.listen,
  },
  ["terminalIdOf"],
);
export const mockSessionsApi = fake.mock;

/** No session open or made, no listener, every call on its fake again (call in `beforeEach`). */
export function resetSessionsApiFake(): void {
  fake.reset();
  backend.open = [];
  backend.created = 0;
  backend.outputs.clear();
  sessionChanged.reset();
}
