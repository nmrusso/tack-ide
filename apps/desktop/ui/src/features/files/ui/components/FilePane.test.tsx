import { undoDepth } from "@codemirror/commands";
import { EditorView } from "@codemirror/view";
import { act, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { FakeLanguageBackend } from "@/features/language/testing";
import { useProjectsStore } from "@/features/projects";
import {
  emitProjectTrustChanged,
  project,
  resetProjectsApiFake,
  resetWorktreesApiFake,
  useProjectsEvents,
} from "@/features/projects/testing";
import { i18n } from "@/shared/i18n";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import { rejectWith } from "@/shared/testing/mockApi";
import { renderApp } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { resetFilesApiFake } from "../../adapters/filesApi.fake";
import { textFile } from "../../domain/files.fixtures";
import { useEditorStore } from "../stores/editorStore";
import { FilePane } from "./FilePane";

/** The backend the app's one set of connections talks to: each test's own. */
const bridge: { backend: object } = vi.hoisted(() => ({ backend: {} }));

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) =>
  (await import("../../adapters/filesApi.fake")).mockFilesApi(importOriginal),
);
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/projects/adapters/worktreesApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/worktreesApi.fake")).mockWorktreesApi(importOriginal),
);
vi.mock("@/features/language/adapters/languageApi", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/language/adapters/languageApi")>()),
  tauriLanguageBackend: new Proxy(
    {},
    {
      get: (_target, method: string) => (...args: unknown[]) =>
        (Reflect.get(bridge.backend, method) as (...args: unknown[]) => unknown).apply(bridge.backend, args),
    },
  ),
}));

const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");

let language: FakeLanguageBackend;
/** A project of its own per test: the app's connections outlive a test. */
let alpha: ReturnType<typeof project>;
let count = 0;

/** The backend: the decision of `alpha`, which also starts and stops its servers. */
function decide(trusted: boolean) {
  language.trust(alpha.root, trusted);
  vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted, projectId: alpha.id });
}

/** Trust changes somewhere else in the app (or in another window). */
async function changeElsewhere(trusted: boolean) {
  decide(trusted);
  emitProjectTrustChanged({ projectId: alpha.id, trusted });
  await settle();
}

async function renderPanesView(...names: string[]) {
  const paths = names.map((name) => `${alpha.root}/${name}`);
  for (const path of paths) await useEditorStore.getState().open(alpha.root, path);
  function Panes() {
    useProjectsEvents();
    return paths.map((path) => <FilePane key={path} root={alpha.root} path={path} />);
  }
  const rendered = await renderApp(Panes);
  await settle();
  return rendered;
}

async function renderPanes(...names: string[]) {
  return (await renderPanesView(...names)).user;
}

function firstOf(elements: readonly HTMLElement[]): HTMLElement {
  const [first] = elements;
  if (!first) throw new Error("none shown");
  return first;
}

const notices = () => screen.queryAllByRole("status", { name: "The language server is off" });
const editors = () => screen.getAllByRole("textbox", { name: "Editor" });
const trustButton = () => screen.getByRole("button", { name: "Trust the project…" });

/** The documents the running server has from the editor. */
function connected(): string[] {
  const server = language.servers.findLast((s) => s.alive);
  return [...(server?.documents ?? [])].map((path) => path.slice(alpha.root.length + 1)).sort();
}

beforeEach(() => {
  installCodeMirrorDomStubs();
  for (const reset of [resetFilesApiFake, resetProjectsApiFake, resetWorktreesApiFake]) reset();
  vi.mocked(filesApi.readFile).mockResolvedValue(textFile("let a = 1;\n"));
  language = new FakeLanguageBackend();
  bridge.backend = language;
  count += 1;
  alpha = project(`alpha-${count}`, { trusted: false });
  useProjectsStore.setState({ projects: [alpha] });
  vi.mocked(projectsApi.setProjectTrust).mockImplementation((id, trusted) => {
    decide(trusted);
    return Promise.resolve({ ...alpha, id, trusted });
  });
});

describe("a file whose language server waits for the folder's trust", () => {
  it("says the server is off and why, without blocking the editor", async () => {
    decide(false);
    const user = await renderPanes("main.rs");

    const [notice] = notices();
    expect(notice).toHaveTextContent("rust-analyzer would run code from this folder, so it only starts in projects you trust.");
    expect(language.servers).toEqual([]);
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    await user.click(firstOf(editors()));
    expect(editors()[0]).toHaveFocus();
    expect(editors()[0]).toHaveAttribute("contenteditable", "true");
  });

  it("says nothing in a trusted folder, nor for a file no server is for", async () => {
    decide(true);
    await renderPanes("main.rs", "notes.txt");

    expect(notices()).toEqual([]);
    expect(connected()).toEqual(["main.rs"]);
  });

  it("trusts the project after confirming, connects every open file and gives the editor the keyboard", async () => {
    decide(false);
    const user = await renderPanes("main.rs", "lib.rs");
    expect(notices()).toHaveLength(2);

    await user.click(within(firstOf(notices())).getByRole("button", { name: "Trust the project…" }));
    expect(projectsApi.setProjectTrust).not.toHaveBeenCalled();
    const question = within(screen.getByRole("alertdialog", { name: `Trust ${alpha.name}?` }));
    await user.click(question.getByRole("button", { name: "Trust the project" }));
    await settle();

    expect(projectsApi.setProjectTrust).toHaveBeenCalledExactlyOnceWith(alpha.id, true);
    expect(notices()).toEqual([]);
    expect(connected()).toEqual(["lib.rs", "main.rs"]);
    await waitFor(() => {
      expect(language.latest().methods().filter((m) => m === "textDocument/didOpen")).toHaveLength(2);
    });
    expect(editors()[0]).toHaveFocus();
  });

  it("changes nothing when the confirmation is cancelled, and the keyboard goes back to the button", async () => {
    decide(false);
    const user = await renderPanes("main.rs");

    await user.click(trustButton());
    await user.keyboard("{Escape}");
    await settle();

    expect(projectsApi.setProjectTrust).not.toHaveBeenCalled();
    expect(notices()).toHaveLength(1);
    expect(trustButton()).toHaveFocus();
  });

  it("connects when the trust is given elsewhere, and goes back when it is taken away, over and over", async () => {
    decide(false);
    await renderPanes("main.rs", "lib.rs");

    for (let round = 1; round <= 2; round += 1) {
      await changeElsewhere(true);
      expect(notices()).toEqual([]);
      expect(connected()).toEqual(["lib.rs", "main.rs"]);

      await changeElsewhere(false);
      expect(notices()).toHaveLength(2);
      expect(language.servers.filter((s) => s.alive)).toEqual([]);
      expect(language.servers).toHaveLength(round);
    }
  });

  it("keeps the unsaved text and the undo history through the changes", async () => {
    decide(false);
    await renderPanes("main.rs");
    const view = EditorView.findFromDOM(firstOf(editors()));
    act(() => {
      view?.dispatch({ changes: { from: 0, insert: "// mine\n" } });
    });

    await changeElsewhere(true);
    await changeElsewhere(false);

    expect(EditorView.findFromDOM(firstOf(editors()))).toBe(view);
    expect(view?.state.doc.toString()).toBe("// mine\nlet a = 1;\n");
    expect(view && undoDepth(view.state)).toBe(1);
    expect(useEditorStore.getState().files[0]?.content).toMatchObject({ buffer: "// mine\nlet a = 1;\n" });
  });

  it("stays away for the whole project once dismissed, and the keyboard goes to the editor", async () => {
    decide(false);
    const user = await renderPanes("main.rs", "app.ts");
    expect(notices()).toHaveLength(2);

    await user.click(within(firstOf(notices())).getByRole("button", { name: "Dismiss for this project" }));
    await settle();
    expect(notices()).toEqual([]);
    expect(editors()[0]).toHaveFocus();

    // Another project's trust is taken back: this one stays dismissed.
    emitProjectTrustChanged({ projectId: "p-other", trusted: false });
    await settle();
    expect(notices()).toEqual([]);
  });

  it("comes back after a dismissal when the trust is taken back, and can be dismissed again", async () => {
    decide(false);
    const user = await renderPanes("main.rs");
    const dismiss = () => user.click(screen.getByRole("button", { name: "Dismiss for this project" }));
    await dismiss();

    await changeElsewhere(true);
    await changeElsewhere(false);
    expect(notices()).toHaveLength(1);

    await dismiss();
    expect(notices()).toEqual([]);
  });

  it("comes back too when the trust was taken back with no file of the project open", async () => {
    decide(false);
    const { view, user } = await renderPanesView("main.rs");
    await user.click(screen.getByRole("button", { name: "Dismiss for this project" }));
    view.unmount();

    act(() => {
      useProjectsStore.getState().applyTrust(alpha.id, true);
      useProjectsStore.getState().applyTrust(alpha.id, false);
    });
    await renderPanes("main.rs");

    expect(notices()).toHaveLength(1);
  });

  it("in a folder of no project, says to open it as one instead of offering to trust it", async () => {
    decide(false);
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: false, projectId: null });
    const user = await renderPanes("main.rs");

    expect(notices()[0]).toHaveTextContent("This folder is not in any project. Open it as a project to be able to trust it.");
    expect(screen.queryByRole("button", { name: "Trust the project…" })).not.toBeInTheDocument();

    // It is opened as a project meanwhile: now it can be trusted.
    decide(false);
    act(() => {
      useProjectsStore.setState({ projects: [alpha, project("other")] });
    });
    await settle();
    expect(trustButton()).toBeInTheDocument();
    expect(notices()[0]).not.toHaveTextContent("not in any project");

    await user.click(screen.getByRole("button", { name: "Dismiss for this project" }));
    expect(notices()).toEqual([]);
  });

  it("says why the trust could not be saved", async () => {
    decide(false);
    vi.mocked(projectsApi.setProjectTrust).mockImplementation(() => rejectWith("storageReadOnly"));
    const user = await renderPanes("main.rs");

    await user.click(trustButton());
    await user.click(screen.getByRole("button", { name: "Trust the project" }));
    await settle();

    expect(screen.getByRole("alert")).toHaveTextContent("Changes cannot be saved: the app's data is read-only on this run.");
    expect(notices()).toHaveLength(1);
  });

  it("is translated", async () => {
    await i18n.changeLanguage("es");
    decide(false);
    await renderPanes("main.rs");

    expect(screen.getByRole("status", { name: "El servidor de lenguaje está apagado" })).toHaveTextContent(
      "rust-analyzer ejecutaría código de esta carpeta",
    );
    expect(screen.getByRole("button", { name: "Confiar en el proyecto…" })).toBeInTheDocument();
  });
});
