import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView } from "@/bindings";
import * as api from "@/features/runs/adapters/runsApi";
import { runConfiguration } from "@/features/runs/domain/runs.fixtures";
import { i18n } from "@/shared/i18n";
import { RunSettingsPage } from "./RunSettingsPage";
import { settle } from "@/shared/testing/settle";

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/runs/adapters/runsApi", async (importOriginal) =>
  (await import("@/features/runs/adapters/runsApi.fake")).mockRunsApi(importOriginal),
);

const alpha: ProjectView = { id: "p-alpha", name: "alpha", root: "/work/alpha", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };
const mine = runConfiguration({ key: "user:1", name: "api", command: "cargo run", origin: "userDefined", saved: true });

async function renderPage() {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <RunSettingsPage project={alpha} context={null} />
    </StrictMode>,
  );
  await settle();
  return { user, page: screen.getByRole("region", { name: "Run configurations" }) };
}

async function speakSpanish() {
  await act(async () => {
    await i18n.changeLanguage("es");
  });
}

beforeEach(() => {
  vi.mocked(api.listRunConfigurations).mockResolvedValue([mine]);
});

describe("Project settings → Run: messages follow the language", () => {
  it("re-renders a validation message in Spanish after a language switch", async () => {
    const { user, page } = await renderPage();
    await user.click(within(page).getByRole("button", { name: "Add configuration" }));
    await user.click(within(page).getByRole("button", { name: "Save" }));
    expect(within(page).getByRole("alert")).toHaveTextContent("Give it a name and a command.");

    await speakSpanish();

    expect(within(page).getByRole("alert")).toHaveTextContent("Ponle un nombre y un comando.");
  });

  it("re-renders a failed save in Spanish, keeping the backend's detail", async () => {
    vi.mocked(api.saveRunConfiguration).mockRejectedValue({ kind: "invalidConfiguration", message: "bad port" });
    const { user, page } = await renderPage();
    await user.click(within(page).getByRole("button", { name: "Add configuration" }));
    const form = within(page).getByRole("form", { name: "New configuration" });
    await user.type(within(form).getByLabelText("Name"), "web");
    await user.type(within(form).getByLabelText("Command"), "pnpm dev");
    await user.click(within(form).getByRole("button", { name: "Save" }));
    await settle();
    expect(within(form).getByRole("alert")).toHaveTextContent("Check the configuration: bad port");

    await speakSpanish();

    expect(within(form).getByRole("alert")).toHaveTextContent("Revisa la configuración: bad port");
  });

  it("re-renders a failed delete in Spanish", async () => {
    vi.mocked(api.deleteRunConfiguration).mockRejectedValue({ kind: "configurationNotFound", message: "" });
    const { user, page } = await renderPage();
    await user.click(within(page).getByRole("button", { name: "Delete api" }));
    await settle();
    expect(within(page).getByRole("alert")).toHaveTextContent("That configuration no longer exists.");

    await speakSpanish();

    expect(within(page).getByRole("alert")).toHaveTextContent("Esa configuración ya no existe.");
  });
});
