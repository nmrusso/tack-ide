import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { PanelStatus, WatchOffNote } from "./panel-status";

describe("PanelStatus", () => {
  it("announces loading", async () => {
    await renderApp(() => <PanelStatus state="loading">Loading skills…</PanelStatus>);
    expect(screen.getByRole("status")).toHaveTextContent("Loading skills…");
  });

  it("says when there is nothing to show, without an alert", async () => {
    await renderApp(() => <PanelStatus state="empty">No skills here</PanelStatus>);
    expect(screen.getByText("No skills here")).toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("shows an error as an alert with Try again", async () => {
    const onRetry = vi.fn();
    const { user } = await renderApp(() => (
      <PanelStatus state="error" retry={{ label: "Try again", onRetry }}>
        The catalog could not be read.
      </PanelStatus>
    ));
    expect(screen.getByRole("alert")).toHaveTextContent("The catalog could not be read.");
    await user.click(screen.getByRole("button", { name: "Try again" }));
    expect(onRetry).toHaveBeenCalledOnce();
  });

  it("shows an error without a button when it cannot be retried", async () => {
    await renderApp(() => <PanelStatus state="error">The document could not be read.</PanelStatus>);
    expect(screen.getByRole("alert")).toHaveTextContent("The document could not be read.");
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });
});

describe("WatchOffNote", () => {
  it("says live updates are off and offers Try again", async () => {
    const onRetry = vi.fn();
    const { user } = await renderApp(() => (
      <WatchOffNote retry={{ label: "Try again", onRetry }}>Live updates are off for this folder.</WatchOffNote>
    ));
    expect(screen.getByRole("note")).toHaveTextContent("Live updates are off for this folder.");
    await user.click(screen.getByRole("button", { name: "Try again" }));
    expect(onRetry).toHaveBeenCalledOnce();
  });

  it("has no button without a retry", async () => {
    await renderApp(() => <WatchOffNote>Live updates are off.</WatchOffNote>);
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });
});
