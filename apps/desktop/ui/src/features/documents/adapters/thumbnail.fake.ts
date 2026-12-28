import { vi } from "vitest";
import type * as Thumbnail from "./thumbnail";

/** The mock factory for `vi.mock("@/features/documents/adapters/thumbnail", …)` (jsdom draws nothing): the small copy names its original. */
export function mockThumbnail(): Pick<typeof Thumbnail, "shrinkImage"> {
  return { shrinkImage: vi.fn((source: string) => Promise.resolve(`${source}#small`)) };
}
