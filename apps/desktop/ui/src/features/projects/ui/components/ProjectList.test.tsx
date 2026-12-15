import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/projects/adapters/projectsApi";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { resetProjectsApiFake } from "../../adapters/projectsApi.fake";
import { alpha, beta } from "@/features/projects/domain/projects.fixtures";
import { i18n } from "@/shared/i18n";
import { ProjectList } from "./ProjectList";

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("../../adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);


function group(name: string): HTMLElement {
  return screen.getByRole("listitem", { name });
}

beforeEach(() => {
  resetProjectsApiFake();
  useProjectsStore.setState({ loaded: true, projects: [alpha, beta], activeProjectId: alpha.id });
});

describe("project groups in the sidebar", () => {
  it("lists one group per open project, in order, each with its own content", () => {
    render(<ProjectList renderContent={(project) => <p>{`sessions of ${project.name}`}</p>} />);

    const list = screen.getByRole("list", { name: "Open projects" });
    const items = within(list).getAllByRole("listitem");
    expect(items.map((item) => item.getAttribute("aria-label"))).toEqual(["alpha", "beta"]);
    expect(within(group("alpha")).getByText("sessions of alpha")).toBeInTheDocument();
    expect(within(group("beta")).getByText("sessions of beta")).toBeInTheDocument();
  });

  it("shows a placeholder where the sessions go when nothing renders them", () => {
    render(<ProjectList />);

    expect(within(group("alpha")).getByText("No sessions yet")).toBeInTheDocument();
  });

  it("shows the root folder as the header's tooltip", () => {
    render(<ProjectList />);

    const header = within(group("beta")).getByRole("button", { name: "beta" });
    expect(header).toHaveAttribute("title", "/work/beta");
  });

  it("marks the active project and activates another one on click", async () => {
    render(<ProjectList />);
    const alphaHeader = within(group("alpha")).getByRole("button", { name: "alpha" });
    const betaHeader = within(group("beta")).getByRole("button", { name: "beta" });
    expect(alphaHeader).toHaveAttribute("aria-current", "true");
    expect(betaHeader).not.toHaveAttribute("aria-current");

    await userEvent.click(betaHeader);

    expect(useProjectsStore.getState().activeProjectId).toBe(beta.id);
    expect(betaHeader).toHaveAttribute("aria-current", "true");
    expect(alphaHeader).not.toHaveAttribute("aria-current");
  });

  it("collapses and expands a group, keeping its content mounted", async () => {
    render(<ProjectList renderContent={(project) => <p>{`sessions of ${project.name}`}</p>} />);
    const toggle = within(group("alpha")).getByRole("button", { name: "Collapse alpha" });
    expect(toggle).toHaveAttribute("aria-expanded", "true");

    await userEvent.click(toggle);

    const expand = within(group("alpha")).getByRole("button", { name: "Expand alpha" });
    expect(expand).toHaveAttribute("aria-expanded", "false");
    expect(within(group("alpha")).getByText("sessions of alpha")).not.toBeVisible();
    expect(within(group("beta")).getByText("sessions of beta")).toBeVisible();

    await userEvent.click(expand);

    expect(within(group("alpha")).getByText("sessions of alpha")).toBeVisible();
  });

  it("closes a project from its group", async () => {
    render(<ProjectList />);

    await userEvent.click(within(group("alpha")).getByRole("button", { name: "Close project alpha" }));

    expect(api.closeProject).toHaveBeenCalledWith(alpha.id);
    expect(screen.queryByRole("listitem", { name: "alpha" })).not.toBeInTheDocument();
    expect(useProjectsStore.getState().activeProjectId).toBe(beta.id);
  });

  it("is translated", async () => {
    await act(() => i18n.changeLanguage("es"));
    render(<ProjectList />);

    expect(screen.getByRole("list", { name: "Proyectos abiertos" })).toBeInTheDocument();
    expect(within(group("alpha")).getByRole("button", { name: "Contraer alpha" })).toBeInTheDocument();
    expect(within(group("alpha")).getByRole("button", { name: "Cerrar el proyecto alpha" })).toBeInTheDocument();
    expect(within(group("alpha")).getByText("Todavía no hay sesiones")).toBeInTheDocument();
  });
});
