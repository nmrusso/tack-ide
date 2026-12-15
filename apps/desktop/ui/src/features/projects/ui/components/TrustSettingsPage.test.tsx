import { screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/projects/adapters/projectsApi";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { i18n } from "@/shared/i18n";
import { rejectWith } from "@/shared/testing/mockApi";
import { renderApp } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { emitProjectTrustChanged, resetProjectsApiFake } from "../../adapters/projectsApi.fake";
import { alpha } from "../../domain/projects.fixtures";
import { useProjectsEvents } from "../hooks/useProjectsEvents";
import { TrustSettingsPage } from "./TrustSettingsPage";

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("../../adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/projects/adapters/worktreesApi", async (importOriginal) =>
  (await import("../../adapters/worktreesApi.fake")).mockWorktreesApi(importOriginal),
);

function Page() {
  useProjectsEvents();
  const project = useProjectsStore((s) => s.projects[0]);
  return project ? <TrustSettingsPage project={project} /> : null;
}

async function renderPage(trusted: boolean) {
  useProjectsStore.setState({ projects: [{ ...alpha, trusted }] });
  const { user } = await renderApp(Page);
  return user;
}

const button = (name: string) => screen.getByRole("button", { name });

beforeEach(() => {
  resetProjectsApiFake();
  vi.mocked(api.setProjectTrust).mockImplementation((id, trusted) => Promise.resolve({ ...alpha, id, trusted }));
});

describe("project settings: Trust", () => {
  it("trusts the project after one confirmation that says what it allows and what it does not cover", async () => {
    const user = await renderPage(false);
    expect(screen.getByRole("status")).toHaveTextContent("You have not trusted this project");
    expect(button("Trust the project…")).toHaveAccessibleDescription(/the changes list may be inaccurate or fail to load/);

    await user.click(button("Trust the project…"));
    const dialog = screen.getByRole("alertdialog", { name: "Trust alpha?" });
    expect(dialog).toHaveAccessibleDescription(/Language servers will be able to run the project's code/);
    expect(dialog).toHaveAccessibleDescription(/the code assistant to load its settings and hooks/);
    expect(dialog).toHaveAccessibleDescription(/git will be able to run programs the project configures and download files it is missing/);
    expect(dialog).toHaveAccessibleDescription(/Agent sessions you start do not depend on it/);
    expect(within(dialog).getByRole("button", { name: "Cancel" })).toHaveFocus();
    expect(api.setProjectTrust).not.toHaveBeenCalled();

    await user.click(within(dialog).getByRole("button", { name: "Trust the project" }));
    await settle();

    expect(api.setProjectTrust).toHaveBeenCalledExactlyOnceWith(alpha.id, true);
    expect(screen.getByRole("status")).toHaveTextContent("You trust this project");
    expect(button("Stop trusting")).toHaveFocus();
  });

  it("changes nothing when the confirmation is cancelled", async () => {
    const user = await renderPage(false);
    await user.click(button("Trust the project…"));

    await user.keyboard("{Escape}");
    await settle();

    expect(api.setProjectTrust).not.toHaveBeenCalled();
    expect(button("Trust the project…")).toHaveFocus();
  });

  it("takes the trust back at once", async () => {
    const user = await renderPage(true);

    await user.click(button("Stop trusting"));
    await settle();

    expect(api.setProjectTrust).toHaveBeenCalledExactlyOnceWith(alpha.id, false);
    expect(screen.getByRole("status")).toHaveTextContent("You have not trusted this project");
  });

  it("follows a change made elsewhere", async () => {
    await renderPage(false);

    emitProjectTrustChanged({ projectId: alpha.id, trusted: true });

    expect(screen.getByRole("status")).toHaveTextContent("You trust this project");
  });

  it("says why it could not be saved, and stays as it was", async () => {
    vi.mocked(api.setProjectTrust).mockImplementation(() => rejectWith("storageReadOnly"));
    const user = await renderPage(true);

    await user.click(button("Stop trusting"));
    await settle();

    expect(screen.getByRole("alert")).toHaveTextContent("Changes cannot be saved: the app's data is read-only on this run.");
    expect(screen.getByRole("status")).toHaveTextContent("You trust this project");
  });

  it("is translated", async () => {
    await i18n.changeLanguage("es");
    const user = await renderPage(false);
    expect(screen.getByRole("status")).toHaveTextContent("Todavía no confías en este proyecto");

    await user.click(button("Confiar en el proyecto…"));

    expect(screen.getByRole("alertdialog", { name: "¿Confiar en alpha?" })).toBeInTheDocument();
  });
});
