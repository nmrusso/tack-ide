import { vi } from "vitest";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import type * as AssistApi from "./assistApi";
import type { AssistProgress } from "../domain/types";

/** `assist-progress`, as the fake delivers it. */
const progress = fakeEvent<AssistProgress>();
let started = 0;

/** Fires one `assist-progress` event to whoever listens through the fake. */
export function emitAssist(event: AssistProgress): void {
  progress.emit(event);
}

/** How many `assist-progress` listeners are attached now. */
export function assistListenerCount(): number {
  return progress.listeners();
}

/**
 * An assist API for tests: `startAssist` answers `r1`, `r2`… (no event fires on its own: tests emit
 * them with `emitAssist`), `cancelAssist` resolves, no file matches a mention. Each function is a
 * `vi.fn`; `resetAssistApiFake` puts them back.
 */
export async function mockAssistApi(importOriginal: <T>() => Promise<T>): Promise<typeof AssistApi> {
  const actual = await importOriginal<typeof AssistApi>();
  return {
    isAssistCommandError: actual.isAssistCommandError,
    startAssist: vi.fn(() => {
      started += 1;
      return Promise.resolve(`r${started}`);
    }),
    cancelAssist: vi.fn(() => Promise.resolve()),
    onAssistProgress: vi.fn(progress.listen),
    findMentionCandidates: vi.fn(() => Promise.resolve([])),
  };
}

/** Back to the fake's behavior with no listener and ids from `r1` again (call in `beforeEach`). */
export function resetAssistApiFake(mocked: typeof AssistApi): void {
  for (const fn of Object.values(mocked)) {
    if (vi.isMockFunction(fn)) fn.mockReset();
  }
  progress.reset();
  started = 0;
}
