import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FileContentView } from "@/bindings";
import { openFile } from "@/features/files";
import { setMaximizedPane, usePanelLayoutStore } from "@/features/layout";
import { FakePaneGrid, installFakePaneGrid } from "@/features/layout/testing";
import * as clipboard from "@/shared/adapters/clipboard";
import { i18n } from "@/shared/i18n";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { useToastsStore } from "@/shared/state/toasts";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { pngOf } from "@/shared/testing/pictures";
import { settle } from "@/shared/testing/settle";
import * as api from "../../adapters/documentsApi";
import { emitDocumentsChanged, resetDocumentsApiFake } from "../../adapters/documentsApi.fake";
import { sessionDocument } from "../../domain/documents.fixtures";
import type { DocumentSession, SessionDocument } from "../../domain/types";
import { showDocumentsTab } from "../actions/documentActions";
import { useDocuments } from "../hooks/useDocuments";
import { useDocumentsStore } from "../stores/documentsStore";
import { registerDocumentPaneKind } from "./documentPaneKind";
import { DocumentsPanel } from "./DocumentsPanel";
import { NewDocumentsCount } from "./NewDocumentsCount";
import { OpenUnshownFile } from "./OpenWithSystemButton";
import { OpenWithSystemDialog } from "./OpenWithSystemDialog";

/** The documents feature at its own boundary: its tab and its pane (through the layout ports), the backend faked at the adapter. */

vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) =>
  (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal),
);
vi.mock("@/features/documents/adapters/thumbnail", async () => (await import("@/features/documents/adapters/thumbnail.fake")).mockThumbnail());
vi.mock("@/shared/adapters/clipboard");
vi.mock("@/features/files", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/files")>()),
  openFile: vi.fn(() => Promise.resolve()),
}));

const A: DocumentSession = { id: "a", root: "/home/dev/app" };
const NOW = Date.UTC(2026, 11, 22, 12);
const HOUR = 3_600_000;
const LIST: SessionDocument[] = [
  sessionDocument("/tmp/shots/home.png", { lastAt: NOW - HOUR }),
  sessionDocument("/home/dev/reports/audit.md", { lastAt: NOW - 2 * HOUR }),
  sessionDocument("/home/dev/app/docs/cart.png", { lastAt: NOW - 3 * HOUR }),
  sessionDocument("/tmp/gone.png", { missing: true, lastAt: null }),
  sessionDocument("/tmp/summary.pdf", { lastAt: NOW - 24 * HOUR }),
  sessionDocument("/tmp/shots/pay.png", { lastAt: NOW - 25 * HOUR }),
];
const CONTENTS: Record<string, FileContentView> = {
  "/home/dev/reports/audit.md": {
    kind: "text",
    content: "# Audit\n\n[shot](../../../tmp/shots/home.png) [secret](../.ssh/id_rsa)\n\n![inline](../../../etc/x.png)",
    version: { hash: "1", modifiedMs: 1 },
  },
};
const onEscape = vi.fn();
let unregister: () => void = () => undefined;

beforeEach(() => {
  resetDocumentsApiFake();
  installFakePaneGrid();
  installFakeResizeObserver();
  installCodeMirrorDomStubs();
  onEscape.mockClear();
  vi.mocked(openFile).mockClear();
  unregister = registerDocumentPaneKind({ onEscape });
  vi.spyOn(Date, "now").mockReturnValue(NOW);
  vi.mocked(api.listDocuments).mockImplementation((id) => Promise.resolve(id === "a" ? LIST : []));
  vi.mocked(api.readDocument).mockImplementation((_id, path) =>
    Promise.resolve(CONTENTS[path] ?? { kind: "image", data: pngOf(800, 600, path) }),
  );
});
afterEach(() => {
  unregister();
});

function Harness({ session, isTabShown }: { session: DocumentSession | null; isTabShown: boolean }) {
  useDocuments();
  return (
    <>
      <div role="tab">
        Documents
        <NewDocumentsCount sessionId={session?.id ?? null} />
      </div>
      {isTabShown && <DocumentsPanel session={session} />}
      <FakePaneGrid projectId="p" />
    </>
  );
}

async function renderDocuments(session: DocumentSession | null = A, isTabShown = true) {
  const ui = (next: DocumentSession | null, shown: boolean) => (
    <StrictMode>
      <Harness session={next} isTabShown={shown} />
    </StrictMode>
  );
  const view = render(ui(session, isTabShown));
  await settle();
  return {
    user: userEvent.setup(),
    show: async (next: DocumentSession | null, shown = true) => {
      view.rerender(ui(next, shown));
      await settle();
    },
  };
}

const list = () => screen.getByRole("list", { name: "Session documents" });
const row = (name: string) => within(list()).getByRole("button", { name: new RegExp(`^${name.replace(".", "\\.")}`) });
const pane = () => screen.getByRole("document");
const picture = () => within(pane()).getByRole("img");

describe("the Documents tab", () => {
  it("lists the session's documents: picture or icon, name, short folder, kind and when", async () => {
    await renderDocuments();

    expect(within(list()).getAllByRole("listitem")).toHaveLength(LIST.length);
    expect(row("home.png")).toHaveAccessibleName(/home\.png\s*Image\s*1 hour ago\s*\/tmp\/shots/);
    expect(row("audit.md")).toHaveTextContent("~/reports");
    expect(row("cart.png")).toHaveTextContent("docs");
    expect(within(row("audit.md")).getByText("audit.md")).toHaveAttribute("title", "/home/dev/reports/audit.md");
    expect(list().querySelectorAll("img[data-thumbnail]")).toHaveLength(3);
    // Never the ones that are gone, nor what is no image.
    expect(vi.mocked(api.readDocument).mock.calls.map(([, path]) => path).sort()).toEqual([
      "/home/dev/app/docs/cart.png",
      "/tmp/shots/home.png",
      "/tmp/shots/pay.png",
    ]);
  });

  it("reads thumbnails only for the rows in view, and drops them when they leave it", async () => {
    const observed = new Map<Element, (isIntersecting: boolean) => void>();
    vi.stubGlobal(
      "IntersectionObserver",
      class {
        constructor(private readonly report: IntersectionObserverCallback) {}
        observe(element: Element) {
          observed.set(element, (isIntersecting) => {
            this.report([{ isIntersecting } as IntersectionObserverEntry], this as unknown as IntersectionObserver);
          });
        }
        disconnect() {
          return undefined;
        }
      },
    );
    await renderDocuments();
    expect(api.readDocument).not.toHaveBeenCalled();
    const place = [...observed.keys()].find((element) => row("pay.png").contains(element));
    const setInView = async (isIntersecting: boolean) => {
      act(() => {
        if (place) observed.get(place)?.(isIntersecting);
      });
      await settle();
    };

    await setInView(true);
    expect(api.readDocument).toHaveBeenCalledExactlyOnceWith("a", "/tmp/shots/pay.png");
    expect(list().querySelectorAll("img[data-thumbnail]")).toHaveLength(1);

    await setInView(false);
    expect(list().querySelectorAll("img[data-thumbnail]")).toHaveLength(0);
    vi.unstubAllGlobals();
  });

  it("marks a document that is gone, which opens nothing", async () => {
    const { user } = await renderDocuments();
    expect(row("gone.png")).toHaveTextContent("No longer there");
    expect(row("gone.png")).toHaveAttribute("aria-disabled", "true");

    await user.click(row("gone.png"));

    expect(screen.queryByRole("document")).not.toBeInTheDocument();
  });

  it("says what will appear, for each agent, and asks for a session without one", async () => {
    const { show } = await renderDocuments({ id: "empty", root: "/x" });
    expect(screen.getByText("No documents yet")).toBeInTheDocument();
    expect(screen.getByText("Claude Code")).toBeInTheDocument();
    expect(screen.getByText("Codex")).toBeInTheDocument();

    await show(null);
    expect(screen.getByText("Select a session to see its documents.")).toBeInTheDocument();
  });

  it("says when the list could not be read, and reads it again", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listDocuments).mockRejectedValue({ kind: "storage", message: "locked" });
    const { user } = await renderDocuments();
    expect(screen.getByRole("alert")).toHaveTextContent("The session's documents could not be read.");

    vi.mocked(api.listDocuments).mockResolvedValue(LIST);
    await user.click(screen.getByRole("button", { name: "Try again" }));

    expect(within(list()).getAllByRole("listitem")).toHaveLength(LIST.length);
  });

  it("is one Tab stop, moved with the arrows, Home and End; Esc goes back to the terminal", async () => {
    const { user } = await renderDocuments();
    act(showDocumentsTab);
    await settle();
    expect(row("home.png")).toHaveFocus();

    await user.keyboard("{ArrowDown}");
    expect(row("audit.md")).toHaveFocus();
    expect(within(list()).getAllByRole("button").filter((button) => button.tabIndex === 0)).toHaveLength(2);
    await user.keyboard("{End}");
    expect(row("pay.png")).toHaveFocus();
    await user.keyboard("{ArrowDown}{Home}");
    expect(row("home.png")).toHaveFocus();

    await user.keyboard("{Escape}");
    expect(onEscape).toHaveBeenCalledTimes(1);
  });

  it("takes the keyboard when it is asked for with nothing to list, uncovering the side panel", async () => {
    usePanelLayoutStore.getState().setCollapsed("right", true);
    await renderDocuments({ id: "empty", root: "/x" });
    act(showDocumentsTab);
    await settle();
    expect(usePanelLayoutStore.getState().right.collapsed).toBe(false);
    expect(screen.getByRole("region", { name: "Session documents" })).toHaveFocus();
  });

  it("offers opening with the system, the folder and the path from the row's button and its context menu", async () => {
    vi.mocked(clipboard.writeClipboardText).mockResolvedValue();
    const { user } = await renderDocuments();

    row("audit.md").focus();
    await user.tab();
    expect(screen.getByRole("button", { name: "Actions for audit.md" })).toHaveFocus();
    await user.keyboard("{Enter}");
    await user.click(screen.getByRole("menuitem", { name: "Open with the system" }));
    expect(api.openWithSystem).toHaveBeenCalledWith("a", "/home/dev/reports/audit.md");

    fireEvent.contextMenu(row("audit.md"));
    await user.click(screen.getByRole("menuitem", { name: "Copy path" }));
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith("/home/dev/reports/audit.md");

    vi.mocked(api.revealDocument).mockRejectedValue({ kind: "revealFailed", message: "raw" });
    fireEvent.contextMenu(row("audit.md"));
    await user.click(screen.getByRole("menuitem", { name: "Show in folder" }));
    await settle();
    expect(useToastsStore.getState().toasts.map((toast) => toast.message)).toEqual(["The file manager could not show “audit.md”."]);
  });

  it("only offers the path of one that is gone", async () => {
    await renderDocuments();
    fireEvent.contextMenu(row("gone.png"));
    expect(screen.getByRole("menuitem", { name: "Open with the system" })).toHaveAttribute("aria-disabled", "true");
    expect(screen.getByRole("menuitem", { name: "Show in folder" })).toHaveAttribute("aria-disabled", "true");
    expect(screen.getByRole("menuitem", { name: "Copy path" })).not.toHaveAttribute("aria-disabled");
  });
});

describe("a file deleted meanwhile", () => {
  it("is marked once the tab is shown again, or once it could not be opened", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const { user, show } = await renderDocuments();
    const without = (...paths: string[]) => LIST.map((one) => (paths.includes(one.path) ? { ...one, missing: true } : one));

    vi.mocked(api.listDocuments).mockResolvedValue(without("/tmp/shots/pay.png"));
    await show(A, false);
    await show(A);
    expect(row("pay.png")).toHaveTextContent("No longer there");

    vi.mocked(api.listDocuments).mockResolvedValue(without("/tmp/shots/home.png"));
    vi.mocked(api.readDocument).mockRejectedValue({ kind: "notFound", message: "raw" });
    await user.click(row("home.png"));
    await settle();
    expect(within(pane()).getByRole("alert")).toHaveTextContent("“home.png” is not there.");
    expect(row("home.png")).toHaveTextContent("No longer there");
  });
});

describe("the count of new documents", () => {
  const tab = () => screen.getByRole("tab");

  it("is in the tab's name until its session's documents are in front", async () => {
    const { show } = await renderDocuments(A, false);
    emitDocumentsChanged({ sessionId: "a", added: ["/tmp/1.png", "/tmp/2.png"] });
    emitDocumentsChanged({ sessionId: "b", added: ["/tmp/3.png"] });
    expect(tab()).toHaveAccessibleName("Documents, 2 new");

    await show({ id: "b", root: "/b" }, false);
    expect(tab()).toHaveAccessibleName("Documents, 1 new");

    await show(A);
    expect(tab()).toHaveAccessibleName("Documents");
    await show({ id: "b", root: "/b" }, false);
    expect(tab()).toHaveAccessibleName("Documents, 1 new");
  });

  it("goes on while the side panel is hidden or a pane covers it", async () => {
    await renderDocuments();
    act(() => {
      usePanelLayoutStore.getState().setCollapsed("right", true);
    });
    emitDocumentsChanged({ sessionId: "a", added: ["/tmp/1.png"] });
    await settle();
    expect(tab()).toHaveAccessibleName("Documents, 1 new");

    act(() => {
      usePanelLayoutStore.getState().setCollapsed("right", false);
    });
    expect(tab()).toHaveAccessibleName("Documents");

    act(() => {
      setMaximizedPane("s");
    });
    emitDocumentsChanged({ sessionId: "a", added: ["/tmp/2.png"] });
    await settle();
    expect(tab()).toHaveAccessibleName("Documents, 1 new");
  });
});

describe("a document's pane", () => {
  it("goes through the images of the list with the arrows and the buttons, stopping at the ends", async () => {
    const { user } = await renderDocuments();
    await user.click(row("home.png"));
    await settle();
    expect(pane()).toHaveFocus();
    expect(pane()).toHaveAccessibleName("home.png, read only");
    expect(picture()).toHaveAttribute("src", pngOf(800, 600, "/tmp/shots/home.png"));
    expect(screen.getByRole("status")).toHaveTextContent("home.png, 1 of 3");
    expect(row("home.png")).toHaveAttribute("aria-current", "true");

    await user.keyboard("{ArrowLeft}");
    expect(picture()).toHaveAttribute("alt", "home.png");
    await user.keyboard("{ArrowRight}");
    await settle();
    // Inside the project: still in this pane, not in the editor.
    expect(picture()).toHaveAttribute("alt", "cart.png");
    expect(openFile).not.toHaveBeenCalled();

    const next = screen.getByRole("button", { name: "Next image" });
    await user.click(next);
    await settle();
    expect(picture()).toHaveAttribute("alt", "pay.png");
    expect(screen.getByRole("status")).toHaveTextContent("3 of 3");
    expect(next).toHaveFocus();
    expect(next).toHaveAttribute("aria-disabled", "true");
    await user.click(next);
    expect(picture()).toHaveAttribute("alt", "pay.png");
    expect(screen.getAllByRole("document")).toHaveLength(1);
    expect(screen.getByRole("region", { name: "pay.png" })).toBeInTheDocument();
  });

  it("fits an image, shows it at its real size with a click or the button, and fits the next one", async () => {
    const { user } = await renderDocuments();
    await user.click(row("home.png"));
    await settle();
    expect(picture()).toHaveAttribute("data-size", "fit");

    await user.click(picture());
    expect(picture()).toHaveAttribute("data-size", "actual");
    await user.click(screen.getByRole("button", { name: "Fit to the pane" }));
    expect(picture()).toHaveAttribute("data-size", "fit");
    await user.click(screen.getByRole("button", { name: "Real size" }));
    pane().focus();
    await user.keyboard("{ArrowRight}");
    await settle();
    expect(picture()).toHaveAttribute("data-size", "fit");
  });

  it("renders an outside Markdown, whose links open only what the session has and whose images load nothing", async () => {
    const { user } = await renderDocuments();
    await user.click(row("audit.md"));
    await settle();
    expect(within(pane()).getByRole("heading", { name: "Audit" })).toBeInTheDocument();
    expect(within(pane()).queryByRole("img", { name: "inline" })?.tagName).not.toBe("IMG");
    vi.mocked(api.readDocument).mockClear();

    await user.click(within(pane()).getByRole("link", { name: "secret" }));
    await settle();
    expect(api.readDocument).not.toHaveBeenCalled();
    expect(api.recordPrintedPath).not.toHaveBeenCalled();
    expect(useToastsStore.getState().toasts).toHaveLength(1);

    await user.click(within(pane()).getByRole("link", { name: "shot" }));
    await settle();
    expect(picture()).toHaveAttribute("alt", "home.png");
  });

  it.each([
    ["a table", "/tmp/data.tsv", "a\tb\n1\t2", () => screen.getByRole("cell", { name: "2" })],
    ["a text", "/tmp/out.txt", "hello there", () => screen.getByRole("textbox", { name: "out.txt, read only" })],
  ])("shows %s read only", async (_kind, path, content, shown) => {
    vi.mocked(api.listDocuments).mockResolvedValue([sessionDocument(path)]);
    vi.mocked(api.readDocument).mockResolvedValue({ kind: "text", content, version: { hash: "1", modifiedMs: 1 } });
    const { user } = await renderDocuments();
    await user.click(within(list()).getByRole("button", { name: new RegExp(`^${path.slice("/tmp/".length)}`) }));
    await waitFor(shown);
    expect(document.querySelector("[contenteditable=true]")).toBeNull();
    if (path.endsWith(".txt")) expect(shown()).toHaveFocus();
  });

  it("keeps the keyboard in a text the agent goes on writing", async () => {
    const log = sessionDocument("/tmp/out.txt");
    vi.mocked(api.listDocuments).mockResolvedValue([log]);
    vi.mocked(api.readDocument).mockResolvedValue({ kind: "text", content: "one", version: { hash: "1", modifiedMs: 1 } });
    const { user } = await renderDocuments();
    await user.click(row("out.txt"));
    const text = () => screen.getByRole("textbox", { name: "out.txt, read only" });
    await waitFor(() => {
      expect(text()).toHaveFocus();
    });

    vi.mocked(api.listDocuments).mockResolvedValue([{ ...log, lastAt: NOW }]);
    vi.mocked(api.readDocument).mockResolvedValue({ kind: "text", content: "two", version: { hash: "2", modifiedMs: 2 } });
    emitDocumentsChanged({ sessionId: "a", added: [] });

    await waitFor(() => {
      expect(text()).toHaveTextContent("two");
    });
    expect(text()).toHaveFocus();
  });

  it("offers the system for what it does not show, and says why one could not be read", async () => {
    vi.mocked(api.readDocument).mockResolvedValue({ kind: "tooLarge", size: 40_000_000, limit: 20_000_000 });
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const { user } = await renderDocuments();
    await user.click(row("audit.md"));
    await settle();
    await user.click(screen.getByRole("button", { name: "Open with the system" }));
    expect(api.openWithSystem).toHaveBeenCalledWith("a", "/home/dev/reports/audit.md");

    vi.mocked(api.readDocument).mockRejectedValue({ kind: "unreadable", message: "raw" });
    await user.click(row("pay.png"));
    await settle();
    expect(within(pane()).getByRole("alert")).toHaveTextContent("“pay.png” could not be read. Check its permissions.");
  });

  it("draws no picture that would take gigabytes: it says so and offers the system", async () => {
    vi.mocked(api.readDocument).mockResolvedValue({ kind: "image", data: pngOf(30_000, 30_000) });
    const { user } = await renderDocuments();
    await user.click(row("home.png"));
    await settle();

    expect(within(pane()).getByText("This image is too large to show: 30000 × 30000 pixels. The limit is 50 megapixels.")).toBeInTheDocument();
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Real size" })).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Open with the system" }));
    expect(api.openWithSystem).toHaveBeenCalledWith("a", "/tmp/shots/home.png");
  });

  it("does not offer the system for a file it is not given", async () => {
    vi.mocked(api.listDocuments).mockResolvedValue([sessionDocument("/tmp/letter.docm"), sessionDocument("/tmp/main.rs")]);
    vi.mocked(api.readDocument).mockResolvedValue({ kind: "binary", size: 10 });
    const { user } = await renderDocuments();
    fireEvent.contextMenu(row("letter.docm"));
    expect(screen.getAllByRole("menuitem").map((item) => item.textContent)).toEqual(["Show in folder", "Copy path"]);
    await user.keyboard("{Escape}");

    await user.click(row("main.rs"));
    await settle();
    expect(pane()).toHaveTextContent("binary");
    expect(screen.queryByRole("button", { name: "Open with the system" })).not.toBeInTheDocument();
  });

  it("is read again when the document changes", async () => {
    const { user } = await renderDocuments();
    await user.click(row("home.png"));
    await settle();
    vi.mocked(api.readDocument).mockClear();
    vi.mocked(api.listDocuments).mockResolvedValue(LIST.map((one, i) => (i === 0 ? { ...one, lastAt: NOW } : one)));

    emitDocumentsChanged({ sessionId: "a", added: [] });
    await settle();

    expect(vi.mocked(api.readDocument).mock.calls.filter(([, path]) => path === "/tmp/shots/home.png")).not.toHaveLength(0);
  });

  it("leaves for the terminal with Esc, and goes when its session closes", async () => {
    const { user } = await renderDocuments();
    await user.click(row("home.png"));
    await user.keyboard("{Escape}");
    expect(onEscape).toHaveBeenCalledTimes(1);

    act(() => {
      announceSessionClosed("a");
    });
    expect(screen.queryByRole("document")).not.toBeInTheDocument();
    expect(useDocumentsStore.getState().shown).toEqual({});
  });
});

describe("a link that leads to what the system opens", () => {
  const ask = (path: string) => {
    act(() => {
      useDocumentsStore.setState({ openRequest: { sessionId: "a", path } });
    });
  };

  it("shows its real path and opens it only when the user agrees, with the keyboard back where it was", async () => {
    const user = userEvent.setup();
    render(
      <>
        <button type="button">Terminal</button>
        <OpenWithSystemDialog />
      </>,
    );
    screen.getByRole("button", { name: "Terminal" }).focus();

    ask("/tmp/x.pdf");
    const dialog = screen.getByRole("alertdialog", { name: "Open with another program?" });
    expect(dialog).toHaveTextContent("/tmp/x.pdf");
    expect(within(dialog).getByRole("button", { name: "Cancel" })).toHaveFocus();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(api.openWithSystem).not.toHaveBeenCalled();
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Terminal" })).toHaveFocus();
    });

    ask("/tmp/x.pdf");
    await user.tab();
    await user.keyboard("{Enter}");
    expect(api.openWithSystem).toHaveBeenCalledExactlyOnceWith("a", "/tmp/x.pdf");
    expect(useDocumentsStore.getState().openRequest).toBeNull();
  });

  it("shows the characters a path hides", () => {
    render(<OpenWithSystemDialog />);
    ask("/tmp/x\u202Efdp.zip");
    expect(screen.getByRole("alertdialog")).toHaveTextContent("/tmp/xU+202Efdp.zip");
  });
});

describe("a file the editor does not show", () => {
  it("offers the system when it is a document of a session, and nothing otherwise", async () => {
    useDocumentsStore.setState({ lists: { a: [sessionDocument("/home/dev/app/dump.zip")] } });
    const { rerender } = render(<OpenUnshownFile path="/home/dev/app/other.zip" />);
    expect(screen.queryByRole("button")).not.toBeInTheDocument();

    rerender(<OpenUnshownFile path="/home/dev/app/dump.zip" />);
    await userEvent.click(screen.getByRole("button", { name: "Open with the system" }));
    expect(api.openWithSystem).toHaveBeenCalledWith("a", "/home/dev/app/dump.zip");
  });
});

it("speaks Spanish", async () => {
  await i18n.changeLanguage("es");
  await renderDocuments({ id: "empty", root: "/x" }, false);
  emitDocumentsChanged({ sessionId: "empty", added: ["/tmp/1.png"] });
  expect(screen.getByRole("tab")).toHaveAccessibleName("Documents, 1 nuevo");
});
