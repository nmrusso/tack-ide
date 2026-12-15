import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openFile } from "@/features/files";
import { useProjectsStore } from "@/features/projects";
import { alpha, beta } from "@/features/projects/testing";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { i18n } from "@/shared/i18n";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { settle } from "@/shared/testing/settle";
import { ProjectSettingsDialog } from "./ProjectSettingsDialog";
import type { ProjectSettingsPageProps, ProjectSettingsPages } from "./projectSettingsPages";

vi.mock("@/features/files", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/files")>()),
  openFile: vi.fn(() => Promise.resolve()),
}));

/** A slot page that shows what it was given, and edits a file of the project. */
function stubPage(name: string) {
  return function StubPage({ project, context, onEditFile }: ProjectSettingsPageProps) {
    return (
      <div>
        <p>{`${name} of ${project.name} in ${context?.cwd ?? "no context"}`}</p>
        <button
          type="button"
          onClick={() => {
            onEditFile(`${project.root}/profile.toml`);
          }}
        >
          {`Edit ${name}`}
        </button>
      </div>
    );
  };
}
const PAGES: ProjectSettingsPages = { artifacts: stubPage("artifacts"), run: stubPage("run") };
const onClosed = vi.fn();

function renderDialog() {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <ProjectSettingsDialog pages={PAGES} onClosed={onClosed} />
    </StrictMode>,
  );
  return user;
}

function open(section?: "artifacts" | "run" | "trust") {
  act(() => {
    useProjectsStore.getState().setSettingsOpen(alpha.id, section);
  });
}

const dialog = () => within(screen.getByRole("dialog", { name: "Project settings" }));

beforeEach(() => {
  installFakeResizeObserver();
  onClosed.mockReset();
  vi.mocked(openFile).mockClear();
  useProjectsStore.setState({ loaded: true, projects: [alpha, beta], activeProjectId: alpha.id });
  useSessionsStore.getState().upsert(session("s-1", { projectId: alpha.id, cwd: `${alpha.root}/.worktrees/feat` }));
});

describe("project settings: its pages", () => {
  it("opens on Worktrees from the project's menu, and switches to the Artifacts and Run slots", async () => {
    const user = renderDialog();
    open();

    expect(await screen.findByRole("radio", { name: "Ask each time" })).toBeInTheDocument();

    await user.click(dialog().getByRole("tab", { name: "Artifacts" }));
    expect(dialog().getByText("artifacts of alpha in /work/alpha/.worktrees/feat")).toBeInTheDocument();

    await user.click(dialog().getByRole("tab", { name: "Run" }));
    expect(dialog().getByText("run of alpha in /work/alpha/.worktrees/feat")).toBeInTheDocument();
  });

  it("shows the project's trust on its Trust page", async () => {
    const user = renderDialog();
    open();

    await user.click(await screen.findByRole("tab", { name: "Trust" }));

    expect(dialog().getByText("You trust this project")).toBeInTheDocument();
    expect(dialog().getByRole("button", { name: "Stop trusting" })).toBeInTheDocument();
  });

  it("asks before trusting over the dialog; Esc closes only the question", async () => {
    useProjectsStore.setState({ projects: [{ ...alpha, trusted: false }, beta] });
    const user = renderDialog();
    open("trust");

    await user.click(await screen.findByRole("button", { name: "Trust the project…" }));
    expect(screen.getByRole("alertdialog", { name: "Trust alpha?" })).toBeInTheDocument();
    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(dialog().getByRole("button", { name: "Trust the project…" })).toHaveFocus();
  });

  it("gives the slots the work context, the project's root without a session", async () => {
    useSessionsStore.setState({ sessions: [], activeId: null });
    renderDialog();
    open("artifacts");

    expect(await screen.findByText("artifacts of alpha in /work/alpha")).toBeInTheDocument();
    expect(dialog().getByRole("tab", { name: "Artifacts" })).toHaveAttribute("aria-selected", "true");
  });

  it("closes to open a file in the editor, which keeps the keyboard", async () => {
    const user = renderDialog();
    open("artifacts");
    const edit = await screen.findByRole("button", { name: "Edit artifacts" });
    await settle();
    // Only what the click does counts (mounting under StrictMode may already have run the handler).
    onClosed.mockClear();

    await user.click(edit);
    await settle();

    expect(openFile).toHaveBeenCalledWith(alpha.root, `${alpha.root}/profile.toml`, { focus: true });
    expect(screen.queryByRole("dialog", { name: "Project settings" })).not.toBeInTheDocument();
    expect(onClosed).not.toHaveBeenCalled();
  });

  it("gives the keyboard back when it closes otherwise", async () => {
    const user = renderDialog();
    open();
    await screen.findByRole("dialog", { name: "Project settings" });
    await settle();
    onClosed.mockClear();

    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("dialog", { name: "Project settings" })).not.toBeInTheDocument();
    expect(onClosed).toHaveBeenCalledTimes(1);
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    renderDialog();
    open("run");

    const shown = within(await screen.findByRole("dialog", { name: "Configuración del proyecto" }));
    expect(shown.getByRole("tab", { name: "Artefactos" })).toBeInTheDocument();
  });
});
