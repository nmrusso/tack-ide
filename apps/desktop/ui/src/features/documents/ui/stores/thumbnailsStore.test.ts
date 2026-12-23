import { beforeEach, describe, expect, it, vi } from "vitest";
import type { FileContentView } from "@/bindings";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { flushPromises } from "@/shared/testing/settle";
import * as api from "../../adapters/documentsApi";
import { resetDocumentsApiFake } from "../../adapters/documentsApi.fake";
import { shrinkImage } from "../../adapters/thumbnail";
import { sessionDocument } from "../../domain/documents.fixtures";
import { thumbnailKey, useThumbnailsStore, wantThumbnail } from "./thumbnailsStore";

vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) =>
  (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal),
);
vi.mock("@/features/documents/adapters/thumbnail", async () => (await import("@/features/documents/adapters/thumbnail.fake")).mockThumbnail());

const want = (name: string, sessionId = "a", lastAt = 1) => {
  const document = sessionDocument(`/tmp/${name}`, { lastAt });
  return wantThumbnail({ key: thumbnailKey(sessionId, document), sessionId, path: document.path });
};
const key = (name: string) => thumbnailKey("a", sessionDocument(`/tmp/${name}`, { lastAt: 1 }));
const thumbnails = () => useThumbnailsStore.getState().thumbnails;

/** Reads answer when the test says so. */
let answers: ((content: FileContentView) => void)[] = [];
const image: FileContentView = { kind: "image", data: "data:image/png;base64,AA" };

beforeEach(() => {
  resetDocumentsApiFake();
  answers = [];
  vi.mocked(api.readDocument).mockImplementation(() => new Promise((resolve) => answers.push(resolve)));
});

async function answerAll(content: FileContentView = image) {
  while (answers.length > 0) {
    for (const answer of answers.splice(0)) answer(content);
    await flushPromises();
  }
}

describe("thumbnails", () => {
  it("are read two at a time, in order, and only the small copy is kept", async () => {
    const leave = ["1.png", "2.png", "3.png"].map((name) => want(name));
    expect(vi.mocked(api.readDocument).mock.calls).toEqual([["a", "/tmp/1.png"], ["a", "/tmp/2.png"]]);

    answers.shift()?.(image);
    await flushPromises();
    expect(api.readDocument).toHaveBeenLastCalledWith("a", "/tmp/3.png");

    await answerAll();
    expect(thumbnails().get(key("3.png"))).toBe("data:image/png;base64,AA#small");
    for (const stop of leave) stop();
  });

  it("are not read for a row that left the view while it waited", async () => {
    const leave = [want("1.png"), want("2.png")];
    want("3.png")();
    await answerAll();

    expect(api.readDocument).toHaveBeenCalledTimes(2);
    for (const stop of leave) stop();
  });

  it("stay bounded: the ones seen longest ago go, never one in view", async () => {
    const stay = want("0.png");
    await answerAll();
    for (let i = 1; i <= 80; i++) {
      const leave = want(`${String(i)}.png`);
      await answerAll();
      leave();
    }

    expect(thumbnails().size).toBeLessThanOrEqual(62);
    expect(thumbnails().has(key("0.png"))).toBe(true);
    expect(thumbnails().has(key("1.png"))).toBe(false);
    expect(thumbnails().has(key("80.png"))).toBe(true);
    stay();
  });

  it("are read again when the row comes back into view after a read that failed", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.readDocument).mockRejectedValueOnce({ kind: "unreadable", message: "busy" });
    const leave = want("1.png");
    await flushPromises();
    expect(warn).toHaveBeenCalledTimes(1);
    expect(thumbnails().size).toBe(0);
    leave();

    want("1.png");
    await answerAll();
    expect(thumbnails().get(key("1.png"))).toBe("data:image/png;base64,AA#small");
  });

  it("are read again for a picture written again, and not for one too large", async () => {
    want("1.png")();
    await answerAll({ kind: "tooLarge", size: 30, limit: 20 });
    want("1.png")();
    expect(api.readDocument).toHaveBeenCalledTimes(1);

    want("1.png", "a", 2)();
    expect(api.readDocument).toHaveBeenCalledTimes(2);
    await answerAll();

    // Few bytes, too many pixels.
    vi.mocked(shrinkImage).mockResolvedValueOnce(null);
    want("2.png")();
    await answerAll();
    want("2.png")();
    expect(api.readDocument).toHaveBeenCalledTimes(3);
    expect(thumbnails().has(key("2.png"))).toBe(false);
  });

  it("go with their session", async () => {
    want("1.png")();
    want("1.png", "ab")();
    await answerAll();
    expect(thumbnails().size).toBe(2);

    announceSessionClosed("a");

    expect(thumbnails().size).toBe(1);
  });
});
