import { resetAppBackend } from "@/app/testing/appBackend";
import { screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { alpha } from "@/features/projects/testing";
import { seedRestorableSessions } from "@/features/sessions/testing";
import { appSettingsIn, seedSettings } from "@/features/settings/testing";
import { i18n } from "@/shared/i18n";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { installFakeBackend, sddBackend } from "@/features/workflows/testing";
import { App } from "../App";
import { catalogs, resources } from "./resources";

beforeEach(async () => {
  resetAppBackend();
  installFakeResizeObserver();
  // The workflows fake has no default answers: the app needs a backend behind it to start.
  type WorkflowsApi = Parameters<typeof installFakeBackend>[0];
  installFakeBackend(await vi.importMock<WorkflowsApi>("@/features/workflows/adapters/workflowsApi"), sddBackend());
});

function flatten(value: object, prefix = ""): [string, string][] {
  return Object.entries(value).flatMap(([key, child]): [string, string][] =>
    typeof child === "string" ? [[`${prefix}${key}`, child]] : flatten(child as object, `${prefix}${key}.`),
  );
}

const keysOf = (catalog: object) =>
  flatten(catalog)
    .map(([key]) => key)
    .sort();

/** Every key → text of a language, sorted by key: the snapshot that keeps keys and texts from changing silently. */
function snapshotOf(catalog: object): string {
  const sorted = flatten(catalog).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  return `${JSON.stringify(Object.fromEntries(sorted), null, 2)}\n`;
}

describe("translation resources", () => {
  // The snapshots were written from the catalogs before they moved to their features, with the
  // renames of that move applied (recentProjects/worktrees → projects.*, restore/panes → sessions.*,
  // provider names → providers.names / providers.cliNames), then the pane grid's own move to the
  // workbench (sessions.panes.* → workbench.panes.*, sessions.main.empty → workbench.main.empty; same
  // texts). Update them only for a deliberate change.
  it("keeps every English key and text", async () => {
    await expect(snapshotOf(resources.en)).toMatchFileSnapshot("./__snapshots__/catalog.en.json");
  });

  it("keeps every Spanish key and text", async () => {
    await expect(snapshotOf(resources.es)).toMatchFileSnapshot("./__snapshots__/catalog.es.json");
  });

  it("names the app Tack IDE in every language", () => {
    expect(resources.en.app.name).toBe("Tack IDE");
    expect(resources.es.app.name).toBe("Tack IDE");
  });

  it("has the same keys in en and es, feature by feature", () => {
    for (const [name, catalog] of Object.entries(catalogs)) {
      expect(keysOf(catalog.es), name).toEqual(keysOf(catalog.en));
    }
  });

  it("has no empty Spanish strings", () => {
    const empty = flatten(resources.es).filter(([, text]) => text.trim().length === 0);
    expect(empty).toEqual([]);
  });

  it("mounts each catalog under its own name and nothing else", () => {
    expect(Object.keys(resources.en).sort()).toEqual(Object.keys(catalogs).sort());
    for (const [name, catalog] of Object.entries(catalogs)) {
      expect(resources.en[name as keyof typeof resources.en], name).toBe(catalog.en);
      expect(resources.es[name as keyof typeof resources.es], name).toBe(catalog.es);
    }
  });

  it("names each provider in one place, owned by providers", () => {
    const names = ["Claude", "Claude Code", "Codex"];
    const providerNames = flatten(resources.en)
      .filter(([, text]) => names.includes(text))
      .map(([key]) => key);
    expect(providerNames.sort()).toEqual([
      // Where a skill comes from (Codex's own folder), not a provider's name.
      "catalog.source.codex",
      "catalog.sourceWord.codex",
      "providers.cliNames.claude",
      "providers.cliNames.codex",
      "providers.names.claude",
      "providers.names.codex",
    ]);
  });

  it("switches language at runtime", async () => {
    expect(i18n.t("layout.sidebar.sessions")).toBe("Sessions");
    await i18n.changeLanguage("es");
    expect(i18n.t("layout.sidebar.sessions")).toBe("Sesiones");
  });
});

describe("the app in Spanish", () => {
  it("shows feature texts and provider names from the assembled resources", async () => {
    seedRestorableSessions([
      {
        id: "s1",
        name: null,
        provider: "claude",
        projectId: alpha.id,
        projectName: alpha.name,
        projectRoot: alpha.root,
        projectOpen: false,
        cwd: alpha.root,
        status: { state: "interrupted" },
        lastActiveAt: Date.now(),
        restorable: true,
        notRestorableReason: null,
      },
    ]);
    seedSettings(appSettingsIn("es"));
    await renderApp(App);

    const dialog = await screen.findByRole("dialog", { name: "Restaura tus sesiones" });
    expect(within(dialog).getByText("Sesión de Claude")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Te damos la bienvenida", hidden: true })).toBeInTheDocument();
  });
});
