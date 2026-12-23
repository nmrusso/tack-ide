import { vi } from "vitest";

/** The mock factory for `vi.mock("@/features/documents/adapters/thumbnail", …)` (jsdom draws nothing): the small copy names its original. */
export function mockThumbnail(): { shrinkImage: (source: string) => Promise<string | null> } {
  return { shrinkImage: vi.fn((source: string) => Promise.resolve(`${source}#small`)) };
}
