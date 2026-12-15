import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, useMemo } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useProjectsStore } from "@/features/projects";
import { workContext } from "@/features/projects/testing";
import { i18n } from "@/shared/i18n";
import * as api from "@/features/workflows/adapters/workflowsApi";
import {
  FEATURE_PATH,
  installFakeBackend,
  PLAN_PATH,
  ROOT,
  sddBackend,
  task,
  type FakeWorkflowsBackend,
} from "@/features/workflows/adapters/workflowsApi.fake";
import { ArtifactsPanel } from "./ArtifactsPanel";
import { openExternal } from "@/shared/adapters/opener";

vi.mock("@/shared/adapters/opener", () => ({ openExternal: vi.fn(() => Promise.resolve(true)) }));
vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => {
  const fake = await import("@/features/workflows/adapters/workflowsApi.fake");
  return fake.mockWorkflowsApi(importOriginal);
});

let backend: FakeWorkflowsBackend;

const sddWorkflow = () => {
  const workflow = sddBackend().workflow;
  if ("kind" in workflow) throw new Error("the SDD backend has a workflow");
  return workflow;
};

function openProject(root: string | null) {
  useProjectsStore.setState({
    loaded: true,
    projects: root === null ? [] : [{ id: "p-alpha", name: "alpha", root, worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true }],
    activeProjectId: root === null ? null : "p-alpha",
  });
}

/** The panel as the workbench passes it the work context with no session active: the active project's root. */
function Harness() {
  const project = useProjectsStore((s) => s.projects.find((p) => p.id === s.activeProjectId));
  const context = useMemo(() => (project ? workContext({ projectId: project.id, cwd: project.root }) : null), [project]);
  return <ArtifactsPanel context={context} />;
}

async function renderPanel() {
  const view = render(
    <StrictMode>
      <Harness />
    </StrictMode>,
  );
  await screen.findByRole("region", { name: "Workflow artifacts" });
  await waitFor(() => {
    expect(screen.queryByText("Loading artifacts…")).not.toBeInTheDocument();
  });
  return view;
}

beforeEach(() => {
  backend = sddBackend();
  installFakeBackend(api, backend);
  openProject(ROOT);
});

describe("artifacts panel: ticket header", () => {
  it("shows the ticket derived from the branch as a link to the tracker, with the branch and profile", async () => {
    await renderPanel();

    const link = screen.getByRole("link", { name: "Open m7-workflows in the tracker" });
    expect(link).toHaveAttribute("href", "https://tracker.example.com/issue/m7-workflows");
    expect(link).toHaveTextContent("m7-workflows");
    expect(screen.getByText("Branch m7-workflows")).toBeInTheDocument();
    expect(screen.getByText("Profile: SDD")).toBeInTheDocument();
    expect(api.resolveWorkflow).toHaveBeenCalledWith({ root: ROOT, branch: null, sessionName: null });
    expect(link).not.toHaveAttribute("target");
    expect(fireEvent.click(link)).toBe(false);
    expect(openExternal).toHaveBeenCalledWith("https://tracker.example.com/issue/m7-workflows");
  });

  it("shows the ticket as text when the profile has no url, and says when the branch has none", async () => {
    backend.workflow = {
      root: ROOT,
      branch: "m7-workflows",
      profile: { name: "SDD", version: 1 },
      ticket: { id: "m7-workflows", url: null },
    };
    const { unmount } = await renderPanel();
    expect(screen.queryByRole("link")).not.toBeInTheDocument();
    expect(screen.getByLabelText("Ticket")).toHaveTextContent("m7-workflows");
    unmount();

    backend.workflow = { root: ROOT, branch: "main", profile: { name: "SDD", version: 1 }, ticket: null };
    await renderPanel();
    expect(screen.getByText("No ticket for this branch")).toBeInTheDocument();
  });
});

describe("artifacts panel: progress and tasks", () => {
  it("shows done/total as a progress bar with the current [>] task and the blocked count", async () => {
    await renderPanel();

    const bar = screen.getByRole("progressbar", { name: "Task progress" });
    expect(bar).toHaveAttribute("aria-valuenow", "1");
    expect(bar).toHaveAttribute("aria-valuemax", "4");
    expect(screen.getByText("1/4")).toBeInTheDocument();
    expect(screen.getByText("Now: T2 Build the panel")).toBeInTheDocument();
    expect(screen.getByText("1 blocked")).toBeInTheDocument();
  });

  it("lists every task with its state ([ ] to do, [>] in progress, [x] done, [!] blocked) and depth", async () => {
    await renderPanel();

    const list = screen.getByRole("list", { name: "Tasks of Plan" });
    const items = within(list).getAllByRole("listitem");
    expect(items.map((item) => item.textContent)).toEqual([
      "DoneT1 Build the backend",
      "In progressT2 Build the panel",
      "To doWrite the tests",
      "BlockedT3 Ship it",
    ]);
    expect(items.map((item) => item.dataset.state)).toEqual(["done", "inProgress", "pending", "blocked"]);
    expect(items[2]?.dataset.depth).toBe("1");
  });

  it("tints the Tasks and Documents headings apart and stripes their rows", async () => {
    await renderPanel();

    expect(screen.getByRole("heading", { name: "Tasks" })).toHaveAttribute("data-section-tone", "green");
    expect(screen.getByRole("heading", { name: "Documents" })).toHaveAttribute("data-section-tone", "teal");
    expect(screen.getByRole("list", { name: "Tasks of Plan" })).toHaveAttribute("data-zebra");
    expect(screen.getByRole("list", { name: "Documents" })).toHaveAttribute("data-zebra");
  });

  it("updates live when the agent ticks a task (artifacts-changed)", async () => {
    await renderPanel();
    const ticked = [task("T1 Build the backend", "done"), task("T2 Build the panel", "done")];
    backend.taskLists[PLAN_PATH] = {
      artifactId: "plan",
      path: PLAN_PATH,
      exists: true,
      progress: { done: 2, total: 2, blocked: 0, current: null },
      tasks: ticked,
      isCut: false,
    };

    act(() => {
      backend.emitChanged({ root: ROOT, paths: [PLAN_PATH] });
    });

    expect(await screen.findByText("2/2")).toBeInTheDocument();
    expect(screen.getByText("No task in progress")).toBeInTheDocument();
    expect(screen.queryByText(/blocked/)).not.toBeInTheDocument();
  });

  it("ignores changes of other working trees", async () => {
    await renderPanel();
    const reads = vi.mocked(api.resolveWorkflow).mock.calls.length;

    act(() => {
      backend.emitChanged({ root: "/work/beta", paths: [PLAN_PATH] });
    });

    expect(api.resolveWorkflow).toHaveBeenCalledTimes(reads);
  });
});

describe("artifacts panel: documents", () => {
  it("lists every doc artifact file, missing ones disabled", async () => {
    await renderPanel();

    const docs = screen.getByRole("list", { name: "Documents" });
    const buttons = within(docs).getAllByRole("button");
    expect(buttons.map((button) => button.textContent)).toEqual([
      "Featurefeature.md",
      "Teststests.mdNot created yet",
      "Othernotes.md",
    ]);
    expect(within(docs).getByRole("button", { name: /Tests/ })).toBeDisabled();
  });

  it("renders a document as sanitized Markdown (GFM tables) and refreshes it when it changes", async () => {
    await renderPanel();

    await userEvent.click(screen.getByRole("button", { name: /^Feature/ }));

    expect(await screen.findByRole("heading", { name: /^Feature/ })).toBeInTheDocument();
    expect(screen.getByRole("table")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /^Feature/ })).toHaveAttribute("aria-expanded", "true");
    expect(api.readDocument).toHaveBeenCalledWith(ROOT, FEATURE_PATH);

    backend.documents[FEATURE_PATH] = "# Feature v2";
    act(() => {
      backend.emitChanged({ root: ROOT, paths: [FEATURE_PATH] });
    });
    expect(await screen.findByRole("heading", { name: "Feature v2" })).toBeInTheDocument();
  });

  it("never runs HTML from a document", async () => {
    const { container } = await renderPanel();

    await userEvent.click(screen.getByRole("button", { name: /Other/ }));

    expect(await screen.findByRole("heading", { name: "Notes" })).toBeInTheDocument();
    expect(container.querySelector("script")).toBeNull();
  });

  it("says why a document cannot be shown", async () => {
    backend.documents = {};
    await renderPanel();

    await userEvent.click(screen.getByRole("button", { name: /^Feature/ }));

    expect(await screen.findByText("The file does not exist.")).toBeInTheDocument();
  });
});

describe("artifacts panel: what was left out", () => {
  const FILES_CUT = "This repository has more files than the app reads at once. Some may be missing here.";
  const tasksSection = () => {
    const section = screen.getByRole("heading", { name: "Tasks" }).parentElement;
    if (section === null) throw new Error("the Tasks heading has no section");
    return within(section);
  };

  /** One glob artifact `Plans` with these files, each with `kept` of its `total` tasks (`null`: it cannot be read). */
  function plans(files: Record<string, { kept: number; total: number } | null>) {
    const entries = Object.entries(files).map(([path, size]) => {
      const progress = size === null ? null : { done: 0, total: size.total, blocked: 0, current: null };
      return { path, size, progress };
    });
    const docs = backend.artifacts.filter((artifact) => artifact.kind === "doc");
    backend.artifacts = [
      {
        id: "plans",
        label: "Plans",
        kind: "tasks",
        missingVariable: null,
        files: entries.map(({ path, progress }) => ({ path, exists: true, progress })),
      },
      ...docs,
    ];
    backend.taskLists = {};
    for (const { path, size, progress } of entries) {
      if (size === null || progress === null) continue;
      const tasks = Array.from({ length: size.kept }, (_, n) => task(`${path} task ${String(n + 1)}`, "pending", 0, n + 1));
      backend.taskLists[path] = { artifactId: "plans", path, exists: true, progress, tasks, isCut: size.kept < size.total };
    }
  }

  it("an ordinary plan has no note and no way to see more", async () => {
    plans({ "plans/a.md": { kept: 250, total: 250 } });
    await renderPanel();

    expect(within(screen.getByRole("list", { name: "Tasks of Plans" })).getAllByRole("listitem")).toHaveLength(250);
    expect(screen.queryByRole("note")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Show more/ })).not.toBeInTheDocument();
  });

  it("says when files are missing from the listing", async () => {
    backend.isCut = true;
    await renderPanel();

    expect(screen.getByRole("note")).toHaveTextContent(FILES_CUT);
    expect(screen.getByRole("list", { name: "Tasks of Plan" })).toBeInTheDocument();
  });

  it("does not say there are no tasks when the listing was cut before finding any", async () => {
    plans({});
    backend.isCut = true;
    await renderPanel();

    expect(screen.getByText(FILES_CUT)).toBeInTheDocument();
    expect(tasksSection().getByText("Nothing found in what was read.")).toBeInTheDocument();
    expect(screen.queryByText("No tasks yet")).not.toBeInTheDocument();
  });

  it("says how many tasks are missing from a list, also when it shows none", async () => {
    plans({ "plans/a.md": { kept: 3, total: 15 }, "plans/b.md": { kept: 2, total: 3 }, "plans/c.md": { kept: 0, total: 7 } });
    backend.taskListsCut = true;
    await renderPanel();

    expect(screen.getAllByRole("note").map((note) => note.textContent)).toEqual([
      "Plans · a.md has 12 more tasks than can be shown.",
      "Plans · b.md has 1 more task than can be shown.",
      "Plans · c.md has 7 more tasks than can be shown.",
    ]);
    expect(screen.queryByText("No tasks yet")).not.toBeInTheDocument();
  });

  it("a shortened text only shows its mark", async () => {
    plans({ "plans/a.md": { kept: 1, total: 1 } });
    const list = backend.taskLists["plans/a.md"];
    if (list === undefined) throw new Error("the list was just made");
    backend.taskLists["plans/a.md"] = { ...list, tasks: [task("A very long **text…", "pending")], isCut: true };
    await renderPanel();

    expect(within(screen.getByRole("list", { name: "Tasks of Plans" })).getByRole("listitem")).toHaveTextContent(/text…$/);
    expect(screen.queryByRole("note")).not.toBeInTheDocument();
  });

  it("says how many task lists were left out", async () => {
    plans({ "plans/a.md": { kept: 1, total: 1 }, "plans/b.md": { kept: 1, total: 1 }, "plans/c.md": { kept: 1, total: 1 } });
    const { "plans/a.md": first } = backend.taskLists;
    if (first === undefined) throw new Error("the list was just made");
    backend.taskLists = { "plans/a.md": first };
    backend.taskListsCut = true;
    await renderPanel();

    expect(screen.getByRole("note")).toHaveTextContent("2 task lists were left out: there is too much to show at once.");
    expect(screen.queryByText(/could not be read/)).not.toBeInTheDocument();
  });

  it("says which files could not be read, in their place, instead of looking empty", async () => {
    plans({ "plans/a.md": { kept: 1, total: 1 }, "plans/b.md": null, "plans/c.md": { kept: 1, total: 1 } });
    await renderPanel();

    expect(tasksSection().getByText("Plans · b.md could not be read. It may be too large.")).toBeInTheDocument();
    expect(screen.queryByText(/left out/)).not.toBeInTheDocument();
    expect(screen.queryByText("No tasks yet")).not.toBeInTheDocument();
  });

  it("tells a file that cannot be read from a list that was left out", async () => {
    plans({
      "plans/a.md": null,
      "plans/b.md": { kept: 1, total: 1 },
      "plans/c.md": null,
      "plans/d.md": { kept: 1, total: 1 },
    });
    delete backend.taskLists["plans/d.md"];
    backend.taskListsCut = true;
    await renderPanel();

    expect(screen.getAllByText(/could not be read/).map((line) => line.textContent)).toEqual([
      "Plans · a.md could not be read. It may be too large.",
      "Plans · c.md could not be read. It may be too large.",
    ]);
    expect(screen.getByRole("note")).toHaveTextContent("1 task list was left out: there is too much to show at once.");
  });

  it("says the task lists could not be read when the whole read fails", async () => {
    vi.mocked(api.readTaskLists).mockRejectedValue({ kind: "git", message: "timed out" });
    await renderPanel();

    expect(tasksSection().getByText("Plan could not be read. It may be too large.")).toBeInTheDocument();
    expect(screen.queryByText("No tasks yet")).not.toBeInTheDocument();
  });

  it("shows the first part of a long list, and more of it on request", async () => {
    plans({ "plans/a.md": { kept: 1200, total: 1500 } });
    await renderPanel();
    const items = () => within(screen.getByRole("list", { name: "Tasks of Plans" })).getAllByRole("listitem");
    expect(items()).toHaveLength(500);
    expect(screen.getByRole("note")).toHaveTextContent("Plans has 300 more tasks than can be shown.");

    fireEvent.click(screen.getByRole("button", { name: "Show more tasks (700 left)" }));
    expect(items()).toHaveLength(1000);

    fireEvent.click(screen.getByRole("button", { name: "Show more tasks (200 left)" }));
    expect(items()).toHaveLength(1200);
    expect(screen.queryByRole("button", { name: /Show more/ })).not.toBeInTheDocument();
  });

  it("shows the first of many lists, never thousands of tasks at once", async () => {
    plans(Object.fromEntries(Array.from({ length: 300 }, (_, n) => [`plans/${String(n)}.md`, { kept: 250, total: 250 }])));
    await renderPanel();
    const lists = () => screen.getAllByRole("list", { name: /^Tasks of Plans/ });
    expect(lists()).toHaveLength(3);

    fireEvent.click(screen.getByRole("button", { name: "Show more task lists (297 left)" }));
    expect(lists()).toHaveLength(7);
  });

  it("shows the first part of many documents, and more on request", async () => {
    backend.artifacts = [
      {
        id: "docs",
        label: "Docs",
        kind: "doc",
        missingVariable: null,
        files: Array.from({ length: 1300 }, (_, n) => ({ path: `docs/${String(n)}.md`, exists: true, progress: null })),
      },
    ];
    await renderPanel();
    const rows = () => within(screen.getByRole("list", { name: "Documents" })).getAllByRole("listitem");
    expect(rows()).toHaveLength(500);

    fireEvent.click(screen.getByRole("button", { name: "Show more files (800 left)" }));
    expect(rows()).toHaveLength(1000);
  });

  it("starts from the first part again in another place", async () => {
    plans({ "plans/a.md": { kept: 800, total: 800 } });
    await renderPanel();
    fireEvent.click(screen.getByRole("button", { name: "Show more tasks (300 left)" }));
    expect(screen.queryByRole("button", { name: /Show more/ })).not.toBeInTheDocument();

    act(() => {
      openProject("/work/beta");
    });

    expect(await screen.findByRole("button", { name: "Show more tasks (300 left)" })).toBeInTheDocument();
  });

  it("says it all in Spanish", async () => {
    await i18n.changeLanguage("es");
    plans({
      "plans/a.md": null,
      "plans/b.md": { kept: 501, total: 513 },
      "plans/c.md": { kept: 1, total: 1 },
      "plans/d.md": { kept: 1, total: 1 },
    });
    delete backend.taskLists["plans/c.md"];
    delete backend.taskLists["plans/d.md"];
    backend.isCut = true;
    backend.taskListsCut = true;
    render(<Harness />);

    expect(await screen.findByText("No se pudo leer Plans · a.md. Puede ser demasiado grande.")).toBeInTheDocument();
    expect(screen.getAllByRole("note").map((note) => note.textContent)).toEqual([
      "Este repositorio tiene más archivos de los que la app lee a la vez. Es posible que aquí falten algunos.",
      "Se omitieron 2 listas de tareas: hay demasiado para mostrar a la vez.",
      "Plans · b.md tiene 12 tareas más de las que se pueden mostrar.",
    ]);
    expect(screen.getByRole("button", { name: "Mostrar más tareas (queda 1)" })).toBeInTheDocument();
  });
});

describe("artifacts panel: errors and no profile", () => {
  it("shows an invalid profile with the backend's reason", async () => {
    backend.workflow = { kind: "invalidProfile", message: "unknown key `foo` in [ticket]" };
    await renderPanel();

    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("The workflow profile (.tack/workflow.toml) is invalid.");
    expect(alert).toHaveTextContent("unknown key `foo` in [ticket]");
  });

  it("says a newer-version profile needs a newer app", async () => {
    backend.workflow = { kind: "unsupportedVersion", message: "version 2" };
    await renderPanel();

    expect(screen.getByRole("alert")).toHaveTextContent(
      "This workflow profile is for a newer version of Tack IDE. Update the app to use it.",
    );
  });

  it("offers Try again for other failures", async () => {
    backend.workflow = { kind: "git", message: "timed out" };
    await renderPanel();
    expect(screen.getByRole("alert")).toHaveTextContent("git could not tell the branch.");

    backend.workflow = sddBackend().workflow;
    await userEvent.click(screen.getByRole("button", { name: "Try again" }));

    expect(await screen.findByText("1/4")).toBeInTheDocument();
  });

  it("without a profile, offers to set one up in Project settings → Artifacts", async () => {
    backend.workflow = { root: ROOT, branch: "m7-workflows", profile: null, ticket: null, source: "none" };
    await renderPanel();
    expect(screen.getByText("No workflow set up")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Set up…" }));

    expect(useProjectsStore.getState().settingsProjectId).toBe("p-alpha");
    expect(useProjectsStore.getState().settingsSection).toBe("artifacts");
  });

  it("says when Artifacts are off for the project, with a way to change it", async () => {
    backend.workflow = { root: ROOT, branch: "main", profile: null, ticket: null, source: "off" };
    await renderPanel();

    expect(screen.getByText("Artifacts are off for this project.")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Change" }));
    expect(useProjectsStore.getState().settingsSection).toBe("artifacts");
  });
});

describe("artifacts panel: detected convention and features", () => {
  it("shows a small Detected note whose Change opens Project settings → Artifacts", async () => {
    backend.workflow = { ...sddWorkflow(), source: "detected", preset: "specKit" };
    await renderPanel();

    const note = screen.getByRole("note");
    expect(note).toHaveTextContent("Detected: Spec Kit");
    await userEvent.click(within(note).getByRole("button", { name: "Change" }));

    expect(useProjectsStore.getState().settingsProjectId).toBe("p-alpha");
    expect(useProjectsStore.getState().settingsSection).toBe("artifacts");
  });

  it("has no note when the profile is set in the app or the repository", async () => {
    backend.workflow = { ...sddWorkflow(), source: "app", preset: "sdd" };
    await renderPanel();
    expect(screen.queryByRole("note")).not.toBeInTheDocument();
  });

  it("offers a feature picker when the profile has feature folders, and shows the one picked", async () => {
    backend.features = {
      dir: "specs",
      features: [
        { name: "002-albums", modifiedMs: 2 },
        { name: "001-photos", modifiedMs: 1 },
      ],
      current: "002-albums",
      branchFeature: null,
    };
    await renderPanel();

    const picker = screen.getByRole("combobox", { name: "Feature" });
    expect(picker).toHaveTextContent("Auto (002-albums)");
    await userEvent.click(picker);
    await userEvent.click(await screen.findByRole("option", { name: "001-photos" }));

    await waitFor(() => {
      expect(api.resolveWorkflow).toHaveBeenLastCalledWith({ root: ROOT, branch: null, sessionName: null, feature: "001-photos" });
    });
    expect(api.watchArtifacts).toHaveBeenLastCalledWith({
      root: ROOT,
      branch: null,
      sessionName: null,
      feature: "001-photos",
      ticket: "m7-workflows",
    });
  });

  it("has no feature picker when the profile has no {feature}", async () => {
    await renderPanel();
    expect(screen.queryByRole("combobox", { name: "Feature" })).not.toBeInTheDocument();
  });

  it("offers the ticket folders the branch changed when there are several, and resolves with the one picked", async () => {
    backend.workflow = {
      ...sddWorkflow(),
      branch: "topic",
      ticket: { id: "ABC-3", url: null },
      ticketCandidates: ["ABC-3", "ABC-2"],
    };
    await renderPanel();

    const picker = screen.getByRole("combobox", { name: "Ticket" });
    expect(picker).toHaveTextContent("Auto (ABC-3)");
    await userEvent.click(picker);
    await userEvent.click(await screen.findByRole("option", { name: "ABC-2" }));

    await waitFor(() => {
      expect(api.resolveWorkflow).toHaveBeenLastCalledWith({ root: ROOT, branch: null, sessionName: null, ticket: "ABC-2" });
    });
  });

  it("has no ticket picker with one candidate or none", async () => {
    backend.workflow = { ...sddWorkflow(), ticket: { id: "ABC-3", url: null }, ticketCandidates: ["ABC-3"] };
    await renderPanel();
    expect(screen.getByText("ABC-3")).toBeInTheDocument();
    expect(screen.queryByRole("combobox", { name: "Ticket" })).not.toBeInTheDocument();
  });
});

describe("artifacts panel: lifecycle", () => {
  it("watches the active project's root while mounted and unwatches on unmount", async () => {
    const { unmount } = await renderPanel();
    expect(backend.watched).toEqual([ROOT]);
    expect(backend.listeners).toBe(1);

    unmount();

    expect(backend.watched).toEqual([]);
    expect(backend.listeners).toBe(0);
  });

  it("follows the active project", async () => {
    await renderPanel();

    act(() => {
      openProject("/work/beta");
    });

    await waitFor(() => {
      expect(backend.watched).toEqual(["/work/beta"]);
    });
    expect(api.unwatchArtifacts).toHaveBeenCalledWith(ROOT);
  });

  it("asks for a project when none is open", () => {
    openProject(null);
    render(<Harness />);

    expect(screen.getByText("Open a project to see its workflow artifacts.")).toBeInTheDocument();
    expect(api.resolveWorkflow).not.toHaveBeenCalled();
  });

  it("says when live updates are off", async () => {
    vi.mocked(api.watchArtifacts).mockRejectedValueOnce({ kind: "watch", message: "limit" });
    await renderPanel();

    expect(await screen.findByText("Live updates are off for this folder.")).toBeInTheDocument();
  });

  it("offers Try again when live updates are off, and resumes them", async () => {
    vi.mocked(api.watchArtifacts).mockRejectedValueOnce({ kind: "watch", message: "limit" });
    await renderPanel();
    const note = (await screen.findByText("Live updates are off for this folder.")).closest("[role=note]");
    if (!(note instanceof HTMLElement)) throw new Error("the live-updates note is not a note");
    const calls = vi.mocked(api.watchArtifacts).mock.calls.length;

    await userEvent.click(within(note).getByRole("button", { name: "Try again" }));

    await waitFor(() => {
      expect(screen.queryByText("Live updates are off for this folder.")).not.toBeInTheDocument();
    });
    expect(vi.mocked(api.watchArtifacts).mock.calls.length).toBeGreaterThan(calls);
    expect(backend.watched).toEqual([ROOT]);
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    render(<Harness />);

    expect(await screen.findByText("Ahora: T2 Build the panel")).toBeInTheDocument();
    expect(screen.getByText("1 bloqueada")).toBeInTheDocument();
  });
});
