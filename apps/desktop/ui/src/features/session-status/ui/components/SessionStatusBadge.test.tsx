import { act, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { SessionStatusView } from "@/bindings";
import { i18n } from "@/shared/i18n";
import type { SubagentsActivity } from "@/features/session-status/domain/describeSessionStatus";
import { SessionStatusBadge } from "./SessionStatusBadge";

const cases: [SessionStatusView, string, string][] = [
  [{ state: "starting" }, "Starting", "pending"],
  [{ state: "running" }, "Running", "pending"],
  [{ state: "working" }, "Working", "working"],
  [{ state: "waiting", reason: "permission" }, "Waiting for your permission", "waiting"],
  [{ state: "waiting", reason: "question" }, "Waiting for your answer", "waiting"],
  [{ state: "waiting", reason: "planApproval" }, "Waiting for plan approval", "waiting"],
  [{ state: "waiting", reason: "unknown" }, "Waiting for you", "waiting"],
  [{ state: "idle" }, "Idle", "idle"],
  [{ state: "exited", code: 0 }, "Exited (code 0)", "ended"],
  [{ state: "exited", code: 137 }, "Exited (code 137)", "error"],
  [{ state: "failed", failure: { kind: "cwdMissing", path: "/work/gone" } }, "Failed: the folder /work/gone no longer exists", "error"],
  [{ state: "failed", failure: { kind: "providerNotInstalled", provider: "codex" } }, "Failed: Codex is not installed", "error"],
  // The backend's technical reason (English) is not shown.
  [{ state: "failed", failure: { kind: "spawnFailed", reason: "ENOENT: spawn" } }, "Failed: its CLI could not be started", "error"],
];

// What its subagents do, with each own status: the tone and the words of the session as a whole.
const withSubagents: [SessionStatusView, SubagentsActivity, string, string][] = [
  [{ state: "idle" }, "working", "Working in the background", "background"],
  [{ state: "idle" }, "waiting", "A subagent waits for you", "waiting"],
  [{ state: "idle" }, "none", "Idle", "idle"],
  [{ state: "running" }, "working", "Working in the background", "background"],
  [{ state: "working" }, "working", "Working", "working"],
  [{ state: "working" }, "waiting", "A subagent waits for you", "waiting"],
  // Its own request says what it waits for.
  [{ state: "waiting", reason: "permission" }, "waiting", "Waiting for your permission", "waiting"],
  [{ state: "waiting", reason: "question" }, "working", "Waiting for your answer", "waiting"],
  [{ state: "starting" }, "waiting", "Starting", "pending"],
  [{ state: "exited", code: 0 }, "waiting", "Exited (code 0)", "ended"],
  [{ state: "exited", code: 1 }, "working", "Exited (code 1)", "error"],
];

describe("SessionStatusBadge", () => {
  it.each(withSubagents)("with %o and subagents %s, says %s", (status, subagents, label, tone) => {
    render(<SessionStatusBadge status={status} subagents={subagents} variant="dot" />);

    const badge = screen.getByRole("img", { name: label });
    expect(badge).toHaveAttribute("data-tone", tone);
    expect(badge).toHaveAttribute("title", label);
  });

  it("draws work in the background as a ring, told apart from the main agent's dot by its shape", () => {
    const { container } = render(<SessionStatusBadge status={{ state: "idle" }} subagents="working" variant="dot" />);

    expect(container.querySelector(".border-sky-500.bg-transparent")).toBeInTheDocument();
  });

  it.each(cases)("maps %o to its label and tone", (status, label, tone) => {
    render(<SessionStatusBadge status={status} />);

    const badge = screen.getByRole("img", { name: label });
    expect(badge).toHaveAttribute("data-tone", tone);
    expect(badge).toHaveAttribute("title", label);
    expect(screen.getByText(label)).toBeInTheDocument();
  });

  it("shows only the dot (label as its accessible name) in the dot variant", () => {
    render(<SessionStatusBadge status={{ state: "waiting", reason: "question" }} variant="dot" />);

    expect(screen.getByRole("img", { name: "Waiting for your answer" })).toHaveAttribute(
      "data-tone",
      "waiting",
    );
    expect(screen.queryByText("Waiting for your answer")).not.toBeInTheDocument();
  });

  it("words why a session failed in the user's language", async () => {
    render(<SessionStatusBadge status={{ state: "failed", failure: { kind: "providerNotInstalled", provider: "claude" } }} />);

    await act(() => i18n.changeLanguage("es"));

    expect(screen.getByRole("img", { name: "Falló: Claude no está instalado" })).toBeInTheDocument();
  });

  it("follows the language", async () => {
    render(<SessionStatusBadge status={{ state: "waiting", reason: "planApproval" }} />);

    await act(() => i18n.changeLanguage("es"));

    expect(screen.getByRole("img", { name: "Esperando que apruebes el plan" })).toBeInTheDocument();
  });
});
