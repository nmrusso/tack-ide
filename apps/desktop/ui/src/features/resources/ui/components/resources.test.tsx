import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/resources/adapters/resourcesApi";
import { appRow, sessionRow, usageSample } from "@/features/resources/domain/resourceUsage.fixtures";
import type { ResourceUsage } from "@/features/resources/domain/types";
import { session } from "@/features/sessions/testing";
import { useSessionsStore } from "@/features/sessions";
import { appSettings } from "@/features/settings/testing";
import { useAppSettingsStore } from "@/features/settings";
import { i18n } from "@/shared/i18n";
import { attachShortcutDispatcher, resetShortcutHandlers, resetShortcutOverrides } from "@/shared/shortcuts";
import { ResourceButton } from "./ResourceButton";
import { FULL_INTERVAL_MS, useResources } from "../hooks/useResources";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/resources/adapters/resourcesApi", async () => (await import("@/features/resources/adapters/resourcesApi.fake")).mockResourcesApi());

const MiB = 1024 * 1024;
const GiB = 1024 * MiB;

let sampled: ((usage: ResourceUsage) => void) | undefined;
let detach: () => void = () => undefined;

/** Resources as the app mounts them: the wiring at the root, the button in the sessions header. */
function Harness() {
  useResources();
  return <ResourceButton />;
}

function withRefresh(secs: number) {
  const settings = appSettings();
  useAppSettingsStore.setState({ settings: { ...settings, general: { ...settings.general, resourceTotalRefreshSecs: secs } } });
}

async function renderResources() {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <Harness />
    </StrictMode>,
  );
  await settle();
  return user;
}

function emit(usage: ResourceUsage) {
  act(() => {
    sampled?.(usage);
  });
}

/** The watch calls in order, as `detail:interval` / `-detail`. */
function watchLog(): string[] {
  const calls: [number, string][] = [
    ...vi.mocked(api.watchResourceUsage).mock.calls.map(
      ([detail, ms], index): [number, string] => [vi.mocked(api.watchResourceUsage).mock.invocationCallOrder[index] ?? 0, `${detail}:${ms}`],
    ),
    ...vi.mocked(api.unwatchResourceUsage).mock.calls.map(
      ([detail], index): [number, string] => [vi.mocked(api.unwatchResourceUsage).mock.invocationCallOrder[index] ?? 0, `-${detail}`],
    ),
  ];
  return calls.sort((a, b) => a[0] - b[0]).map(([, call]) => call);
}

/** What is still watched once every watch and unwatch is applied in order. */
function watched(): string[] {
  const live = new Map<string, string>();
  for (const call of watchLog()) {
    if (call.startsWith("-")) live.delete(call.slice(1));
    else live.set(call.split(":")[0] ?? "", call);
  }
  return [...live.values()].sort();
}

const button = () => screen.getByRole("button", { name: /^Resources/ });
const popover = () => screen.getByRole("dialog", { name: "Resources" });
const bodyRows = () =>
  within(popover())
    .getAllByRole("row")
    .filter((row) => row.hasAttribute("data-row"));

function bodyRow(index: number): HTMLElement {
  const row = bodyRows()[index];
  if (!row) throw new Error(`no row ${index}`);
  return row;
}

const fullSample = () =>
  usageSample({
    rows: [
      sessionRow({ sessionId: "s-1", name: "api", projectName: "acme", cpuPercent: 1.5, memoryBytes: 300 * MiB, processCount: 4 }),
      sessionRow({
        sessionId: "s-2",
        name: "web",
        projectName: "shop",
        cpuPercent: 30,
        memoryBytes: 120 * MiB,
        processCount: 2,
        top: [
          { pid: 4242, name: "node", cpuPercent: 26, memoryBytes: 90 * MiB },
          { pid: 4100, name: "codex", cpuPercent: 4, memoryBytes: 30 * MiB },
        ],
      }),
      appRow({ cpuPercent: 0.5, memoryBytes: 2 * GiB, processCount: 6 }),
    ],
  });

beforeEach(() => {
  resetShortcutHandlers();
  vi.mocked(api.watchResourceUsage).mockClear();
  vi.mocked(api.unwatchResourceUsage).mockClear();
  detach = attachShortcutDispatcher();
  sampled = undefined;
  vi.mocked(api.onResourceUsageChanged).mockImplementation((listener) => {
    sampled = listener;
    return Promise.resolve(() => undefined);
  });
  withRefresh(30);
});

afterEach(() => {
  detach();
  resetShortcutOverrides();
});

describe("resources: the button's total", () => {
  it("watches the total in the background at the setting's interval, once under StrictMode", async () => {
    await renderResources();

    expect(watched()).toEqual(["totals:30000"]);
    expect(api.watchResourceUsage).not.toHaveBeenCalledWith("full", expect.anything());
  });

  it("shows the total CPU (a share of the whole machine) and memory once a sample arrives, colored when high", async () => {
    await renderResources();
    expect(button()).toHaveAccessibleName("Resources");

    emit(usageSample({ detail: "totals", cpuCount: 16, totals: { cpuPercent: 8.125, memoryBytes: 1.84 * GiB, processCount: 9 } }));
    expect(button()).toHaveTextContent("8.1% · 1.8 GB");
    expect(button()).toHaveAccessibleName("Resources: 8.1% CPU (1.3 of 16 cores), 1.8 GB memory");
    expect(button().className).not.toMatch(/text-usage/);

    emit(usageSample({ detail: "totals", cpuCount: 8, totals: { cpuPercent: 52, memoryBytes: 2 * GiB, processCount: 9 } }));
    expect(button().className).toMatch(/text-usage-critical/);
  });

  it("with the setting off: no background sampling and just the icon", async () => {
    withRefresh(0);
    await renderResources();
    emit(usageSample({ detail: "totals", totals: { cpuPercent: 12, memoryBytes: GiB, processCount: 3 } }));

    expect(watched()).toEqual([]);
    expect(button()).toHaveAccessibleName("Resources");
    expect(button()).toHaveTextContent("");
  });

  it("follows a change of the setting", async () => {
    await renderResources();

    act(() => {
      withRefresh(60);
    });
    expect(watched()).toEqual(["totals:60000"]);

    act(() => {
      withRefresh(0);
    });
    expect(watched()).toEqual([]);
  });
});

describe("resources: the popover", () => {
  it("opens on click, samples in full every 2 s while open and goes back to the total on close", async () => {
    const user = await renderResources();

    await user.click(button());
    expect(popover()).toBeInTheDocument();
    expect(within(popover()).getByRole("status")).toHaveTextContent("Measuring…");
    expect(watched()).toEqual([`full:${FULL_INTERVAL_MS}`, "totals:30000"]);

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(watched()).toEqual(["totals:30000"]);
  });

  it("lists a row per session with its project, the app last, and the totals", async () => {
    const user = await renderResources();
    await user.click(button());
    emit(fullSample());

    const rows = bodyRows();
    expect(rows.map((row) => within(row).getByRole("rowheader").textContent)).toEqual([
      "webshop",
      "apiacme",
      expect.stringMatching(/^This app/),
    ]);
    expect(within(bodyRow(0)).getByText("30%").className).toMatch(/text-usage-high/);
    expect(within(bodyRow(1)).getByText("1.5%").className).not.toMatch(/text-usage/);
    expect(within(bodyRow(2)).getByText("2 GB").className).toMatch(/text-usage-high/);
    expect(within(popover()).getByRole("rowheader", { name: "Total" }).closest("tr")).toHaveTextContent("32%");
    expect(popover()).toHaveTextContent("CPU is a share of the whole machine: 100% = all 8 cores busy.");
  });

  it("tells how many cores a CPU figure is in its tooltip", async () => {
    const user = await renderResources();
    await user.click(button());
    emit(fullSample());

    expect(within(bodyRow(0)).getByText("30%")).toHaveAttribute("title", "2.4 of 8 cores");
    const total = within(popover()).getByRole("rowheader", { name: "Total" }).closest("tr");
    expect(within(total ?? popover()).getByText("32%")).toHaveAttribute("title", "2.6 of 8 cores");
    await user.click(within(popover()).getByRole("button", { name: "Show the busiest processes of web" }));
    expect(within(popover()).getByText("26%")).toHaveAttribute("title", "2.1 of 8 cores");
  });

  it("sorts by memory or CPU", async () => {
    const user = await renderResources();
    await user.click(button());
    emit(fullSample());

    await user.click(within(popover()).getByRole("button", { name: "Memory" }));
    expect(bodyRows().map((row) => row.getAttribute("data-row"))).toEqual(["session:s-1", "session:s-2", "app"]);

    await user.click(within(popover()).getByRole("button", { name: "CPU" }));
    expect(bodyRows().map((row) => row.getAttribute("data-row"))).toEqual(["session:s-2", "session:s-1", "app"]);
  });

  it("expands a row to its busiest processes", async () => {
    const user = await renderResources();
    await user.click(button());
    emit(fullSample());

    await user.click(within(popover()).getByRole("button", { name: "Show the busiest processes of web" }));

    const top = within(popover()).getByRole("list", { name: "Busiest processes of web" });
    expect(within(top).getAllByRole("listitem").map((item) => item.textContent)).toEqual([
      "nodePID 424226%90 MB",
      "codexPID 41004%30 MB",
    ]);
    expect(within(popover()).getByRole("button", { name: "Hide the busiest processes of web" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
  });

  it("draws each row's CPU since it opened", async () => {
    const user = await renderResources();
    await user.click(button());
    emit(fullSample());
    emit(fullSample());

    expect(bodyRow(0).querySelector("polyline")).not.toBeNull();
  });

  it("clicking a session's row goes to that session and closes", async () => {
    const activate = vi.fn();
    useSessionsStore.setState({ sessions: [session("s-1")], activate });
    const user = await renderResources();
    await user.click(button());
    emit(fullSample());

    await user.click(bodyRow(1));

    expect(activate).toHaveBeenCalledWith("s-1");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(watched()).toEqual(["totals:30000"]);
  });

  it("opens and closes with its rebindable shortcut, shown in the tooltip", async () => {
    const user = await renderResources();
    expect(button()).toHaveAttribute("title", "Resources (Ctrl+Shift+M)");

    await user.keyboard("{Control>}{Shift>}M{/Shift}{/Control}");
    expect(popover()).toBeInTheDocument();
    await user.keyboard("{Control>}{Shift>}M{/Shift}{/Control}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    const user = await renderResources();
    await user.click(screen.getByRole("button", { name: /^Recursos/ }));
    emit(fullSample());

    const dialog = screen.getByRole("dialog", { name: "Recursos" });
    expect(within(dialog).getByRole("columnheader", { name: "Memoria" })).toBeInTheDocument();
    expect(within(dialog).getByText("Esta app")).toBeInTheDocument();
  });
});
