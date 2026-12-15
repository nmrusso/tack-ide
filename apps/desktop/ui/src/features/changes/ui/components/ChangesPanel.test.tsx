import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useMemo } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ChangesUpdatedEvent, ProjectView } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import {
  changeSet,
  comparison,
  featureWorktree,
  fileChange,
  goneWorktree,
  mainWorktree,
  overview,
  rejection,
} from "@/features/changes/domain/changes.fixtures";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { useProjectsStore } from "@/features/projects";
import { emitProjectTrustChanged, resetProjectsApiFake, workContext } from "@/features/projects/testing";
import { i18n } from "@/shared/i18n";
import { useAppearanceStore } from "@/features/layout";
import { ChangesPanel } from "./ChangesPanel";
import type { ChangesSlots } from "./changesSlots";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isChangesCommandError: actual.isChangesCommandError,
    listChanges: vi.fn(),
    listPushedChanges: vi.fn(),
    readFileAtRevision: vi.fn(),
    setBaseBranch: vi.fn(),
    listWorktreeChanges: vi.fn(),
    compareWorktrees: vi.fn(),
    refreshChanges: vi.fn(),
    onChangesUpdated: vi.fn(),
  };
});

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");

const alpha: ProjectView = { id: "p-alpha", name: "alpha", root: "/work/alpha", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };

let announce: ((event: ChangesUpdatedEvent) => void) | null = null;

/** The panel as the workbench passes it the work context with no session active: the active project's root. */
function Harness({ slots }: { slots?: ChangesSlots | undefined }) {
  const project = useProjectsStore((s) => s.projects.find((p) => p.id === s.activeProjectId));
  const context = useMemo(() => (project ? workContext({ projectId: project.id, cwd: project.root }) : null), [project]);
  return <ChangesPanel context={context} {...(slots ? { slots } : {})} />;
}

async function renderPanel(slots?: ChangesSlots) {
  const view = render(<Harness slots={slots} />);
  await settle();
  return view;
}

const group = (name: string) => screen.getByRole("list", { name });

beforeEach(() => {
  resetProjectsApiFake();
  useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id, loaded: true });
  announce = null;
  vi.mocked(api.onChangesUpdated).mockImplementation((listener) => {
    announce = listener;
    return Promise.resolve(() => {
      announce = null;
    });
  });
  vi.mocked(api.listChanges).mockResolvedValue(
    changeSet({
      uncommitted: [
        fileChange("src/app.ts", "modified", { additions: 3, deletions: 1 }),
        fileChange("logo.png", "added", { additions: null, deletions: null }),
      ],
      onBranch: [fileChange("src/new.ts", "renamed", { previousPath: "src/old.ts", additions: 0, deletions: 0 })],
    }),
  );
  vi.mocked(api.readFileAtRevision).mockResolvedValue({ kind: "text", text: "x" });
  vi.mocked(api.refreshChanges).mockResolvedValue(undefined);
  vi.mocked(api.setBaseBranch).mockResolvedValue(undefined);
  vi.mocked(api.listWorktreeChanges).mockResolvedValue(overview());
  vi.mocked(api.compareWorktrees).mockResolvedValue(comparison());
});

describe("Changes tab: compact view names", () => {
  it("shortens This worktree | All worktrees | Compare when compact, keeping the full names as labels", async () => {
    act(() => {
      useAppearanceStore.getState().setCompactPanelTabs("on");
    });
    await renderPanel();
    const views = within(screen.getByRole("group", { name: "What to show" })).getAllByRole("button");
    expect(views.map((button) => button.textContent)).toEqual(["This", "All", "Compare"]);
    expect(screen.getByRole("button", { name: "All worktrees" })).toHaveAttribute("title", "All worktrees");

    act(() => {
      useAppearanceStore.getState().setCompactPanelTabs("off");
    });
    expect(screen.getByRole("button", { name: "This worktree" })).toHaveTextContent("This worktree");
  });
});

describe("Changes tab: this worktree", () => {
  it("puts the review of the worktree shown above its lists (the workbench fills the slot)", async () => {
    await renderPanel({ Review: ({ worktreePath, compact }) => <p>{`review of ${worktreePath}${compact ? ", compact" : ""}`}</p> });

    expect(await screen.findByText(`review of ${changeSet().root}`)).toBeInTheDocument();
  });

  it("puts one line about the pull request of the folder shown above its lists (the workbench fills the slot)", async () => {
    await renderPanel({ PullRequest: ({ projectId, directory }) => <p>{`pull request of ${directory} in ${projectId}`}</p> });

    const line = screen.getByText("pull request of /work/alpha in p-alpha");
    expect(line.compareDocumentPosition(group("Uncommitted")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("asks for a project when none is open", async () => {
    useProjectsStore.setState({ projects: [], activeProjectId: null });
    await renderPanel();

    expect(screen.getByText("Open a project to see its changes.")).toBeInTheDocument();
    expect(api.listChanges).not.toHaveBeenCalled();
  });

  it("lists the active project's changes in two groups, with status and +n −m", async () => {
    await renderPanel();

    expect(api.listChanges).toHaveBeenCalledWith("/work/alpha");
    expect(screen.getByText("feature vs main")).toBeInTheDocument();

    const uncommitted = within(group("Uncommitted")).getAllByRole("listitem");
    expect(uncommitted).toHaveLength(2);
    const [modified, binary] = uncommitted;
    if (!modified || !binary) throw new Error("rows missing");
    expect(modified).toHaveTextContent("Mapp.tssrc+3 −1");
    expect(within(modified).getByLabelText("Modified")).toBeInTheDocument();
    expect(binary).toHaveTextContent("Alogo.pngno line count");

    const onBranch = within(group("On the branch")).getAllByRole("listitem");
    expect(onBranch).toHaveLength(1);
    expect(onBranch[0]).toHaveTextContent("Rnew.tssrcfrom src/old.ts+0 −0");
  });

  it("tints each group's heading by its kind and stripes its rows", async () => {
    await renderPanel();

    const uncommitted = screen.getByRole("heading", { name: /^Uncommitted/ });
    const onBranch = screen.getByRole("heading", { name: /^On the branch/ });
    expect(uncommitted).toHaveAttribute("data-section-tone", "amber");
    expect(onBranch).toHaveAttribute("data-section-tone", "blue");
    expect(group("Uncommitted")).toHaveAttribute("data-zebra");
    expect(group("On the branch")).toHaveAttribute("data-zebra");
  });

  it("says when a group has no changes, and when the base branch is missing", async () => {
    vi.mocked(api.listChanges).mockResolvedValue(changeSet({ mergeBase: null, base: "trunk" }));
    await renderPanel();

    expect(within(group("Uncommitted")).getByText("No changes")).toBeInTheDocument();
    expect(
      screen.getByText("The base branch trunk was not found: there is nothing on the branch to show."),
    ).toBeInTheDocument();
  });

  it("explains there is nothing to compare in a folder outside git", async () => {
    vi.mocked(api.listChanges).mockRejectedValue(rejection("notAGitRepository"));
    await renderPanel();

    expect(
      screen.getByText("This folder is not in a git repository: there is nothing to compare."),
    ).toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "Uncommitted" })).not.toBeInTheDocument();
  });

  it("shows other failures with a retry", async () => {
    vi.mocked(api.listChanges).mockRejectedValueOnce(rejection("gitUnavailable"));
    await renderPanel();

    expect(screen.getByRole("alert")).toHaveTextContent("Git is not installed or cannot be started.");
    await userEvent.click(screen.getByRole("button", { name: "Try again" }));
    await settle();

    expect(screen.getByRole("list", { name: "Uncommitted" })).toBeInTheDocument();
  });

  it("refresh announces the change and the announcement reloads the list", async () => {
    await renderPanel();

    await userEvent.click(screen.getByRole("button", { name: "Refresh" }));
    expect(api.refreshChanges).toHaveBeenCalledWith("/work/alpha");

    vi.mocked(api.listChanges).mockResolvedValue(changeSet({ uncommitted: [fileChange("later.ts")] }));
    act(() => {
      announce?.({ root: "/work/alpha", repository: "/work/alpha/.git", reasons: ["workingTree"] });
    });
    await settle();

    expect(within(group("Uncommitted")).getByText("later.ts")).toBeInTheDocument();
  });

  it("follows the active project", async () => {
    await renderPanel();
    const beta: ProjectView = { id: "p-beta", name: "beta", root: "/work/beta", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };

    act(() => {
      useProjectsStore.setState({ projects: [alpha, beta], activeProjectId: beta.id });
    });
    await settle();

    expect(api.listChanges).toHaveBeenLastCalledWith("/work/beta");
  });

  it("changes the base branch from its field, which opens on demand", async () => {
    await renderPanel();
    expect(screen.queryByRole("textbox", { name: "Base branch" })).not.toBeInTheDocument();
    const change = screen.getByRole("button", { name: "Change the base branch", expanded: false });
    await userEvent.click(change);
    const field = screen.getByRole("textbox", { name: "Base branch" });
    expect(field).toHaveValue("main");
    expect(field).toHaveFocus();

    await userEvent.clear(field);
    await userEvent.type(field, "develop{Enter}");

    expect(api.setBaseBranch).toHaveBeenCalledWith("/work/alpha", "develop");
    await settle();
    expect(screen.queryByRole("textbox", { name: "Base branch" })).not.toBeInTheDocument();
    expect(change).toHaveFocus();
  });

  it("says why a base branch was refused", async () => {
    vi.mocked(api.setBaseBranch).mockRejectedValueOnce(rejection("notFound"));
    await renderPanel();
    await userEvent.click(screen.getByRole("button", { name: "Change the base branch" }));
    const field = screen.getByRole("textbox", { name: "Base branch" });

    await userEvent.clear(field);
    await userEvent.type(field, "nope");
    await userEvent.click(screen.getByRole("button", { name: "Apply" }));

    expect(screen.getByRole("alert")).toHaveTextContent("That branch does not exist, locally or on origin.");
    expect(field).toHaveValue("nope");

    // Opened again, it does not start with what the last try failed with.
    await userEvent.click(screen.getByRole("button", { name: "Change the base branch" }));
    await userEvent.click(screen.getByRole("button", { name: "Change the base branch" }));
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("on the base branch, hides the branch comparison and says it is the base", async () => {
    vi.mocked(api.listChanges).mockResolvedValue(
      changeSet({ branch: "main", base: "main", uncommitted: [fileChange("src/app.ts")], onBranch: [] }),
    );
    await renderPanel();

    expect(screen.getByText("On the base branch (main): nothing to compare.")).toBeInTheDocument();
    expect(screen.queryByText("main vs main")).not.toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "On the branch" })).not.toBeInTheDocument();
    expect(within(group("Uncommitted")).getAllByRole("listitem")).toHaveLength(1);
  });

  it("shows the file name first and its folder dimmed after, the full path as tooltip", async () => {
    const deep = "apps/desktop/ui/src/sessions/components/a-really-long-component-name.test.tsx";
    vi.mocked(api.listChanges).mockResolvedValue(changeSet({ uncommitted: [fileChange(deep), fileChange("README.md")] }));
    await renderPanel();

    const row = screen.getByRole("button", { name: `Show the diff of ${deep}` });
    expect(row).toHaveAttribute("title", deep);
    const name = within(row).getByText("a-really-long-component-name.test.tsx");
    const folder = within(row).getByTitle("apps/desktop/ui/src/sessions/components");
    expect(folder).toHaveTextContent("apps/desktop/ui/src/sessions/components");
    expect(name.compareDocumentPosition(folder) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(name).not.toHaveClass("truncate");
    // Short of room, the folder gives way in the middle: its first and last folders stay.
    expect(folder.querySelector("[data-path-part=middle]")).toHaveClass("truncate");
    expect(folder.querySelector("[data-path-part=tail]")).toHaveTextContent("components");
    const top = screen.getByRole("button", { name: "Show the diff of README.md" });
    expect(top).toHaveTextContent("MREADME.md+1 −0");
  });

  it("groups more than 50 files by folder, each group collapsible", async () => {
    const many = [
      ...Array.from({ length: 40 }, (_, i) => fileChange(`src/a/file-${i}.ts`)),
      ...Array.from({ length: 15 }, (_, i) => fileChange(`docs/page-${i}.md`)),
      fileChange("README.md"),
    ];
    vi.mocked(api.listChanges).mockResolvedValue(changeSet({ uncommitted: many }));
    await renderPanel();

    const uncommitted = within(group("Uncommitted"));
    const folders = uncommitted.getAllByRole("button", { expanded: true });
    expect(folders.map((f) => f.textContent)).toEqual(["(root)1", "docs15", "src/a40"]);
    const src = uncommitted.getByRole("button", { name: /^src\/a/ });
    expect(uncommitted.getByRole("button", { name: "Show the diff of src/a/file-0.ts" })).toHaveTextContent("Mfile-0.ts+1 −0");

    await userEvent.click(src);
    expect(src).toHaveAttribute("aria-expanded", "false");
    expect(uncommitted.queryByRole("button", { name: "Show the diff of src/a/file-0.ts" })).not.toBeInTheDocument();
    expect(uncommitted.getByRole("button", { name: "Show the diff of docs/page-0.md" })).toBeInTheDocument();
  });

  it("selecting a file opens its diff and marks it as the one shown", async () => {
    await renderPanel();

    const row = screen.getByRole("button", { name: "Show the diff of src/app.ts" });
    await userEvent.click(row);
    await settle();

    expect(useChangesStore.getState().diff?.source).toMatchObject({
      group: "uncommitted",
      left: { directory: "/work/alpha", path: "src/app.ts", revision: "h1" },
      right: { directory: "/work/alpha", path: "src/app.ts", revision: null },
    });
    expect(row).toHaveAttribute("aria-current", "true");
    expect(screen.getByRole("button", { name: "Show the diff of src/new.ts" })).not.toHaveAttribute("aria-current");
  });
});

describe("Changes tab: all worktrees", () => {
  it("groups the changes by worktree and flags the files at risk", async () => {
    await renderPanel();

    await userEvent.click(screen.getByRole("button", { name: "All worktrees" }));
    await settle();

    expect(api.listWorktreeChanges).toHaveBeenCalledWith("/work/alpha");
    const worktrees = within(screen.getByRole("list", { name: "Worktrees of the repository" }));
    const items = worktrees.getAllByRole("listitem", { name: /^\/work/ });
    expect(items.map((i) => i.getAttribute("aria-label"))).toEqual([
      mainWorktree.root,
      featureWorktree.root,
      goneWorktree.root,
    ]);

    const feature = within(worktrees.getByRole("listitem", { name: featureWorktree.root }));
    expect(feature.getByText("feature")).toBeInTheDocument();
    const shared = feature.getByRole("button", { name: "Show the diff of src/shared.ts" });
    expect(within(shared).getByLabelText("At risk: also changed in another worktree")).toBeInTheDocument();
    const own = feature.getByRole("button", { name: "Show the diff of src/feature.ts" });
    expect(within(own).queryByLabelText("At risk: also changed in another worktree")).not.toBeInTheDocument();

    const gone = within(worktrees.getByRole("listitem", { name: goneWorktree.root }));
    expect(gone.getByText("The folder is not available.")).toBeInTheDocument();

    const atRisk = within(screen.getByRole("list", { name: "Files at risk" }));
    expect(atRisk.getByRole("listitem")).toHaveTextContent("src/shared.ts2 worktrees");
  });

  it("opens a worktree's file from the overview against that worktree", async () => {
    await renderPanel();
    await userEvent.click(screen.getByRole("button", { name: "All worktrees" }));
    await settle();

    const feature = within(screen.getByRole("listitem", { name: featureWorktree.root }));
    await userEvent.click(feature.getByRole("button", { name: "Show the diff of src/feature.ts" }));

    expect(useChangesStore.getState().diff?.source).toMatchObject({
      group: "onBranch",
      left: null,
      right: { directory: featureWorktree.root, path: "src/feature.ts", revision: "h1" },
    });
  });

  it("says when no file is at risk", async () => {
    vi.mocked(api.listWorktreeChanges).mockResolvedValue(overview({ atRiskFiles: [] }));
    await renderPanel();
    await userEvent.click(screen.getByRole("button", { name: "All worktrees" }));
    await settle();

    expect(screen.getByText("No file is changed in more than one worktree.")).toBeInTheDocument();
  });
});

describe("Changes tab: compare two worktrees", () => {
  it("compares the two picked worktrees and opens a file of the comparison", async () => {
    await renderPanel();
    await userEvent.click(screen.getByRole("button", { name: "Compare" }));
    await settle();

    const left = screen.getByRole("combobox", { name: "Left" });
    const right = screen.getByRole("combobox", { name: "Right" });
    expect(left).toHaveTextContent(mainWorktree.root);
    expect(right).toHaveTextContent(featureWorktree.root);
    await userEvent.click(left);
    expect(screen.getAllByRole("option").map((option) => option.textContent)).toEqual([
      `main (${mainWorktree.root})`,
      `feature (${featureWorktree.root})`,
    ]);
    await userEvent.keyboard("{Escape}");

    await userEvent.click(screen.getByRole("button", { name: "Compare worktrees" }));
    await settle();

    expect(api.compareWorktrees).toHaveBeenCalledWith(mainWorktree.root, featureWorktree.root);
    expect(within(group("Committed")).getByRole("button", { name: "Show the diff of src/feature.ts" })).toBeInTheDocument();
    expect(within(group("On disk")).getByText("README.md")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Show the diff of README.md" }));
    expect(useChangesStore.getState().diff?.source).toMatchObject({
      group: "onDisk",
      left: { directory: mainWorktree.root, revision: null },
      right: { directory: featureWorktree.root, revision: null },
    });
  });

  it("asks for two different worktrees", async () => {
    await renderPanel();
    await userEvent.click(screen.getByRole("button", { name: "Compare" }));
    await settle();

    await userEvent.click(screen.getByRole("combobox", { name: "Right" }));
    await userEvent.click(screen.getByRole("option", { name: `main (${mainWorktree.root})` }));

    expect(screen.getByText("Pick two different worktrees.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Compare worktrees" })).toBeDisabled();
  });

  it("says there is nothing to compare with a single worktree", async () => {
    vi.mocked(api.listWorktreeChanges).mockResolvedValue(
      overview({ worktrees: [{ worktree: mainWorktree, changes: changeSet() }], atRiskFiles: [] }),
    );
    await renderPanel();
    await userEvent.click(screen.getByRole("button", { name: "Compare" }));
    await settle();

    expect(
      screen.getByText("This repository has a single worktree: there is nothing to compare it with."),
    ).toBeInTheDocument();
  });
});

describe("Changes tab: language", () => {
  it("is translated", async () => {
    await i18n.changeLanguage("es");
    await renderPanel();

    expect(screen.getByRole("list", { name: "Sin commitear" })).toBeInTheDocument();
    expect(screen.getByRole("list", { name: "En la rama" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Actualizar" })).toBeInTheDocument();
  });

  it("says it is the base branch in Spanish", async () => {
    await i18n.changeLanguage("es");
    vi.mocked(api.listChanges).mockResolvedValue(changeSet({ branch: "main", base: "main" }));
    await renderPanel();

    expect(screen.getByText("En la rama base (main): nada que comparar.")).toBeInTheDocument();
  });
});

describe("Changes tab: a folder that needs to be trusted", () => {
  const notice = () => screen.queryByRole("status", { name: "These changes cannot be shown yet" });
  const list = () => screen.queryByRole("list", { name: "Uncommitted" });

  /** The backend's decision, and what git can read with it. */
  function decide(trusted: boolean) {
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted, projectId: alpha.id });
    for (const command of [api.listChanges, api.listWorktreeChanges, api.compareWorktrees]) {
      if (!trusted) vi.mocked(command).mockRejectedValue(rejection("needsTrust"));
    }
    if (trusted) {
      vi.mocked(api.listChanges).mockResolvedValue(changeSet({ uncommitted: [fileChange("src/app.ts")] }));
      vi.mocked(api.listWorktreeChanges).mockResolvedValue(overview());
      vi.mocked(api.compareWorktrees).mockResolvedValue(comparison());
    }
  }

  async function changeElsewhere(trusted: boolean, projectId = alpha.id) {
    emitProjectTrustChanged({ projectId, trusted });
    await settle();
  }

  beforeEach(() => {
    vi.mocked(projectsApi.setProjectTrust).mockImplementation((id, trusted) => {
      decide(trusted);
      return Promise.resolve({ ...alpha, id, trusted });
    });
  });

  it("says why, and trusting the project after confirming lists the changes", async () => {
    const user = userEvent.setup();
    decide(false);
    render(
      <div tabIndex={-1} data-testid="panel">
        <Harness />
      </div>,
    );
    await settle();
    expect(notice()).toHaveTextContent("The missing ones are only downloaded in projects you trust.");
    expect(screen.queryByRole("button", { name: "Try again" })).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Trust the project…" }));
    expect(projectsApi.setProjectTrust).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Trust the project" }));
    // The backend announces what it saved.
    await changeElsewhere(true);

    expect(projectsApi.setProjectTrust).toHaveBeenCalledExactlyOnceWith(alpha.id, true);
    expect(notice()).not.toBeInTheDocument();
    expect(list()).toBeInTheDocument();
    expect(screen.getByTestId("panel")).toHaveFocus();
  });

  it("hints at opening the folder as a project when it is in none", async () => {
    decide(false);
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: false, projectId: null });
    await renderPanel();

    expect(notice()).toHaveTextContent("Open it as a project to be able to trust it.");
    expect(screen.queryByRole("button", { name: "Trust the project…" })).not.toBeInTheDocument();
  });

  it("offers trust for no other failure of an untrusted folder", async () => {
    decide(false);
    vi.mocked(api.listChanges).mockRejectedValue(rejection("gitFailed"));
    await renderPanel();

    expect(screen.getByRole("alert")).toHaveTextContent("Git could not read the changes.");
    expect(screen.queryByRole("button", { name: "Trust the project…" })).not.toBeInTheDocument();
  });

  it("follows the trust given and taken back elsewhere", async () => {
    decide(false);
    await renderPanel();

    decide(true);
    await changeElsewhere(true);
    expect(list()).toBeInTheDocument();

    decide(false);
    await changeElsewhere(false);
    expect(list()).not.toBeInTheDocument();
    expect(notice()).toBeInTheDocument();
  });

  it("keeps the list in place while it reads it again, and ignores another project's trust", async () => {
    decide(true);
    await renderPanel();
    const shown = list();
    expect(api.listChanges).toHaveBeenCalledTimes(1);

    await changeElsewhere(false, "p-other");
    expect(api.listChanges).toHaveBeenCalledTimes(1);

    let answer: (changes: ReturnType<typeof changeSet>) => void = () => undefined;
    vi.mocked(api.listChanges).mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    await changeElsewhere(false);
    expect(list()).toBe(shown);
    answer(changeSet({ uncommitted: [fileChange("src/app.ts"), fileChange("vendor/lib")] }));
    await settle();

    expect(list()).toBe(shown);
    expect(within(group("Uncommitted")).getAllByRole("listitem")).toHaveLength(2);
  });

  it("covers every worktree and the comparison too", async () => {
    const user = userEvent.setup();
    decide(true);
    await renderPanel();
    await user.click(screen.getByRole("button", { name: "Compare" }));
    await settle();
    vi.mocked(api.compareWorktrees).mockRejectedValue(rejection("needsTrust"));
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: false, projectId: alpha.id });
    await user.click(screen.getByRole("button", { name: "Compare worktrees" }));
    await settle();
    expect(notice()).toBeInTheDocument();

    decide(true);
    await changeElsewhere(true);
    expect(notice()).not.toBeInTheDocument();
    expect(useChangesStore.getState().comparisonStatus).toBe("ready");

    await user.click(screen.getByRole("button", { name: "All worktrees" }));
    decide(false);
    await changeElsewhere(false);
    expect(notice()).toBeInTheDocument();
  });

  it("is translated", async () => {
    await i18n.changeLanguage("es");
    decide(false);
    await renderPanel();

    expect(screen.getByRole("status", { name: "Todavía no se pueden mostrar estos cambios" })).toHaveTextContent(
      "Este clon se hizo sin todos sus archivos.",
    );
  });
});
