import { beforeEach, describe, expect, it, vi } from "vitest";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { flushPromises } from "@/shared/testing/settle";
import * as api from "../../adapters/documentsApi";
import { resetDocumentsApiFake } from "../../adapters/documentsApi.fake";
import { sessionDocument } from "../../domain/documents.fixtures";
import { useDocumentsStore } from "./documentsStore";

vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) =>
  (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal),
);

const store = () => useDocumentsStore.getState();
const change = (sessionId: string, ...added: string[]) => {
  store().apply({ sessionId, added });
};

beforeEach(resetDocumentsApiFake);

describe("new documents", () => {
  it("are counted per session, each once, while its tab is not in front", () => {
    change("a", "/tmp/1.png", "/tmp/2.png");
    change("a", "/tmp/2.png");
    change("b", "/tmp/3.png");
    change("b");

    expect(store().unseen).toEqual({ a: ["/tmp/1.png", "/tmp/2.png"], b: ["/tmp/3.png"] });
  });

  it("are new no more once their session is in front, and later ones there are not counted", () => {
    change("a", "/tmp/1.png");
    change("b", "/tmp/2.png");

    store().setInView("a");
    change("a", "/tmp/3.png");

    expect(store().unseen).toEqual({ b: ["/tmp/2.png"] });

    store().setInView(null);
    change("a", "/tmp/4.png");
    expect(store().unseen.a).toEqual(["/tmp/4.png"]);
  });
});

describe("a session's list", () => {
  it("is read when asked for, and again on each change", async () => {
    await store().load("a");
    expect(api.listDocuments).toHaveBeenCalledTimes(1);

    vi.mocked(api.listDocuments).mockResolvedValue([sessionDocument("/tmp/1.png")]);
    change("a", "/tmp/1.png");
    await flushPromises();

    expect(store().lists.a).toEqual([sessionDocument("/tmp/1.png")]);
  });

  it("is not read for a session nobody looked at", () => {
    change("a", "/tmp/1.png");
    expect(api.listDocuments).not.toHaveBeenCalled();
  });

  it("goes with everything else of the session when it closes", async () => {
    await store().load("a");
    change("a", "/tmp/1.png");
    store().setShown("a", { document: sessionDocument("/tmp/1.png"), root: "/app" });

    announceSessionClosed("a");

    expect(store()).toMatchObject({ lists: {}, loadStates: {}, unseen: {}, shown: {} });
  });
});
