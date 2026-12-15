import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectCommandError, RecentProjectView } from "@/bindings";
import * as api from "@/features/projects/adapters/projectsApi";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { resetProjectsApiFake } from "../../adapters/projectsApi.fake";
import { alpha } from "@/features/projects/domain/projects.fixtures";
import { i18n } from "@/shared/i18n";
import { WelcomeScreen } from "./WelcomeScreen";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("../../adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);


function failOpening(path: string, kind: ProjectCommandError["kind"]) {
  vi.mocked(api.pickFolder).mockResolvedValueOnce(path);
  vi.mocked(api.openProject).mockRejectedValueOnce({ kind, message: "raw backend text" });
}

beforeEach(() => {
  resetProjectsApiFake();
  useProjectsStore.setState({ loaded: true });
});

describe("welcome screen", () => {
  it("offers Open folder… with its shortcut", () => {
    render(<WelcomeScreen />);

    expect(screen.getByRole("heading", { name: "Welcome" })).toBeInTheDocument();
    const button = screen.getByRole("button", { name: /Open folder…/ });
    expect(button).toHaveTextContent("Ctrl");
    expect(screen.getByLabelText("Ctrl+Shift+O")).toBeInTheDocument();
  });

  it("shows the app's logo over the title", () => {
    render(<WelcomeScreen />);

    const title = screen.getByRole("heading", { name: "Welcome" });
    expect(title.previousElementSibling).toMatchObject({ tagName: "svg" });
  });

  it("opens the chosen folder as the active project", async () => {
    vi.mocked(api.pickFolder).mockResolvedValueOnce(alpha.root);
    vi.mocked(api.openProject).mockResolvedValueOnce(alpha);
    render(<WelcomeScreen />);

    await userEvent.click(screen.getByRole("button", { name: /Open folder…/ }));

    expect(api.openProject).toHaveBeenCalledWith(alpha.root);
    expect(useProjectsStore.getState().projects).toEqual([alpha]);
    expect(useProjectsStore.getState().activeProjectId).toBe(alpha.id);
  });

  it("stays as it was when the picker is cancelled", async () => {
    vi.mocked(api.pickFolder).mockResolvedValueOnce(null);
    render(<WelcomeScreen />);

    await userEvent.click(screen.getByRole("button", { name: /Open folder…/ }));

    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Open folder…/ })).toBeEnabled();
  });

  it("disables the button while the picker is open", async () => {
    vi.mocked(api.pickFolder).mockReturnValueOnce(new Promise(() => undefined));
    render(<WelcomeScreen />);

    await userEvent.click(screen.getByRole("button", { name: /Open folder…/ }));

    expect(screen.getByRole("button", { name: /Opening…/ })).toBeDisabled();
  });

  it.each([
    ["pathNotFound", "The folder does not exist."],
    ["notADirectory", "That path is not a folder."],
    ["inaccessible", "The folder cannot be read. Check its permissions."],
    ["invalidInput", "That is not a valid folder path."],
  ] as const)("explains a %s error in the user's words, with the path", async (kind, text) => {
    failOpening("/work/broken", kind);
    render(<WelcomeScreen />);

    await userEvent.click(screen.getByRole("button", { name: /Open folder…/ }));

    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("Could not open the folder");
    expect(alert).toHaveTextContent(text);
    expect(alert).toHaveTextContent("/work/broken");
    expect(alert).not.toHaveTextContent("raw backend text");
  });

  it("explains an unexpected failure (the picker itself broke)", async () => {
    vi.mocked(api.pickFolder).mockRejectedValueOnce(new Error("no portal"));
    render(<WelcomeScreen />);

    await userEvent.click(screen.getByRole("button", { name: /Open folder…/ }));

    expect(screen.getByRole("alert")).toHaveTextContent("Something went wrong. Try again.");
  });

  it("lets the user dismiss the error", async () => {
    failOpening("/work/broken", "pathNotFound");
    render(<WelcomeScreen />);
    await userEvent.click(screen.getByRole("button", { name: /Open folder…/ }));

    await userEvent.click(screen.getByRole("button", { name: "Dismiss" }));

    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("speaks Spanish, error messages included", async () => {
    failOpening("/work/broken", "notADirectory");
    await act(() => i18n.changeLanguage("es"));
    render(<WelcomeScreen />);

    expect(screen.getByRole("heading", { name: "Te damos la bienvenida" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: /Abrir carpeta…/ }));

    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("No se pudo abrir la carpeta");
    expect(alert).toHaveTextContent("Esa ruta no es una carpeta.");
  });

  it("shows nothing to click until the open projects are known (no flash of the welcome)", () => {
    useProjectsStore.setState({ loaded: false });
    render(<WelcomeScreen />);

    expect(screen.getByRole("main")).toBeInTheDocument();
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });
});

describe("welcome screen: recent projects", () => {
  const MINUTE = 60_000;
  const recentAlpha: RecentProjectView = { ...alpha, isOpen: false, lastOpenedAt: Date.now() - 5 * MINUTE };
  const recentBeta: RecentProjectView = {
    id: "p-beta",
    name: "beta",
    root: "/work/beta",
    isOpen: true,
    lastOpenedAt: Date.now() - 3 * 24 * 60 * MINUTE,
  };

  async function renderWith(recents: RecentProjectView[]) {
    vi.mocked(api.listRecentProjects).mockResolvedValue(recents);
    render(<WelcomeScreen />);
    await act(async () => {
      await flushPromises();
    });
  }

  const recentList = () => screen.getByRole("list", { name: "Recent projects" });

  it("lists them next to Open folder…, most recent first, with folder and when", async () => {
    await renderWith([recentAlpha, recentBeta]);

    expect(screen.getByRole("button", { name: /Open folder…/ })).toBeInTheDocument();
    const buttons = within(recentList()).getAllByRole("button");
    expect(buttons.map((b) => b.textContent)).toEqual([
      expect.stringContaining("alpha"),
      expect.stringContaining("beta"),
    ]);
    const first = within(recentList()).getByRole("button", { name: "alpha" });
    expect(first).toHaveAccessibleDescription(/\/work\/alpha/);
    expect(first).toHaveAccessibleDescription(/Opened 5 minutes ago/);
  });

  it("flags the ones that are open", async () => {
    await renderWith([recentAlpha, recentBeta]);

    expect(within(recentList()).getByRole("button", { name: "beta" })).toHaveAccessibleDescription(/Open now/);
    expect(within(recentList()).getByRole("button", { name: "alpha" })).not.toHaveAccessibleDescription(/Open now/);
  });

  it("shows no list when there are none", async () => {
    await renderWith([]);

    expect(api.listRecentProjects).toHaveBeenCalled();
    expect(screen.queryByRole("list", { name: "Recent projects" })).not.toBeInTheDocument();
  });

  it("clicking one reopens it, without the picker", async () => {
    vi.mocked(api.openProject).mockResolvedValueOnce(alpha);
    await renderWith([recentAlpha]);

    await userEvent.click(within(recentList()).getByRole("button", { name: "alpha" }));

    expect(api.pickFolder).not.toHaveBeenCalled();
    expect(api.openProject).toHaveBeenCalledWith("/work/alpha");
    expect(useProjectsStore.getState().activeProjectId).toBe(alpha.id);
  });

  it("explains why one could not be reopened", async () => {
    vi.mocked(api.openProject).mockRejectedValueOnce({ kind: "pathNotFound", message: "x" });
    await renderWith([recentAlpha]);

    await userEvent.click(within(recentList()).getByRole("button", { name: "alpha" }));

    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("The folder does not exist.");
    expect(alert).toHaveTextContent("/work/alpha");
  });

  it("speaks Spanish", async () => {
    await act(() => i18n.changeLanguage("es"));
    await renderWith([recentBeta]);

    const list = screen.getByRole("list", { name: "Proyectos recientes" });
    expect(within(list).getByRole("button", { name: "beta" })).toHaveAccessibleDescription(/hace 3 días/);
  });
});
