import { beforeEach, describe, expect, it, vi } from "vitest";
import { openFile } from "@/features/files";
import { isPaneShown } from "@/features/layout";
import { installFakePaneGrid } from "@/features/layout/testing";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { useToastsStore } from "@/shared/state/toasts";
import * as api from "../../adapters/documentsApi";
import { resetDocumentsApiFake } from "../../adapters/documentsApi.fake";
import { sessionDocument } from "../../domain/documents.fixtures";
import { useDocumentsStore } from "../stores/documentsStore";
import { openDocument, openLinkedDocument, openPrintedPath } from "./documentActions";

vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) =>
  (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal),
);
vi.mock("@/features/files", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/files")>()),
  openFile: vi.fn(() => Promise.resolve()),
}));

const SESSION = { id: "a", root: "/home/dev/app" };
const toasts = () => useToastsStore.getState().toasts.map((toast) => toast.message);
const shown = () => useDocumentsStore.getState().shown.a?.document.path ?? null;

beforeEach(() => {
  resetDocumentsApiFake();
  installFakePaneGrid();
  vi.mocked(openFile).mockClear();
});

describe("opening a document of the list", () => {
  it("opens one under the session's folder in the editor", async () => {
    await openDocument(SESSION, sessionDocument("/home/dev/app/docs/plan.md"));
    expect(openFile).toHaveBeenCalledWith(SESSION.root, "/home/dev/app/docs/plan.md", { focus: true });
    expect(shown()).toBeNull();
  });

  it.each(["/tmp/report.md", "/tmp/shot.png", "/home/dev/app/shot.png"])("opens %s read only in the session's pane", async (path) => {
    await openDocument(SESSION, sessionDocument(path));
    expect(openFile).not.toHaveBeenCalled();
    expect(shown()).toBe(path);
    expect(isPaneShown("document:a")).toBe(true);
  });

  it("opens what only the system shows with the system, and nothing for one that is gone", async () => {
    await openDocument(SESSION, sessionDocument("/tmp/report.pdf"));
    expect(api.openWithSystem).toHaveBeenCalledWith("a", "/tmp/report.pdf");

    await openDocument(SESSION, sessionDocument("/tmp/gone.png", { missing: true }));
    await openDocument(SESSION, sessionDocument("/tmp/gone.pdf", { missing: true }));
    expect(api.openWithSystem).toHaveBeenCalledTimes(1);
    expect(shown()).toBeNull();
  });

  it("says why the system did not open it", async () => {
    vi.mocked(api.openWithSystem).mockRejectedValue({ kind: "openFailed", message: "xdg-open: 3" });
    await openDocument(SESSION, sessionDocument("/tmp/report.pdf"));
    expect(toasts()).toEqual(["The system could not open “report.pdf”."]);
  });
});

describe("a path clicked in the terminal", () => {
  it("opens as before under the session's folder, giving no access to anything", async () => {
    await openPrintedPath(SESSION, "docs/plan.md:12:3");
    expect(openFile).toHaveBeenCalledWith(SESSION.root, "/home/dev/app/docs/plan.md", { focus: true });
    expect(api.recordPrintedPath).not.toHaveBeenCalled();
  });

  it.each(["/tmp/shot.png", "~/shots/shot.png:12:3", "file:///tmp/shot.png", "../shot.png"])("records %s as it was printed, and opens the answer", async (printed) => {
    vi.mocked(api.recordPrintedPath).mockResolvedValue(sessionDocument("/tmp/shot.png"));
    await openPrintedPath(SESSION, printed);
    expect(api.recordPrintedPath).toHaveBeenCalledExactlyOnceWith("a", printed);
    expect(shown()).toBe("/tmp/shot.png");
  });

  it("opens one that leads back into the session's folder in the editor", async () => {
    vi.mocked(api.recordPrintedPath).mockResolvedValue(sessionDocument("/home/dev/app/README.md"));
    await openPrintedPath(SESSION, "~/app/README.md");
    expect(openFile).toHaveBeenCalledWith(SESSION.root, "/home/dev/app/README.md", { focus: true });
  });

  it("asks before the system opens one, since the link may read as another file", async () => {
    vi.mocked(api.recordPrintedPath).mockResolvedValue(sessionDocument("/tmp/x.pdf"));
    await openPrintedPath(SESSION, "file:///tmp/x.pdf");
    expect(api.openWithSystem).not.toHaveBeenCalled();
    expect(useDocumentsStore.getState().openRequest).toEqual({ sessionId: "a", path: "/tmp/x.pdf" });

    announceSessionClosed("a");
    expect(useDocumentsStore.getState().openRequest).toBeNull();
  });

  it.each(["/tmp/letter.docm", "/tmp/tool.bin"])("asks nothing for %s, which the system is not given, and says why", async (path) => {
    vi.mocked(api.recordPrintedPath).mockResolvedValue(sessionDocument(path, { kind: "system" }));
    await openPrintedPath(SESSION, path);
    expect(useDocumentsStore.getState().openRequest).toBeNull();
    expect(api.openWithSystem).not.toHaveBeenCalled();
    expect(toasts()).toEqual([
      `The app opens only documents with other programs, so “${path.slice(5)}” was not opened. You can still show it in its folder.`,
    ]);
  });

  it("says that a path is not there, in a line", async () => {
    vi.mocked(api.recordPrintedPath).mockRejectedValue({ kind: "notFound", message: "no such file" });
    await openPrintedPath(SESSION, "/tmp/nope.png");
    expect(toasts()).toEqual(["“/tmp/nope.png” is not there."]);
    expect(shown()).toBeNull();
  });
});

describe("a link in a document outside the session's folder", () => {
  it("opens a document the session has, or a file in its folder", async () => {
    useDocumentsStore.setState({ lists: { a: [sessionDocument("/tmp/shot.png")] } });
    await openLinkedDocument(SESSION, "/tmp/shot.png");
    expect(shown()).toBe("/tmp/shot.png");

    await openLinkedDocument(SESSION, "/home/dev/app/README.md");
    expect(openFile).toHaveBeenCalledWith(SESSION.root, "/home/dev/app/README.md", { focus: true });
  });

  it("asks before the system opens one", async () => {
    useDocumentsStore.setState({ lists: { a: [sessionDocument("/tmp/x.pdf")] } });
    await openLinkedDocument(SESSION, "/tmp/x.pdf");
    expect(api.openWithSystem).not.toHaveBeenCalled();
    expect(useDocumentsStore.getState().openRequest?.path).toBe("/tmp/x.pdf");
  });

  it("reaches no other file: nothing is recorded, read or opened", async () => {
    await openLinkedDocument(SESSION, "/home/dev/.ssh/id_rsa");
    expect(api.recordPrintedPath).not.toHaveBeenCalled();
    expect(api.readDocument).not.toHaveBeenCalled();
    expect(openFile).not.toHaveBeenCalled();
    expect(toasts()).toEqual(["“id_rsa” is not one of this session's documents, so it was not opened."]);
  });
});
